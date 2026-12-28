//! Keep direct entry, sliders and adjacent buttons available in a narrow dock.
use eframe::egui::{self, Vec2};

pub(crate) struct NumericField {
    pub size: Vec2,
    font_size: f32,
}

impl NumericField {
    /// Reserve space for the longest displayed value so dragging never shifts
    /// the rail. Only shrink the number and its suffix when space runs out.
    pub fn fit(
        ui: &egui::Ui,
        sample: &str,
        min_width: f32,
        limit: Vec2,
    ) -> Self {
        let mut font = ui.style().drag_value_text_style.resolve(ui.style());
        let limit = limit.max(egui::vec2(min_width, 20.));
        let inset = egui::vec2(6., 3.);
        let mut size = Vec2::ZERO;
        for iteration in 0..3 {
            let text = ui
                .painter()
                .layout_no_wrap(
                    sample.to_owned(),
                    font.clone(),
                    ui.visuals().text_color(),
                )
                .size();
            size = text.ceil() + inset;
            if iteration == 2 || (size.x <= limit.x && size.y <= limit.y) {
                break;
            }
            let scale = (limit - inset) / text;
            font.size = (font.size * scale.min_elem()).floor().max(9.);
        }
        Self {
            size: size.min(limit).max(egui::vec2(min_width, 20.)),
            font_size: font.size,
        }
    }

    pub fn fit_slider(&self, ui: &mut egui::Ui) {
        // egui uses the Body height even for a slider with the value hidden.
        if let Some(font) =
            ui.style_mut().text_styles.get_mut(&egui::TextStyle::Body)
        {
            font.size = self.font_size;
        }
    }

    pub fn add(
        &self,
        ui: &mut egui::Ui,
        value: egui::DragValue<'_>,
    ) -> egui::Response {
        ui.scope(|ui| {
            let style = ui.style_mut();
            style.spacing.button_padding = egui::vec2(2., 1.);
            for key in [
                style.drag_value_text_style.clone(),
                egui::TextStyle::Button,
                egui::TextStyle::Body,
            ] {
                if let Some(font) = style.text_styles.get_mut(&key) {
                    font.size = self.font_size;
                }
            }
            ui.add_sized(self.size, value)
        })
        .inner
    }
}
