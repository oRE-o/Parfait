//! Both views share two full-precision channel states. RGB is authoritative
//! when the eyedropper, presets or another color tool changes either ink.
use super::*;
use crate::shortcuts::Command;

fn guard_input(ui: &mut Ui, enabled: bool) {
    if !enabled && ui.is_enabled() {
        ui.visuals_mut().disabled_alpha = 1.;
        ui.disable();
    }
}

impl Parfait {
    pub(in crate::color_settings) fn take_live_inks(&mut self) -> Sliders {
        let (colors, active) = self.drawing_inks();
        let mut live =
            self.settings.live_inks.take().unwrap_or_else(|| Sliders {
                inks: [Dialog::new(0, colors[0]), Dialog::new(1, colors[1])],
                active,
                model: self.tools.slider_model,
            });
        live.active = active;
        live.model = self.tools.slider_model;
        for (ink, rgb) in live.inks.iter_mut().zip(colors) {
            if ink.color != rgb {
                ink.set_rgb(rgb);
            }
            ink.remember();
        }
        live
    }

    pub(crate) fn live_hsv(&self) -> [f32; 3] {
        let (_, slot) = self.drawing_inks();
        if let Some(live) = &self.settings.live_inks {
            let ink = &live.inks[slot];
            if ink.color == self.brush.color {
                return ink.hsv;
            }
        }
        widgets::rgb_to_hsv(self.brush.color)
    }

    fn update_live_inks(
        &mut self,
        ui: &mut Ui,
        show: impl FnOnce(&mut Sliders, &mut Ui, bool) -> bool,
    ) {
        let mut live = self.take_live_inks();
        let previous = live.active;
        let before = live.inks[previous].hsv;
        let enabled =
            self.command_disabled_reason(Command::ColorSlider).is_none()
                && ui.is_enabled();
        // Input is locked during a stroke, but color ramps must not flash
        // darker with each pen contact or be dimmed twice behind a dialog.
        let chosen = ui
            .scope(|ui| {
                guard_input(ui, enabled);
                show(&mut live, ui, self.tools.color_slot == 2)
            })
            .inner;
        let active = live.active;
        let ink = &live.inks[active];
        if enabled {
            self.tools.slider_model = live.model;
            if chosen
                || previous != active
                || before != ink.hsv
                || ink.original != ink.color
            {
                // Preserve an externally selected brush color when switching slots.
                let (colors, _) = self.drawing_inks();
                [self.tools.primary, self.tools.secondary] = colors;
                self.tools.color_slot = active as u8;
                self.set_sampled_ink(ink.color);
                ui.ctx().request_repaint();
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        }
        self.settings.live_inks = Some(live);
    }

    pub(crate) fn wheel_palette_ui(&mut self, ui: &mut Ui, height: f32) {
        let mut restore_transparent = false;
        self.update_live_inks(ui, |live, ui, transparent| {
            let ink = &mut live.inks[live.active];
            let mut hsv = ink.hsv;
            ui.push_id(("wheel_ink", live.active), |ui| {
                ui.vertical_centered(|ui| {
                    let footer =
                        if ui.available_width() < 320. { 55. } else { 25. };
                    restore_transparent = widgets::color_wheel_sized(
                        ui,
                        &mut hsv,
                        height - footer - ui.spacing().item_spacing.y,
                        transparent,
                    );
                })
            });
            if hsv != ink.hsv && ui.is_enabled() {
                ink.set(Model::Hsv, hsv);
            }
            false
        });
        if restore_transparent {
            self.select_ink_slot(2, ui.ctx());
        }
        // Keep swatch and history input under the same stroke guard.
        ui.scope(|ui| {
            guard_input(
                ui,
                self.command_disabled_reason(Command::ColorSlider).is_none(),
            );
            self.color_slots(ui, false);
        });
    }

    pub(crate) fn slider_palette_ui(&mut self, ui: &mut Ui) {
        let mut open_dialog = false;
        self.update_live_inks(ui, |live, ui, transparent| {
            ui.spacing_mut().item_spacing = vec2(3., 3.);
            // Keep room for the rail and 360.0° even at narrow dock widths.
            let width = ui.available_width();
            let size = (width / 10.).clamp(13., 24.);
            for (style, font) in &mut ui.style_mut().text_styles {
                if matches!(
                    style,
                    egui::TextStyle::Button
                        | egui::TextStyle::Body
                        | egui::TextStyle::Monospace
                ) {
                    font.size = font.size.min(size);
                }
            }
            let selected = live.ink_buttons(ui, transparent, false);
            live.model_buttons(ui, false);
            let ink = &mut live.inks[live.active];
            ui.push_id(
                ("live_channels", live.active, live.model as u8),
                |ui| {
                    for i in 0..3 {
                        ui.push_id(i, |ui| {
                            ink.channel(ui, live.model, i, &mut false, true);
                        });
                    }
                },
            );
            ui.horizontal(|ui| {
                let code = &ink.hex;
                let copy = ui
                    .add_sized(
                        [(ui.available_width() - 29.).max(52.), 23.],
                        egui::Button::new(code.as_str()).truncate(),
                    )
                    .on_hover_text("HEX 색상 코드 복사");
                if copy.clicked() {
                    ui.ctx().copy_text(code.clone());
                }
                let edit = widgets::icon(
                    ui,
                    widgets::Icon::Pencil,
                    false,
                    "컬러 슬라이더에서 두 색과 HEX 편집…",
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("live_copy"), copy.rect);
                    d.insert_temp(egui::Id::new("live_edit"), edit.rect);
                });
                open_dialog = edit.clicked();
            });
            selected
        });
        if open_dialog {
            self.execute_command(Command::ColorSlider, ui.ctx());
            ui.ctx().send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Focus,
            );
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
    }
}

