//! A selection changes coverage, so its immutable artwork background is reusable.
use eframe::egui;
use parfait_core::{Document, PixelRect};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Base {
    dimensions: [u32; 2],
    pub(super) pixels: Arc<Vec<u8>>,
}

impl Base {
    pub(super) fn build(
        doc: &Document,
        cancelled: impl Fn() -> bool,
    ) -> Option<Self> {
        let width = doc.width as usize;
        let mut pixels = Vec::with_capacity(width * doc.height as usize * 4);
        // Keep cancellation bounded during cold composition too. Coordinates of
        // checker squares are global, independent of the strip height.
        for y in (0..doc.height).step_by(32) {
            if cancelled() {
                return None;
            }
            let mut strip = doc.composite_region(PixelRect {
                x0: 0,
                y0: y,
                x1: doc.width,
                y1: (y + 32).min(doc.height),
            });
            for (i, pixel) in
                strip.as_chunks_mut::<4>().0.iter_mut().enumerate()
            {
                let row = y as usize + i / width;
                let bg = if (i % width / 16 + row / 16).is_multiple_of(2) {
                    235.
                } else {
                    218.
                };
                let alpha = f32::from(pixel[3]) / 255.;
                for channel in &mut pixel[..3] {
                    *channel = (f32::from(*channel) * alpha + bg * (1. - alpha))
                        .round() as u8;
                }
                pixel[3] = 255;
            }
            pixels.extend_from_slice(&strip);
        }
        if cancelled() {
            return None;
        }
        Some(Self {
            dimensions: [doc.width, doc.height],
            pixels: Arc::new(pixels),
        })
    }

    pub(super) fn image(
        &self,
        doc: &Document,
        cancelled: impl Fn() -> bool,
    ) -> Option<egui::ColorImage> {
        if self.dimensions != [doc.width, doc.height] {
            return None;
        }
        let width = doc.width as usize;
        let mut pixels = Vec::with_capacity(width * doc.height as usize);
        for (y, row) in self.pixels.chunks_exact(width * 4).enumerate() {
            if cancelled() {
                return None;
            }
            for (x, base) in row.as_chunks::<4>().0.iter().enumerate() {
                let amount =
                    f32::from(doc.selection_value(y * width + x)) / 255. * 0.38;
                let mut color = [0; 3];
                for ((out, &value), tint) in
                    color.iter_mut().zip(base).zip([85., 145., 245.])
                {
                    *out = (f32::from(value) * (1. - amount) + tint * amount)
                        .round() as u8;
                }
                pixels.push(egui::Color32::from_rgb(
                    color[0], color[1], color[2],
                ));
            }
        }
        if cancelled() {
            return None;
        }
        Some(egui::ColorImage::new(
            [doc.width as usize, doc.height as usize],
            pixels,
        ))
    }
}

#[cfg(test)]
#[path = "selection_image/tests.rs"]
mod tests;
