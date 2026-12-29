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
    let code = hex_text(color);
    let mut rect = rect;
    if rect.width() >= 165. {
        let copy =
            Rect::from_min_size(rect.min, egui::vec2(65., rect.height()));
        let button =
            ui.interact(copy, ui.id().with("wheel_hex"), egui::Sense::click());
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("{code} 복사 · Copy HEX"),
            )
        });
        let hot = button.hovered() || button.has_focus();
        ui.painter().rect_filled(
            copy,
            4.,
            if hot {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().extreme_bg_color
            },
        );
        ui.painter().text(
            copy.center(),
            egui::Align2::CENTER_CENTER,
            &code,
            egui::FontId::proportional(11.),
            ui.visuals().selection.stroke.color,
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("wheel_hex"), copy));
        if button.on_hover_text("색상 코드 복사 · Copy HEX").clicked() {
            ui.ctx().copy_text(code.clone());
        }
        rect.min.x = copy.right() + 3.;
    }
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
            "{label} · {code}\n클릭으로 HSV / RGB 전환 · Switch display\n우클릭으로 색상 편집 및 복사 · Edit or copy"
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
