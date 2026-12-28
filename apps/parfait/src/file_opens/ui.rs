//! Compact pending-file controls, separate from each bounded decoder's modal.
use super::*;

impl FileOpens {
    pub(crate) fn hint_ui(&self, ui: &mut egui::Ui) {
        if let Some(next) = self.pending.front() {
            ui.add(
                egui::Label::new(format!(
                    "추가 {}개 대기 · 다음: {}",
                    self.pending.len(),
                    crate::ui_text::display_name(
                        &next
                            .path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                    )
                ))
                .truncate(),
            )
            .on_hover_text(next.path.display().to_string());
        }
    }
}
impl Parfait {
    pub(crate) fn file_open_ui(&mut self, ctx: &egui::Context) {
        if !self.file_opens.pending.is_empty() && !self.dialog_open() {
            egui::Area::new(egui::Id::new("file_open_queue"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-18., 42.))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width((ctx.content_rect().width() - 48.).clamp(1., 320.));
                        ui.horizontal(|ui| {
                            ui.strong(if self.file_opens.paused { "파일 열기 일시 중지" } else { "파일 열기" });
                            ui.menu_button(format!("대기 목록 · {}개", self.file_opens.pending.len()), |ui| {
                                ui.set_width(280.);
                                egui::ScrollArea::vertical().max_height(140.).show(ui, |ui| {
                                    for request in &self.file_opens.pending {
                                        ui.add(egui::Label::new(crate::ui_text::display_name(&request.path.file_name().unwrap_or_default().to_string_lossy())).truncate())
                                            .on_hover_text(request.path.display().to_string());
                                    }
                                });
                            });
                        });
                        self.file_opens.hint_ui(ui);
                        crate::widgets::action_row(ui, |ui| {
                            if crate::widgets::action_button(ui, "대기 취소", 85.)
                                .on_hover_text("아직 시작하지 않은 파일만 취소합니다. 현재 읽는 파일과 열린 그림은 유지합니다.").clicked() {
                                self.file_opens.cancel_waiting();
                                self.tabs.input_barrier = true;
                                ctx.request_repaint();
                            }
                            if self.file_opens.paused && crate::widgets::action_button(ui, "계속 열기", 85.).clicked() {
                                self.file_opens.paused = false;
                                self.tabs.input_barrier = true;
                                ctx.request_repaint();
                            }
                        });
                    });
                });
        }
        self.drop_overlay(ctx, false);
    }
}
