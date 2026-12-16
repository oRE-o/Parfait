//! Reproducible region + selection/fill workload, not end-to-end pen latency.
use parfait_core::{
    Document, MaskCoverage, RegionOptions, SampleSource, SelectionMode,
};
use std::{hint::black_box, sync::Arc, time::Instant};

fn hash(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(14695981039346656037, |value, byte| {
        (value ^ u64::from(byte)).wrapping_mul(1099511628211)
    })
}

fn fixture(size: u32) -> Document {
    let mut doc = Document::new(size, size);
    doc.layers[0].visible = false;
    doc.layers[1].reference = true;
    doc.layers[1].pixels = Arc::new(
        (0..size * size)
            .flat_map(|i| {
                let (x, y) = (i % size, i / size);
                if x == size / 2 || y % 97 == 0 {
                    [12, 18, 40, 255]
                } else {
                    [234, 225, 205, 255]
                }
            })
            .collect(),
    );
    doc.add_layer();
    doc.layers[2].pixels = Arc::new(
        (0..size * size)
            .flat_map(|i| {
                if (i % size).is_multiple_of(113) {
                    [30, 80, 160, 128]
                } else {
                    [0; 4]
                }
            })
            .collect(),
    );
    doc.active = 1;
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
        (0..size * size).map(|i| [0, 128, 255][(i % 3) as usize]).collect(),
    ))));
    doc
}

fn main() {
    if cfg!(debug_assertions) {
        eprintln!("Use --release");
        std::process::exit(1);
    }
    let mut gap_radius = 0;
    let mut anti_alias = false;
    let mut fill_narrow_areas = true;
    for argument in std::env::args().skip(1) {
        if let Some(radius) = argument.strip_prefix("--gap=") {
            gap_radius = radius
                .parse::<u8>()
                .expect("Gap radius must be an integer in 0..=16");
            assert!(gap_radius <= 16, "Gap radius must be in 0..=16");
        } else if argument == "--anti-alias" {
            anti_alias = true;
        } else if argument == "--no-narrow" {
            fill_narrow_areas = false;
        } else {
            panic!("Unknown benchmark option: {argument}");
        }
    }
    println!(
        "size,source,contiguous,gap_radius,fill_narrow_areas,anti_alias,p50_total_ms,max_total_ms,coverage_checksum,selection_checksum,pixel_checksum"
    );
    for size in [512, 1024, 2048] {
        let doc = fixture(size);
        let count = (size * size) as usize;
        for (source, name, contiguous) in [
            (SampleSource::Active, "active", true),
            (SampleSource::Composite, "composite", true),
            (SampleSource::Reference, "reference", false),
        ] {
            let mut elapsed = Vec::new();
            let mut expected = None;
            for round in 0..8 {
                let mut selected = doc.clone();
                let mut filled = doc.clone();
                let started = Instant::now();
                let coverage = black_box(&doc)
                    .region_at_with_options_cancellable(
                        8,
                        8,
                        RegionOptions {
                            tolerance: 12.,
                            contiguous,
                            source,
                            gap_radius,
                            fill_narrow_areas,
                            anti_alias,
                        },
                        || false,
                    )
                    .unwrap();
                selected
                    .combine_selection(coverage.clone(), SelectionMode::Add);
                filled.paint_tool(
                    Some(&coverage),
                    [62, 130, 210],
                    None,
                    None,
                    0.65,
                    false,
                );
                let duration = started.elapsed().as_secs_f64() * 1000.;
                let checksums = (
                    hash((0..count).map(|i| coverage.value(i))),
                    hash((0..count).map(|i| selected.selection_value(i))),
                    hash(filled.layers[1].pixels.iter().copied()),
                );
                if let Some(expected) = expected {
                    assert_eq!(checksums, expected);
                }
                expected = Some(checksums);
                if round > 0 {
                    elapsed.push(duration);
                }
            }
            elapsed.sort_by(f64::total_cmp);
            let (coverage, selection, pixels) = expected.unwrap();
            println!(
                "{size},{name},{contiguous},{gap_radius},{fill_narrow_areas},{anti_alias},{:.3},{:.3},{coverage:016x},{selection:016x},{pixels:016x}",
                elapsed[3], elapsed[6]
            );
        }
    }
}
