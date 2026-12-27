use crate::settings::Gesture;
use eframe::egui;

pub(super) fn row(
    ui: &mut egui::Ui,
    gesture: Gesture,
    enabled: bool,
    selected: bool,
) -> egui::Response {
    let (name, keys) = gesture.labels();
    let width = ui.available_width();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let line = ui.text_style_height(&egui::TextStyle::Button);
    let compact = width < line * 18.;
    let height = if compact { line * 2. + 8. } else { (line + 6.).max(22.) };
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let state = if enabled { "켬" } else { "끔" };
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            true,
            selected,
            format!("{name} · {keys} · {state}"),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("guide_gesture", gesture)), rect)
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        let style = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.has_focus() {
            p.rect_filled(rect, 3., style.weak_bg_fill);
        }
        let color = style.fg_stroke.color;
        let weak = ui.visuals().weak_text_color();
        let y = if compact {
            rect.top() + line * 0.5 + 3.
        } else {
            rect.center().y
        };
        p.text(
            egui::pos2(rect.left() + 6., y),
            egui::Align2::LEFT_CENTER,
            name,
            font.clone(),
            color,
        );
        p.text(
            egui::pos2(rect.right() - 6., y),
            egui::Align2::RIGHT_CENTER,
            state,
            font.clone(),
            if enabled { ui.visuals().selection.stroke.color } else { weak },
        );
        let pos = if compact {
            egui::pos2(rect.left() + 14., y + line + 2.)
        } else {
            egui::pos2(rect.left() + width * 0.39, y)
        };
        p.text(
            pos,
            egui::Align2::LEFT_CENTER,
            keys,
            font,
            if enabled { color } else { weak },
        );
    }
    response.on_hover_text(format!(
        "{name} · {keys} · {state}\n보조키 설정에서 변경"
    ))
}
