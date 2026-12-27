//! Compact, document-owned original-save activity and conflict decisions.
use super::*;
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
        let mut target = None;
        let enabled = !self.dialog_open()
            && !self.workspace.has_drag()
            && !self.workspace.resizing;
        let response = ui.add_enabled_ui(enabled, |ui| {
            ui.menu_button(RichText::new(format!("원본 저장 중 · {count}")).size(11.).color(ui.visuals().selection.stroke.color), |ui| {
                ui.set_width(330.);
                ui.strong(format!("작업 파일 저장 · {count}개"));
                ui.separator();
                let mut jobs: Vec<_> = self.source_saves.pending.iter().collect();
                jobs.sort_by_key(|(_, pending)| pending.key.request_id);
                let mut delayed = false;
                egui::ScrollArea::vertical().id_salt("source_save_jobs").max_height(220.).auto_shrink([false,true]).show(ui, |ui| {
                for (id, pending) in jobs {
                    let seconds = pending.elapsed_secs();
                    delayed |= seconds >= 10;
                    let owner = self.documents.get(*id).filter(|s| s.key.epoch.bytes() == pending.key.session_epoch);
                    let filename = crate::ui_text::display_name(&pending.path.file_name().unwrap_or_default().to_string_lossy());
                    ui.horizontal(|ui| {
                        ui.add_sized([185.,20.], egui::Label::new(&filename).truncate())
                            .on_hover_text(pending.path.display().to_string());
                        ui.add_sized([55.,20.], egui::Label::new(format!("{seconds}초")).truncate());
                        let can_switch = owner.is_some_and(|s| Some(s.key) != self.documents.active_key()) && !self.tab_switch_blocked();
                        let button = ui.add_enabled(can_switch, egui::Button::new("그림 보기"));
                        #[cfg(test)] ui.data_mut(|d| d.insert_temp(egui::Id::new(("source_save_view", *id)), button.rect));
                        if button.clicked() { target = owner.map(|s| s.key); ui.close(); }
                    });
                    if let Some(owner) = owner { ui.weak(format!("문서: {}", owner.title())); }
                }
                });
                ui.separator();
                ui.label("저장 요청 시점의 그림을 기록합니다. 그 뒤 편집한 내용은 다시 저장해 주세요.");
                ui.weak("대상 그림은 저장이 끝난 뒤 닫을 수 있습니다.");
                if delayed {
                    ui.separator();
                    ui.label("저장이 지연되고 있습니다. OS의 권한 확인 창이나 저장 장치의 응답을 확인해 주세요.");
                    ui.weak("원본 저장이 지연되면 복구 저장도 기다릴 수 있습니다. 앱을 강제 종료하지 말고 현재 그림을 유지해 주세요.");
                }
            })
        }).inner;
        response.response.clone().on_hover_text(
            "다른 탭에서 진행 중인 작업 파일 저장과 경과 시간을 확인합니다.",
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
        let output = egui::Modal::new(egui::Id::new(("source_save_conflict", prompt.request.key))).show(ctx, |ui| {
            ui.set_width(430.);
            ui.heading("저장할 파일이 변경되었습니다");
            ui.separator();
            ui.strong(crate::ui_text::display_name(&prompt.request.path.file_name().unwrap_or_default().to_string_lossy()));
            if let Some(owner) = owner { ui.label(format!("대상 그림: {}", owner.title())); }
            ui.add(egui::Label::new(prompt.request.path.display().to_string()).wrap());
            ui.label("다른 그림이 이미 저장되어 있거나 원본이 외부에서 변경되었습니다. 확인한 파일을 덮어쓸지 선택해 주세요.");
            if newer {
                ui.weak("덮어쓰기는 저장 요청 시점의 그림을 기록합니다. 그 뒤의 편집은 현재 문서에 남으며 다시 저장해야 합니다.");
            }
            if owner.is_none() { ui.label("대상 그림이나 저장 위치가 바뀌었습니다. 이 요청을 취소하고 다시 저장해 주세요."); }
            ui.weak("취소하면 현재 그림과 기존 파일을 그대로 유지합니다.");
            ui.separator();
            crate::widgets::action_row(ui, |ui| {
                if crate::widgets::action_button(ui,"취소",70.).clicked() { action=3; }
                ui.add_enabled_ui(owner.is_some(), |ui| {
                    let save_as = crate::widgets::action_button(ui,"다른 이름으로 저장…",145.)
                        .on_hover_text("대상 그림의 현재 편집 내용을 새 위치에 저장합니다.");
                    if save_as.clicked() { action=2; }
                    let overwrite = crate::widgets::action_button(ui,"덮어쓰기",90.);
                    #[cfg(test)] ui.data_mut(|d| d.insert_temp(egui::Id::new("source_overwrite"), overwrite.rect));
                    if overwrite.clicked() { action=1; }
                });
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
