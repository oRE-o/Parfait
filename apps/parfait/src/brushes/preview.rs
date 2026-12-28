//! Shared comparison of raw coverage and a painted stroke.
use super::{Brush, BrushTip, library_preview_image};
use eframe::egui::{self, Color32};

#[derive(Default)]
pub(super) struct Preview {
    stroke: Option<egui::TextureHandle>,
    tip: Option<egui::TextureHandle>,
}

impl Preview {
    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        brush: &Brush,
        white: bool,
    ) {
        let stroke = self.stroke.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "brush-stroke-sample",
                library_preview_image(brush),
                egui::TextureOptions::LINEAR,
            )
        });
        let (area, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 76.),
            egui::Sense::hover(),
        );
        let p = ui.painter_at(area);
        p.rect_filled(area, 4., ui.visuals().extreme_bg_color);
        let mut sample = area.shrink(6.);
        if let BrushTip::Image { width, height, mask } = &brush.tip {
            let tip = self.tip.get_or_insert_with(|| {
                let size = [*width as usize, *height as usize];
                let pixels = mask
                    .iter()
                    .map(|&a| Color32::from_black_alpha(a))
                    .collect();
                ui.ctx().load_texture(
                    "brush-tip-sample",
                    egui::ColorImage::new(size, pixels),
                    egui::TextureOptions::NEAREST,
                )
            });
            let frame =
                egui::Rect::from_min_size(sample.min, egui::Vec2::splat(64.));
            sample.min.x += 72.;
            p.rect_filled(frame, 0., Color32::WHITE);
            if !white {
                for y in 0..8 {
                    for x in (y % 2..8).step_by(2) {
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                frame.min + egui::vec2(x as f32, y as f32) * 8.,
                                egui::Vec2::splat(8.),
                            ),
                            0.,
                            Color32::from_gray(202),
                        );
                    }
                }
            }
            let size = tip.size_vec2();
            let rect = egui::Rect::from_center_size(
                frame.center(),
                size * (64. / size.max_elem()),
            );
            egui::Image::new(&*tip).paint_at(ui, rect);
        }
        let size = stroke.size_vec2();
        let rect = egui::Rect::from_center_size(
            sample.center(),
            size * (sample.size() / size).min_elem(),
        );
        egui::Image::new(&*stroke).paint_at(ui, rect);
    }
}
