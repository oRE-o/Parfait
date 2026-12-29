//! Quick canvas sizes. These controls change only the draft dimensions.
use super::{NewDrawing, PRESETS, Rect, egui};
use egui::{Align2, FontId, Ui, vec2};

pub(super) fn aspect([w, h]: [u32; 2]) -> String {
    let (mut a, mut b) = (w, h);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    format!("{}:{}", w / a.max(1), h / a.max(1))
}

impl NewDrawing {
    pub(super) fn size_gallery(&mut self, ui: &mut Ui) {
        let font = egui::TextStyle::Body.resolve(ui.style()).size;
        let columns =
            if font <= 14. && ui.available_width() >= 606. { 4 } else { 2 };
        let gap = 6.;
        let width = (ui.available_width() - gap * (columns - 1) as f32)
            / columns as f32;
        ui.spacing_mut().item_spacing.y = gap;
        ui.horizontal(|ui| {
            ui.strong("크기 프리셋");
            ui.add_space(6.);
            ui.label(
                egui::RichText::new("용지 색과 그림 이름은 유지됩니다.")
                    .weak()
                    .size(font.clamp(11., 15.)),
            );
        });
        for group in PRESETS.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(label, w, h) in group {
                    let r = size_button(
                        ui,
                        width,
                        label,
                        [w, h],
                        self.size() == [w, h],
                    );
                    if r.clicked() {
                        self.set_size([w, h]);
                    }
                    if r.gained_focus() {
                        r.scroll_to_me(None);
                    }
                }
            });
        }
    }
}

fn size_button(
    ui: &mut Ui,
    width: f32,
    label: &str,
    dimensions: [u32; 2],
    active: bool,
) -> egui::Response {
    let [w, h] = dimensions;
    let name_size =
        egui::TextStyle::Button.resolve(ui.style()).size.clamp(11., 20.);
    let detail_size = (name_size - 1.).clamp(11., 16.);
    let height = (name_size + detail_size) * 1.3 + 16.;
    let r = ui.add_sized([width, height], egui::Button::selectable(active, ""));
    let rect = r.rect;
    let v = ui.visuals();
    let accent = v.selection.stroke.color;
    let ink = if active { accent } else { v.text_color() };
    let muted = v.weak_text_color();
    let p = ui.painter_at(rect);
    if !active
        && !r.hovered()
        && !r.has_focus()
        && !r.is_pointer_button_down_on()
    {
        p.rect_filled(rect, v.widgets.inactive.corner_radius, v.faint_bg_color);
    }
    if active || r.has_focus() {
        p.rect_stroke(
            rect,
            v.widgets.inactive.corner_radius,
            v.selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
    let scale = 25. / w.max(h) as f32;
    let paper = Rect::from_center_size(
        rect.left_center() + vec2(21., 0.),
        vec2(w as f32, h as f32) * scale,
    );
    p.rect_filled(paper, 1., v.extreme_bg_color);
    p.rect_stroke(
        paper,
        1.,
        egui::Stroke::new(1.3, if active { accent } else { muted }),
        egui::StrokeKind::Inside,
    );
    let center = rect.left_center() + vec2(42., 0.);
    let dims = format!("{w} × {h} px");
    for (text, size, color, y) in [
        (label, name_size, ink, -(detail_size * 0.6 + 1.)),
        (dims.as_str(), detail_size, muted, name_size * 0.6 + 1.),
    ] {
        p.text(
            center + vec2(0., y),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(size),
            color,
        );
    }
    r.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            r.enabled(),
            active,
            format!("{label} {dims}"),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("canvas_size", dimensions)), rect)
    });
    r.on_hover_text(format!("{label} · {dims} · {}", aspect(dimensions)))
}
