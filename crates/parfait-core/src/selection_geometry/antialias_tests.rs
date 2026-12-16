use super::*;

// Deliberately checks each sample against all edges; no spans/binary searches.
fn reference(shape: GeometricSelection<'_>, n: usize) -> Vec<u8> {
    let (min, max) = shape.bounds();
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let radius = [(max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5];
    let mut result = Vec::new();
    for y in 0..11 {
        for x in 0..13 {
            let mut count = 0;
            for sy in 0..n {
                for sx in 0..n {
                    let p = [
                        x as f32 + (sx as f32 + 0.5) / n as f32,
                        y as f32 + (sy as f32 + 0.5) / n as f32,
                    ];
                    let inside = match shape {
                        GeometricSelection::Rectangle { .. } => {
                            min[0] <= p[0]
                                && p[0] < max[0]
                                && min[1] <= p[1]
                                && p[1] < max[1]
                        }
                        GeometricSelection::Ellipse { .. } => {
                            let dx = (p[0] - center[0]) / radius[0];
                            let dy = (p[1] - center[1]) / radius[1];
                            radius[0] > 0.
                                && radius[1] > 0.
                                && dx * dx + dy * dy <= 1.
                        }
                        GeometricSelection::Polygon(points) => {
                            let mut inside = false;
                            let mut previous = points[points.len() - 1];
                            for current in points {
                                if (current[1] > p[1]) != (previous[1] > p[1])
                                    && p[0]
                                        < (previous[0] - current[0])
                                            * (p[1] - current[1])
                                            / (previous[1] - current[1])
                                            + current[0]
                                {
                                    inside = !inside;
                                }
                                previous = *current;
                            }
                            inside
                        }
                    };
                    count += usize::from(inside);
                }
            }
            result.push(((count * 255 + n * n / 2) / (n * n)) as u8);
        }
    }
    result
}

#[test]
fn antialias_levels_match_independent_subpixel_oracle_at_clipped_and_crossed_edges()
 {
    fn check(shape: GeometricSelection<'_>) {
        for (level, n) in [
            (SelectionAntialias::Weak, 2),
            (SelectionAntialias::Medium, 4),
            (SelectionAntialias::Strong, 8),
        ] {
            let result = geometric_selection_with_antialias_cancellable(
                [13, 11],
                shape,
                level,
                || false,
            )
            .unwrap();
            for (i, expected) in reference(shape, n).into_iter().enumerate() {
                assert_eq!(
                    result.value(i),
                    expected,
                    "{shape:?} {level:?} pixel={i}"
                );
            }
        }
        let none = geometric_selection_with_antialias_cancellable(
            [13, 11],
            shape,
            SelectionAntialias::None,
            || false,
        )
        .unwrap();
        let old =
            geometric_selection_cancellable([13, 11], shape, || false).unwrap();
        assert!((0..143).all(|i| none.value(i) == old.value(i)));
    }
    for (start, end) in [
        ([0.25, 0.25], [4.25, 5.25]),
        ([-3.2, -2.7], [6.8, 7.1]),
        ([11.13, 8.87], [1.31, 2.19]),
        ([1.8; 2], [1.8; 2]),
        ([2., 3.], [2., 8.]),
        ([-20.; 2], [30.; 2]),
        ([21., 25.], [22., 30.]),
    ] {
        check(GeometricSelection::Rectangle { start, end });
        check(GeometricSelection::Ellipse { start, end });
    }
    for points in [
        vec![[1.5, 1.5], [9.5, 1.5], [9.5, 8.5], [1.5, 8.5]],
        vec![[-2., -2.], [10., 9.], [10., 1.], [-2., 9.]],
        vec![[1., 1.], [11., 1.], [5., 5.], [11., 9.], [1., 9.]],
        vec![[1.; 2]; 3],
        vec![[1.; 2], [5.; 2], [9.; 2]],
    ] {
        check(GeometricSelection::Polygon(&points));
        check(GeometricSelection::Polygon(
            &points.into_iter().rev().collect::<Vec<_>>(),
        ));
    }
    let mut sequence = 91_u32;
    for count in 3..=24 {
        let mut points = Vec::new();
        for _ in 0..count {
            let mut coord = || {
                sequence =
                    sequence.wrapping_mul(1664525).wrapping_add(1013904223);
                (sequence % 200) as f32 / 10. - 3.
            };
            points.push([coord(), coord()]);
        }
        check(GeometricSelection::Polygon(&points));
        check(GeometricSelection::Ellipse { start: points[0], end: points[1] });
    }
    let rectangle =
        GeometricSelection::Rectangle { start: [0.25; 2], end: [4.25, 5.25] };
    let mask = geometric_selection_with_antialias_cancellable(
        [13, 11],
        rectangle,
        SelectionAntialias::Strong,
        || false,
    )
    .unwrap();
    assert_eq!(mask.value(0), 143);
    assert_eq!(mask.value(4), 48);
    assert_eq!(mask.value(14), 255);
}

#[test]
fn antialias_cancellation_fast_paths_and_invalid_input_never_return_partial_coverage()
 {
    use SelectionAntialias::*;
    for level in [Weak, Medium, Strong] {
        for shape in [
            GeometricSelection::Ellipse { start: [0.2; 2], end: [7.8; 2] },
            GeometricSelection::Polygon(&[
                [-2., 1.],
                [8., 8.],
                [9., 0.],
                [1., 7.],
            ]),
        ] {
            let count = std::cell::Cell::new(0);
            geometric_selection_with_antialias_cancellable(
                [9, 9],
                shape,
                level,
                || {
                    count.set(count.get() + 1);
                    false
                },
            )
            .unwrap();
            for checkpoint in 0..count.get() {
                let seen = std::cell::Cell::new(0);
                assert!(
                    geometric_selection_with_antialias_cancellable(
                        [9, 9],
                        shape,
                        level,
                        || {
                            let n = seen.get();
                            seen.set(n + 1);
                            n >= checkpoint
                        }
                    )
                    .is_none()
                );
            }
            for dimensions in [[0, 9], [9, 4097]] {
                assert!(
                    geometric_selection_with_antialias_cancellable(
                        dimensions,
                        shape,
                        level,
                        || false
                    )
                    .is_none()
                );
            }
        }
        for (shape, expected) in [
            (
                GeometricSelection::Rectangle {
                    start: [-1.; 2],
                    end: [4097.; 2],
                },
                255,
            ),
            (
                GeometricSelection::Rectangle {
                    start: [5000.; 2],
                    end: [6000.; 2],
                },
                0,
            ),
        ] {
            assert_eq!(
                geometric_selection_with_antialias_cancellable(
                    [4096, 4096],
                    shape,
                    level,
                    || false
                ),
                Some(MaskCoverage::Uniform(expected))
            );
            assert!(
                geometric_selection_with_antialias_cancellable(
                    [4096, 4096],
                    shape,
                    level,
                    || true
                )
                .is_none()
            );
        }
        for shape in [
            GeometricSelection::Polygon(&[[0.; 2]; 2]),
            GeometricSelection::Ellipse { start: [f32::NAN; 2], end: [1.; 2] },
        ] {
            assert!(
                geometric_selection_with_antialias_cancellable(
                    [9, 9],
                    shape,
                    level,
                    || false
                )
                .is_none()
            );
        }
    }
}
