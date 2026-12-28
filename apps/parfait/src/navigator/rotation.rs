use super::*;

pub(crate) fn angle_input(degrees: &mut f32) -> egui::DragValue<'_> {
    egui::DragValue::new(degrees)
        .range(-180. ..=180.)
        .suffix("°")
        .speed(0.5)
        .max_decimals(1)
        .custom_parser(|text| {
            text.trim()
                .trim_end_matches('°')
                .trim()
                .replace('−', "-")
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
        })
}

pub(crate) fn rotation_slider(
    ui: &mut egui::Ui,
    degrees: &mut f32,
    step: f32,
) -> egui::Response {
    let snap = ui.input(|i| i.modifiers.shift);
    let slider = ui.add(
        egui::Slider::from_get_set(-180. ..=180., |input| {
            if let Some(value) = input {
                // Anchor the grid at zero even for steps that don't divide 180.
                let value = value as f32;
                *degrees = if snap && value.abs() < 180. {
                    ((value / step).round() * step).clamp(-180., 180.)
                } else {
                    value.round()
                };
            }
            f64::from(*degrees)
        })
        .clamping(egui::SliderClamping::Edits)
        .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: 0.25 })
        .show_value(false),
    );
    slider.widget_info(|| {
        egui::WidgetInfo::slider(
            ui.is_enabled(),
            f64::from(*degrees),
            "보기 회전",
        )
    });
    slider.on_hover_text(format!(
        "보기 회전 · Rotate view · Shift를 누르면 {step}° 간격"
    ))
}

impl Parfait {
    /// Both reset buttons keep their primary action. The secondary menu
    /// sets an absolute display angle, independent of the user's step size.
    pub(crate) fn rotation_presets(&mut self, reset: &egui::Response) {
        use crate::shortcuts::Command;
        if reset
            .context_menu(|ui| {
                ui.strong("보기 각도");
                ui.separator();
                for (command, label) in [
                    (Command::ResetRotation, "0°"),
                    (Command::View90, "90°"),
                    (Command::View180, "180°"),
                    (Command::View270, "270°  (−90°)"),
                ] {
                    let selected = if command == Command::ResetRotation {
                        self.documents.active_session.view.angle_degrees().abs()
                            < 0.001
                    } else {
                        self.command_selected(command)
                    };
                    let reason = self.command_disabled_reason(command);
                    let button = egui::Button::selectable(selected, label)
                        .shortcut_text(self.keymap.hint(command));
                    let response = ui.add_enabled(reason.is_none(), button);
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("rotation_choice", command)),
                            response.rect,
                        )
                    });
                    if response.clicked() {
                        self.execute_command(command, ui.ctx());
                        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                        ui.close();
                    }
                    if let Some(reason) = reason {
                        response.on_disabled_hover_text(reason);
                    }
                }
            })
            .is_some()
        {
            self.navigator.owns_pointer = true;
        }
    }

    pub(super) fn navigator_rotation(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
        field: &widgets::NumericField,
    ) {
        let mut degrees = self.documents.active_session.view.angle_degrees();
        ui.spacing_mut().slider_width = width;
        let slider =
            rotation_slider(ui, &mut degrees, self.display.rotation_step);
        let angle = field.add(ui, angle_input(&mut degrees));
        angle.widget_info(|| {
            let mut info = egui::WidgetInfo::drag_value(
                ui.is_enabled(),
                f64::from(degrees),
            );
            info.label = Some("표시 회전각 (도)".into());
            info
        });
        if slider.changed() || angle.changed() {
            self.documents.active_session.view.rotate_to(degrees.to_radians());
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
        self.own_navigator_control(&slider);
        self.own_navigator_control(&angle);
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("navigator_rotation_slider"),
                slider.rect,
            );
            data.insert_temp(
                egui::Id::new("navigator_rotation_number"),
                angle.rect,
            );
        });
        angle.on_hover_text(
            "표시 회전각 · View angle · 클릭하여 직접 입력 · 드래그하여 미세 조정",
        );
    }
}
