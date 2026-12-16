use crate::{Document, RegionOptions, SampleSource};
use std::{cell::Cell, sync::Arc};

fn ring(gap: u32) -> Document {
    let mut doc = Document::new(32, 32);
    doc.layers[0].visible = false;
    doc.layers[1].reference = true;
    doc.layers[1].pixels = Arc::new(
        (0..1024)
            .flat_map(|i| {
                let (x, y) = (i % 32, i / 32);
                let wall = ((x == 8 || x == 23) && (8..=23).contains(&y))
                    || ((y == 8 || y == 23) && (8..=23).contains(&x));
                let opening =
                    y == 8 && (16 - gap / 2..=16 + gap / 2).contains(&x);
                if wall && !opening {
                    [15, 20, 30, 255]
                } else {
                    [90, 45, 170, 0]
                }
            })
            .collect(),
    );
    doc
}

#[test]
fn gap_size_thresholds_sources_corners_and_global_matching() {
    for (gap, radius) in [(1, 1), (3, 2), (5, 3)] {
        let doc = ring(gap);
        let original = doc.clone();
        for source in [
            SampleSource::Active,
            SampleSource::Composite,
            SampleSource::Reference,
        ] {
            let options = RegionOptions {
                source,
                tolerance: 0.,
                gap_radius: radius,
                ..Default::default()
            };
            let ordinary = doc.region_at(16, 16, 0., true, source).unwrap();
            assert_eq!(ordinary.value(0), 255, "the original gap must leak");
            for (x, y) in [(16, 16), (9, 16), (22, 16)] {
                let closed = doc
                    .region_at_with_options_cancellable(x, y, options, || false)
                    .unwrap();
                for i in 0..1024 {
                    assert_eq!(
                        closed.value(i),
                        if (9..23).contains(&(i % 32))
                            && (9..23).contains(&(i / 32))
                        {
                            255
                        } else {
                            0
                        },
                        "gap={gap}, source={source:?}, seed=({x},{y}), i={i}"
                    );
                }
            }
            let without_narrow = doc
                .region_at_with_options_cancellable(
                    16,
                    16,
                    RegionOptions { fill_narrow_areas: false, ..options },
                    || false,
                )
                .unwrap();
            assert_eq!(without_narrow.value(9 * 32 + 9), 0);
            let global = doc
                .region_at_with_options_cancellable(
                    16,
                    16,
                    RegionOptions { contiguous: false, ..options },
                    || false,
                )
                .unwrap();
            let old_global = doc.region_at(16, 16, 0., false, source).unwrap();
            for i in 0..1024 {
                assert_eq!(global.value(i), old_global.value(i));
            }
        }
        if gap >= 3 {
            let too_small = doc
                .region_at_with_options_cancellable(
                    16,
                    16,
                    RegionOptions {
                        source: SampleSource::Active,
                        tolerance: 0.,
                        gap_radius: radius - 1,
                        ..Default::default()
                    },
                    || false,
                )
                .unwrap();
            assert_eq!(too_small.value(0), 255, "wider passages remain open");
        }
        assert_eq!(doc, original);
    }
}

#[test]
fn narrow_branches_and_enclosed_thin_regions_do_not_fall_back_to_open_floods() {
    let mut doc = Document::new(32, 32);
    doc.layers[1].pixels = Arc::new(
        (0..1024)
            .flat_map(|i| {
                let (x, y) = (i % 32, i / 32);
                if ((5..15).contains(&x) && (5..16).contains(&y))
                    || (y == 10 && (15..25).contains(&x))
                {
                    [0; 4]
                } else {
                    [0, 0, 0, 255]
                }
            })
            .collect(),
    );
    let options = RegionOptions {
        source: SampleSource::Active,
        gap_radius: 1,
        ..Default::default()
    };
    let filled = doc
        .region_at_with_options_cancellable(10, 10, options, || false)
        .unwrap();
    assert_eq!(filled.value(10 * 32 + 24), 255);
    assert_eq!(filled.value(0), 0);
    let limited = doc
        .region_at_with_options_cancellable(
            10,
            10,
            RegionOptions { fill_narrow_areas: false, ..options },
            || false,
        )
        .unwrap();
    assert_eq!(limited.value(10 * 32 + 24), 0);
    for enclosed in [true, false] {
        doc.layers[1].pixels = Arc::new(
            (0..1024)
                .flat_map(|i| {
                    let (x, y) = (i % 32, i / 32);
                    if x == 9 && (!enclosed || (9..23).contains(&y)) {
                        [0; 4]
                    } else {
                        [0, 0, 0, 255]
                    }
                })
                .collect(),
        );
        let result = doc.region_at_with_options_cancellable(
            9,
            16,
            RegionOptions { gap_radius: 2, ..options },
            || false,
        );
        if enclosed {
            let result = result.unwrap();
            for i in 0..1024 {
                assert_eq!(
                    result.value(i),
                    if i % 32 == 9 && (9..23).contains(&(i / 32)) {
                        255
                    } else {
                        0
                    }
                );
            }
        } else {
            assert!(
                result.is_none(),
                "an ambiguous open strip must not become a whole-canvas flood"
            );
        }
        assert!(
            doc.region_at_with_options_cancellable(
                9,
                16,
                RegionOptions {
                    gap_radius: 2,
                    fill_narrow_areas: false,
                    ..options
                },
                || false
            )
            .is_none()
        );
    }
}

