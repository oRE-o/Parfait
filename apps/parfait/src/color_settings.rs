//! A local color draft: no live ink or artwork mutation before confirmation.
use crate::{app::Parfait, widgets};
use eframe::egui::{self, Color32};
mod sliders;
pub(crate) use sliders::{Model, Sliders};

#[derive(Clone)]
pub(crate) struct Dialog {
    slot: u8,
    original: [u8; 3],
    original_hsv: [f32; 3],
    original_saturation: f32,
    saturation: f32,
    color: [u8; 3],
    hsv: [f32; 3],
    hex: String,
}
pub(crate) fn hex(color: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}
pub(crate) fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let text = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&text[0..2], 16).ok()?,
        u8::from_str_radix(&text[2..4], 16).ok()?,
        u8::from_str_radix(&text[4..6], 16).ok()?,
    ])
}
fn preview(
    ui: &mut egui::Ui,
    name: &str,
    color: [u8; 3],
    size: [f32; 2],
    restore: bool,
) -> egui::Response {
    let fill = Color32::from_rgb(color[0], color[1], color[2]);
    let linear = egui::Rgba::from(fill);
    let brightness =
        0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
    let text = if brightness > 0.179 { Color32::BLACK } else { Color32::WHITE };
    ui.add_sized(
        size,
        egui::Button::new(egui::RichText::new(name).color(text))
            .fill(fill)
            .sense(if restore {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            }),
    )
    .on_hover_text(if restore {
        format!("{} · 클릭하여 원래 색으로 복원", hex(color))
    } else {
        hex(color)
    })
}

impl Dialog {
    fn new(slot: u8, color: [u8; 3]) -> Self {
        let hsv = widgets::rgb_to_hsv(color);
        let mut ink = Self {
            slot,
            original: color,
            color,
            hsv,
            original_hsv: hsv,
            saturation: 0.,
            original_saturation: 0.,
            hex: hex(color),
        };
        ink.saturation = ink.values(Model::Hsl)[1];
        ink.remember();
        ink
    }
    fn remember(&mut self) {
        self.original = self.color;
        self.original_hsv = self.hsv;
        self.original_saturation = self.saturation;
    }
    fn restore(&mut self) {
        self.color = self.original;
        self.hsv = self.original_hsv;
        self.saturation = self.original_saturation;
        self.hex = hex(self.color);
    }
    fn set_rgb(&mut self, color: [u8; 3]) {
        let mut hsv = widgets::rgb_to_hsv(color);
        // Hue remains useful while numeric saturation/value is zero.
        if hsv[1] < 0.001 || hsv[2] < 0.001 {
            hsv[0] = self.hsv[0];
        }
        self.color = color;
        self.hsv = hsv;
        self.saturation = self.values(Model::Hsl)[1];
        self.hex = hex(color);
    }
    fn set_hsv(&mut self, hsv: [f32; 3]) {
        if hsv.iter().any(|v| !v.is_finite() || !(0. ..=1.).contains(v)) {
            return;
        }
        self.hsv = hsv;
        self.color = widgets::hsv_to_rgb(hsv[0], hsv[1], hsv[2]);
        self.saturation = self.values(Model::Hsl)[1];
        self.hex = hex(self.color);
    }
    fn valid(&self) -> bool {
        parse_hex(&self.hex) == Some(self.color)
    }
    fn hex_field(&mut self, ui: &mut egui::Ui) -> bool {
        let response = ui.add(
            egui::TextEdit::singleline(&mut self.hex)
                .desired_width((ui.available_width() - 34.).max(80.))
                // Retain excess pasted digits so #RRGGBBAA is visibly
                // invalid instead of silently accepting a truncated color.
                .char_limit(32)
                .hint_text("#RRGGBB"),
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("color_settings", "hex")),
                response.rect,
            )
        });

        if response.changed()
            && let Some(color) = parse_hex(&self.hex)
        {
            let typed = self.hex.clone();
            self.set_rgb(color);
            self.hex = typed;
        }
        response.has_focus() || response.lost_focus()
    }
    fn hex_row(&mut self, ui: &mut egui::Ui) -> bool {
        let mut owned = false;
        ui.horizontal(|ui| {
            ui.label("HEX");
            owned = self.hex_field(ui);
            let response = ui
                .add_enabled_ui(self.valid(), |ui| {
                    widgets::icon(
                        ui,
                        widgets::Icon::Copy,
                        false,
                        "HEX 색상 코드 복사 · Copy HEX",
                    )
                })
                .inner;
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("color_settings", "copy")),
                    response.rect,
                )
            });
            if response.clicked() {
                ui.ctx().copy_text(hex(self.color));
            }
        });
        if !self.valid() {
            ui.colored_label(
                Color32::LIGHT_RED,
                "6자리 HEX 코드를 입력하세요.",
            );
        }
        owned
    }

    fn comparison(&mut self, ui: &mut egui::Ui, _group: &'static str) {
        ui.horizontal(|ui| {
            let width =
                (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
            for (name, color, restore) in
                [("원래 색", self.original, true), ("새 색", self.color, false)]
            {
                let response = preview(ui, name, color, [width, 38.], restore);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new((_group, name)), response.rect)
                });
                if restore && response.clicked() {
                    self.restore();
                }
            }
        });
    }

    fn contents(&mut self, ui: &mut egui::Ui, rail_focused: &mut bool) -> bool {
        let mut owned = false;
        // The wheel and both sets of ramps edit one draft. No live ink is
        // published until Apply. Short, narrow windows retain a fixed footer.
        let width = ui.available_width();
        let wide = width >= 480.;
        let side =
            if wide { (width * 0.39).min(240.) } else { width.min(164.) };
        let wheel = |ui: &mut egui::Ui, draft: &mut Self| {
            let mut hsv = draft.hsv;
            widgets::color_wheel_sized(ui, &mut hsv, side, false);
            if hsv != draft.hsv {
                draft.set_hsv(hsv);
            }
        };
        let mut channels = |ui: &mut egui::Ui, draft: &mut Self| {
            for (model, name, hint) in [
                (Model::Rgb, "RGB", "빨강 · 초록 · 파랑"),
                (Model::Hsv, "HSV", "색상 · 채도 · 명도"),
            ] {
                if model == Model::Hsv {
                    ui.add_space(4.);
                }
                ui.horizontal(|ui| {
                    ui.strong(
                        egui::RichText::new(name)
                            .size(
                                ui.text_style_height(&egui::TextStyle::Body)
                                    .clamp(14., 19.),
                            )
                            .color(ui.visuals().selection.stroke.color),
                    );
                    ui.label(
                        egui::RichText::new(hint)
                            .size(
                                ui.text_style_height(&egui::TextStyle::Body)
                                    .clamp(12., 16.),
                            )
                            .weak(),
                    );
                });
                for i in 0..3 {
                    ui.push_id((model as u8, i), |ui| {
                        owned |=
                            draft.channel(ui, model, i, rail_focused, false);
                    });
                }
            }
            ui.separator();
            owned |= draft.hex_row(ui);
        };
        if wide {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 14.;
                ui.vertical(|ui| {
                    ui.set_width(side);
                    wheel(ui, self);
                    self.comparison(ui, "color_settings");
                });
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.x = 4.;
                    channels(ui, self);
                });
            });
        } else {
            ui.vertical_centered(|ui| wheel(ui, self));
            self.comparison(ui, "color_settings");
            channels(ui, self);
        }
        owned
    }
}
// Align the buttons at their top edge even when a large font exceeds
// the nominal height of a button inside an enabled/disabled child UI.
fn color_actions(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 24.),
        egui::Layout::right_to_left(egui::Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            contents(ui)
        },
    );
}
fn enter_state(ctx: &egui::Context) -> (bool, bool) {
    ctx.input(|i| {
        i.events.iter().fold((false, false), |(seen, fresh), event| {
            if let egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            {
                (true, fresh || (!repeat && modifiers.is_none()))
            } else {
                (seen, fresh)
            }
        })
    })
}

