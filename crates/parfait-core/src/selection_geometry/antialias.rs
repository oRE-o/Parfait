use super::{GeometricSelection, MaskCoverage};
use std::sync::Arc;

/// Fill contiguous sample spans rather than testing every pixel against every
/// polygon edge. Extra storage is one u16 row and at most 4096 crossings.
pub(super) fn coverage(
    [width, height]: [u32; 2],
    geometry: GeometricSelection<'_>,
    samples: usize,
    cancelled: impl Fn() -> bool,
) -> Option<MaskCoverage> {
    if !(1..=4096).contains(&width)
        || !(1..=4096).contains(&height)
        || !geometry.is_valid()
        || cancelled()
    {
        return None;
    }
    let (w, h) = (width as usize, height as usize);
    let (min, max) = geometry.bounds();
    let lo = [
        min[0].floor().clamp(0., width as f32) as usize,
        min[1].floor().clamp(0., height as f32) as usize,
    ];
    let hi = [
        max[0].ceil().clamp(0., width as f32) as usize,
        max[1].ceil().clamp(0., height as f32) as usize,
    ];
    if lo[0] >= hi[0] || lo[1] >= hi[1] {
        return Some(MaskCoverage::Uniform(0));
    }
    if matches!(geometry, GeometricSelection::Rectangle { .. })
        && min[0] <= 0.
        && min[1] <= 0.
        && max[0] >= width as f32
        && max[1] >= height as f32
    {
        return Some(MaskCoverage::Uniform(255));
    }
    let n = samples as f32;
    let limit = w * samples;
    let sample_edge =
        |x: f32| (x * n - 0.5).ceil().clamp(0., limit as f32) as usize;
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let radius = [(max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5];
    let mut values = vec![0; w * h];
    let mut sums = vec![0_u16; w];
    let mut crossings = Vec::with_capacity(match geometry {
        GeometricSelection::Polygon(points) => points.len(),
        _ => 0,
    });
    for y in lo[1]..hi[1] {
        sums.fill(0);
        for sy in 0..samples {
            if cancelled() {
                return None;
            }
            let py = y as f32 + (sy as f32 + 0.5) / n;
            match geometry {
                GeometricSelection::Rectangle { .. } => {
                    if min[1] <= py && py < max[1] {
                        add_span(
                            &mut sums,
                            sample_edge(min[0]),
                            sample_edge(max[0]),
                            samples,
                        );
                    }
                }
                GeometricSelection::Ellipse { .. } => {
                    if radius[0] <= 0. || radius[1] <= 0. {
                        continue;
                    }
                    let dy = (py - center[1]) / radius[1];
                    let inside = |t: usize| {
                        let px = (t as f32 + 0.5) / n;
                        let dx = (px - center[0]) / radius[0];
                        dx * dx + dy * dy <= 1.
                    };
                    let (start, end) = (lo[0] * samples, hi[0] * samples);
                    let middle = (center[0] * n)
                        .floor()
                        .clamp(start as f32, (end - 1) as f32)
                        as usize;
                    if !inside(middle) {
                        continue;
                    }
                    let (mut low, mut high) = (start, middle);
                    while low < high {
                        let t = low + (high - low) / 2;
                        if inside(t) {
                            high = t;
                        } else {
                            low = t + 1;
                        }
                    }
                    let left = low;
                    (low, high) = (middle + 1, end);
                    while low < high {
                        let t = low + (high - low) / 2;
                        if inside(t) {
                            low = t + 1;
                        } else {
                            high = t;
                        }
                    }
                    add_span(&mut sums, left, low, samples);
                }
                GeometricSelection::Polygon(points) => {
                    crossings.clear();
                    let mut previous = points[points.len() - 1];
                    for (index, current) in points.iter().enumerate() {
                        if index.is_multiple_of(256) && cancelled() {
                            return None;
                        }
                        if (current[1] > py) != (previous[1] > py) {
                            let x = (previous[0] - current[0])
                                * (py - current[1])
                                / (previous[1] - current[1])
                                + current[0];
                            if !x.is_finite() {
                                return None;
                            }
                            crossings.push(x);
                        }
                        previous = *current;
                    }
                    crossings.sort_unstable_by(f32::total_cmp);
                    for pair in crossings.as_chunks::<2>().0 {
                        add_span(
                            &mut sums,
                            sample_edge(pair[0]),
                            sample_edge(pair[1]),
                            samples,
                        );
                    }
                }
            }
        }
        let denominator = (samples * samples) as u16;
        for x in lo[0]..hi[0] {
            values[y * w + x] =
                ((sums[x] * 255 + denominator / 2) / denominator) as u8;
        }
    }
    let (mut full, mut empty) = (true, true);
    for chunk in values.chunks(4096) {
        if cancelled() {
            return None;
        }
        full &= chunk.iter().all(|v| *v == 255);
        empty &= chunk.iter().all(|v| *v == 0);
        if !full && !empty {
            break;
        }
    }
    if cancelled() {
        return None;
    }
    Some(if full {
        MaskCoverage::Uniform(255)
    } else if empty {
        MaskCoverage::Uniform(0)
    } else {
        MaskCoverage::Dense(Arc::new(values))
    })
}

fn add_span(sums: &mut [u16], left: usize, right: usize, n: usize) {
    if left >= right {
        return;
    }
    let first = left / n;
    let last = (right - 1) / n;
    if first == last {
        sums[first] += (right - left) as u16;
    } else {
        sums[first] += (n - left % n) as u16;
        sums[last] += (right - last * n) as u16;
        for sum in &mut sums[first + 1..last] {
            *sum += n as u16;
        }
    }
}
