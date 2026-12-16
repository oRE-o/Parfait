use super::*;

// The previous desktop pixel-center loop, deliberately without scanline spans.
fn reference([w, h]: [u32; 2], shape: GeometricSelection<'_>) -> Vec<u8> {
    let (min, max) = shape.bounds();
    let center = [(min[0] + max[0]) / 2., (min[1] + max[1]) / 2.];
    let radius = [(max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5];
    let mut values = vec![0; (w * h) as usize];
    for y in min[1].floor().max(0.) as u32..max[1].ceil().min(h as f32) as u32 {
        for x in
            min[0].floor().max(0.) as u32..max[0].ceil().min(w as f32) as u32
        {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let inside = match shape {
                GeometricSelection::Rectangle { .. } => true,
                GeometricSelection::Ellipse { .. } => {
                    let dx = (p[0] - center[0]) / radius[0];
                    let dy = (p[1] - center[1]) / radius[1];
                    radius[0] > 0. && radius[1] > 0. && dx * dx + dy * dy <= 1.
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
            if inside {
                values[(y * w + x) as usize] = 255;
            }
        }
    }
    values
}

#[test]
fn geometry_matches_previous_pixel_centers_for_fractional_clipped_and_crossed_paths()
 {
    fn check(shape: GeometricSelection<'_>) {
        let dimensions = [13, 11];
        let expected = reference(dimensions, shape);
        let actual =
            geometric_selection_cancellable(dimensions, shape, || false)
                .unwrap();
        for (i, value) in expected.into_iter().enumerate() {
            assert_eq!(actual.value(i), value, "{shape:?}, index={i}");
        }
    }
    for (start, end) in [
        ([1., 2.], [9., 7.]),
        ([9.2, 7.7], [1.8, 2.1]),
        ([-4.2, -2.7], [5.8, 4.1]),
        ([-20., -30.], [50., 40.]),
        ([1.8, 1.8], [1.8, 1.8]),
        ([2., 3.], [2., 8.]),
        ([21., 25.], [22., 30.]),
    ] {
        check(GeometricSelection::Rectangle { start, end });
        check(GeometricSelection::Ellipse { start, end });
    }
    for points in [
        vec![[1.5, 1.5], [9.5, 1.5], [9.5, 8.5], [1.5, 8.5]],
        vec![[-2., -2.], [10., 9.], [10., 1.], [-2., 9.]],
        vec![[1., 1.], [11., 1.], [5., 5.], [11., 9.], [1., 9.]],
        vec![[1., 1.], [1., 1.], [1., 1.]],
        vec![[1., 1.], [5., 5.], [9., 9.]],
    ] {
        check(GeometricSelection::Polygon(&points));
        let reversed: Vec<_> = points.iter().copied().rev().collect();
        check(GeometricSelection::Polygon(&reversed));
    }
    // Deterministic arbitrary concavities/self-crossings; no random dependency.
    let mut sequence = 91_u32;
    for count in 3..=64 {
        let mut points = Vec::new();
        for _ in 0..count {
            let mut coordinate = || {
                sequence =
                    sequence.wrapping_mul(1664525).wrapping_add(1013904223);
                (sequence % 200) as f32 / 10. - 3.
            };
            points.push([coordinate(), coordinate()]);
        }
        check(GeometricSelection::Polygon(&points));
        check(GeometricSelection::Ellipse { start: points[0], end: points[1] });
        check(GeometricSelection::Rectangle {
            start: points[0],
            end: points[1],
        });
    }
    assert!(matches!(
        geometric_selection_cancellable(
            [4096, 4096],
            GeometricSelection::Rectangle { start: [-1.; 2], end: [4097.; 2] },
            || false
        ),
        Some(MaskCoverage::Uniform(255))
    ));
}

#[test]
fn geometry_cancellation_and_invalid_inputs_never_return_partial_coverage() {
    let points = [[1., 1.], [8., 2.], [2., 8.], [7., 7.]];
    for shape in [
        GeometricSelection::Rectangle { start: [1.; 2], end: [8.; 2] },
        GeometricSelection::Ellipse { start: [1.; 2], end: [8.; 2] },
        GeometricSelection::Polygon(&points),
    ] {
        let count = std::cell::Cell::new(0);
        let expected = geometric_selection_cancellable([9, 9], shape, || {
            count.set(count.get() + 1);
            false
        })
        .unwrap();
        for checkpoint in 0..count.get() {
            let seen = std::cell::Cell::new(0);
            assert!(
                geometric_selection_cancellable([9, 9], shape, || {
                    let n = seen.get();
                    seen.set(n + 1);
                    n >= checkpoint
                })
                .is_none()
            );
        }
        let after =
            geometric_selection_cancellable([9, 9], shape, || false).unwrap();
        for i in 0..81 {
            assert_eq!(expected.value(i), after.value(i));
        }
        assert!(
            geometric_selection_cancellable([0, 9], shape, || false).is_none()
        );
        assert!(
            geometric_selection_cancellable([4097, 9], shape, || false)
                .is_none()
        );
    }
    for points in
        [vec![], vec![[0.; 2]; 2], vec![[0.; 2]; 4097], vec![[f32::NAN, 0.]; 3]]
    {
        assert!(
            geometric_selection_cancellable(
                [9, 9],
                GeometricSelection::Polygon(&points),
                || false
            )
            .is_none()
        );
    }
    assert!(
        geometric_selection_cancellable(
            [9, 9],
            GeometricSelection::Ellipse {
                start: [f32::INFINITY, 0.],
                end: [1.; 2]
            },
            || false
        )
        .is_none()
    );
}
