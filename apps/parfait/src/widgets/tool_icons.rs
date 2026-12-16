//! Small, independently drawn selection outlines and operation badges.
use super::Icon;
use eframe::egui::{self, Color32, Painter, Rect, Stroke};

pub(super) fn paint(
    painter: &Painter,
    bounds: Rect,
    kind: Icon,
    color: Color32,
    side: f32,
) -> bool {
    let scale = side / 24.;
    let point = |x, y| bounds.center() + egui::vec2(x, y) * scale;
    let stroke = Stroke::new(1.2 * scale, color);
    let rectangle = |x, y, width, height| {
        Rect::from_min_max(point(x, y), point(x + width, y + height))
    };
    match kind {
        Icon::SelectionPen | Icon::SelectionEraser => {
            paint(painter, bounds, Icon::SelectEllipse, color, side);
            let badge = rectangle(1., 0., 9., 10.);
            painter.rect_filled(badge, 1., Color32::from_gray(65));
            painter.line_segment([point(3., 5.), point(9., 5.)], stroke);
            if matches!(kind, Icon::SelectionPen) {
                painter.line_segment([point(6., 2.), point(6., 8.)], stroke);
            }
        }
        Icon::Select
        | Icon::SelectEllipse
        | Icon::SelectLasso
        | Icon::SelectPolygon => {
            let path = match kind {
                Icon::Select => vec![
                    point(-8., -7.),
                    point(8., -7.),
                    point(8., 7.),
                    point(-8., 7.),
                    point(-8., -7.),
                ],
                Icon::SelectEllipse => (0..=40)
                    .map(|i| {
                        let angle = i as f32 * std::f32::consts::TAU / 40.;
                        point(angle.cos() * 8., angle.sin() * 7.)
                    })
                    .collect(),
                Icon::SelectPolygon => vec![
                    point(-8., 6.),
                    point(-5., -7.),
                    point(8., -2.),
                    point(4., 7.),
                    point(-8., 6.),
                ],
                _ => vec![
                    point(-7., -4.),
                    point(-3., -7.),
                    point(3., -7.),
                    point(8., -3.),
                    point(7., 3.),
                    point(2., 6.),
                    point(-5., 5.),
                    point(-8., 1.),
                    point(-7., -4.),
                ],
            };
            // Fixed dashes distinguish a selection boundary from a shape tool.
            let mut distance = 0.;
            for segment in path.windows(2) {
                let delta = segment[1] - segment[0];
                let length = delta.length();
                let period = 4. * scale;
                let first = (distance / period).floor() as usize;
                let last = ((distance + length) / period).ceil() as usize;
                for dash in first..last {
                    let at =
                        (dash as f32 * period - distance).clamp(0., length);
                    let end = (dash as f32 * period + 2.5 * scale - distance)
                        .clamp(0., length);
                    if end > at {
                        painter.line_segment(
                            [
                                segment[0] + delta * (at / length),
                                segment[0] + delta * (end / length),
                            ],
                            stroke,
                        );
                    }
                }
                distance += length;
            }
            if matches!(kind, Icon::SelectLasso) {
                painter.line_segment([point(-5., 5.), point(-4., 9.)], stroke);
            }
        }
        Icon::SelectionNew => {
            painter.rect_stroke(
                rectangle(-7., -7., 14., 14.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::SelectionAdd
        | Icon::SelectionSubtract
        | Icon::SelectionIntersect => {
            painter.rect_stroke(
                rectangle(-8., -8., 11., 11.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                rectangle(-3., -3., 11., 11.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            if matches!(kind, Icon::SelectionIntersect) {
                painter.rect_filled(rectangle(-3., -3., 6., 6.), 0., color);
            } else {
                painter.line_segment([point(2., 5.), point(7., 5.)], stroke);
                if matches!(kind, Icon::SelectionAdd) {
                    painter.line_segment(
                        [point(4.5, 2.5), point(4.5, 7.5)],
                        stroke,
                    );
                }
            }
        }
        Icon::Line => {
            painter.line_segment([point(-8., 7.), point(8., -7.)], stroke);
        }
        Icon::Rectangle => {
            painter.rect_stroke(
                rectangle(-8., -6., 16., 12.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Ellipse => {
            let path = (0..=40)
                .map(|i| {
                    let angle = i as f32 * std::f32::consts::TAU / 40.;
                    point(angle.cos() * 8., angle.sin() * 6.)
                })
                .collect();
            painter.add(egui::Shape::line(path, stroke));
        }
        _ => return false,
    }
    true
}
