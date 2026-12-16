use super::*;
use std::{cell::Cell, sync::Arc};

#[test]
fn selection_display_patches_match_full_independent_maxima_and_reject_invalid_data()
 {
    let dims = [67, 39];
    let bounds = PixelRect { x0: 3, y0: 2, x1: 66, y1: 38 };
    let values: Vec<u8> = (0..67 * 39)
        .map(|i| if i % 17 == 0 { (i % 128) as u8 } else { 0 })
        .collect();
    for budget in [1, 16, 256, 1_048_576] {
        let grid = SelectionDisplayGrid::new(dims, bounds, budget).unwrap();
        assert!(grid.size()[0] * grid.size()[1] <= budget);
        let mut actual = vec![];
        assert!(grid.visit(
            &MaskCoverage::Dense(Arc::new(values.clone())),
            grid.full_patch(),
            || false,
            |v| actual.push(v)
        ));
        let step = grid.step();
        let expected: Vec<u8> = (0..grid.size()[1])
            .flat_map(|y| (0..grid.size()[0]).map(move |x| (x, y)))
            .map(|(x, y)| {
                (bounds.y0 + y * step
                    ..(bounds.y0 + (y + 1) * step).min(bounds.y1))
                    .flat_map(|sy| {
                        (bounds.x0 + x * step
                            ..(bounds.x0 + (x + 1) * step).min(bounds.x1))
                            .map(move |sx| (sy * 67 + sx) as usize)
                    })
                    .map(|i| values[i])
                    .max()
                    .unwrap()
            })
            .collect();
        assert_eq!(actual, expected);
        let patch =
            grid.patch(PixelRect { x0: 21, y0: 12, x1: 36, y1: 29 }).unwrap();
        let mut partial = vec![];
        assert!(grid.visit(
            &MaskCoverage::Dense(Arc::new(values.clone())),
            patch,
            || false,
            |v| partial.push(v)
        ));
        let expected: Vec<_> = (patch.y0..patch.y1)
            .flat_map(|y| {
                (patch.x0..patch.x1)
                    .map(move |x| (y * grid.size()[0] + x) as usize)
            })
            .map(|i| actual[i])
            .collect();
        assert_eq!(partial, expected);
        assert!(
            grid.patch(PixelRect { x0: 66, y0: 0, x1: 67, y1: 39 }).is_none()
        );
        for value in [0, 17, 255] {
            let mut constant = vec![];
            assert!(grid.visit(
                &MaskCoverage::Uniform(value),
                grid.full_patch(),
                || false,
                |v| constant.push(v)
            ));
            assert_eq!(constant, vec![value; actual.len()]);
        }
        assert!(!grid.visit(
            &MaskCoverage::Dense(Arc::new(vec![0; 2])),
            grid.full_patch(),
            || false,
            |_| panic!()
        ));
        assert!(!grid.visit(
            &MaskCoverage::Uniform(1),
            grid.full_patch(),
            || true,
            |_| panic!()
        ));
    }
    assert!(SelectionDisplayGrid::new([0, 39], bounds, 100).is_none());
    assert!(SelectionDisplayGrid::new(dims, bounds, 0).is_none());
    assert!(
        SelectionDisplayGrid::new(dims, PixelRect { x1: 68, ..bounds }, 10)
            .is_none()
    );
    let grid = SelectionDisplayGrid::new(
        [4096, 4096],
        PixelRect { x0: 0, y0: 0, x1: 4096, y1: 4096 },
        1,
    )
    .unwrap();
    let calls = Cell::new(0);
    assert!(!grid.visit(
        &MaskCoverage::Dense(Arc::new(vec![0; 4096 * 4096])),
        grid.full_patch(),
        || {
            calls.set(calls.get() + 1);
            calls.get() > 3
        },
        |_| panic!()
    ));
}

#[test]
fn selection_display_replace_and_intersect_damage_include_the_cleared_canvas() {
    use crate::{
        Brush, Document, Point, SelectionAntialias, SelectionMode, Stroke,
    };
    for mode in [SelectionMode::Replace, SelectionMode::Intersect] {
        let mut doc = Document::new(32, 24);
        doc.selection = Some(MaskCoverage::Uniform(128));
        let mut stroke = Stroke::begin_selection(
            &mut doc,
            Brush { size: 4., pressure: false, ..Brush::default() },
            Point { x: 8., y: 8., pressure: 1. },
            mode,
            SelectionAntialias::None,
        )
        .unwrap();
        assert_eq!(
            stroke.take_damage(),
            Some(PixelRect { x0: 0, y0: 0, x1: 32, y1: 24 })
        );
        stroke.extend(&mut doc, Point { x: 12., y: 8., pressure: 1. });
        let damage = stroke.take_damage().unwrap();
        assert!(
            damage.x0 > 0 && damage.x1 < 32 && damage.y0 > 0 && damage.y1 < 24
        );
    }
}
