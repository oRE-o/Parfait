use super::*;

impl Placement {
    pub(crate) fn opacity_controls(&mut self, ui: &mut egui::Ui, track: f32) {
        // Edit in displayed units. Keep existing fractional preferences intact
        // until this particular control receives an edit.
        let mut percent = (self.inactive_opacity * 100.).round() as u8;
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = track;
            let slider = ui
                .add(
                    egui::Slider::new(&mut percent, 20..=100)
                        .show_value(false)
                        .step_by(1.),
                )
                .on_hover_text("포인터가 팔레트 밖에 있을 때의 불투명도");
            let width =
                (ui.text_style_height(&egui::TextStyle::Button) * 2.9).max(58.);
            let number = ui
                .add_sized(
                    [width, 22.],
                    egui::DragValue::new(&mut percent)
                        .range(20..=100)
                        .speed(1.)
                        .suffix("%")
                        .custom_parser(parse_opacity_percent),
                )
                .on_hover_text("클릭해서 20~100 입력 · ↑ ↓ 1%씩 조절");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("opacity_number", self.palette)),
                    number.rect,
                )
            });
            if slider.changed() || number.changed() {
                self.inactive_opacity = f32::from(percent) / 100.;
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
}

impl Workspace {
    pub(crate) fn opacity_for(&self, panel: &Placement) -> f32 {
        self.panels
            .iter()
            .find(|p| p.palette == panel.palette)
            .map_or(panel.inactive_opacity, |p| p.inactive_opacity)
    }

    pub(crate) fn copy_opacities_from(&mut self, other: &Workspace) {
        for panel in &mut self.panels {
            panel.inactive_opacity = other.opacity_for(panel);
        }
    }
}