#[test]
fn every_gap_cancellation_checkpoint_is_atomic_and_invalid_radius_is_rejected()
{
    let doc = ring(1);
    let before = doc.clone();
    for (x, y) in [(16, 16), (9, 16)] {
        for narrow in [true, false] {
            let options = RegionOptions {
                source: SampleSource::Active,
                gap_radius: 1,
                fill_narrow_areas: narrow,
                ..Default::default()
            };
            let calls = Cell::new(0);
            assert!(
                doc.region_at_with_options_cancellable(x, y, options, || {
                    calls.set(calls.get() + 1);
                    false
                })
                .is_some()
            );
            let checkpoints = calls.get();
            assert!(
                checkpoints > 0,
                "the cancellation sweep must not be empty"
            );
            for cut in 1..=checkpoints {
                calls.set(0);
                assert!(
                    doc.region_at_with_options_cancellable(
                        x,
                        y,
                        options,
                        || {
                            calls.set(calls.get() + 1);
                            calls.get() >= cut
                        }
                    )
                    .is_none(),
                    "seed=({x},{y}), cut={cut}, narrow={narrow}"
                );
                assert_eq!(doc, before);
            }
        }
    }
    assert!(
        doc.region_at_with_options_cancellable(
            16,
            16,
            RegionOptions { gap_radius: 17, ..Default::default() },
            || false
        )
        .is_none()
    );
}

#[test]
fn antialias_regions_preserve_straight_edges_and_sample_corners_for_all_sources()
 {
    let mut doc = Document::new(7, 7);
    doc.layers[0].visible = false;
    doc.layers[1].reference = true;
    doc.layers[1].pixels = Arc::new(
        (0..49)
            .flat_map(|i| {
                if (2..=4).contains(&(i % 7)) && (2..=4).contains(&(i / 7)) {
                    [255; 4]
                } else {
                    [0, 0, 0, 255]
                }
            })
            .collect(),
    );
    let before = doc.clone();
    for source in
        [SampleSource::Active, SampleSource::Composite, SampleSource::Reference]
    {
        for gap_radius in [0, 1] {
            for contiguous in [false, true] {
                let options = RegionOptions {
                    tolerance: 0.,
                    source,
                    gap_radius,
                    contiguous,
                    anti_alias: true,
                    ..Default::default()
                };
                let smooth = doc
                    .region_at_with_options_cancellable(3, 3, options, || false)
                    .unwrap();
                let hard = doc
                    .region_at_with_options_cancellable(
                        3,
                        3,
                        RegionOptions { anti_alias: false, ..options },
                        || false,
                    )
                    .unwrap();
                let legacy =
                    doc.region_at(3, 3, 0., contiguous, source).unwrap();
                for i in 0..49 {
                    let (x, y) = (i % 7, i / 7);
                    let inside = (2..=4).contains(&x) && (2..=4).contains(&y);
                    let corner = [2, 4].contains(&x) && [2, 4].contains(&y);
                    assert_eq!(hard.value(i), legacy.value(i));
                    assert_eq!(
                        smooth.value(i),
                        if !inside {
                            0
                        } else if corner {
                            231
                        } else {
                            255
                        },
                        "{source:?} {gap_radius} {contiguous} {i}"
                    );
                }
            }
        }
    }
    assert_eq!(doc, before);
}
