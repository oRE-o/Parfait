//! Opt-in framebuffer export for visual QA, independent of desktop capture tools.
use eframe::egui;
use std::path::PathBuf;

pub struct Capture {
    path: PathBuf,
    frames: u8,
    pub close_after_save: bool,
    tag: egui::UserData,
}
impl Capture {
    pub fn new(path: PathBuf, close_after_save: bool) -> Self {
        Self { path, frames: 0, close_after_save, tag: egui::UserData::new(()) }
    }
    pub fn update(&mut self, ctx: &egui::Context) -> anyhow::Result<bool> {
        if self.frames < 5 {
            self.frames += 1;
            if self.frames == 5 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    self.tag.clone(),
                ));
            } else {
                ctx.request_repaint();
            }
            return Ok(false);
        }
        let captured =
            ctx.input(|i| {
                i.events.iter().find_map(|event| {
                    if let egui::Event::Screenshot {
                        image,
                        user_data,
                        viewport_id,
                    } = event
                        && *viewport_id == egui::ViewportId::ROOT
                        && user_data == &self.tag
                    {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
        if let Some(image) = captured {
            let pixels: Vec<u8> = image
                .pixels
                .iter()
                .flat_map(|p| p.to_srgba_unmultiplied())
                .collect();
            image::save_buffer_with_format(
                &self.path,
                &pixels,
                image.size[0] as u32,
                image.size[1] as u32,
                image::ColorType::Rgba8,
                image::ImageFormat::Png,
            )?;
            return Ok(true);
        }
        Ok(false)
    }
}

/// Local QA document: a transparent border, a sunset, and a visible draft guide.
/// The transparent edge and crosshair reveal accidental matte and draft leaks.
pub(crate) fn export_sample() -> parfait_core::Document {
    let mut doc = crate::layers::preview_stack();
    doc.name = "노을 지는 호수".into();
    doc.layers[0].visible = false;
    doc.layers[2].visible = false;
    doc.layers[1].visible = true;
    let mut guide = vec![0; 800 * 600 * 4];
    let mut artwork = Vec::with_capacity(800 * 600 * 4);
    for y in 0..600i32 {
        for x in 0..800i32 {
            let i = (y * 800 + x) as usize * 4;
            if (398..402).contains(&x) || (298..302).contains(&y) {
                guide[i..i + 4].copy_from_slice(&[226, 61, 111, 235]);
            }
            let pixel = if (x - 400).pow(2) + (y - 300).pow(2) > 273 * 273 {
                [0; 4]
            } else if y >= 355 {
                if (x - 473).abs() < 68 - (y - 355) / 4 && y % 21 < 6 {
                    [255, 205, 156, 255]
                } else {
                    [74, 135 - (y - 355) as u8 / 3, 169, 255]
                }
            } else if y > 318 - (x - 300).abs() / 3 && x < 480
                || y > 311 - (x - 540).abs() / 2 && x >= 480
            {
                [53, 55, 104, 255]
            } else if y > 221 + (x - 294).abs() / 2
                || y > 209 + (x - 640).abs() / 2
            {
                [145, 92, 137, 255]
            } else if (x - 473).pow(2) + (y - 209).pow(2) < 72 * 72 {
                [255, 239, 183, 255]
            } else {
                [
                    141 + (y / 4) as u8,
                    110 + (y / 6) as u8,
                    195 - (y / 8) as u8,
                    255,
                ]
            };
            artwork.extend_from_slice(&pixel);
        }
    }
    doc.layers[3].pixels = std::sync::Arc::new(artwork);
    // The draft must sit above the artwork to be visible when enabled.
    doc.active = doc.layers.len() - 1;
    doc.add_layer();
    doc.layers[doc.active].pixels = std::sync::Arc::new(guide);
    doc.layers[doc.active].draft = true;
    doc.layers[doc.active].name = "중심선".into();
    doc.layers[1].draft = false;
    doc.layers[1].name = "배경 스케치".into();
    doc
}
