//! Read-only coverage sampling only: no RGBA conversion, GPU or pen-latency claim.
use parfait_core::{MaskCoverage, PixelRect, SelectionDisplayGrid};
use std::{hint::black_box, sync::Arc, time::Instant};
fn hash(values: &[u8]) -> u64 {
    values.iter().fold(14695981039346656037, |h, v| {
        (h ^ u64::from(*v)).wrapping_mul(1099511628211)
    })
}
fn main() {
    if cfg!(debug_assertions) {
        panic!("Use --release");
    }
    println!(
        "side,step,texels,patch_texels,full_p50_ms,patch_p50_ms,full_checksum,patched_checksum"
    );
    for side in [512, 1024, 2048, 4096] {
        let bounds = PixelRect { x0: 0, y0: 0, x1: side, y1: side };
        let grid =
            SelectionDisplayGrid::new([side, side], bounds, 1_048_576).unwrap();
        let values: Vec<u8> = (0..side * side)
            .map(|i| {
                let x = i % side;
                let y = i / side;
                if x > side / 4
                    && x < 3 * side / 4
                    && y > side / 4
                    && y < 3 * side / 4
                {
                    1 + ((x * 3 + y * 7) % 100) as u8
                } else {
                    0
                }
            })
            .collect();
        let original = MaskCoverage::Dense(Arc::new(values.clone()));
        let mut changed = values;
        let damage = PixelRect {
            x0: side / 2 - 128,
            y0: side / 2 - 128,
            x1: side / 2 + 128,
            y1: side / 2 + 128,
        };
        for y in damage.y0..damage.y1 {
            for x in damage.x0..damage.x1 {
                changed[(y * side + x) as usize] =
                    if (x + y) % 3 == 0 { 0 } else { 51 };
            }
        }
        let changed = MaskCoverage::Dense(Arc::new(changed));
        let patch = grid.patch(damage).unwrap();
        let mut expected = vec![];
        assert!(grid.visit(
            &changed,
            grid.full_patch(),
            || false,
            |v| expected.push(v)
        ));
        let mut full_times = vec![];
        let mut patch_times = vec![];
        let mut baseline_hash = None;
        for run in 0..4 {
            let start = Instant::now();
            let mut pixels =
                Vec::with_capacity((grid.size()[0] * grid.size()[1]) as usize);
            assert!(grid.visit(
                &original,
                grid.full_patch(),
                || false,
                |v| pixels.push(v)
            ));
            let full = start.elapsed().as_secs_f64() * 1000.;
            let before = hash(black_box(&pixels));
            if let Some(value) = baseline_hash {
                assert_eq!(before, value);
            } else {
                baseline_hash = Some(before);
            }
            let start = Instant::now();
            let mut i = 0;
            let width = (patch.x1 - patch.x0) as usize;
            assert!(grid.visit(
                &changed,
                patch,
                || false,
                |v| {
                    pixels[(patch.y0 as usize + i / width)
                        * grid.size()[0] as usize
                        + patch.x0 as usize
                        + i % width] = v;
                    i += 1;
                }
            ));
            let partial = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(pixels, expected);
            if run > 0 {
                full_times.push(full);
                patch_times.push(partial);
            }
        }
        full_times.sort_by(f64::total_cmp);
        patch_times.sort_by(f64::total_cmp);
        println!(
            "{side},{},{},{},{:.3},{:.3},{:016x},{:016x}",
            grid.step(),
            grid.size()[0] * grid.size()[1],
            (patch.x1 - patch.x0) * (patch.y1 - patch.y0),
            full_times[1],
            patch_times[1],
            baseline_hash.unwrap(),
            hash(&expected)
        );
    }
}
