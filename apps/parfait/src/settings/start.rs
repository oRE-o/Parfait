//! Optional entry points into existing local editors. Nothing is applied here.
use super::*;
use crate::widgets::{self, Icon};
use egui::{Key, RichText, vec2};

const ROUTES: [(Command, Icon, &str, &str); 6] = [
    (
        Command::WorkspacePresets,
        Icon::WorkspacePresets,
        "작업 공간",
        "일러스트 · 코믹 등 배치 6종과 좌우 전환",
    ),
    (
        Command::ToolKeyPresets,
        Icon::ToolKeyPresets,
        "도구 키 프리셋",
        "Parfait · CSP · Photoshop 도구 키 비교",
    ),
    (
        Command::EditPreferences,
        Icon::Gradient,
        "화면 꾸미기",
        "스킨과 강조색, 글자 크기 설정",
    ),
    (
        Command::EditPressure,
        Icon::Pen,
        "필압 조정",
        "직접 그려 보며 펜의 반응 조절",
    ),
    (
        Command::FormatHub,
        Icon::Import,
        "파일 형식과 가져오기",
        "브러시 · 색상표 · 설정 파일 호환 범위 확인",
    ),
    (
        Command::ShortcutGuide,
        Icon::Search,
        "명령 검색",
        "한글이나 영어로 검색하고 단축키 편집",
    ),
];

enum GuideAction {
    Open(Command),
    EditKey(Command),
    Close,
}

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
            .on_hover_text("작업 공간 · 도구 키 · 스킨 · 필압 · 파일 가져오기")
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
        let screen = ctx.content_rect();
        let width = (screen.width() - 48.).clamp(180., 612.);
        // The format browser checks for other modal owners. Exclude only this guide.
        self.settings.start_open = false;
        let blocked = self.brush_exchange_reason();
        self.settings.start_open = true;
        let modal =
            egui::Modal::new(egui::Id::new("parfait_start")).show(ctx, |ui| {
                ui.set_width(width);
                self.guide_contents(ui, screen.height(), blocked)
            });
        if !modal.is_top_modal || crate::file_dialog::input_blocked(ctx) {
            return;
        }
        let action = if modal.should_close() {
            GuideAction::Close
        } else if let Some(action) = modal.inner {
            action
        } else {
            let Some(command) = number_route(ctx) else { return };
            if command == Command::FormatHub && blocked.is_some() {
                return;
            }
            GuideAction::Open(command)
        };
        self.settings.start_open = false;
        self.tabs.input_barrier = true;
        ctx.request_repaint();
        match action {
            GuideAction::EditKey(tool) => self.open_tool_shortcut(tool),
            GuideAction::Open(command) => self.execute_command(command, ctx),
            GuideAction::Close => {}
        }
    }

    fn guide_contents(
        &self,
        ui: &mut egui::Ui,
        screen_height: f32,
        blocked: Option<&str>,
    ) -> Option<GuideAction> {
        let width = ui.available_width();
        let mut next = None;
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        let line = ui.text_style_height(&egui::TextStyle::Body);
        ui.horizontal(|ui| {
            let (mark, _) =
                ui.allocate_exact_size(vec2(26., 26.), egui::Sense::hover());
            crate::chrome::mark::paint(ui, mark, false);
            ui.heading("Parfait 시작 안내");
            if width > 400. {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  ·  {} pt",
                                self.options.skin.name(),
                                size
                            ))
                            .size(size.clamp(11., 15.))
                            .color(ui.visuals().selection.stroke.color),
                        );
                    },
                );
            }
        });
        ui.add_space(5.);
        let wide = width >= 548. && size <= 16.;
        let columns = if wide { 2 } else { 1 };
        let height = (screen_height - 100. - line.max(20.)).max(82.);
        egui::ScrollArea::vertical()
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(6., 6.);
                for (row, group) in ROUTES.chunks(columns).enumerate() {
                    ui.horizontal(|ui| {
                        let w =
                            (ui.available_width() + 6.) / columns as f32 - 6.;
                        for (col, &(command, icon, title, help)) in
                            group.iter().enumerate()
                        {
                            let number = row * columns + col + 1;
                            let reason = if command == Command::FormatHub {
                                blocked
                            } else {
                                None
                            };
                            let r = ui
                                .add_enabled_ui(reason.is_none(), |ui| {
                                    route(ui, w, number, icon, title, help)
                                })
                                .inner;
                            if let Some(reason) = reason {
                                r.on_disabled_hover_text(reason);
                                continue;
                            }
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("start_route", command)),
                                    r.rect,
                                )
                            });
                            if r.clicked() {
                                next = Some(GuideAction::Open(command));
                            }
                            if r.gained_focus() {
                                r.scroll_to_me(None);
                            }
                        }
                    });
                }
                ui.add_space(3.);
                ui.strong("도구별 단축키 편집");
                let tools = [
                    Command::ToolInk,
                    Command::ToolEraser,
                    Command::ToolHand,
                    Command::ToolPicker,
                ];
                let per_row = if wide {
                    4
                } else if ui.available_width() >= (size * 10. + 145.).max(315.)
                {
                    2
                } else {
                    1
                };
                // Keep key legends legible at large UI sizes without enlarging
                // the drawing toolbar or changing other command rows.
                ui.style_mut().text_styles.insert(
                    egui::TextStyle::Small,
                    egui::FontId::proportional(size.clamp(11., 16.)),
                );
                for group in tools.chunks(per_row) {
                    ui.horizontal(|ui| {
                        let w =
                            (ui.available_width() + 6.) / per_row as f32 - 6.;
                        for &tool in group {
                            let r = CommandRow::new(&self.keymap, tool, false)
                                .button(ui, vec2(w, (line + 10.).max(32.)))
                                .on_hover_text(format!(
                                    "{}\n단축키 편집…",
                                    self.keymap.tooltip(tool)
                                ));
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("start_key", tool)),
                                    r.rect,
                                )
                            });
                            if r.gained_focus() {
                                r.scroll_to_me(None);
                            }
                            if r.clicked() {
                                next = Some(GuideAction::EditKey(tool));
                            }
                        }
                    });
                }
            });
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::primary_button(ui, "닫기", 80.)
                .on_hover_text("닫기 · Esc")
                .clicked()
            {
                next = Some(GuideAction::Close);
            }
            let hint = if width >= 418. {
                "도움말에서 다시 열기     ·     1–6 열기     Tab 이동     Esc 닫기"
            } else {
                "1–6 열기   ·   Esc 닫기"
            };
            ui.add(
                egui::Label::new(
                    RichText::new(hint).size(size.clamp(11., 14.)).weak(),
                )
                .truncate(),
            );
        });
        next
    }
}

