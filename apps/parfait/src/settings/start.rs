//! Optional entry points into existing local editors. Nothing is applied here.
use super::*;
use crate::widgets::{self, Icon};
use egui::{RichText, vec2};

const ROUTES: [(Command, Icon, &str, &str); 5] = [
    (
        Command::ManageWorkspaces,
        Icon::Fit,
        "작업 공간 고르기",
        "선화 · 채색 · 레이어 편집 · 넓은 캔버스",
    ),
    (
        Command::ShortcutSettings,
        Icon::Settings,
        "익숙한 도구 키 선택하기",
        "Parfait · CSP · Photoshop 키를 비교하고 선택",
    ),
    (
        Command::EditPreferences,
        Icon::Gradient,
        "화면 꾸미기",
        "스킨과 강조색을 바꿔 보고 원래대로 복원",
    ),
    (
        Command::EditPressure,
        Icon::Pen,
        "펜 필압 맞추기",
        "직접 그려 보며 장치의 필압 반응 조절",
    ),
    (
        Command::ShortcutGuide,
        Icon::Search,
        "명령과 단축키 찾기",
        "한글이나 영어로 검색하고 단축키 편집",
    ),
];

impl Parfait {
    pub(crate) fn start_guide_button(
        &mut self,
        ui: &mut egui::Ui,
        first: bool,
    ) {
        let enable = !self.dialog_open()
            && !self.documents.is_empty()
            && !crate::file_dialog::input_blocked(ui.ctx())
            && self.command_disabled_reason(Command::ShortcutGuide).is_none()
            && !self.workspace.has_drag()
            && !self.workspace.resizing;
        let label = if first {
            RichText::new("시작 안내")
                .color(ui.visuals().selection.stroke.color)
        } else {
            RichText::new("시작 안내…")
        };
        let r = ui
            .add_enabled(enable, egui::Button::new(label))
            .on_hover_text("작업 공간 · 도구 키 · 스킨 · 필압 설정")
            .on_disabled_hover_text(
                "그림을 열고 현재 작업을 마친 뒤 이용해 주세요.",
            );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("start_guide", first)), r.rect)
        });
        if r.clicked() {
            if !first {
                ui.close();
            }
            self.settings.offer_start = false;
            self.settings.start_open = true;
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn start_guide_ui(&mut self, ctx: &egui::Context) {
        let mut next = None;
        let mut close = false;
        let screen = ctx.content_rect();
        let modal =
            egui::Modal::new(egui::Id::new("parfait_start")).show(ctx, |ui| {
                ui.set_width((screen.width() - 48.).clamp(180., 452.));
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(
                        vec2(24., 24.),
                        egui::Sense::hover(),
                    );
                    crate::chrome::mark::paint(ui, mark, false);
                    ui.heading("Parfait 시작 안내");
                });
                ui.add_space(4.);
                let line = ui.text_style_height(&egui::TextStyle::Body);
                egui::ScrollArea::vertical()
                    .max_height((screen.height() - line * 3. - 96.).max(82.))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 5.;
                        for (command, icon, title, help) in ROUTES {
                            let size =
                                vec2(ui.available_width(), line * 2. + 19.);
                            let (rect, r) = ui.allocate_exact_size(
                                size,
                                egui::Sense::click(),
                            );
                            let hot = r.hovered() || r.has_focus();
                            let v = ui.visuals();
                            let bg = if hot {
                                v.selection.bg_fill
                            } else {
                                v.widgets.inactive.bg_fill
                            };
                            ui.painter().rect_filled(rect, 5., bg);
                            if r.has_focus() {
                                ui.painter().rect_stroke(
                                    rect,
                                    5.,
                                    v.selection.stroke,
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let slot = egui::Rect::from_center_size(
                                rect.left_center() + vec2(22., 0.),
                                vec2(25., 25.),
                            );
                            widgets::paint_flat_icon(ui, slot, icon, true, 22.);
                            // Paint both lines in the button's hit region. A nested
                            // selectable label would own clicks on the lettering.
                            let width = (rect.width() - 69.).max(1.);
                            for (text, style, ink, y) in [
                                (
                                    title,
                                    egui::TextStyle::Body,
                                    v.strong_text_color(),
                                    6.,
                                ),
                                (
                                    help,
                                    egui::TextStyle::Small,
                                    v.weak_text_color(),
                                    line + 9.,
                                ),
                            ] {
                                let mut job =
                                    egui::text::LayoutJob::simple_singleline(
                                        text.to_owned(),
                                        style.resolve(ui.style()),
                                        ink,
                                    );
                                job.wrap =
                                    egui::text::TextWrapping::truncate_at_width(
                                        width,
                                    );
                                let galley = ui.painter().layout_job(job);
                                ui.painter().galley(
                                    rect.min + vec2(44., y),
                                    galley,
                                    ink,
                                );
                            }
                            let arrow = rect.right_center() - vec2(14., 0.);
                            ui.painter().add(egui::Shape::line(
                                vec![
                                    arrow - vec2(2., 4.),
                                    arrow + vec2(2., 0.),
                                    arrow + vec2(-2., 4.),
                                ],
                                (1.4, ui.visuals().weak_text_color()),
                            ));
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    r.enabled(),
                                    title,
                                )
                            });
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("start_route", command)),
                                    r.rect,
                                )
                            });
                            if r.clicked() {
                                next = Some(command);
                            }
                            r.on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(format!("{title}\n{help}"));
                        }
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    close = widgets::primary_button(ui, "닫기", 80.).clicked();
                    ui.add(
                        egui::Label::new(
                            RichText::new("도움말에서 다시 열 수 있습니다.")
                                .weak()
                                .small(),
                        )
                        .truncate(),
                    );
                });
            });
        if !modal.is_top_modal || crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if close || modal.should_close() || next.is_some() {
            self.settings.start_open = false;
            self.tabs.input_barrier = true;
            ctx.request_repaint();
            if let Some(command) = next {
                self.execute_command(command, ctx);
                match command {
                    Command::ShortcutSettings => {
                        if let Some(editor) = &mut self.shortcut_editor {
                            editor.show_tool_presets();
                        }
                    }
                    Command::ManageWorkspaces => {
                        if let Some(dialog) = &mut self.layouts.dialog {
                            dialog.show_templates();
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
