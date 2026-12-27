//! Read the bound original with the existing single project loader, then publish
//! one undoable edit. The reader never writes to the original or recovery files.
use crate::{
    app::Parfait, document_session::SessionKey, project_loader::LoadResult,
};
use crate::{
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui;
use parfait_core::EditStateId;
use std::{path::PathBuf, time::Duration};

const READ_RESERVATION: u64 = 512 * 1024 * 1024;
#[derive(Clone)]
struct Request {
    owner: SessionKey,
    binding: u64,
    state: EditStateId,
    revision: u64,
    path: PathBuf,
}
struct Reading {
    request: Request,
    id: u64,
    cancelled: bool,
    before: parfait_core::Document,
}
#[derive(Default)]
pub(crate) struct ProjectRevert {
    prompt: Option<Request>,
    reading: Option<Reading>,
    pub(crate) ready: Option<LoadResult>,
}
impl ProjectRevert {
    pub(crate) fn dialog_open(&self) -> bool {
        self.prompt.is_some()
            || self.reading.as_ref().is_some_and(|r| !r.cancelled)
    }
    pub(crate) fn expects(&self, id: u64) -> bool {
        self.reading.as_ref().is_some_and(|r| r.id == id)
    }
    pub(crate) fn source(&self) -> Option<&parfait_core::Document> {
        self.reading.as_ref().map(|r| &r.before)
    }
}
impl Parfait {
    fn revert_target_reason(&self, owner: SessionKey) -> Option<&'static str> {
        let Some(s) = self.documents.get_by_key(owner) else {
            return Some("대상 그림이 닫혔습니다.");
        };
        if self.dialog_open() {
            return Some("현재 편집 창을 마쳐 주세요.");
        }
        if !self.tabs.enabled {
            return Some("여러 그림을 여는 작업 공간에서 사용할 수 있습니다.");
        }
        if s.project.is_none() {
            return Some("먼저 Parfait 작업 파일로 저장해 주세요.");
        }
        if self.workspace.has_drag()
            || self.workspace.resizing
            || self.tools.drag.is_some()
            || s.editing.stroke.is_some()
            || s.editing.layer_edit.is_some()
            || s.layer_ui.list.owns_pointer()
            || s.layer_ui.list.has_name_editor()
            || self.has_pending_region_edit()
        {
            return Some(
                "현재 그리기·선택 처리·레이어·팔레트 조작을 마쳐 주세요.",
            );
        }
        if self.source_saves.pending.contains_key(&owner.document_id) {
            return Some("원본 저장이 끝난 뒤 다시 시도해 주세요.");
        }
        if s.binding_epoch == u64::MAX || s.document.revision == u64::MAX {
            return Some("그림 상태 번호의 한도에 도달했습니다.");
        }
        None
    }
    pub(crate) fn project_revert_reason(&self) -> Option<&'static str> {
        let Some(owner) = self.documents.active_key() else {
            return Some("열린 그림이 없습니다.");
        };
        if self.project_revert.reading.is_some()
            || self.tabs.in_flight.is_some()
            || !self.tabs.pending.is_empty()
            || self.image_import.reserved_bytes() != 0
            || self.psd_import.reserved_bytes() != 0
        {
            return Some("진행 중인 파일 읽기를 마쳐 주세요.");
        }
        self.revert_target_reason(owner)
    }
    pub(crate) fn request_project_revert(&mut self) {
        if let Some(reason) = self.project_revert_reason() {
            self.notice = Some(reason.into());
            return;
        }
        let s = &self.documents.active_session;
        self.project_revert.prompt = Some(Request {
            owner: s.key,
            binding: s.binding_epoch,
            state: s.history.state_id(),
            revision: s.document.revision,
            path: s.project.clone().unwrap(),
        });
    }
    fn valid_revert_request(&self, r: &Request) -> bool {
        self.documents.get_by_key(r.owner).is_some_and(|s| {
            s.binding_epoch == r.binding
                && s.history.state_id() == r.state
                && s.document.revision == r.revision
                && s.project.as_ref() == Some(&r.path)
        })
    }
    fn start_project_revert(&mut self) -> anyhow::Result<()> {
        let request =
            self.project_revert.prompt.take().ok_or_else(|| {
                anyhow::anyhow!("되돌리기 확인 창이 없습니다.")
            })?;
        let result = (|| {
            if let Some(reason) = self.revert_target_reason(request.owner) {
                anyhow::bail!(reason);
            }
            anyhow::ensure!(
                self.valid_revert_request(&request),
                "확인 중에 대상 그림이나 저장 위치가 바뀌었습니다. 다시 시도해 주세요."
            );
            anyhow::ensure!(
                self.tabs.in_flight.is_none()
                    && self.tabs.pending.is_empty()
                    && self.project_revert.reading.is_none()
                    && self.image_import.reserved_bytes() == 0
                    && self.psd_import.reserved_bytes() == 0,
                "다른 원본 읽기가 진행 중입니다."
            );
            // Reading or cancelling must not evict the user's Undo history.
            anyhow::ensure!(
                self.can_reserve_pixel_headroom(READ_RESERVATION),
                "원본을 읽을 메모리가 부족합니다. 다른 그림을 닫고 다시 시도해 주세요."
            );
            let id = self.tabs.next();
            let before = self
                .documents
                .get_by_key(request.owner)
                .unwrap()
                .document
                .clone();
            self.tabs
                .loader
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("원본 읽기 작업자가 없습니다."))?
                .submit_restore(id, request.path.clone(), before.clone())?;
            self.tabs.in_flight = Some(id);
            self.project_revert.reading = Some(Reading {
                request: request.clone(),
                id,
                cancelled: false,
                before,
            });
            Ok(())
        })();
        if result.is_err() {
            self.project_revert.prompt = Some(request);
        }
        result
    }
    fn cancel_project_revert(&mut self) {
        self.project_revert.prompt = None;
        if let Some(reading) = &mut self.project_revert.reading {
            reading.cancelled = true;
        }
        self.tabs.input_barrier = true;
    }
    fn apply_project_revert(
        &mut self,
        r: Request,
        loaded: LoadResult,
    ) -> anyhow::Result<()> {
        if let Some(reason) = self.revert_target_reason(r.owner) {
            anyhow::bail!(reason);
        }
        anyhow::ensure!(
            self.valid_revert_request(&r),
            "읽는 동안 대상 그림이나 저장 위치가 바뀌어 결과를 적용하지 않았습니다."
        );
        loaded.result.map_err(anyhow::Error::msg)?;
        anyhow::ensure!(
            !loaded.fell_back,
            "최신 저장본이 손상되어 되돌리지 않았습니다. 현재 그림과 원본은 그대로 보존했습니다. 복구하려면 다른 이름으로 저장한 뒤 해당 원본을 열어 주세요."
        );
        let head = loaded.source_head.ok_or_else(|| {
            anyhow::anyhow!("원본 저장 정보를 확인하지 못했습니다.")
        })?;
        let digest = loaded.digest.ok_or_else(|| {
            anyhow::anyhow!("원본 그림을 검증하지 못했습니다.")
        })?;
        let prepared = loaded
            .restore
            .ok_or_else(|| anyhow::anyhow!("원본 비교 결과가 없습니다."))?;
        let candidate = prepared.document();
        let s = self.documents.get_by_key(r.owner).unwrap();
        anyhow::ensure!(
            self.documents.logical_bytes() - s.document.logical_pixel_bytes()
                + candidate.logical_pixel_bytes()
                <= self.documents.logical_limit,
            "복원할 그림이 열린 문서의 메모리 한도를 넘습니다."
        );
        // The loader reservation still covers candidate buffers through commit.
        anyhow::ensure!(
            self.can_reserve_pixel_headroom(0),
            "복원할 그림을 보관할 메모리가 부족합니다."
        );
        let mut history = s.history.clone();
        let mut restored = s.document.clone();
        history
            .restore_prepared(&mut restored, prepared, "저장된 상태로 되돌리기")
            .map_err(anyhow::Error::msg)?;
        let selected = s.history_layer_selection();
        let before =
            crate::pixel_selection::SelectionState::capture(&s.document);
        let active = self.documents.active_key() == Some(r.owner);
        if active {
            self.cancel_region_tools();
            self.tools.drag = None;
        }
        let s = self.documents.get_by_key_mut(r.owner).unwrap();
        s.document = restored;
        s.history = history;
        s.edit_reservation = 0;
        s.binding_epoch += 1;
        s.source_head = Some(head);
        s.saved_digest = Some(digest);
        s.saved_edit_state = Some(s.history.state_id());
        s.project_saved_state = Some(s.document.clone());
        s.overwrite_required = false;
        s.untouched_new = false;
        s.selection_recall.observe(before, &s.document);
        s.restore_history_layer_selection(selected);
        let valid_mask = |id| {
            s.document.layers.iter().any(|l| l.id == id && l.mask.is_some())
        };
        s.editing.mask_target =
            s.editing.mask_target.filter(|id| valid_mask(*id));
        s.editing.mask_overlay =
            s.editing.mask_overlay.filter(|id| valid_mask(*id));
        s.view.cancel_gesture();
        if active {
            self.render_cache = Default::default();
        }
        self.tabs.input_barrier = true;
        self.force_save_for(r.owner);
        self.notice = Some("원본 파일의 저장 상태로 되돌렸습니다. 실행 취소로 이전 그림을 복원할 수 있습니다.".into());
        Ok(())
    }
    fn finish_project_revert(&mut self) {
        let Some(loaded) = self.project_revert.ready.take() else {
            return;
        };
        let Some(reading) = self.project_revert.reading.take() else {
            return;
        };
        let result = if reading.cancelled {
            Ok(())
        } else {
            self.apply_project_revert(reading.request, loaded)
        };
        if self.tabs.in_flight == Some(reading.id) {
            self.tabs.in_flight = None;
        }
        if let Err(error) = result {
            self.error = Some(format!("원본 되돌리기 실패: {error:#}"));
        }
    }
    pub(crate) fn project_revert_ui(&mut self, ctx: &egui::Context) {
        if self.project_revert.reading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if self.project_revert.reading.as_ref().is_some_and(|r| r.cancelled) {
            self.finish_project_revert();
            return;
        }
        let request = self.project_revert.prompt.as_ref().or_else(|| {
            self.project_revert.reading.as_ref().map(|r| &r.request)
        });
        let Some(request) = request else {
            return;
        };
        let path = &request.path;
        let loading = self.project_revert.reading.is_some();
        let owner = self.documents.get_by_key(request.owner);
        let valid = self.valid_revert_request(request);
        let mut accept = false;
        let mut cancel = false;
        let id = egui::Id::new(("project_revert", request.owner));
        let output=egui::Modal::new(id).show(ctx,|ui|{
            ui.set_width((ctx.content_rect().width()-48.).clamp(1.,420.));
            ui.heading("저장된 상태로 되돌리기");
            ui.separator();
            let name=crate::ui_text::display_name(&path.file_name().unwrap_or_default().to_string_lossy())
                .replace(char::is_control," ");
            let location=crate::ui_text::display_name(&path.to_string_lossy())
                .replace(char::is_control," ");
            ui.add(egui::Label::new(egui::RichText::new(&name).strong()).truncate()).on_hover_text(&location);
            egui::ScrollArea::vertical()
                .id_salt(id.with("details"))
                .auto_shrink([false,true])
                .max_height((ctx.content_rect().height()-200.).clamp(50.,250.))
                .show(ui,|ui|{
                    if !valid {
                        ui.label("대상 그림이나 저장 위치가 바뀌었습니다. 취소하고 다시 시도하세요.");
                    } else if let Some(session)=owner {
                        let doc=&session.document;
                        ui.label(format!("현재 그림 · {} × {} px · 레이어 {}개",doc.width,doc.height,doc.layers.len()));
                        if session.modified(){
                            ui.strong("저장하지 않은 편집 내용이 원본 파일의 내용으로 바뀝니다.");
                        }else{
                            ui.label("디스크에서 원본을 다시 읽어 외부에서 변경된 내용도 반영합니다.");
                        }
                        let shortcut=self.keymap.hint(Command::Undo);
                        let undo=if shortcut.is_empty(){String::new()}else{format!(" ({shortcut})")};
                        ui.label(format!("그림이 바뀌면 실행 취소{undo}로 이전 상태를 복원할 수 있습니다."));
                    }
                    ui.add(egui::Label::new(egui::RichText::new(&location).weak()).selectable(true).wrap());
                });
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                if loading{
                    ui.spinner();
                    ui.label("원본 파일을 읽는 중…");
                }else{
                    accept=widgets::labeled_action(ui,Icon::Refresh,"되돌리기",
                        "파일을 변경하지 않고 그림을 다시 읽습니다 · Revert to saved",true,valid).clicked();
                }
                cancel=widgets::labeled_action(ui,Icon::Undo,"취소",
                    "현재 그림을 유지합니다 · Cancel · Esc",false,true).clicked();
            });
        });
        if output.is_top_modal && !output.any_popup_open {
            cancel |= ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
        }
        if cancel {
            self.cancel_project_revert();
        }
        if !cancel
            && accept
            && let Err(error) = self.start_project_revert()
        {
            self.notice = Some(format!("되돌릴 수 없습니다: {error:#}"));
        }
        // Keep the modal through this frame's canvas input. Cancellation wins
        // over a result which arrived in the same frame; no click-through edit.
        self.finish_project_revert();
        if cancel || accept || !self.project_revert.dialog_open() {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests;
