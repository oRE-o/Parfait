//! Independent binary-contour reconstruction, without blurring straight edges.
use crate::MaskCoverage;
use std::sync::Arc;

// Each binary 3×3 neighborhood has one of 512 configurations. Reconstruct its
// bilinear 0.5 contour and integrate an 8×8 subpixel grid in the central pixel.
// Integer weights make this identical on all targets and avoid per-pixel
// supersampling. Straight axis-aligned edges retain their exact coverage.
const fn make_table() -> [u8; 512] {
    let mut table = [0; 512];
    let mut pattern = 0;
    while pattern < 512 {
        let mut covered = 0;
        let mut y = 0_i32;
        while y < 8 {
            let dy = 2 * y - 7;
            let ay = dy.unsigned_abs();
            let ny = if dy < 0 { 0 } else { 2 };
            let mut x = 0_i32;
            while x < 8 {
                let dx = 2 * x - 7;
                let ax = dx.unsigned_abs();
                let nx = if dx < 0 { 0 } else { 2 };
                let c = ((pattern >> 4) & 1) as u32;
                let h = ((pattern >> (3 + nx)) & 1) as u32;
                let v = ((pattern >> (ny * 3 + 1)) & 1) as u32;
                let d = ((pattern >> (ny * 3 + nx)) & 1) as u32;
                let sample = c * (16 - ax) * (16 - ay)
                    + h * ax * (16 - ay)
                    + v * (16 - ax) * ay
                    + d * ax * ay;
                if sample >= 128 {
                    covered += 1;
                }
                x += 1;
            }
            y += 1;
        }
        table[pattern] = ((covered * 255 + 32) / 64) as u8;
        pattern += 1;
    }
    table
}
const COVERAGE: [u8; 512] = make_table();

pub(in crate::tools) fn apply(
    source: &MaskCoverage,
    [width, height]: [u32; 2],
    cancelled: &impl Fn() -> bool,
) -> Option<MaskCoverage> {
    if cancelled() {
        return None;
    }
    let MaskCoverage::Dense(values) = source else {
        return Some(source.clone());
    };
    let (w, h) = (width as usize, height as usize);
    let mut result = Vec::with_capacity(w * h);
    let mut changed = false;
    for y in 0..h {
        if cancelled() {
            return None;
        }
        let row = |y| &values[y * w..(y + 1) * w];
        let above = row(y.saturating_sub(1));
        let middle = row(y);
        let below = row((y + 1).min(h - 1));
        let first = |row: &[u8]| {
            let bit = usize::from(row[0] != 0);
            bit | (bit << 1) | (usize::from(row[1.min(w - 1)] != 0) << 2)
        };
        let mut top = first(above);
        let mut center = first(middle);
        let mut bottom = first(below);
        for x in 0..w {
            let pattern = top | (center << 3) | (bottom << 6);
            let value = COVERAGE[pattern];
            changed |= value != middle[x];
            result.push(value);
            // Reuse the preceding two columns instead of loading nine samples.
            let next = (x + 2).min(w - 1);
            top = (top >> 1) | (usize::from(above[next] != 0) << 2);
            center = (center >> 1) | (usize::from(middle[next] != 0) << 2);
            bottom = (bottom >> 1) | (usize::from(below[next] != 0) << 2);
        }
    }
    if cancelled() {
        return None;
    }
    Some(if changed {
        MaskCoverage::Dense(Arc::new(result))
    } else {
        source.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contour_symmetry_thin_lines_canvas_edges_and_cancellation() {
        for pattern in 0..512 {
            let mut rotated = 0;
            for y in 0..3 {
                for x in 0..3 {
                    rotated |=
                        ((pattern >> (y * 3 + x)) & 1) << (x * 3 + 2 - y);
                }
            }
            assert_eq!(COVERAGE[pattern], COVERAGE[rotated]);
            assert!(
                (i16::from(COVERAGE[pattern])
                    + i16::from(COVERAGE[511 - pattern])
                    - 255)
                    .abs()
                    <= 1
            );
        }
        // Compare the rolling window with the original nine-sample stencil,
        // including single-row/column and clamped canvas boundaries.
        for pattern in 0..512 {
            for (w, h) in [(3_usize, 3_usize), (1, 9), (9, 1), (2, 3)] {
                let source = MaskCoverage::Dense(Arc::new(
                    (0..w * h)
                        .map(|i| if pattern & (1 << i) != 0 { 255 } else { 0 })
                        .collect(),
                ));
                let actual =
                    apply(&source, [w as u32, h as u32], &|| false).unwrap();
                for y in 0..h {
                    for x in 0..w {
                        let mut expected_pattern = 0;
                        for dy in 0..3 {
                            for dx in 0..3 {
                                let row = (y + dy).saturating_sub(1).min(h - 1);
                                let column =
                                    (x + dx).saturating_sub(1).min(w - 1);
                                expected_pattern |= usize::from(
                                    source.value(row * w + column) != 0,
                                ) << (dy * 3 + dx);
                            }
                        }
                        assert_eq!(
                            actual.value(y * w + x),
                            COVERAGE[expected_pattern],
                            "pattern={pattern}, {w}x{h}, ({x},{y})"
                        );
                    }
                }
            }
        }
        assert_eq!(COVERAGE[0], 0);
        assert_eq!(COVERAGE[511], 255);
        assert_eq!(COVERAGE[16], 159, "a one-pixel feature remains present");
        let source = MaskCoverage::Dense(Arc::new(
            (0..35).map(|i| if i % 5 == 2 { 255 } else { 0 }).collect(),
        ));
        let result = apply(&source, [5, 7], &|| false).unwrap();
        for i in 0..35 {
            assert_eq!(
                result.value(i),
                source.value(i),
                "one pixel vertical line and clamped edges"
            );
        }
        let calls = std::cell::Cell::new(0);
        apply(&source, [5, 7], &|| {
            calls.set(calls.get() + 1);
            false
        })
        .unwrap();
        for stop in 0..calls.get() {
            let seen = std::cell::Cell::new(0);
            assert!(
                apply(&source, [5, 7], &|| {
                    let n = seen.get();
                    seen.set(n + 1);
                    n >= stop
                })
                .is_none()
            );
        }
        assert!(matches!(
            apply(&MaskCoverage::Uniform(255), [4096, 4096], &|| false),
            Some(MaskCoverage::Uniform(255))
        ));
        assert!(apply(&MaskCoverage::Uniform(255), [1, 1], &|| true).is_none());
    }
}