impl Sliders {
    pub(super) fn model_buttons(&mut self, ui: &mut Ui, dialog: bool) {
        ui.horizontal(|ui| {
            let width =
                (ui.available_width() - 2. * ui.spacing().item_spacing.x) / 3.;
            for (model, text, help) in [
                (Model::Rgb, "RGB", "빨강 · 초록 · 파랑 / Red, Green, Blue"),
                (
                    Model::Hsv,
                    "HSV",
                    "색상 · 채도 · 명도 / Hue, Saturation, Value (HSB)",
                ),
                (
                    Model::Hsl,
                    "HSL",
                    "색상 · 채도 · 밝기 / Hue, Saturation, Lightness",
                ),
            ] {
                let button = ui
                    .add_sized(
                        [width, if dialog { 28. } else { 22. }],
                        egui::Button::selectable(self.model == model, text)
                            .truncate(),
                    )
                    .on_hover_text(help);
                if button.clicked() {
                    self.model = model;
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    let name =
                        if dialog { "slider_model" } else { "live_model" };
                    d.insert_temp(egui::Id::new((name, text)), button.rect)
                });
            }
        });
    }
    pub(super) fn ink_buttons(
        &mut self,
        ui: &mut Ui,
        transparent: bool,
        dialog: bool,
    ) -> bool {
        let mut selected = false;
        ui.horizontal(|ui| {
            let gap = ui.spacing().item_spacing.x;
            let width = (ui.available_width()
                - gap
                - if dialog { 25. + gap } else { 0. })
                / 2.;
            for (slot, name) in ["메인", "서브"].into_iter().enumerate() {
                let color = self.inks[slot].color;
                let [r, g, b] = color;
                let active = self.active == slot && !transparent;
                let button = ui
                    .add_sized(
                        [width, if dialog { 32. } else { 25. }],
                        egui::Button::selectable(active, "").truncate(),
                    )
                    .on_hover_text(format!(
                        "{name} 컬러 · {}",
                        super::super::hex(color)
                    ));
                button.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        active,
                        name,
                    )
                });
                let font = egui::TextStyle::Button.resolve(ui.style());
                let ink = ui
                    .style()
                    .interact_selectable(&button, active)
                    .text_color();
                ui.painter().text(
                    button.rect.center() + vec2(9., 0.),
                    egui::Align2::CENTER_CENTER,
                    name,
                    font,
                    ink,
                );
                let chip = Rect::from_center_size(
                    egui::pos2(
                        button.rect.left() + 13.,
                        button.rect.center().y,
                    ),
                    vec2(15., 15.),
                );
                ui.painter().rect_filled(chip, 2., Color32::from_rgb(r, g, b));
                ui.painter().rect_stroke(
                    chip,
                    2.,
                    Stroke::new(
                        1.,
                        if active {
                            ui.visuals().selection.stroke.color
                        } else {
                            ui.visuals().weak_text_color()
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
                if !self.inks[slot].valid() {
                    ui.painter().text(
                        button.rect.right_center() - vec2(8., 0.),
                        egui::Align2::RIGHT_CENTER,
                        "!",
                        egui::FontId::proportional(15.),
                        Color32::LIGHT_RED,
                    );
                }
                if button.clicked() {
                    selected = true;
                    self.active = slot;
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new((
                            if dialog { "slider_slot" } else { "live_slot" },
                            slot,
                        )),
                        button.rect,
                    )
                });
            }
            if dialog {
                let swap = ui
                    .add_enabled_ui(self.inks.iter().all(Dialog::valid), |ui| {
                        widgets::icon(
                            ui,
                            widgets::Icon::SwitchInk,
                            false,
                            "두 색 맞바꾸기 · Swap colors",
                        )
                    })
                    .inner
                    .on_disabled_hover_text("두 색의 HEX 값을 확인하세요.");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("slider_swap"), swap.rect)
                });
                if swap.clicked() {
                    let [a, b] = &mut self.inks;
                    std::mem::swap(&mut a.color, &mut b.color);
                    std::mem::swap(&mut a.hsv, &mut b.hsv);
                    std::mem::swap(&mut a.saturation, &mut b.saturation);
                    std::mem::swap(&mut a.hex, &mut b.hex);
                }
            }
        });
        selected
    }
}
