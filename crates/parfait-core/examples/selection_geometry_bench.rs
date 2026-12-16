//! Release comparison of the former per-pixel loop and cancellable core geometry.
//! Measures geometry plus selection combination, never end-to-end pen latency.
use parfait_core::{
    Document, GeometricSelection, MaskCoverage, SelectionAntialias,
    SelectionMode, geometric_selection_with_antialias_cancellable,
};
use std::{hint::black_box, sync::Arc, time::Instant};

fn hash(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(14695981039346656037, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}
fn legacy(
    [width, height]: [u32; 2],
    shape: GeometricSelection<'_>,
) -> MaskCoverage {
    let (min, max) = match shape {
        GeometricSelection::Rectangle { start, end }
        | GeometricSelection::Ellipse { start, end } => (
            [start[0].min(end[0]), start[1].min(end[1])],
            [start[0].max(end[0]), start[1].max(end[1])],
        ),
        GeometricSelection::Polygon(points) => {
            let mut min = [f32::INFINITY; 2];
            let mut max = [f32::NEG_INFINITY; 2];
            for p in points {
                for axis in 0..2 {
                    min[axis] = min[axis].min(p[axis]);
                    max[axis] = max[axis].max(p[axis]);
                }
            }
            (min, max)
        }
    };
    let center = [(min[0] + max[0]) / 2., (min[1] + max[1]) / 2.];
    let radius = [(max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5];
    let mut values = vec![0; (width * height) as usize];
    for y in
        min[1].floor().max(0.) as u32..max[1].ceil().min(height as f32) as u32
    {
        for x in min[0].floor().max(0.) as u32
            ..max[0].ceil().min(width as f32) as u32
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
                values[(y * width + x) as usize] = 255;
            }
        }
    }
    MaskCoverage::Dense(Arc::new(values))
}
fn main() {
    if cfg!(debug_assertions) {
        eprintln!("Use --release");
        std::process::exit(1);
    }
    let (old, antialias) = match std::env::args().nth(1).as_deref() {
        None => (false, SelectionAntialias::None),
        Some("--legacy") => (true, SelectionAntialias::None),
        Some("--aa=weak") => (false, SelectionAntialias::Weak),
        Some("--aa=medium") => (false, SelectionAntialias::Medium),
        Some("--aa=strong") => (false, SelectionAntialias::Strong),
        Some(arg) => panic!("Unknown argument {arg}"),
    };
    println!(
        "size,shape,points,p50_total_ms,max_total_ms,mask_checksum,selection_checksum"
    );
    for size in [512, 1024, 2048] {
        let mut doc = Document::new(size, size);
        let count = (size * size) as usize;
        doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
            (0..count).map(|i| [0, 128, 255][i % 3]).collect(),
        ))));
        let start = [size as f32 * 0.13, size as f32 * 0.11];
        let end = [size as f32 * 0.86, size as f32 * 0.83];
        let points: Vec<_> = (0..128)
            .map(|i| {
                let angle = i as f32 * std::f32::consts::TAU / 128.;
                let radius = size as f32 * (0.32 + 0.06 * (angle * 5.).cos());
                [
                    size as f32 * 0.5 + angle.cos() * radius,
                    size as f32 * 0.5 + angle.sin() * radius,
                ]
            })
            .collect();
        for (name, shape) in [
            ("rectangle", GeometricSelection::Rectangle { start, end }),
            ("ellipse", GeometricSelection::Ellipse { start, end }),
            ("lasso", GeometricSelection::Polygon(&points)),
        ] {
            let mut times = Vec::new();
            let mut expected = None;
            for round in 0..4 {
                let mut selected = doc.clone();
                let began = Instant::now();
                let mask = if old {
                    legacy([size, size], black_box(shape))
                } else {
                    geometric_selection_with_antialias_cancellable(
                        [size, size],
                        black_box(shape),
                        antialias,
                        || false,
                    )
                    .unwrap()
                };
                selected.combine_selection(mask.clone(), SelectionMode::Add);
                let ms = began.elapsed().as_secs_f64() * 1000.;
                let checksums = (
                    hash((0..count).map(|i| mask.value(i))),
                    hash((0..count).map(|i| selected.selection_value(i))),
                );
                if let Some(expected) = expected {
                    assert_eq!(checksums, expected);
                }
                expected = Some(checksums);
                if round > 0 {
                    times.push(ms);
                }
            }
            times.sort_by(f64::total_cmp);
            let (mask, selection) = expected.unwrap();
            let n = if name == "lasso" { points.len() } else { 0 };
            println!(
                "{size},{name},{n},{:.3},{:.3},{mask:016x},{selection:016x}",
                times[1], times[2]
            );
        }
    }
}