fn number_route(ctx: &egui::Context) -> Option<Command> {
    let keys: [Key; ROUTES.len()] =
        [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6];
    ctx.input_mut(|input| {
        if input.events.iter().any(|e| matches!(e, egui::Event::Ime(_))) {
            return None;
        }
        let mut next = None;
        input.events.retain(|e| {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } = e
                && modifiers.is_none()
                && let Some(i) = keys.iter().position(|k| k == key)
            {
                if !repeat && next.is_none() {
                    next = Some(ROUTES[i].0);
                }
                return false;
            }
            true
        });
        // Search editors open later in this same frame. Do not type the
        // accelerator into the newly focused field.
        if next.is_some() {
            input.events.retain(|e| !matches!(e, egui::Event::Text(text) if matches!(text.as_bytes(), [b'1'..=b'6'])));
        }
        next
    })
}

fn route(
    ui: &mut egui::Ui,
    width: f32,
    number: usize,
    icon: Icon,
    title: &str,
    help: &str,
) -> egui::Response {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    let title_size = (size + 2.).clamp(12., 24.);
    let help_size = size.clamp(10.5, 16.);
    let height = (title_size + help_size) * 1.3 + 21.;
    let (rect, r) =
        ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    let hot = r.hovered() || r.has_focus();
    let v = ui.visuals();
    let p = ui.painter_at(rect);
    let accent = v.selection.stroke.color;
    let ink = v.strong_text_color();
    let muted = v.weak_text_color();
    let radius = v.widgets.inactive.corner_radius;
    p.rect_filled(
        rect,
        radius,
        if hot { v.selection.bg_fill } else { v.widgets.inactive.bg_fill },
    );
    if r.has_focus() {
        p.rect_stroke(
            rect,
            radius,
            v.selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
    let slot = egui::Rect::from_center_size(
        rect.left_center() + vec2(23., 0.),
        vec2(28., 28.),
    );
    p.rect_filled(slot, radius, v.extreme_bg_color);
    widgets::paint_flat_icon(ui, slot, icon, true, 20.);
    let badge = egui::Rect::from_center_size(
        rect.right_top() + vec2(-17., 17.),
        vec2(18., 18.),
    );
    p.rect_filled(badge, 4., v.extreme_bg_color);
    p.text(
        badge.center(),
        egui::Align2::CENTER_CENTER,
        number.to_string(),
        egui::FontId::proportional(size.clamp(11., 14.)),
        if hot { accent } else { muted },
    );
    let text = |label: &str, size, color, right: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.to_owned(),
            egui::FontId::proportional(size),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (width - 46. - right).max(1.),
        );
        p.layout_job(job)
    };
    let main = text(title, title_size, ink, 32.);
    let sub = text(help, help_size, muted, 8.);
    let y = rect.center().y - (main.size().y + sub.size().y + 4.) / 2.;
    let origin = egui::pos2(rect.left() + 46., y);
    p.galley(origin + vec2(0., main.size().y + 4.), sub, muted);
    p.galley(origin, main, ink);
    r.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, r.enabled(), title)
    });
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{title} · {number}\n{help}"))
}
