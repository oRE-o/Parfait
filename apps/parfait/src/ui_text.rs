//! Compose display text without changing document content or native file paths.
use eframe::egui;
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;
pub(crate) fn display_name(text: &str) -> String {
    text.nfc().collect()
}

pub(crate) fn search_text(value: &str) -> String {
    value
        .nfc()
        .filter(|ch| !ch.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn fit_name(
    ui: &egui::Ui,
    name: &str,
    width: f32,
    font: egui::FontId,
    color: egui::Color32,
) -> Arc<egui::Galley> {
    // Preserve sequence numbers and collision suffixes even on narrow tiles.
    ui.fonts_mut(|f| {
        let full = f.layout_no_wrap(name.to_owned(), font.clone(), color);
        if full.size().x <= width {
            return full;
        }
        let chars: Vec<_> = name.chars().collect();
        let mut suffix = chars.len().min(5);
        let (end, mut best) = loop {
            let end: String = chars[chars.len() - suffix..].iter().collect();
            let candidate =
                f.layout_no_wrap(format!("…{end}"), font.clone(), color);
            if candidate.size().x <= width {
                break (end, candidate);
            }
            if suffix == 0 {
                return f.layout_no_wrap(String::new(), font, color);
            }
            suffix -= 1;
        };
        let mut start = 1;
        let mut stop = chars.len() - suffix;
        while start < stop {
            let mid = (start + stop) / 2;
            let text =
                format!("{}…{end}", chars[..mid].iter().collect::<String>());
            let candidate = f.layout_no_wrap(text, font.clone(), color);
            if candidate.size().x <= width {
                best = candidate;
                start = mid + 1;
            } else {
                stop = mid;
            }
        }
        best
    })
}
