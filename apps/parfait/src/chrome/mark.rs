//! The menu mark is drawn at the current display scale. No image asset is needed.
use eframe::egui::{self, Rect, Ui, vec2};

pub(crate) fn paint(ui: &Ui, rect: Rect, hot: bool) {
    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    let v = ui.visuals();
    let c = rect.center();
    let side = rect.width().min(rect.height()).min(21.);
    let point = |x: f32, y: f32| c + vec2(x, y) * (side / 20.);
    let accent = v.selection.stroke.color;
    let paper = if hot { v.strong_text_color() } else { accent };
    let cut = v.extreme_bg_color;
    // The counter of the P continues into the split tip of a pen nib.
    p.rect_filled(
        Rect::from_min_max(point(-7., -9.), point(2., 2.)),
        2.,
        paper,
    );
    p.circle_filled(point(2., -3.5), side * 0.275, paper);
    p.add(egui::Shape::convex_polygon(
        vec![
            point(-7., -1.),
            point(0., -1.),
            point(0., 4.),
            point(-3.5, 9.),
            point(-7., 4.),
        ],
        paper,
        egui::Stroke::NONE,
    ));
    p.rect_filled(
        Rect::from_min_max(point(-3., -5.6), point(4., -1.5)),
        2.,
        cut,
    );
    p.circle_filled(point(-3.5, 3.), side * 0.058, cut);
    p.line_segment([point(-3.5, 3.), point(-3.5, 9.)], (1., cut));
    p.circle_filled(point(5.5, 5.5), side * 0.092, accent);
}
