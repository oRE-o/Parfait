//! Keep navigation controls still while the current drawing preview is prepared.
use crate::app::Parfait;
use eframe::egui;

impl Parfait {
    pub(crate) fn navigator_preview_ui(&self, ui: &mut egui::Ui, height: f32) {
        let doc = &self.documents.active_session.document;
        // Palette geometry belongs to its host, not the drawing's aspect ratio
        // or whether a background texture has arrived yet.
        let size = egui::vec2(ui.available_width(), (height - 66.).max(30.));
        let texture = self
            .local_canvas_texture()
            .or(self.transform_canvas_texture())
            .or(self.render_cache.texture.as_ref());
        ui.vertical_centered(|ui| {
            let (rect, response) =
                ui.allocate_exact_size(size, egui::Sense::hover());
            let scale = (rect.width() / doc.width as f32)
                .min(rect.height() / doc.height as f32);
            let image = egui::Rect::from_center_size(
                rect.center(),
                egui::vec2(doc.width as f32, doc.height as f32) * scale,
            );
            let painter = if self.dialog_open() {
                egui::Painter::new(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    ui.clip_rect(),
                )
            } else {
                ui.painter().clone()
            };
            painter.rect_filled(rect, 0., egui::Color32::from_gray(42));
            if let Some(texture) = texture {
                painter.image(
                    texture.id(),
                    image,
                    egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1., 1.),
                    ),
                    egui::Color32::WHITE,
                );
            } else {
                let painter =
                    painter.with_clip_rect(rect.intersect(ui.clip_rect()));
                if rect.width() >= 90. && rect.height() >= 24. {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "미리보기 준비 중",
                        egui::FontId::proportional(11.),
                        egui::Color32::from_gray(168),
                    );
                }
            }
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Image,
                    ui.is_enabled(),
                    if texture.is_some() {
                        "내비게이터 미리보기"
                    } else {
                        "내비게이터 미리보기 준비 중"
                    },
                )
            });
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new("navigator_preview"), rect);
                data.insert_temp(egui::Id::new("navigator_image"), image);
            });
        });
    }
}
