use crate::theme::Skin;
use eframe::egui::{
    self, Align2, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, vec2,
};

pub(super) fn controls(ui: &mut Ui, draft: &mut Skin, original: Skin) {
    let width = ui.available_width();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let min = (font.size * 5. + 32.).max(106.);
    let gap = 6.;
    let columns = if width >= 4. * min + 3. * gap {
        4
    } else if width >= 2. * min + gap {
        2
    } else {
        1
    };
    let cell = (width - (columns - 1) as f32 * gap) / columns as f32;
    for row in Skin::ALL.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &skin in row {
                if sample(ui, skin, *draft == skin, cell, &font) {
                    *draft = skin;
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        let revert = ui
            .add_enabled(*draft != original, egui::Button::new("변경 전으로"));
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("skin_revert"), revert.rect)
        });
        if revert.clicked() {
            *draft = original;
        }
        let reset = ui.add_enabled(
            *draft != Skin::default(),
            egui::Button::new("기본값으로"),
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("skin_reset"), reset.rect));
        if reset.clicked() {
            *draft = Skin::default();
        }
        ui.weak("그림과 캔버스 배경은 유지됩니다.");
    });
}

fn sample(
    ui: &mut Ui,
    skin: Skin,
    selected: bool,
    width: f32,
    font: &FontId,
) -> bool {
    let preview = if width >= 108. { 46. } else { 32. };
    let text_h = ui.text_style_height(&egui::TextStyle::Button) + 10.;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, preview + text_h), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            skin.name(),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new(("skin_sample", skin)), rect));
    if ui.is_rect_visible(rect) {
        let paint = ui.painter_at(rect);
        let v = skin.visuals();
        let active = selected || response.has_focus() || response.hovered();
        let border = if active {
            v.selection.stroke.color
        } else {
            ui.visuals().widgets.inactive.bg_stroke.color
        };
        let x = rect.left();
        let y = rect.top();
        let r = |l: f32, t: f32, w: f32, h: f32| {
            Rect::from_min_size(Pos2::new(x + l, y + t), vec2(w, h))
        };
        paint.rect_filled(rect, 6., v.panel_fill);
        // A miniature workspace with its own tab, canvas, tool rail and inspector.
        paint.rect_filled(
            r(6., 6., width - 12., preview - 6.),
            3.,
            v.extreme_bg_color,
        );
        paint.rect_filled(
            r(10., 10., width * 0.37, 3.),
            1.,
            v.selection.stroke.color,
        );
        let body = preview - 19.;
        paint.rect_filled(
            r(10., 16., 7., body),
            2.,
            v.widgets.inactive.bg_fill,
        );
        paint.rect_filled(r(10., 16., 7., 7.), 2., v.selection.stroke.color);
        paint.rect_filled(
            r(20., 16., width * 0.58 - 20., body),
            2.,
            v.faint_bg_color,
        );
        paint.rect_filled(
            r(width * 0.58 + 3., 16., width * 0.42 - 13., body),
            2.,
            v.widgets.inactive.bg_fill,
        );
        paint.rect_filled(
            r(width * 0.58 + 3., 16., width * 0.42 - 13., body * 0.5),
            2.,
            v.selection.bg_fill,
        );
        if selected {
            let center = rect.right_top() + vec2(-14., 14.);
            paint.circle_filled(center, 9., v.selection.stroke.color);
            paint.text(
                center,
                Align2::CENTER_CENTER,
                crate::widgets::Icon::Check.glyph(),
                FontId::new(10., egui::FontFamily::Name("icons".into())),
                v.extreme_bg_color,
            );
        }
        paint.text(
            rect.center_bottom() - vec2(0., text_h * 0.5),
            Align2::CENTER_CENTER,
            skin.name(),
            font.clone(),
            if selected { v.selection.stroke.color } else { v.text_color() },
        );
        paint.rect_stroke(
            rect,
            6.,
            Stroke::new(if selected { 2. } else { 1. }, border),
            StrokeKind::Inside,
        );
    }
    response
        .on_hover_text(format!("{} 스킨 미리보기 · 확인으로 저장", skin.name()))
        .clicked()
}
