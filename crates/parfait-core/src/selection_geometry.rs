//! Bounded, cancellable selection geometry independent of the desktop UI.
use crate::MaskCoverage;
use std::sync::Arc;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SelectionAntialias {
    #[default]
    None,
    Weak,
    Medium,
    Strong,
}

/// Subpixel coverage is independently defined by 2×2, 4×4 or 8×8 samples.
/// None retains the former pixel-center/floor-ceil selection behavior.
pub fn geometric_selection_with_antialias_cancellable(
    dimensions: [u32; 2],
    geometry: GeometricSelection<'_>,
    antialias: SelectionAntialias,
    cancelled: impl Fn() -> bool,
) -> Option<MaskCoverage> {
    match antialias {
        SelectionAntialias::None => {
            geometric_selection_cancellable(dimensions, geometry, cancelled)
        }
        SelectionAntialias::Weak => {
            antialias::coverage(dimensions, geometry, 2, cancelled)
        }
        SelectionAntialias::Medium => {
            antialias::coverage(dimensions, geometry, 4, cancelled)
        }
        SelectionAntialias::Strong => {
            antialias::coverage(dimensions, geometry, 8, cancelled)
        }
    }
}

mod antialias;

#[derive(Clone, Copy, Debug)]
pub enum GeometricSelection<'a> {
    Rectangle { start: [f32; 2], end: [f32; 2] },
    Ellipse { start: [f32; 2], end: [f32; 2] },
    Polygon(&'a [[f32; 2]]),
}

impl GeometricSelection<'_> {
    /// Validating a drag never allocates a full-canvas mask.
    pub fn is_valid(self) -> bool {
        match self {
            Self::Rectangle { start, end } | Self::Ellipse { start, end } => {
                start.into_iter().chain(end).all(f32::is_finite)
                    && start.into_iter().zip(end).all(|(a, b)| {
                        (a + b).is_finite() && (a - b).is_finite()
                    })
            }
            Self::Polygon(points) => {
                (3..=4096).contains(&points.len())
                    && points.iter().flatten().all(|v| v.is_finite())
            }
        }
    }
    fn bounds(self) -> ([f32; 2], [f32; 2]) {
        match self {
            Self::Rectangle { start, end } | Self::Ellipse { start, end } => (
                [start[0].min(end[0]), start[1].min(end[1])],
                [start[0].max(end[0]), start[1].max(end[1])],
            ),
            Self::Polygon(points) => {
                let mut min = [f32::INFINITY; 2];
                let mut max = [f32::NEG_INFINITY; 2];
                for point in points {
                    for axis in 0..2 {
                        min[axis] = min[axis].min(point[axis]);
                        max[axis] = max[axis].max(point[axis]);
                    }
                }
                (min, max)
            }
        }
    }
}

/// Rectangle keeps the desktop's floor/ceil pixel bounds. Ellipse and polygon
/// use pixel centers, including the existing strict even-odd crossing rule.
/// Invalid dimensions/coordinates or cancellation return no partially built mask.
pub fn geometric_selection_cancellable(
    [width, height]: [u32; 2],
    geometry: GeometricSelection<'_>,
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
        && lo == [0, 0]
        && hi == [w, h]
    {
        return Some(MaskCoverage::Uniform(255));
    }
    let mut values = vec![0; w * h];
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let radius = [(max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5];
    let mut crossings = Vec::with_capacity(match geometry {
        GeometricSelection::Polygon(points) => points.len(),
        _ => 0,
    });
    for y in lo[1]..hi[1] {
        if cancelled() {
            return None;
        }
        let row = &mut values[y * w..(y + 1) * w];
        match geometry {
            GeometricSelection::Rectangle { .. } => row[lo[0]..hi[0]].fill(255),
            GeometricSelection::Ellipse { .. } => {
                if radius[0] > 0. && radius[1] > 0. {
                    let dy = (y as f32 + 0.5 - center[1]) / radius[1];
                    let inside = |x: usize| {
                        let dx = (x as f32 + 0.5 - center[0]) / radius[0];
                        dx * dx + dy * dy <= 1.
                    };
                    // A row is a single interval. Search using the original
                    // f32 predicate, avoiding square-root rounding changes.
                    let middle = center[0]
                        .floor()
                        .clamp(lo[0] as f32, (hi[0] - 1) as f32)
                        as usize;
                    if !inside(middle) {
                        continue;
                    }
                    let (mut low, mut high) = (lo[0], middle);
                    while low < high {
                        let x = low + (high - low) / 2;
                        if inside(x) {
                            high = x;
                        } else {
                            low = x + 1;
                        }
                    }
                    let left = low;
                    (low, high) = (middle + 1, hi[0]);
                    while low < high {
                        let x = low + (high - low) / 2;
                        if inside(x) {
                            low = x + 1;
                        } else {
                            high = x;
                        }
                    }
                    row[left..low].fill(255);
                }
            }
            GeometricSelection::Polygon(points) => {
                crossings.clear();
                let py = y as f32 + 0.5;
                let mut previous = points[points.len() - 1];
                for (index, current) in points.iter().enumerate() {
                    if index.is_multiple_of(256) && cancelled() {
                        return None;
                    }
                    if (current[1] > py) != (previous[1] > py) {
                        // Preserve the former point-in-polygon arithmetic order.
                        let x = (previous[0] - current[0]) * (py - current[1])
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
                    // The left crossing is included and the right excluded,
                    // matching `pixel_center.x < crossing` parity exactly.
                    let left = ((pair[0] - 0.5).ceil().clamp(0., width as f32)
                        as usize)
                        .max(lo[0]);
                    let right = ((pair[1] - 0.5).ceil().clamp(0., width as f32)
                        as usize)
                        .min(hi[0]);
                    if left < right {
                        row[left..right].fill(255);
                    }
                }
            }
        }
    }
    let mut full = true;
    let mut empty = true;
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

#[cfg(test)]
mod antialias_tests;
#[cfg(test)]
mod tests;
