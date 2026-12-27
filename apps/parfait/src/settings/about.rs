//! Application details are available even with no open document.
use super::{Command, Parfait, egui};
use crate::widgets;
use egui::{Id, Label, RichText};

// Only these fields are shown in the copy preview. Never derive this from
// debug output, document state, file names, or the settings object as a whole.
fn report(skin: crate::theme::Skin, font_size: f32) -> String {
    format!(
        "Parfait {}\n{} · {}\n설정 형식 {} · {} · 글자 {:.1} pt",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        crate::preferences::VERSION,
        skin.name(),
        font_size
    )
}

impl Parfait {
    pub(crate) fn show_app_information(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        if command == Command::About {
            self.settings.about_open = true;
            self.settings.about_copied = false;
            self.settings.about_path = false;
        } else {
            self.show_licenses = true;
        }
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    pub(super) fn about_ui(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let preview = report(self.options.skin, self.options.font_size);
        let mut close = false;
        let mut licenses = false;
        let modal =
            egui::Modal::new(Id::new("parfait_about")).show(ctx, |ui| {
                licenses = self.about_details(ui, &preview, screen.size());
                widgets::action_row(ui, |ui| {
                    close = widgets::primary_button(ui, "닫기", 76.).clicked();
                    let label = if self.settings.about_copied {
                        "복사 완료"
                    } else {
                        "기본 정보 복사"
                    };
                    let width =
                        (ui.available_width() - 8.).clamp(86., 168.).min(
                            (ui.text_style_height(&egui::TextStyle::Body)
                                * 6.5)
                                .max(116.),
                        );
                    let copy = ui
                        .add_enabled_ui(self.options.clipboard_write, |ui| {
                            widgets::action_button(ui, label, width)
                        })
                        .inner;
                    if copy.clicked() && self.options.clipboard_write {
                        ctx.copy_text(preview);
                        self.settings.about_copied = true;
                    }
                });
            });
        #[cfg(test)]
        ctx.data_mut(|d| {
            d.insert_temp(Id::new("about_window"), modal.response.rect)
        });
        if !modal.is_top_modal || crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if close || licenses || modal.should_close() {
            self.settings.about_open = false;
            self.tabs.input_barrier = true;
            if licenses {
                self.execute_command(Command::Notices, ctx);
            }
            ctx.request_repaint();
        }
    }

    fn about_details(
        &mut self,
        ui: &mut egui::Ui,
        preview: &str,
        screen: egui::Vec2,
    ) -> bool {
        let mut licenses = false;
        ui.set_width((screen.x - 48.).clamp(180., 410.));
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(
                egui::vec2(38., 38.),
                egui::Sense::hover(),
            );
            crate::chrome::mark::paint(ui, mark, false);
            ui.vertical(|ui| {
                ui.heading(RichText::new("Parfait").size(22.).strong());
                ui.add(
                    Label::new(RichText::new("오프라인 드로잉 도구").weak())
                        .wrap(),
                );
            });
        });
        ui.add_space(6.);
        let line = ui.text_style_height(&egui::TextStyle::Body);
        egui::ScrollArea::vertical()
                .max_height((screen.y - line*4. - 106.).max(86.))
                .auto_shrink([false,true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.;

                    egui::Frame::group(ui.style())
                        .fill(ui.visuals().extreme_bg_color)
                        .inner_margin(12.)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(RichText::new("문제 보고용 기본 정보").strong().color(ui.visuals().selection.stroke.color));
                            ui.add(Label::new(preview).wrap().selectable(false));
                            ui.add(Label::new(RichText::new("작품과 파일 경로는 포함되지 않습니다.").weak()).wrap());
                        });
                    let _path = ui.toggle_value(&mut self.settings.about_path, "로컬 설정 경로 보기");
                    #[cfg(test)]
                    ui.data_mut(|d| d.insert_temp(Id::new("about_path"),_path.rect));
                    if self.settings.about_path {
                        let file = self.recovery_path.with_file_name("preferences.sqlite");
                        ui.add(Label::new(file.display().to_string()).wrap().selectable(false));
                    }
                    let link = ui.link("오픈소스 라이선스…");
                    #[cfg(test)]
                    ui.data_mut(|d| d.insert_temp(Id::new("about_licenses"),link.rect));
                    licenses = link.clicked();
                    if !self.options.clipboard_write {
                        ui.add(Label::new("개인정보 설정에서 클립보드 쓰기를 허용하면 복사할 수 있습니다.").wrap());
                    }
                });
        ui.separator();
        licenses
    }
}
