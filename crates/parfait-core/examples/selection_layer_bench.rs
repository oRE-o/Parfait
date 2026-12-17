//! Reproducible CPU composition cost of persistent selection-only nodes.
//! No GUI, GPU upload or physical pen timing is measured.
use parfait_core::{BlendMode, Document, MaskCoverage, PixelRect};
use std::{hint::black_box, sync::Arc, time::Instant};
fn measure(mut f: impl FnMut() -> Vec<u8>, expected: &[u8]) -> f64 {
    let start = Instant::now();
    let pixels = black_box(f());
    let ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(pixels, expected);
    ms
}
fn report(label: &str, mut values: Vec<f64>) {
    values.sort_by(f64::total_cmp);
    println!(
        "{label}: median={:.4}ms p95={:.4}ms n={}",
        values[values.len() / 2],
        values[values.len() - 1],
        values.len()
    );
}
fn main() {
    for side in [512, 2048] {
        for through in [false, true] {
            let mut art = Document::new(side, side);
            art.layers[1].pixels = Arc::new(
                (0..side * side)
                    .flat_map(|i| [(i % 251) as u8, 70, 180, 190])
                    .collect(),
            );
            if through {
                let id = art.create_layer_folder("Pass".into()).unwrap();
                art.layers[1].parent = Some(id);
                art.layers[art.active].blend_mode = BlendMode::Through;
                art.layers[art.active].opacity = 0.7;
                art.active = 1;
            }
            art.add_layer();
            let clip = art.active;
            art.layers[clip].clipped = true;
            art.layers[clip].pixels =
                Arc::new([30, 190, 80, 130].repeat((side * side) as usize));
            let expected = art.composite();
            let mut stored = art.clone();
            stored.active = 1;
            stored.selection = Some(MaskCoverage::Dense(Arc::new(
                (0..side * side).map(|i| (i % 256) as u8).collect(),
            )));
            for i in 0..8 {
                stored.save_selection_layer(format!("Saved {i}")).unwrap();
            }
            let region = PixelRect {
                x0: side / 2 - 32,
                y0: side / 2 - 32,
                x1: side / 2 + 32,
                y1: side / 2 + 32,
            };
            let expected_region = art.composite_region(region);
            let mut full_a = Vec::new();
            let mut full_b = Vec::new();
            let mut part_a = Vec::new();
            let mut part_b = Vec::new();
            for i in 0..9 {
                if i % 2 == 0 {
                    full_a.push(measure(|| art.composite(), &expected));
                    full_b.push(measure(|| stored.composite(), &expected));
                } else {
                    full_b.push(measure(|| stored.composite(), &expected));
                    full_a.push(measure(|| art.composite(), &expected));
                }
                part_a.push(measure(
                    || art.composite_region(region),
                    &expected_region,
                ));
                part_b.push(measure(
                    || stored.composite_region(region),
                    &expected_region,
                ));
            }
            let checksum =
                expected.iter().enumerate().fold(0_u64, |sum, (i, &b)| {
                    sum.wrapping_add((i as u64 + 1) * u64::from(b))
                });
            println!(
                "size={side} through={through} saved_layers=8 checksum={checksum}"
            );
            report("art/full", full_a);
            report("selection/full", full_b);
            report("art/64x64", part_a);
            report("selection/64x64", part_b);
        }
    }
}
