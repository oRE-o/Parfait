//! CPU selection-stroke costs only; not pen-to-display latency or a CSP comparison.
use parfait_core::{
    Brush, Document, MaskCoverage, Point, SelectionAntialias, SelectionMode,
    Stroke,
};
use std::{hint::black_box, sync::Arc, time::Instant};
fn checksum(mask: &MaskCoverage, count: usize) -> u64 {
    (0..count).fold(14695981039346656037, |hash, i| {
        (hash ^ u64::from(mask.value(i))).wrapping_mul(1099511628211)
    })
}
fn main() {
    if cfg!(debug_assertions) {
        panic!("Use --release");
    }
    println!(
        "dimensions,size,antialias,p50_ms,max_ms,scratch_bytes,selection_checksum"
    );
    for side in [512, 1024, 2048] {
        let mut source = Document::new(side, side);
        source.selection = Some(MaskCoverage::Dense(Arc::new(
            (0..side * side)
                .map(|i| if i % side < side / 2 { 128 } else { 0 })
                .collect(),
        )));
        for size in [24., 256.] {
            for aa in [
                SelectionAntialias::None,
                SelectionAntialias::Weak,
                SelectionAntialias::Medium,
                SelectionAntialias::Strong,
            ] {
                let brush = Brush { size, pressure: false, ..Brush::default() };
                let mut times = Vec::new();
                let mut expected = None;
                let mut scratch = 0;
                for run in 0..4 {
                    let mut doc = source.clone();
                    let point = |i| Point {
                        x: side as f32 * (0.1 + 0.8 * i as f32 / 64.),
                        y: side as f32 * (0.5 + 0.2 * (i as f32 * 0.15).sin()),
                        pressure: 1.,
                    };
                    let start = Instant::now();
                    let mut stroke = Stroke::begin_selection(
                        &mut doc,
                        brush.clone(),
                        point(0),
                        SelectionMode::Add,
                        aa,
                    )
                    .unwrap();
                    for i in 1..=64 {
                        stroke.extend(&mut doc, point(i));
                    }
                    scratch = stroke.scratch_capacity_bytes();
                    stroke.finish(&mut doc);
                    let elapsed = start.elapsed().as_secs_f64() * 1000.;
                    assert!(
                        doc.layers
                            .iter()
                            .zip(&source.layers)
                            .all(|(a, b)| Arc::ptr_eq(&a.pixels, &b.pixels))
                    );
                    let hash = checksum(
                        black_box(doc.selection.as_ref().unwrap()),
                        (side * side) as usize,
                    );
                    if let Some(expected) = expected {
                        assert_eq!(hash, expected);
                    } else {
                        expected = Some(hash);
                    }
                    if run > 0 {
                        times.push(elapsed);
                    }
                }
                times.sort_by(f64::total_cmp);
                println!(
                    "{side},{size},{aa:?},{:.3},{:.3},{scratch},{:016x}",
                    times[1],
                    times[2],
                    expected.unwrap()
                );
            }
        }
    }
}
