//! Channel math and tracks shared by the two-ink dialog and live palette.
mod panel;
use super::{Dialog, Parfait, enter_state, widgets};
use eframe::egui::{self, Color32, Key, Rect, Sense, Stroke, Ui, vec2};

#[derive(
    Default,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Model {
    #[default]
    Rgb,
    Hsv,
    Hsl,
}
impl Model {
    fn names(self) -> [&'static str; 3] {
        match self {
            Self::Rgb => ["R", "G", "B"],
            Self::Hsv => ["H", "S", "V"],
            Self::Hsl => ["H", "S", "L"],
        }
    }
    fn limits(self) -> [f32; 3] {
        if self == Self::Rgb { [255.; 3] } else { [360., 100., 100.] }
    }
}

// HSL saturation is undefined at black and white. Keep its last setting
// while the user passes through either end of the lightness ramp.
fn hsl([h, s, v]: [f32; 3], last: f32) -> [f32; 3] {
    let l = v * (1. - s * 0.5);
    let d = l.min(1. - l);
    [h, if d > 0. { ((v - l) / d).clamp(0., 1.) } else { last }, l]
}
fn hsv([h, s, l]: [f32; 3]) -> [f32; 3] {
    let v = (l + s * l.min(1. - l)).min(1.);
    [h, if v > 0. { (2. * (1. - l / v)).clamp(0., 1.) } else { s }, v]
}

impl Dialog {
    pub(super) fn values(&self, model: Model) -> [f32; 3] {
        match model {
            Model::Rgb => self.color.map(|n| f32::from(n) / 255.),
            Model::Hsv => self.hsv,
            Model::Hsl => hsl(self.hsv, self.saturation),
        }
    }
    fn set(&mut self, model: Model, values: [f32; 3]) {
        match model {
            Model::Rgb => {
                self.set_rgb(values.map(|v| (v * 255.).round() as u8))
            }
            Model::Hsv => self.set_hsv(values),
            Model::Hsl => {
                self.saturation = values[1];
                self.set_hsv(hsv(values));
            }
        }
    }

    pub(super) fn channel(
        &mut self,
        ui: &mut Ui,
        model: Model,
        index: usize,
        rail_focused: &mut bool,
        live: bool,
    ) -> bool {
        let label = model.names()[index];
        let max = model.limits()[index];
        let mut values = self.values(model);
        let mut value = values[index] * max;
        let mut owned = false;
        ui.horizontal(|ui| {
            let row = (ui.text_style_height(&egui::TextStyle::Button) + 6.)
                .max(if live { 23. } else { 26. });
            let letter = if live { (row - 8.).max(15.) } else { row };
            ui.add_sized([letter, row], egui::Label::new(label));
            let number = if live {
                let limit = (ui.available_width() - 46.).max(48.);
                (row * 2.7).clamp(58., 98.).min(limit)
            } else {
                (row * 2.65).clamp(74., 104.)
            };
            let width =
                (ui.available_width() - number - ui.spacing().item_spacing.x)
                    .max(40.);
            let (bounds, mut response) = ui
                .allocate_exact_size(vec2(width, row), Sense::click_and_drag());
            let rail = bounds.shrink2(vec2(4., 5.));
            let start = value;
            if let Some(f) =
                widgets::track_pointer_in(ui, response.id, rail, bounds)
            {
                value = f * max;
                if model == Model::Rgb {
                    value = value.round();
                }
                response.request_focus();
            }
            if ui.is_enabled() && response.has_focus() {
                *rail_focused = true;
                let mut moved = false;
                ui.input_mut(|input| {
                    input.events.retain(|event| {
                        let egui::Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } = event
                        else {
                            return true;
                        };
                        if !modifiers.is_none() && !modifiers.shift_only() {
                            return true;
                        }
                        let step = if modifiers.shift { 10. } else { 1. };
                        value = match key {
                            Key::ArrowLeft | Key::ArrowDown => {
                                (value - step).max(0.)
                            }
                            Key::ArrowRight | Key::ArrowUp => {
                                (value + step).min(max)
                            }
                            Key::Home => 0.,
                            Key::End => max,
                            _ => return true,
                        };
                        moved = true;
                        false
                    })
                });
                if moved {
                    ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                }
            }
            if value != start {
                response.mark_changed();
            }
            response.widget_info(|| {
                egui::WidgetInfo::slider(ui.is_enabled(), value.into(), label)
            });
            let suffix = if model == Model::Rgb {
                ""
            } else if index == 0 {
                "°"
            } else {
                "%"
            };
            let field = ui.add_sized(
                [number, row],
                egui::DragValue::new(&mut value)
                    .range(0. ..=max)
                    .speed(if model == Model::Rgb { 1. } else { 0.5 })
                    .max_decimals(if model == Model::Rgb { 0 } else { 1 })
                    .suffix(suffix),
            );
            owned = field.has_focus() || field.lost_focus();
            if ui.is_enabled() && (field.changed() || response.changed()) {
                if model == Model::Rgb {
                    value = value.round();
                }
                values[index] = (value / max).clamp(0., 1.);
                self.set(model, values);
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("slider_channel", label)),
                    (rail, field.rect),
                )
            });
            if ui.is_rect_visible(bounds) {
                paint_ramp(
                    ui,
                    rail,
                    model,
                    values,
                    index,
                    response.has_focus(),
                );
            }
            response.on_hover_text(if live {
                "즉시 적용 · 방향키로 1씩 · Shift와 함께 10씩 · Home / End"
            } else {
                "방향키로 1씩 · Shift와 함께 10씩 · Home / End · Enter로 적용"
            });
        });
        owned
    }
}

