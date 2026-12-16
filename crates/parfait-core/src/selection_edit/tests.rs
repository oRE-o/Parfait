use super::*;

#[test]
fn standalone_region_scaling_rejects_invalid_inputs_and_keeps_zero_empty() {
    let edit =
        SelectionEdit::Expand { radius: 2, shape: SelectionShape::Round };
    let zero = MaskCoverage::Uniform(0);
    assert_eq!(
        zero.edited_cancellable([8, 6], edit, || false),
        Some(zero.clone())
    );
    assert!(zero.edited_cancellable([0, 6], edit, || false).is_none());
    assert!(zero.edited_cancellable([4097, 6], edit, || false).is_none());
    assert!(zero.edited_cancellable([8, 6], edit, || true).is_none());
    assert!(
        zero.edited_cancellable(
            [8, 6],
            SelectionEdit::Feather { radius: 0 },
            || false
        )
        .is_none()
    );
    assert!(
        MaskCoverage::Dense(Arc::new(vec![255; 7]))
            .edited_cancellable([8, 6], edit, || false)
            .is_none()
    );
}

#[test]
fn square_and_round_match_independent_neighborhoods_for_soft_hard_and_edge_selections()
 {
    let (w, h) = (7usize, 5usize);
    for kind in 0..4 {
        let source: Vec<u8> = (0..w * h)
            .map(|i| match kind {
                0 => {
                    if (i * 17 + 3) % 7 < 3 {
                        255
                    } else {
                        0
                    }
                }
                1 => ((i * 53 + 17) % 256) as u8,
                2 => 170,
                _ => {
                    if i % 3 == 0 {
                        190
                    } else {
                        64
                    }
                }
            })
            .collect();
        for shape in [SelectionShape::Square, SelectionShape::Round] {
            for r in [1, 2, 9] {
                for (shrink, preserve) in
                    [(false, true), (true, true), (true, false)]
                {
                    let edit = if shrink {
                        SelectionEdit::Shrink {
                            radius: r,
                            shape,
                            preserve_edges: preserve,
                        }
                    } else {
                        SelectionEdit::Expand { radius: r, shape }
                    };
                    let mut doc = Document::new(w as u32, h as u32);
                    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
                        source.clone(),
                    ))));
                    let artwork = doc.layers.clone();
                    doc.edit_selection_cancellable(edit, || false);
                    for y in 0..h {
                        for x in 0..w {
                            let mut expected = if shrink { 255 } else { 0 };
                            for dy in -(r as i32)..=r as i32 {
                                for dx in -(r as i32)..=r as i32 {
                                    if shape == SelectionShape::Round
                                        && dx * dx + dy * dy > (r * r) as i32
                                    {
                                        continue;
                                    }
                                    let (sx, sy) =
                                        (x as i32 + dx, y as i32 + dy);
                                    let value = if sx < 0
                                        || sy < 0
                                        || sx >= w as i32
                                        || sy >= h as i32
                                    {
                                        if !shrink || preserve {
                                            continue;
                                        } else {
                                            0
                                        }
                                    } else {
                                        source[sy as usize * w + sx as usize]
                                    };
                                    expected = if shrink {
                                        expected.min(value)
                                    } else {
                                        expected.max(value)
                                    };
                                }
                            }
                            assert_eq!(
                                doc.selection_value(y * w + x),
                                expected,
                                "{edit:?} at {x},{y}, source {kind}"
                            );
                        }
                    }
                    assert_eq!(doc.layers, artwork);
                }
            }
        }
    }
}

#[test]
fn feather_matches_box_reference_and_cancellation_is_atomic_even_when_empty() {
    let (w, h) = (7usize, 5usize);
    let mut doc = Document::new(w as u32, h as u32);
    let values: Vec<u8> =
        (0..w * h).map(|i| if i % 7 < 3 { 255 } else { 0 }).collect();
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(values.clone()))));
    let original = doc.clone();
    for (radius, kernels) in
        [(1usize, [0usize, 0, 1]), (4, [1, 1, 2]), (8, [2, 3, 3])]
    {
        let mut expected = values.clone();
        for r in kernels {
            for vertical in [false, true] {
                let before = expected.clone();
                for y in 0..h {
                    for x in 0..w {
                        let sum: u32 = (-(r as isize)..=r as isize)
                            .map(|d| {
                                let sx = if vertical {
                                    x
                                } else {
                                    (x as isize + d).clamp(0, w as isize - 1)
                                        as usize
                                };
                                let sy = if vertical {
                                    (y as isize + d).clamp(0, h as isize - 1)
                                        as usize
                                } else {
                                    y
                                };
                                u32::from(before[sy * w + sx])
                            })
                            .sum();
                        expected[y * w + x] =
                            ((sum + r as u32) / (2 * r + 1) as u32) as u8;
                    }
                }
            }
        }
        let mut work = original.clone();
        assert!(work.edit_selection_cancellable(
            SelectionEdit::Feather { radius: radius as u32 },
            || false
        ));
        assert_eq!(
            (0..w * h).map(|i| work.selection_value(i)).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(work.layers, original.layers);
    }
    for edit in [
        SelectionEdit::Feather { radius: 5 },
        SelectionEdit::Expand { radius: 3, shape: SelectionShape::Round },
        SelectionEdit::Shrink {
            radius: 3,
            shape: SelectionShape::Square,
            preserve_edges: false,
        },
    ] {
        let calls = std::cell::Cell::new(0);
        let mut work = original.clone();
        assert!(!work.edit_selection_cancellable(edit, || {
            calls.set(calls.get() + 1);
            calls.get() > 4
        }));
        assert!(work.same_edit_state(&original));
        assert_eq!(work.revision, original.revision);
    }
    doc.set_selection(Some(MaskCoverage::Uniform(255)));
    assert!(doc.edit_selection_cancellable(
        SelectionEdit::Shrink {
            radius: 20,
            shape: SelectionShape::Round,
            preserve_edges: false
        },
        || false
    ));
    assert_eq!(
        doc.selection,
        Some(MaskCoverage::Uniform(0)),
        "empty selection must continue protecting artwork"
    );
    assert!(
        doc.selection_edit_reason(SelectionEdit::Feather { radius: 0 })
            .is_some()
    );
}
