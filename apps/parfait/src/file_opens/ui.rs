//! Compact pending-file controls, separate from each bounded decoder's modal.
use super::*;
use eframe::egui::Color32;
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
        let (count, layout) = ctx.input(|i| {
            let files = &i.raw.hovered_files;
            (
                files.len(),
                files
                    .iter()
                    .any(|file| file.path.as_deref().is_some_and(is_layout)),
            )
        });
        if count == 0 {
            return;
        }
        let rect = ctx.content_rect().shrink(8.);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("file_drop_target"),
        ));
        painter.rect_filled(rect, 0., Color32::from_black_alpha(170));
        painter.rect_stroke(
            rect,
            0.,
            egui::Stroke::new(
                2.,
                ctx.style_of(egui::Theme::Dark).visuals.selection.stroke.color,
            ),
            egui::StrokeKind::Inside,
        );
        let allowed = !self.dialog_open() && self.tabs.enabled;
        let headline = if layout {
            self.layout_drop_reason(count)
                .unwrap_or("워크스페이스 배치 미리 보기")
                .into()
        } else if allowed {
            format!("{count}개 파일을 새 탭으로 열기")
        } else {
            "현재 편집 창을 마친 뒤 파일을 놓아 주세요".into()
        };
        let wrap = |text: String, size, color| {
            painter.layout(
                text,
                egui::FontId::proportional(size),
                color,
                (rect.width() - 24.).max(1.),
            )
        };
        let title = wrap(headline, 20., Color32::WHITE);
        let hint = wrap(
            if layout {
                ".playout · Workspace files".into()
            } else {
                format!("Parfait · PSD · {}", crate::image_import::FILTER)
            },
            13.,
            Color32::LIGHT_GRAY,
        );
        let mut y =
            rect.center().y - (title.size().y + hint.size().y + 12.) / 2.;
        for line in [title, hint] {
            let size = line.size();
            painter.galley(
                egui::pos2(rect.center().x - size.x / 2., y),
                line,
                Color32::WHITE,
            );
            y += size.y + 12.;
        }
    }
}
