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
