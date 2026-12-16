use super::*;
use crate::{BrushOperation, BrushTip, Stroke};

#[test]
fn selection_brush_overlapping_pressure_caps_match_independent_samples() {
    for mode in [
        SelectionMode::Replace,
        SelectionMode::Add,
        SelectionMode::Subtract,
        SelectionMode::Intersect,
    ] {
        for (aa, n) in [
            (SelectionAntialias::None, 1),
            (SelectionAntialias::Weak, 2),
            (SelectionAntialias::Medium, 4),
            (SelectionAntialias::Strong, 8),
        ] {
            let mut doc = Document::new(20, 16);
            doc.selection = Some(MaskCoverage::Uniform(128));
            let original = doc.clone();
            let brush = Brush {
                size: 8.,
                spacing: 0.25,
                pressure: false,
                pressure_opacity: true,
                minimum_opacity: 0.,
                opacity: 0.8,
                flow: 0.6,
                ..Brush::default()
            };
            let points = [
                Point { x: 8.25, y: 7.25, pressure: 0.8 },
                Point { x: 10.25, y: 7.25, pressure: 0.2 },
                Point { x: 8.25, y: 7.25, pressure: 1. },
            ];
            let mut stroke =
                Stroke::begin_selection(&mut doc, brush, points[0], mode, aa)
                    .unwrap();
            stroke.extend(&mut doc, points[1]);
            stroke.extend(&mut doc, points[2]);
            for y in 0..16 {
                for x in 0..20 {
                    let mut union = 0;
                    for p in points {
                        let mut inside = 0;
                        for sy in 0..n {
                            for sx in 0..n {
                                let dx = x as f32
                                    + (sx as f32 + 0.5) / n as f32
                                    - p.x;
                                let dy = y as f32
                                    + (sy as f32 + 0.5) / n as f32
                                    - p.y;
                                inside += usize::from(dx * dx + dy * dy < 16.);
                            }
                        }
                        union = union.max(
                            (inside as f32 / (n * n) as f32
                                * (0.8 * p.pressure)
                                * 0.6
                                * 255.)
                                .round() as u8,
                        );
                    }
                    assert_eq!(
                        doc.selection.as_ref().unwrap().value(y * 20 + x),
                        mode.combine(128, union),
                        "{mode:?}/{aa:?}/{x},{y}"
                    );
                }
            }
            assert_eq!(doc.layers, original.layers);
            assert!(Arc::ptr_eq(
                &doc.layers[1].pixels,
                &original.layers[1].pixels
            ));
        }
    }
}

#[test]
fn selection_brush_matches_independent_subpixel_union_and_preserves_artwork() {
    for mode in [
        SelectionMode::Replace,
        SelectionMode::Add,
        SelectionMode::Subtract,
        SelectionMode::Intersect,
    ] {
        for (antialias, n) in [
            (SelectionAntialias::None, 1),
            (SelectionAntialias::Weak, 2),
            (SelectionAntialias::Medium, 4),
            (SelectionAntialias::Strong, 8),
        ] {
            for baseline in [
                None,
                Some(MaskCoverage::Uniform(0)),
                Some(MaskCoverage::Uniform(128)),
                Some(MaskCoverage::Dense(Arc::new(
                    (0..24 * 16).map(|i| ((i * 53 + 17) % 256) as u8).collect(),
                ))),
            ] {
                let mut doc = Document::new(24, 16);
                doc.selection = baseline.clone();
                doc.layers[1].locked = true;
                doc.layers[1].visible = false;
                doc.layers[1].alpha_locked = true;
                let original = doc.clone();
                let brush = Brush {
                    size: 4.,
                    spacing: 0.5,
                    pressure: false,
                    opacity: 0.65,
                    flow: 0.8,
                    ..Brush::default()
                };
                let start = Point { x: 5.25, y: 4.75, pressure: 1. };
                let stroke = Stroke::begin_selection(
                    &mut doc, brush, start, mode, antialias,
                );
                if mode == SelectionMode::Subtract && baseline.is_none() {
                    assert!(stroke.is_none());
                    assert_eq!(doc, original);
                    continue;
                }
                let mut stroke = stroke.unwrap();
                stroke.extend(&mut doc, Point { x: 15.25, ..start });
                assert!(stroke.edits_selection());
                for y in 0..16 {
                    for x in 0..24 {
                        let mut union = 0;
                        for dab in 0..=5 {
                            let mut inside = 0;
                            for sy in 0..n {
                                for sx in 0..n {
                                    let dx = x as f32
                                        + (sx as f32 + 0.5) / n as f32
                                        - (5.25 + 2. * dab as f32);
                                    let dy = y as f32
                                        + (sy as f32 + 0.5) / n as f32
                                        - 4.75;
                                    inside +=
                                        usize::from(dx * dx + dy * dy < 4.);
                                }
                            }
                            union = union.max(
                                (inside as f32 / (n * n) as f32
                                    * 0.65
                                    * 0.8
                                    * 255.)
                                    .round()
                                    as u8,
                            );
                        }
                        let before = baseline
                            .as_ref()
                            .map_or(0, |v| v.value(y * 24 + x));
                        let expected = if baseline.is_none()
                            && mode == SelectionMode::Intersect
                        {
                            union
                        } else {
                            mode.combine(before, union)
                        };
                        assert_eq!(
                            doc.selection
                                .as_ref()
                                .map_or(0, |v| v.value(y * 24 + x)),
                            expected,
                            "{mode:?}/{antialias:?}/{x},{y}"
                        );
                    }
                }
                assert_eq!(doc.layers, original.layers);
                assert!(Arc::ptr_eq(
                    &doc.layers[1].pixels,
                    &original.layers[1].pixels
                ));
                assert_eq!(doc.composite(), original.composite());
                assert!(stroke.scratch_capacity_bytes() <= 24 * 16);
            }
        }
    }
}

