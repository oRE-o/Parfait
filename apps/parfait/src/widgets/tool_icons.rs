//! Small, independently drawn selection outlines and operation badges.
use super::Icon;
use eframe::egui::{self, Color32, Painter, Rect, Stroke};

pub(crate) fn paint(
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
        Icon::ExportBrushSet
        | Icon::DefineBrush
        | Icon::ImportBrushes
        | Icon::ExportBrush => {
            painter.line_segment(
                [point(-3., 1.), point(6., -9.)],
                Stroke::new(3.2 * scale, color),
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    point(-10., 9.),
                    point(-8., 4.),
                    point(-5., 2.),
                    point(-2., 5.),
                    point(-4., 8.),
                ],
                color,
                Stroke::NONE,
            ));
            if kind == Icon::ExportBrushSet {
                for y in [0., 4., 8.] {
                    painter.line_segment([point(2., y), point(10., y)], stroke);
                }
                return true;
            }
            if kind == Icon::DefineBrush {
                for x in [2., 10.] {
                    for y in [0., 8.] {
                        painter.line_segment(
                            [point(x, y), point(x + (6. - x) * 0.65, y)],
                            stroke,
                        );
                        painter.line_segment(
                            [point(x, y), point(x, y + (4. - y) * 0.65)],
                            stroke,
                        );
                    }
                }
                painter.circle_filled(point(6., 4.), 1.4 * scale, color);
                return true;
            }
            painter.line_segment([point(6., -1.), point(6., 9.)], stroke);
            let (head, base) =
                if kind == Icon::ImportBrushes { (9., 5.) } else { (-1., 3.) };
            for x in [2., 10.] {
                painter.line_segment([point(x, base), point(6., head)], stroke);
            }
        }
        Icon::PreferencePresets | Icon::ShortcutPresets => {
            // Stacked cards share the same silhouette for stored presets.
            painter.add(egui::Shape::line(
                vec![point(-10., 4.), point(-10., -9.), point(6., -9.)],
                stroke,
            ));
            painter.rect_stroke(
                rectangle(-7., -6., 17., 14.),
                1.5,
                stroke,
                egui::StrokeKind::Inside,
            );
            if kind == Icon::PreferencePresets {
                for (x, y) in [(4., -1.5), (-1., 3.5)] {
                    painter.line_segment([point(-4., y), point(7., y)], stroke);
                    painter.circle_filled(point(x, y), 1.6 * scale, color);
                }
            } else {
                for x in [-3., 1.5, 6.] {
                    painter.rect_filled(
                        rectangle(x - 1.2, -2.5, 2.4, 2.5),
                        0.3,
                        color,
                    );
                }
                painter.line_segment([point(-3., 3.5), point(6., 3.5)], stroke);
            }
        }
        Icon::ToolKeyPresets => {
            for (x, y) in [(-9., -9.), (1., -9.), (-9., 1.), (1., 1.)] {
                let key = rectangle(x, y, 8., 8.);
                if x == 1. && y == -9. {
                    painter.rect_filled(key, 1.5, color);
                } else {
                    painter.rect_stroke(
                        key,
                        1.5,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        Icon::Raster => {
            // A pixel grid identifies an existing layer. Only creation has a +.
            for (x, y) in [(-8., -8.), (1., -8.), (-8., 1.), (1., 1.)] {
                let tile = rectangle(x, y, 7., 7.);
                if x == y {
                    painter.rect_filled(tile, 0.5, color);
                } else {
                    painter.rect_stroke(
                        tile,
                        0.5,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        Icon::LayerDetails => {
            // Two handles in a layer frame, distinct from the toolbar wrench.
            painter.rect_stroke(
                rectangle(-10., -8., 20., 16.),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            for (x, y) in [(-3., -3.), (3., 3.)] {
                painter.line_segment([point(-6., y), point(6., y)], stroke);
                painter.circle_filled(point(x, y), 2. * scale, color);
            }
        }
        Icon::LayerDraft => {
            // Broken page border and a loose ink line, without the tool pencil.
            for (x, y) in [(-8., -8.), (8., -8.), (8., 8.), (-8., 8.)] {
                painter.add(egui::Shape::line(
                    vec![point(x * 0.36, y), point(x, y), point(x, y * 0.36)],
                    stroke,
                ));
            }
            painter.add(egui::Shape::line(
                vec![
                    point(-8., 3.),
                    point(-3., -2.),
                    point(0., 2.),
                    point(5., -4.),
                    point(8., 0.),
                ],
                stroke,
            ));
        }
        Icon::MaskInside | Icon::MaskOutside | Icon::MaskHideAll => {
            // Filled areas show what is hidden. Keep the two complementary
            // masks legible without relying on hue or the background color.
            painter.rect_stroke(
                rectangle(-9., -8., 18., 16.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            match kind {
                Icon::MaskHideAll => {
                    painter.circle_filled(point(0., 0.), 5. * scale, color);
                    painter
                        .line_segment([point(-8., 7.), point(8., -7.)], stroke);
                }
                Icon::MaskInside => {
                    painter.rect_filled(rectangle(-4., -3., 8., 6.), 0., color);
                }
                _ => {
                    for band in [
                        rectangle(-9., -8., 18., 5.),
                        rectangle(-9., 3., 18., 5.),
                        rectangle(-9., -3., 5., 6.),
                        rectangle(4., -3., 5., 6.),
                    ] {
                        painter.rect_filled(band, 0., color);
                    }
                }
            }
        }
        Icon::TransparentInk => {
            for y in 0..4 {
                for x in 0..4 {
                    if (x + y) % 2 == 0 {
                        painter.rect_filled(
                            rectangle(
                                -8. + x as f32 * 4.,
                                -8. + y as f32 * 4.,
                                4.,
                                4.,
                            ),
                            0.,
                            color,
                        );
                    }
                }
            }
            painter.rect_stroke(
                rectangle(-8., -8., 16., 16.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::SwitchInk => {
            painter.rect_filled(rectangle(-9., -9., 10., 10.), 1., color);
            painter.rect_stroke(
                rectangle(-1., -1., 10., 10.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            for dir in [1., -1.] {
                let arrow = |x: f32, y: f32| point(dir * x, dir * y);
                painter.line_segment([arrow(3., -7.), arrow(7., -7.)], stroke);
                painter.line_segment([arrow(7., -7.), arrow(7., -3.)], stroke);
                for x in [5., 9.] {
                    painter
                        .line_segment([arrow(x, -5.), arrow(7., -3.)], stroke);
                }
            }
        }
        Icon::SwapDimensions => {
            for d in [-1., 1.] {
                painter.add(egui::Shape::line(
                    vec![
                        point(-8. * d, -1. * d),
                        point(-8. * d, -6. * d),
                        point(8. * d, -6. * d),
                    ],
                    stroke,
                ));
                painter.add(egui::Shape::line(
                    vec![
                        point(4. * d, -10. * d),
                        point(8. * d, -6. * d),
                        point(4. * d, -2. * d),
                    ],
                    stroke,
                ));
            }
        }
        Icon::MatchCanvas => {
            painter.rect_stroke(
                rectangle(-10., -8., 20., 16.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([point(-6., 0.), point(6., 0.)], stroke);
            for d in [-1., 1.] {
                painter.add(egui::Shape::line(
                    vec![
                        point(3. * d, -3.),
                        point(6. * d, 0.),
                        point(3. * d, 3.),
                    ],
                    stroke,
                ));
            }
        }
        Icon::Scrollbars => {
            painter.rect_stroke(
                rectangle(-10., -9., 14., 13.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([point(-10., 8.), point(4., 8.)], stroke);
            painter.line_segment([point(8., -9.), point(8., 4.)], stroke);
            painter.rect_filled(rectangle(-6., 6., 7., 4.), 1., color);
            painter.rect_filled(rectangle(6., -7., 4., 7.), 1., color);
        }
        Icon::AutoFit => {
            // A nested frame with live resize arrows, distinct from one-shot Fit.
            painter.rect_stroke(
                rectangle(-5., -4., 10., 8.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            for d in [-1., 1.] {
                painter.line_segment(
                    [point(5. * d, 4. * d), point(10. * d, 9. * d)],
                    stroke,
                );
                painter.add(egui::Shape::line(
                    vec![
                        point(5. * d, 9. * d),
                        point(10. * d, 9. * d),
                        point(10. * d, 4. * d),
                    ],
                    stroke,
                ));
            }
        }
        Icon::CanvasTabs | Icon::NextCanvas | Icon::PreviousCanvas => {
            painter.rect_stroke(
                rectangle(-10., -8., 20., 16.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([point(-9., -3.), point(9., -3.)], stroke);
            for x in [-3., 3.] {
                painter.line_segment([point(x, -8.), point(x, -3.)], stroke);
            }
            if kind == Icon::CanvasTabs {
                painter.rect_filled(rectangle(-9., -7., 6., 4.), 0., color);
            } else {
                let dir = if kind == Icon::NextCanvas { 1. } else { -1. };
                painter.line_segment([point(-5., 2.), point(5., 2.)], stroke);
                painter.add(egui::Shape::line(
                    vec![
                        point(2. * dir, -1.),
                        point(5. * dir, 2.),
                        point(2. * dir, 5.),
                    ],
                    stroke,
                ));
            }
        }
        Icon::WorkspacePresets
        | Icon::WorkspaceFiles
        | Icon::RegisterWorkspace
        | Icon::PreviousWorkspace => {
            painter.rect_stroke(
                rectangle(-10., -8., 20., 16.),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([point(-4., -8.), point(-4., 8.)], stroke);
            painter.line_segment([point(-9., -1.), point(-4., -1.)], stroke);
            if kind == Icon::WorkspacePresets {
                painter.line_segment([point(5., -8.), point(5., 8.)], stroke);
                painter.line_segment([point(5., 2.), point(9., 2.)], stroke);
            } else if kind == Icon::WorkspaceFiles {
                for d in [-1., 1.] {
                    let x = 3. + 4. * d;
                    let y = 3. * d;
                    painter.line_segment([point(-1., y), point(7., y)], stroke);
                    painter.add(egui::Shape::line(
                        vec![
                            point(x - 2. * d, y - 2.),
                            point(x, y),
                            point(x - 2. * d, y + 2.),
                        ],
                        stroke,
                    ));
                }
            } else if kind == Icon::RegisterWorkspace {
                painter.line_segment([point(3., -4.), point(3., 4.)], stroke);
                painter.line_segment([point(-1., 0.), point(7., 0.)], stroke);
            } else {
                painter.add(egui::Shape::line(
                    vec![point(2., -4.), point(-1., -1.), point(2., 2.)],
                    stroke,
                ));
                painter.add(egui::Shape::line(
                    vec![point(-1., -1.), point(6., -1.), point(6., 4.)],
                    stroke,
                ));
            }
        }
        Icon::IllustrationWorkspace => {
            painter.rect_stroke(
                rectangle(-10., -8., 20., 16.),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(point(4., -3.), 2. * scale, color);
            painter.add(egui::Shape::line(
                vec![
                    point(-9., 5.),
                    point(-3., -2.),
                    point(2., 4.),
                    point(5., 1.),
                    point(9., 5.),
                ],
                stroke,
            ));
        }
        Icon::ComicWorkspace => {
            for panel in [
                rectangle(-9., -9., 18., 7.),
                rectangle(-9., 0., 6., 9.),
                rectangle(-1., 0., 10., 9.),
            ] {
                painter.rect_stroke(
                    panel,
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
        }
        Icon::ResetTransform => {
            // Return to the original bounds. Keep separate from the twin
            // refresh arrows used for recalculating the preview.
            painter.rect_stroke(
                rectangle(-7., -1., 14., 10.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.add(egui::Shape::line(
                vec![point(6., -4.), point(4., -7.), point(-6., -7.)],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![point(-3., -10.), point(-6., -7.), point(-3., -4.)],
                stroke,
            ));
            for x in [-7., 7.] {
                for y in [-1., 9.] {
                    painter.rect_filled(
                        rectangle(x - 1.5, y - 1.5, 3., 3.),
                        0.,
                        color,
                    );
                }
            }
        }
        Icon::ScaleRotate => {
            // A rotation arrow above a resizable box. No vector path nodes.
            painter.rect_stroke(
                rectangle(-8., -2., 13., 11.),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(rectangle(2., 6., 5., 5.), 0., color);
            painter.add(egui::Shape::line(
                vec![
                    point(-6., -5.),
                    point(-3., -8.),
                    point(2., -9.),
                    point(6., -7.),
                    point(9., -3.),
                ],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![point(9., -8.), point(9., -3.), point(4., -3.)],
                stroke,
            ));
        }
        Icon::Feather => {
            for i in 0..5 {
                let x = i as f32 * 4. - 8.;
                for y in [-6., -2., 2., 6.] {
                    painter.circle_filled(
                        point(x, y),
                        scale * (1.9 - i as f32 * 0.34),
                        color,
                    );
                }
            }
        }
        Icon::SelectAll
        | Icon::Deselect
        | Icon::InvertSelection
        | Icon::GrowSelection
        | Icon::ShrinkSelection
        | Icon::InsideBorder
        | Icon::SaveSelection
        | Icon::ClearTarget
        | Icon::ClearOutside => {
            // Reserve the outer corners for the marching outline. Inner marks
            // stay legible on both bright and dim surfaces.
            for start in [-8., -2., 4.] {
                for edge in [-8., 8.] {
                    painter.line_segment(
                        [point(start, edge), point(start + 4., edge)],
                        stroke,
                    );
                    painter.line_segment(
                        [point(edge, start), point(edge, start + 4.)],
                        stroke,
                    );
                }
            }
            match kind {
                Icon::GrowSelection | Icon::ShrinkSelection => {
                    let bold = Stroke::new(1.8 * scale, color);
                    painter.line_segment([point(-4., 0.), point(4., 0.)], bold);
                    if kind == Icon::GrowSelection {
                        painter.line_segment(
                            [point(0., -4.), point(0., 4.)],
                            bold,
                        );
                    }
                }
                Icon::ClearTarget | Icon::ClearOutside => {
                    let cross = |x: f32, y: f32, r: f32| {
                        for dy in [-r, r] {
                            painter.line_segment(
                                [point(x - r, y - dy), point(x + r, y + dy)],
                                stroke,
                            );
                        }
                    };
                    if kind == Icon::ClearTarget {
                        cross(0., 0., 4.);
                    } else {
                        painter.rect_stroke(
                            rectangle(-2.5, -2.5, 5., 5.),
                            0.,
                            stroke,
                            egui::StrokeKind::Inside,
                        );
                        for (x, y) in
                            [(-5., -5.), (5., 5.), (-5., 5.), (5., -5.)]
                        {
                            cross(x, y, 1.4);
                        }
                    }
                }
                Icon::InsideBorder => {
                    painter.rect_stroke(
                        rectangle(-5., -5., 10., 10.),
                        0.,
                        Stroke::new(2.4 * scale, color),
                        egui::StrokeKind::Inside,
                    );
                }
                Icon::SaveSelection => {
                    painter.add(egui::Shape::closed_line(
                        vec![
                            point(-6., -1.),
                            point(0., -4.),
                            point(6., -1.),
                            point(0., 2.),
                        ],
                        stroke,
                    ));
                    painter.add(egui::Shape::line(
                        vec![point(-6., 2.), point(0., 5.), point(6., 2.)],
                        stroke,
                    ));
                }
                Icon::SelectAll => {
                    painter.rect_filled(
                        rectangle(-5., -5., 10., 10.),
                        1.,
                        color,
                    );
                }
                Icon::Deselect => {
                    painter.line_segment(
                        [point(-5., 5.), point(5., -5.)],
                        Stroke::new(2. * scale, color),
                    );
                }
                _ => {
                    painter.rect_stroke(
                        rectangle(-5., -5., 10., 10.),
                        0.,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    painter.add(egui::Shape::convex_polygon(
                        vec![point(-5., 5.), point(5., -5.), point(5., 5.)],
                        color,
                        Stroke::NONE,
                    ));
                }
            }
        }
        Icon::PsdFile => {
            painter.rect_stroke(
                rectangle(-11., -8., 22., 16.),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.text(
                point(0., 0.),
                egui::Align2::CENTER_CENTER,
                "PSD",
                egui::FontId::proportional(side * 0.42),
                color,
            );
        }
        Icon::Export(format) => {
            let font = egui::FontId::proportional(if format == "WebP" {
                side * 0.34
            } else {
                side * 0.4
            });
            painter.text(
                point(0., 4.5),
                egui::Align2::CENTER_CENTER,
                format,
                font,
                color,
            );
            painter.line_segment([point(0., -1.), point(0., -9.)], stroke);
            for x in [-4., 4.] {
                painter.line_segment([point(x, -5.), point(0., -9.)], stroke);
            }
        }
        Icon::ActualSize | Icon::DoubleSize | Icon::ViewAngle(_) => {
            let (text, ratio) = match kind {
                Icon::ViewAngle(label) => (label, 0.4),
                Icon::DoubleSize => ("2:1", 0.5),
                _ => ("1:1", 0.5),
            };
            painter.text(
                bounds.center(),
                egui::Align2::CENTER_CENTER,
                text,
                egui::FontId::proportional(side * ratio),
                color,
            );
        }
        Icon::BrushLarger | Icon::BrushSmaller => {
            let larger = kind == Icon::BrushLarger;
            painter.circle_stroke(
                bounds.center(),
                scale * if larger { 9. } else { 6.5 },
                stroke,
            );
            painter.line_segment([point(-3.5, 0.), point(3.5, 0.)], stroke);
            if larger {
                painter.line_segment([point(0., -3.5), point(0., 3.5)], stroke);
            }
        }
        Icon::ViewLeft
        | Icon::ViewRight
        | Icon::CanvasLeft
        | Icon::CanvasRight
        | Icon::CanvasHalf
        | Icon::CanvasFlipX
        | Icon::CanvasFlipY
        | Icon::FlipHorizontal
        | Icon::FlipVertical => {
            // A frame always means the entire drawing changes. View controls
            // keep the same silhouette without the frame, even at 16 pt.
            let framed = matches!(
                kind,
                Icon::CanvasLeft
                    | Icon::CanvasRight
                    | Icon::CanvasHalf
                    | Icon::CanvasFlipX
                    | Icon::CanvasFlipY
            );
            if framed {
                painter.rect_stroke(
                    rectangle(-10., -10., 20., 20.),
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
            let factor = if framed { 0.73 } else { 1. };
            let at = |x: f32, y: f32| point(x * factor, y * factor);
            if matches!(
                kind,
                Icon::FlipHorizontal
                    | Icon::FlipVertical
                    | Icon::CanvasFlipX
                    | Icon::CanvasFlipY
            ) {
                let p = |x, y| {
                    if matches!(kind, Icon::FlipVertical | Icon::CanvasFlipY) {
                        at(y, x)
                    } else {
                        at(x, y)
                    }
                };
                for (a, b) in [(-8., -5.), (-2., 1.), (5., 8.)] {
                    painter.line_segment([p(0., a), p(0., b)], stroke);
                }
                for sign in [-1., 1.] {
                    painter.add(egui::Shape::closed_line(
                        vec![
                            p(sign * 3., -6.),
                            p(sign * 9., 6.),
                            p(sign * 3., 6.),
                        ],
                        stroke,
                    ));
                }
            } else if kind == Icon::CanvasHalf {
                painter.text(
                    bounds.center(),
                    egui::Align2::CENTER_CENTER,
                    "180",
                    egui::FontId::proportional(side * 0.38),
                    color,
                );
            } else {
                let sign = if matches!(kind, Icon::ViewLeft | Icon::CanvasLeft)
                {
                    -1.
                } else {
                    1.
                };
                let p = |x: f32, y| at(sign * x, y);
                // A quarter turn with a pivot, distinct from history arrows.
                painter.add(egui::Shape::QuadraticBezier(
                    egui::epaint::QuadraticBezierShape::from_points_stroke(
                        [p(-7., -7.), p(7., -7.), p(7., 7.)],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(1.7 * scale, color),
                    ),
                ));
                painter.line_segment([p(2., 2.), p(7., 7.)], stroke);
                painter.line_segment([p(7., 7.), p(10., 1.)], stroke);
                painter.circle_filled(p(-5., 5.), 2.3 * scale, color);
            }
        }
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