impl Parfait {
    pub(crate) fn open_color_settings(
        &mut self,
        slot: u8,
        ctx: &egui::Context,
    ) {
        if slot > 1 || self.dialog_open() {
            return;
        }
        let live = self.take_live_inks();
        self.settings.color_dialog = Some(live.inks[slot as usize].clone());
        self.settings.live_inks = Some(live);
        self.settings.color_keys = Default::default();
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Focus,
        );
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    pub(crate) fn color_settings_ui(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.settings.color_dialog.take() else {
            return;
        };
        let shortcut = self.settings.color_keys.apply_shortcut(ctx);
        let keyboard_owned = ctx.egui_wants_keyboard_input();
        let mut rail_focused = false;
        let screen = ctx.content_rect();
        let width = (screen.width() - 42.).clamp(256., 590.);
        let height = (screen.height() - 144.).clamp(110., 405.);
        let (enter_pressed, fresh_enter) = enter_state(ctx);
        let mut open = true;
        let mut accept = false;
        let mut cancel = false;
        let mut input_owned = false;
        egui::Window::new(if dialog.slot == 0 {
            "메인 컬러 설정 · 색상 1"
        } else {
            "서브 컬러 설정 · 색상 2"
        })
        .id(egui::Id::new("color_settings"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_pos(
            screen.center() - egui::vec2(width * 0.5, (height + 50.) * 0.5),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                input_owned = dialog.contents(ui, &mut rail_focused);
            });
            ui.separator();
            color_actions(ui, |ui| {
                accept = ui
                    .add_enabled_ui(dialog.valid(), |ui| {
                        widgets::primary_button(ui, "색상 적용", 108.)
                            .on_hover_text(format!(
                                "{} · Apply color",
                                widgets::dialog_keys::APPLY
                            ))
                    })
                    .inner
                    .clicked();
                cancel = widgets::action_button(ui, "취소", 64.).clicked();
                if ui.available_width() > 180. {
                    ui.add_sized(
                        [
                            164.,
                            ui.text_style_height(&egui::TextStyle::Button)
                                .max(24.),
                        ],
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "{} 적용  ·  Esc 취소",
                                widgets::dialog_keys::APPLY
                            ))
                            .size(12.)
                            .weak(),
                        ),
                    );
                }
            });
        });
        // The same Enter that commits a numeric/text field must not also
        // apply the dialog. Only the explicit shortcut bypasses this check.
        if enter_pressed {
            accept = fresh_enter
                && !input_owned
                && (accept
                    || rail_focused
                    || (!keyboard_owned && !ctx.egui_wants_keyboard_input()));
        }
        cancel |= !open || ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if (shortcut || accept) && !cancel && dialog.valid() {
            let mut live = self.take_live_inks();
            let slot = dialog.slot as usize;
            if dialog.slot == 0 {
                self.tools.primary = dialog.color;
            } else {
                self.tools.secondary = dialog.color;
            }
            if self.tools.color_slot == dialog.slot {
                self.brush.color = dialog.color;
            }
            dialog.remember();
            live.inks[slot] = dialog;
            self.settings.live_inks = Some(live);
            ctx.request_repaint();
        } else if !cancel {
            self.settings.color_dialog = Some(dialog);
        }
    }
}

#[cfg(test)]
mod tests;