#[test]
fn selection_brush_pressure_empty_input_and_dimension_changes_are_safe() {
    let mut doc = Document::new(32, 24);
    doc.selection = Some(MaskCoverage::Uniform(0));
    let point = Point { x: 15.5, y: 12.5, pressure: 0.25 };
    let brush = Brush { size: 16., minimum_size: 0., ..Brush::default() };
    let mut stroke = Stroke::begin_selection(
        &mut doc,
        brush.clone(),
        point,
        SelectionMode::Add,
        SelectionAntialias::None,
    )
    .unwrap();
    assert_eq!(
        doc.selection_bounds().unwrap(),
        PixelRect { x0: 14, y0: 11, x1: 17, y1: 14 }
    );
    assert!(stroke.take_damage().is_some());
    let before = doc.clone();
    stroke.extend(&mut doc, Point { x: f32::NAN, ..point });
    assert_eq!(doc, before);
    for point in [
        Point { x: -100., y: -100., pressure: 1. },
        Point { x: f32::NAN, ..point },
    ] {
        let stroke = Stroke::begin_selection(
            &mut doc,
            brush.clone(),
            point,
            SelectionMode::Replace,
            SelectionAntialias::Strong,
        )
        .unwrap();
        assert_eq!(doc, before);
        assert_eq!(stroke.scratch_capacity_bytes(), 0);
    }
    let zero = Brush { opacity: 0., ..brush.clone() };
    let mut stroke = Stroke::begin_selection(
        &mut doc,
        zero,
        point,
        SelectionMode::Replace,
        SelectionAntialias::Strong,
    )
    .unwrap();
    assert_eq!(doc, before);
    assert_eq!(stroke.scratch_capacity_bytes(), 0);
    let mut invalid = brush.clone();
    invalid.tip = BrushTip::Soft;
    assert!(
        Stroke::begin_selection(
            &mut doc,
            invalid,
            point,
            SelectionMode::Add,
            SelectionAntialias::None
        )
        .is_none()
    );
    let mut invalid = brush.clone();
    invalid.operation = BrushOperation::Blur;
    assert!(
        Stroke::begin_selection(
            &mut doc,
            invalid,
            point,
            SelectionMode::Add,
            SelectionAntialias::None
        )
        .is_none()
    );
    let mut resized = Document::new(16, 16);
    let expected = resized.clone();
    stroke.extend(&mut resized, Point { x: 8., y: 8., pressure: 1. });
    assert_eq!(resized, expected);

    doc.create_content_layer(
        crate::LayerContent::Vector(crate::VectorContent {
            matrix: crate::Affine::default(),
            paths: vec![crate::VectorPath {
                points: Arc::new(vec![[2., 2.], [12., 8.]]),
                color: [20, 30, 40, 255],
                width: 2.,
                closed: false,
                fill: false,
            }],
        }),
        "벡터".into(),
    )
    .unwrap();
    doc.layers[doc.active].locked = true;
    doc.layers[doc.active].visible = false;
    doc.layers[doc.active].mask = Some(crate::LayerMask {
        enabled: true,
        coverage: MaskCoverage::Uniform(0),
    });
    let original = doc.clone();
    Stroke::begin_selection(
        &mut doc,
        brush,
        Point { x: 4., y: 4., pressure: 1. },
        SelectionMode::Replace,
        SelectionAntialias::Strong,
    )
    .unwrap()
    .finish(&mut doc);
    assert_ne!(doc.selection, original.selection);
    assert_eq!(doc.layers, original.layers);
    assert_eq!(doc.contents, original.contents);
    for x in [0., 10., 10.125, 31.999] {
        let mut small = Document::new(32, 24);
        Stroke::begin_selection(
            &mut small,
            Brush { size: 1., pressure: false, ..Brush::default() },
            Point { x, y: 12., pressure: 1. },
            SelectionMode::Add,
            SelectionAntialias::None,
        )
        .unwrap()
        .finish(&mut small);
        assert_eq!(
            small.selection_bounds(),
            Some(PixelRect {
                x0: x.floor() as u32,
                y0: 12,
                x1: x.floor() as u32 + 1,
                y1: 13
            })
        );
    }
}

#[test]
fn selection_brush_finish_keeps_empty_constraints_and_restores_identical_selection_identity()
 {
    let mut doc = Document::new(32, 24);
    let point = Point { x: 15., y: 12., pressure: 1. };
    let brush = Brush { size: 8., pressure: false, ..Brush::default() };
    Stroke::begin_selection(
        &mut doc,
        brush.clone(),
        point,
        SelectionMode::Replace,
        SelectionAntialias::Strong,
    )
    .unwrap()
    .finish(&mut doc);
    let before = doc.clone();
    Stroke::begin_selection(
        &mut doc,
        brush,
        point,
        SelectionMode::Replace,
        SelectionAntialias::Strong,
    )
    .unwrap()
    .finish(&mut doc);
    assert!(doc.same_edit_state(&before));
    Stroke::begin_selection(
        &mut doc,
        Brush { size: 512., pressure: false, ..Brush::default() },
        point,
        SelectionMode::Subtract,
        SelectionAntialias::None,
    )
    .unwrap()
    .finish(&mut doc);
    assert_eq!(doc.selection, Some(MaskCoverage::Uniform(0)));
    assert_eq!(doc.layers, before.layers);
}
