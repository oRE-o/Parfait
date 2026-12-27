//! Compact, document-owned original-save activity and conflict decisions.
use super::*;
use crate::widgets::{self, Icon};
use eframe::egui::{self, RichText};
use std::time::Duration;

impl Parfait {
    pub(crate) fn pending_source_for(
        &self,
        owner: SessionKey,
    ) -> Option<&PendingSource> {
        self.source_saves
            .pending
            .get(&owner.document_id)
            .filter(|pending| pending.key.session_epoch == owner.epoch.bytes())
    }

    /// Visible even when the save belongs to an inactive canvas. No file I/O or
    /// artwork clones are needed to show this bounded list of submitted jobs.
    pub(crate) fn source_save_status_ui(&mut self, ui: &mut egui::Ui) {
        let count = self.source_saves.pending.len();
        if count == 0 {
            return;
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        let enabled = !self.dialog_open()
            && !self.workspace.has_drag()
            && !self.workspace.resizing;
        let title = RichText::new(format!("원본 저장 중 · {count}"))
            .size(11.)
            .color(ui.visuals().selection.stroke.color);
        let mut target = None;
        let response = ui
            .add_enabled_ui(enabled, |ui| {
                ui.menu_button(title, |ui| {
                    if let Some(key) = self.save_jobs_menu(ui) {
                        target = Some(key);
                        ui.close();
                    }
                })
            })
            .inner;
        response.response.clone().on_hover_text(
            "다른 탭의 원본 저장과 경과 시간을 확인합니다 · View active saves",
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("source_save_status"),
                response.response.rect,
            )
        });
        if let Some(target) = target
            && self.documents.get_by_key(target).is_some()
        {
            self.activate_document(target.document_id, true);
        }
    }

    fn save_jobs_menu(&self, ui: &mut egui::Ui) -> Option<SessionKey> {
        let screen = ui.ctx().content_rect();
        ui.set_width((screen.width() - 54.).clamp(150., 340.));
        let mut jobs: Vec<_> = self.source_saves.pending.iter().collect();
        jobs.sort_by_key(|(_, job)| job.key.request_id);
        let delayed = jobs.iter().any(|(_, job)| job.elapsed_secs() >= 10);
        let mut target = None;
        ui.strong(format!("작업 파일 저장 · {}개", jobs.len()));
        ui.separator();
        egui::ScrollArea::vertical().id_salt("source_save_jobs")
            .max_height((screen.height()-160.).clamp(100.,425.))
            .auto_shrink([false,true]).show(ui,|ui|{
                for (id,job) in jobs {
                    ui.push_id(job.key,|ui| {
                        if let Some(key)=self.save_job_row(ui,*id,job) {
                            target=Some(key);
                        }
                    });
                    ui.separator();
                }
                if delayed {
                    ui.label("저장이 지연되고 있습니다. OS의 권한 확인 창이나 저장 장치의 응답을 확인해 주세요.");
                    ui.weak("복구 저장도 기다릴 수 있습니다. 앱을 강제 종료하지 마세요.");
                    ui.separator();
                }
                ui.label("저장 요청 시점의 그림을 기록합니다. 그 뒤 편집한 내용은 다시 저장해 주세요.");
                ui.weak("저장이 끝나면 그림을 닫을 수 있습니다.");
            });
        target
    }

    fn save_job_row(
        &self,
        ui: &mut egui::Ui,
        id: DocumentId,
        job: &PendingSource,
    ) -> Option<SessionKey> {
        let owner = self
            .documents
            .get(id)
            .filter(|s| s.key.epoch.bytes() == job.key.session_epoch);
        let active =
            owner.is_some_and(|s| Some(s.key) == self.documents.active_key());
        let elapsed = job.elapsed_secs();
        let filename =
            job.path.file_name().unwrap_or_default().to_string_lossy();
        let filename = crate::ui_text::display_name(&filename)
            .replace(char::is_control, " ");
        let path = crate::ui_text::display_name(&job.path.to_string_lossy())
            .replace(char::is_control, " ");
        let mut chosen = None;
        ui.horizontal(|ui| {
            let button = ui
                .add_enabled_ui(
                    owner.is_some() && !active && !self.tab_switch_blocked(),
                    |ui| {
                        widgets::flat_icon(
                            ui,
                            Icon::Eye,
                            active,
                            "그림 보기 · Show canvas",
                            26.,
                        )
                    },
                )
                .inner;
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("source_save_view", id)),
                    button.rect,
                )
            });
            if button.clicked() {
                chosen = owner.map(|s| s.key);
            }
            let time = RichText::new(format!("{elapsed}초")).size(12.);
            let time = if elapsed >= 10 {
                time.color(ui.visuals().selection.stroke.color)
            } else {
                time
            };
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.label(time)
                        .on_hover_text("저장 경과 시간 · Elapsed time");
                    ui.add(
                        egui::Label::new(RichText::new(&filename).strong())
                            .truncate(),
                    )
                    .on_hover_text(&path);
                },
            );
        });
        if let Some(owner) = owner {
            let label = if active { "현재 그림" } else { "그림" };
            let title = owner.title().replace(char::is_control, " ");
            let folder = job
                .path
                .parent()
                .and_then(|p| p.file_name())
                .unwrap_or_default()
                .to_string_lossy();
            let folder = crate::ui_text::display_name(&folder)
                .replace(char::is_control, " ");
            let detail = format!("{label} · {title}   /   {folder}");
            ui.add(egui::Label::new(RichText::new(detail).weak()).truncate())
                .on_hover_text(format!("{title}\n{path}"));
        }
        chosen
    }

    pub(crate) fn source_save_dialogs(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.source_saves.prompts.first() else {
            return;
        };
        let owner = self
            .documents
            .get(DocumentId::from_bytes(prompt.request.key.document_id))
            .filter(|s| {
                s.key.epoch.bytes() == prompt.request.key.session_epoch
                    && s.binding_epoch == prompt.request.binding_epoch
            });
        let newer = owner.is_some_and(|s| {
            s.history.state_id() != prompt.request.edit_state_id
        });
        let mut action = 0;
        let id = egui::Id::new(("source_save_conflict", prompt.request.key));
        let output = egui::Modal::new(id).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width()-48.).clamp(1.,430.));
            ui.heading("저장할 파일이 변경되었습니다");
            ui.separator();
            let path=&prompt.request.path;
            let name=crate::ui_text::display_name(&path.file_name().unwrap_or_default().to_string_lossy())
                .replace(char::is_control," ");
            let location=crate::ui_text::display_name(&path.to_string_lossy()).replace(char::is_control," ");
            ui.add(egui::Label::new(RichText::new(&name).strong()).truncate()).on_hover_text(&name);
            let height=(ctx.content_rect().height()-270.).clamp(48.,260.);
            egui::ScrollArea::vertical().id_salt(id.with("details"))
                .max_height(height).auto_shrink([false,true])
                .show(ui, |ui| {
                    if let Some(owner)=owner {
                        ui.label(format!("대상 그림: {}",owner.title().replace(char::is_control," ")));
                    }
                    ui.add(egui::Label::new(RichText::new(location).weak()).wrap().selectable(true));
                    if owner.is_none(){
                        ui.label("대상 그림이나 저장 위치가 바뀌었습니다. 이 요청을 취소하고 다시 저장해 주세요.");
                    }else{
                        ui.label("다른 그림이 이미 저장되어 있거나 원본이 외부에서 변경되었습니다. 덮어쓰면 기존 파일의 내용이 바뀝니다.");
                        if newer {
                            ui.strong("덮어쓰기는 저장 요청 시점의 그림을 기록합니다. 그 뒤의 편집은 현재 문서에 남으며 다시 저장해야 합니다.");
                        }
                        ui.weak("다른 이름으로 저장하면 현재 편집 내용을 새 위치에 저장할 수 있습니다.");
                    }
                });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let overwrite = widgets::labeled_action(ui,Icon::Save,"덮어쓰기",
                    "저장 요청 당시의 내용으로 기존 파일을 교체합니다 · Overwrite",false,owner.is_some());
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new("source_overwrite"),overwrite.rect));
                if overwrite.clicked(){action=1;}
                if widgets::labeled_action(ui,Icon::SaveAs,"다른 이름으로 저장…",
                    "현재 편집 내용을 새 위치에 저장합니다 · Save as",true,owner.is_some()).clicked(){action=2;}
                if widgets::labeled_action(ui,Icon::Undo,"취소",
                    "현재 그림과 기존 파일을 유지합니다 · Cancel · Esc",false,true).clicked(){action=3;}
            });
        });
        if output.is_top_modal
            && !output.any_popup_open
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            action = 3;
        }
        if action != 0 {
            self.resolve_source_prompt(action, ctx);
            self.tabs.input_barrier = true;
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests;
