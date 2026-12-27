//! Read-only color values beside the existing swatches, without another picker.
use eframe::egui::{self, Rect};

pub(super) fn rgb_text([r, g, b]: [u8; 3]) -> String {
    format!("R {r}  G {g}  B {b}")
}
pub(super) fn hsv_text(color: [u8; 3]) -> String {
    hsv_values(crate::widgets::rgb_to_hsv(color))
}
fn hsv_values([h, s, v]: [f32; 3]) -> String {
    format!("H {:.0}  S {:.0}  V {:.0}", h * 360., s * 100., v * 100.)
}
pub(super) fn hex_text([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    color: [u8; 3],
    hsv: [f32; 3],
    rgb: &mut bool,
    editable: bool,
) -> bool {
    if !rect.is_positive() {
        return false;
    }
    let label = if *rgb { rgb_text(color) } else { hsv_values(hsv) };
    let response = ui
        .place(
            rect,
            egui::Button::new((
                egui::Atom::grow(),
                egui::RichText::new(&label)
                    .size(11.)
                    .color(ui.visuals().weak_text_color()),
            ))
            .frame(false)
            .truncate(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!(
            "{label} · {}\n클릭: HSV / RGB 표시 전환\n오른쪽 클릭: 색상 코드 복사",
            hex_text(color)
        ));
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new("color_readout"), response.rect);
        d.insert_temp(egui::Id::new("color_readout_label"), label);
    });
    if response.clicked() {
        *rgb = !*rgb;
    }
    let mut edit = false;
    response.context_menu(|ui| {
        if ui
            .add_enabled(editable, egui::Button::new("색상 값 입력…"))
            .clicked()
        {
            edit = true;
            ui.close();
        }
        ui.separator();
        for (name, value) in [
            ("HEX 색상 코드 복사", hex_text(color)),
            ("RGB 값 복사", rgb_text(color)),
            ("HSV 값 복사", hsv_values(hsv)),
        ] {
            let response = ui.button(name);
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(name), response.rect));
            if response.clicked() {
                ui.ctx().copy_text(value);
                ui.close();
            }
        }
    });
    edit
}

#[cfg(test)]
mod tests;
