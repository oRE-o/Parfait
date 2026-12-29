//! Bounded, cancellable thumbnail sampling shared by import and export.
use anyhow::ensure;
use eframe::egui;
use parfait_core::{Document, PixelRect};
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn thumbnail(
    doc: &Document,
    merged: bool,
    cancel: &AtomicBool,
) -> anyhow::Result<egui::ColorImage> {
    let scale = (240. / doc.width as f32).min(160. / doc.height as f32);
    let width = (doc.width as f32 * scale).round().max(1.) as usize;
    let height = (doc.height as f32 * scale).round().max(1.) as usize;
    let mut thumbnail = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        ensure!(!cancel.load(Ordering::Acquire), "미리보기를 취소했습니다.");
        let source_y = (y * doc.height as usize / height) as u32;
        let row;
        let source = if merged {
            let start = source_y as usize * doc.width as usize * 4;
            &doc.layers[0].pixels[start..start + doc.width as usize * 4]
        } else {
            row = doc.composite_region(PixelRect {
                x0: 0,
                y0: source_y,
                x1: doc.width,
                y1: source_y + 1,
            });
            &row
        };
        for x in 0..width {
            let i = x * doc.width as usize / width * 4;
            thumbnail.extend_from_slice(&source[i..i + 4]);
        }
    }
    Ok(egui::ColorImage::from_rgba_unmultiplied([width, height], &thumbnail))
}
pub(crate) fn preview_ui(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    original: Option<egui::Rect>,
    matte: Option<[u8; 3]>,
    rect: egui::Rect,
) {
    let painter = ui.painter_at(rect);
    if let Some([r, g, b]) = matte {
        painter.rect_filled(rect, 0., egui::Color32::from_rgb(r, g, b));
    } else {
        for y in 0..(rect.height() / 10.).ceil() as usize {
            for x in 0..(rect.width() / 10.).ceil() as usize {
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        rect.min + egui::vec2(x as f32 * 10., y as f32 * 10.),
                        egui::vec2(10., 10.),
                    )
                    .intersect(rect),
                    0.,
                    egui::Color32::from_gray(if (x + y) % 2 == 0 {
                        218
                    } else {
                        235
                    }),
                );
            }
        }
    }
    painter.image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
        egui::Color32::WHITE,
    );
    if let Some(original) = original {
        painter.rect_stroke(
            egui::Rect::from_min_max(
                rect.min + original.min.to_vec2() * rect.size(),
                rect.min + original.max.to_vec2() * rect.size(),
            ),
            0.,
            egui::Stroke::new(1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
}