fn sample(model: Model, mut values: [f32; 3], index: usize, t: f32) -> [u8; 3] {
    values[index] = t;
    if model == Model::Rgb {
        return values.map(|v| (v * 255.).round() as u8);
    }
    // A full hue spectrum remains legible even when the selected ink is gray.
    if index == 0 {
        return widgets::hsv_to_rgb(t, 1., 1.);
    }
    let [h, s, v] = if model == Model::Hsl { hsv(values) } else { values };
    widgets::hsv_to_rgb(h, s, v)
}

fn paint_ramp(
    ui: &Ui,
    r: Rect,
    model: Model,
    values: [f32; 3],
    index: usize,
    focused: bool,
) {
    let mut mesh = egui::Mesh::default();
    // RGB, saturation and value ramps are linear between endpoints. HSL
    // lightness changes slope halfway. Hue changes slope at each sector.
    let steps = match (model, index) {
        (Model::Rgb, _) => 1u32,
        (_, 0) => 6,
        (Model::Hsl, 2) => 2,
        _ => 1,
    };
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = egui::lerp(r.x_range(), t);
        let [red, green, blue] = sample(model, values, index, t);
        let color = Color32::from_rgb(red, green, blue);
        mesh.colored_vertex(egui::pos2(x, r.top()), color);
        mesh.colored_vertex(egui::pos2(x, r.bottom()), color);
        if i < steps {
            let k = i * 2;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 3, k + 2);
        }
    }
    let p = ui.painter();
    p.add(egui::Shape::mesh(mesh));
    p.rect_stroke(
        r,
        0.,
        Stroke::new(
            1.,
            if focused {
                ui.visuals().selection.stroke.color
            } else {
                Color32::from_gray(35)
            },
        ),
        egui::StrokeKind::Outside,
    );
    let handle = Rect::from_center_size(
        egui::pos2(egui::lerp(r.x_range(), values[index]), r.center().y),
        vec2(7., r.height() + 6.),
    );
    for (offset, color) in [(0., Color32::BLACK), (1., Color32::WHITE)] {
        p.rect_stroke(
            handle.shrink(offset),
            1.,
            Stroke::new(1., color),
            egui::StrokeKind::Inside,
        );
    }
}

pub(crate) struct Sliders {
    pub(super) inks: [Dialog; 2],
    active: usize,
    model: Model,
}

impl Sliders {
    fn contents(&mut self, ui: &mut Ui, rail_focused: &mut bool) -> bool {
        self.ink_buttons(ui, false, true);
        self.model_buttons(ui, true);
        let ink = &mut self.inks[self.active];
        let mut owned = false;
        ui.push_id(("slider_inputs", self.active, self.model as u8), |ui| {
            for i in 0..3 {
                ui.push_id(i, |ui| {
                    owned |= ink.channel(ui, self.model, i, rail_focused, false)
                });
            }
        });
        ui.separator();
        owned |=
            ui.push_id(("ink_hex", self.active), |ui| ink.hex_row(ui)).inner;
        ink.comparison(ui, "slider_preview");
        owned
    }
}

impl Parfait {
    pub(crate) fn open_color_sliders(&mut self) {
        self.settings.color_keys = Default::default();
        let draft = self.take_live_inks();
        self.settings.color_sliders = Some(Sliders {
            inks: draft.inks.clone(),
            active: draft.active,
            model: Model::Rgb,
        });
        self.settings.live_inks = Some(draft);
    }

    pub(crate) fn color_sliders_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.settings.color_sliders.take() else {
            return;
        };
        let mut open = true;
        let mut accept = false;
        let mut cancel = false;
        let mut owned = false;
        let mut rail_focused = false;
        let shortcut = self.settings.color_keys.apply_shortcut(ctx);
        let (pressed, fresh) = enter_state(ctx);
        let typing = ctx.text_edit_focused();
        let size = ctx.content_rect().size();
        let width = (size.x - 42.).clamp(258., 392.);
        let height = (size.y - 144.).clamp(110., 402.);
        egui::Window::new("컬러 슬라이더")
            .id(egui::Id::new("color_sliders"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                ctx.content_rect().center()
                    - vec2(width / 2., (height + 64.) / 2.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 6.;
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| {
                        owned = draft.contents(ui, &mut rail_focused)
                    });
                ui.separator();
                let valid = draft.inks.iter().all(|ink| ink.valid());
                super::color_actions(ui, |ui| {
                    accept = ui
                        .add_enabled_ui(valid, |ui| {
                            widgets::primary_button(ui, "둘 다 적용", 104.)
                        })
                        .inner
                        .on_hover_text(format!(
                            "{} · Apply both",
                            widgets::dialog_keys::APPLY
                        ))
                        .on_disabled_hover_text(
                            "메인·서브의 HEX 값을 확인하세요.",
                        )
                        .clicked();
                    cancel = widgets::action_button(ui, "취소", 62.).clicked();
                    let active = &mut draft.inks[draft.active];
                    if widgets::action_button(ui, "복원", 64.)
                        .on_hover_text("선택한 색만 원래 값으로 복원")
                        .clicked()
                    {
                        active.restore();
                    }
                });
            });
        if !open || cancel || ctx.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        if pressed {
            accept = fresh
                && !typing
                && !owned
                && (accept || rail_focused || !ctx.egui_wants_keyboard_input());
        }
        if (accept || shortcut) && draft.inks.iter().all(|ink| ink.valid()) {
            self.tools.primary = draft.inks[0].color;
            self.tools.secondary = draft.inks[1].color;
            self.tools.front_color = draft.active as u8;
            self.tools.color_slot = draft.active as u8;
            self.brush.color = draft.inks[draft.active].color;
            self.settings.live_inks = Some(draft);
            ctx.request_repaint();
        } else {
            self.settings.color_sliders = Some(draft);
        }
    }
}

#[cfg(test)]
mod tests;
