//! A local color draft: no live ink or artwork mutation before confirmation.
use crate::{app::Parfait, widgets};
use eframe::egui::{self, Color32};

pub(crate) struct Dialog {
    slot: u8,
    original: [u8; 3],
    color: [u8; 3],
    hsv: [f32; 3],
    hex: String,
}
fn hex(color: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}
fn parse_hex(text: &str) -> Option<[u8; 3]> {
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
impl Dialog {
    fn new(slot: u8, color: [u8; 3]) -> Self {
        Self {
            slot,
            original: color,
            color,
            hsv: widgets::rgb_to_hsv(color),
            hex: hex(color),
        }
    }
    fn set_rgb(&mut self, color: [u8; 3]) {
        let mut hsv = widgets::rgb_to_hsv(color);
        // Hue remains useful while numeric saturation/value is zero.
        if hsv[1] < 0.001 || hsv[2] < 0.001 {
            hsv[0] = self.hsv[0];
        }
        self.color = color;
        self.hsv = hsv;
        self.hex = hex(color);
    }
    fn set_hsv(&mut self, hsv: [f32; 3]) {
        if hsv.iter().any(|v| !v.is_finite() || !(0. ..=1.).contains(v)) {
            return;
        }
        self.hsv = hsv;
        self.color = widgets::hsv_to_rgb(hsv[0], hsv[1], hsv[2]);
        self.hex = hex(self.color);
    }
    fn valid(&self) -> bool {
        parse_hex(&self.hex) == Some(self.color)
    }
    fn contents(&mut self, ui: &mut egui::Ui) -> bool {
        let mut input_owned = false;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(180.);
                for (name, color, restore) in [
                    ("새 색", self.color, false),
                    ("원래 색", self.original, true),
                ] {
                    let fill = Color32::from_rgb(color[0], color[1], color[2]);
                    let linear = egui::Rgba::from(fill);
                    let brightness = 0.2126 * linear.r()
                        + 0.7152 * linear.g()
                        + 0.0722 * linear.b();
                    let text = if brightness > 0.179 {
                        Color32::BLACK
                    } else {
                        Color32::WHITE
                    };
                    let response = ui
                        .add_sized(
                            [180., if restore { 28. } else { 168. }],
                            egui::Button::new(
                                egui::RichText::new(name).color(text),
                            )
                            .fill(fill)
                            .sense(if restore {
                                egui::Sense::click()
                            } else {
                                egui::Sense::hover()
                            }),
                        )
                        .on_hover_text(if restore {
                            format!(
                                "{} · 클릭하여 원래 색으로 복원",
                                hex(color)
                            )
                        } else {
                            hex(color)
                        });
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("color_settings", name)),
                            response.rect,
                        )
                    });
                    if restore && response.clicked() {
                        self.set_rgb(self.original);
                    }
                }
            });
            ui.vertical(|ui| {
                ui.set_width(232.);
                ui.strong("RGB");
                let mut rgb = self.color;
                let mut changed = false;
                ui.horizontal(|ui| {
                    for (index, name) in
                        ["R ", "G ", "B "].into_iter().enumerate()
                    {
                        let response = ui.add_sized(
                            [72., 24.],
                            egui::DragValue::new(&mut rgb[index])
                                .range(0..=255)
                                .prefix(name),
                        );
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("color_settings", name)),
                                response.rect,
                            )
                        });
                        changed |= response.changed();
                        input_owned |=
                            response.has_focus() || response.lost_focus();
                    }
                });
                if changed {
                    self.set_rgb(rgb);
                }
                ui.add_space(6.);
                ui.strong("HSV");
                let mut hsv = [
                    self.hsv[0] * 360.,
                    self.hsv[1] * 100.,
                    self.hsv[2] * 100.,
                ];
                let mut changed = false;
                ui.horizontal(|ui| {
                    for (index, name) in
                        ["H ", "S ", "V "].into_iter().enumerate()
                    {
                        let response = ui.add_sized(
                            [72., 24.],
                            egui::DragValue::new(&mut hsv[index])
                                .range(
                                    0. ..=if index == 0 { 360. } else { 100. },
                                )
                                .max_decimals(1)
                                .prefix(name),
                        );
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("color_settings", name)),
                                response.rect,
                            )
                        });
                        changed |= response.changed();
                        input_owned |=
                            response.has_focus() || response.lost_focus();
                    }
                });
                if changed {
                    self.set_hsv([hsv[0] / 360., hsv[1] / 100., hsv[2] / 100.]);
                }
                ui.add_space(6.);
                ui.label("HEX 색상 코드");
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.hex)
                        .desired_width(150.)
                        .char_limit(7)
                        .hint_text("#RRGGBB"),
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("color_settings", "hex")),
                        response.rect,
                    )
                });
                input_owned |= response.has_focus() || response.lost_focus();
                if response.changed()
                    && let Some(color) = parse_hex(&self.hex)
                {
                    let typed = self.hex.clone();
                    self.set_rgb(color);
                    self.hex = typed;
                }
                if !self.valid() {
                    ui.colored_label(
                        Color32::LIGHT_RED,
                        "6자리 HEX 코드를 입력해 주세요.",
                    );
                }
                ui.add_space(6.);
                ui.small("H: 색상각(°) · S: 채도(%) · V: 명도(%)");
            });
        });
        input_owned
    }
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
        let color = if self.tools.color_slot == slot {
            self.brush.color
        } else if slot == 0 {
            self.tools.primary
        } else {
            self.tools.secondary
        };
        self.settings.color_dialog = Some(Dialog::new(slot, color));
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
        let keyboard_owned = ctx.egui_wants_keyboard_input();
        let (enter_pressed, fresh_enter) = ctx.input(|i| {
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
        });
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
        .default_pos(ctx.content_rect().center() - egui::vec2(220., 160.))
        .show(ctx, |ui| {
            ui.set_width(440.);
            input_owned = dialog.contents(ui);
            ui.separator();
            ui.weak("값을 확정한 뒤 Enter로 적용 · Esc로 취소")
                .on_hover_text("입력 칸에서는 Enter로 값을 확정합니다. 입력 포커스가 없을 때 Enter를 다시 누르면 색상을 적용합니다.");
            widgets::action_row(ui, |ui| {
                accept = ui
                    .add_enabled_ui(dialog.valid(), |ui| {
                        widgets::action_button(ui, "색상 적용", 80.)
                    })
                    .inner
                    .clicked();
                cancel = widgets::action_button(ui, "취소", 64.).clicked();
            });
        });
        // The same Enter that commits a numeric/text field must not also
        // apply the dialog. Held keys and modified shortcuts are not submits.
        if enter_pressed {
            accept = fresh_enter
                && !input_owned
                && (accept
                    || (!keyboard_owned && !ctx.egui_wants_keyboard_input()));
        }
        cancel |= !open || ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if accept && !cancel && dialog.valid() {
            if dialog.slot == 0 {
                self.tools.primary = dialog.color;
            } else {
                self.tools.secondary = dialog.color;
            }
            if self.tools.color_slot == dialog.slot {
                self.brush.color = dialog.color;
            }
        } else if !cancel {
            self.settings.color_dialog = Some(dialog);
        }
    }
}

#[cfg(test)]
mod tests;
