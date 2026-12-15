// Match the application's egui import while including its actual source file.
extern crate self as eframe;
pub use egui;

#[cfg(test)]
#[path = "../../../apps/parfait/src/image_edit/local_preview/selection_image.rs"]
mod selection_image;
