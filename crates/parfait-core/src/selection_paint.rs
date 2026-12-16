//! Selection-only round strokes. No artwork, mask or layer permission is involved.
use crate::{
    Brush, Document, MaskCoverage, PixelRect, Point, SelectionAntialias,
    SelectionMode, brush::Dab,
};
use std::sync::Arc;

pub(crate) struct SelectionPaint {
    dimensions: [u32; 2],
    baseline: Option<MaskCoverage>,
    union: MaskCoverage,
    mode: SelectionMode,
    antialias: SelectionAntialias,
    started: bool,
}

// Allocate on the first actual change, then keep the Vec uniquely borrowed for
// the whole dab. Empty erasing and zero-strength input preserve None and Redo.
enum Destination<'a> {
    Shared(&'a mut Option<MaskCoverage>),
    Unique(&'a mut Vec<u8>),
}
impl<'a> Destination<'a> {
    fn value(&self, i: usize) -> u8 {
        match self {
            Self::Shared(value) => value.as_ref().map_or(0, |v| v.value(i)),
            Self::Unique(value) => value[i],
        }
    }
    fn write(self, i: usize, value: u8, count: usize) -> (Self, bool) {
        if self.value(i) == value {
            return (self, false);
        }
        let values = match self {
            Self::Shared(coverage) => {
                let coverage = coverage.get_or_insert(MaskCoverage::Uniform(0));
                if let MaskCoverage::Uniform(initial) = coverage {
                    *coverage =
                        MaskCoverage::Dense(Arc::new(vec![*initial; count]));
                }
                let MaskCoverage::Dense(values) = coverage else {
                    unreachable!()
                };
                Arc::make_mut(values)
            }
            Self::Unique(values) => values,
        };
        values[i] = value;
        (Self::Unique(values), true)
    }
}
impl SelectionPaint {
    pub fn new(
        doc: &Document,
        mode: SelectionMode,
        antialias: SelectionAntialias,
    ) -> Self {
        let mode =
            if doc.selection.is_none() && mode == SelectionMode::Intersect {
                SelectionMode::Replace
            } else {
                mode
            };
        Self {
            dimensions: [doc.width, doc.height],
            baseline: doc.selection.clone(),
            union: MaskCoverage::Uniform(0),
            mode,
            antialias,
            started: false,
        }
    }
    pub fn capacity_bytes(&self) -> usize {
        match &self.union {
            MaskCoverage::Uniform(_) => 0,
            MaskCoverage::Dense(v) => v.capacity(),
        }
    }
    pub fn finish(self, doc: &mut Document) {
        if !self.started || self.dimensions != [doc.width, doc.height] {
            return;
        }
        let count = doc.width as usize * doc.height as usize;
        if let (Some(before), Some(after)) = (&self.baseline, &doc.selection)
            && (0..count).all(|i| before.value(i) == after.value(i))
        {
            doc.selection = self.baseline;
            return;
        }
        if let Some(MaskCoverage::Dense(values)) = &doc.selection {
            let first = values[0];
            if values.iter().all(|v| *v == first) {
                doc.selection = Some(MaskCoverage::Uniform(first));
                doc.touch();
            }
        }
    }
    pub fn stamp(
        &mut self,
        doc: &mut Document,
        brush: &Brush,
        point: Point,
    ) -> Option<PixelRect> {
        if self.dimensions != [doc.width, doc.height] {
            return None;
        }
        let dab = Dab::new_selection(doc, brush, point)?;
        if !dab.has_strength(brush) {
            return None;
        }
        let maximum =
            (dab.opacity_limit(brush) * brush.flow * 255.).round() as u8;
        if maximum == 0 {
            return None;
        }
        let count = doc.width as usize * doc.height as usize;
        let radius = dab.radius;
        let n = match self.antialias {
            SelectionAntialias::None => 1,
            SelectionAntialias::Weak => 2,
            SelectionAntialias::Medium => 4,
            SelectionAntialias::Strong => 8,
        };
        let mut changed = false;
        let mut cleared_canvas = false;
        let alpha = |x, y| {
            (coverage(x, y, point, radius, n)
                * dab.opacity_limit(brush)
                * brush.flow
                * 255.)
                .round() as u8
        };
        if !self.started {
            if !(dab.bounds.y0..dab.bounds.y1).any(|y| {
                (dab.bounds.x0..dab.bounds.x1).any(|x| alpha(x, y) > 0)
            }) {
                return None;
            }
            self.started = true;
            if matches!(
                self.mode,
                SelectionMode::Replace | SelectionMode::Intersect
            ) {
                cleared_canvas = !matches!(
                    doc.selection,
                    None | Some(MaskCoverage::Uniform(0))
                );
                changed =
                    !matches!(doc.selection, Some(MaskCoverage::Uniform(0)));
                doc.selection = Some(MaskCoverage::Uniform(0));
            }
        }
        // The stroke union has no other owner and allocates at most one byte/pixel.
        let mut union =
            Some(std::mem::replace(&mut self.union, MaskCoverage::Uniform(0)));
        let mut union_destination = Destination::Shared(&mut union);
        // Clear Replace/Intersect only after the first nonzero sample. This keeps
        // invalid/off-canvas/zero-strength strokes entirely unchanged.
        let mut destination = Destination::Shared(&mut doc.selection);
        for y in dab.bounds.y0..dab.bounds.y1 {
            for x in dab.bounds.x0..dab.bounds.x1 {
                let i = (y * doc.width + x) as usize;
                let previous = union_destination.value(i);
                // Coverage cannot exceed this dab's pressure/opacity cap. The
                // union already contains these pixels, so no geometry or AA
                // samples can change them. Recompute the cap for every dab.
                if previous >= maximum {
                    continue;
                }
                let alpha = alpha(x, y);
                if alpha == 0 {
                    continue;
                }
                if alpha <= previous {
                    continue;
                }
                union_destination = union_destination.write(i, alpha, count).0;
                let value = self.mode.combine(
                    self.baseline.as_ref().map_or(0, |v| v.value(i)),
                    alpha,
                );
                // Move the enum through write without reborrowing its Vec per pixel.
                let (next, written) = destination.write(i, value, count);
                destination = next;
                changed |= written;
            }
        }
        self.union = union.unwrap();
        if !changed {
            return None;
        }
        doc.touch();
        Some(if cleared_canvas {
            PixelRect { x0: 0, y0: 0, x1: doc.width, y1: doc.height }
        } else {
            dab.bounds
        })
    }
}

fn coverage(x: u32, y: u32, point: Point, radius: f32, samples: usize) -> f32 {
    // A 1px non-antialiased tip always covers the containing pixel, even when
    // input lands on a pixel corner. Otherwise small-pressure strokes vanish.
    if samples == 1 && radius <= 0.5 {
        return f32::from(
            x as f32 == point.x.floor() && y as f32 == point.y.floor(),
        );
    }
    let dx = x as f32 + 0.5 - point.x;
    let dy = y as f32 + 0.5 - point.y;
    let radius2 = radius * radius;
    if samples == 1 {
        return f32::from(dx * dx + dy * dy < radius2);
    }
    if (dx.abs() + 0.5).powi(2) + (dy.abs() + 0.5).powi(2) <= radius2 {
        return 1.;
    }
    if (dx.abs() - 0.5).max(0.).powi(2) + (dy.abs() - 0.5).max(0.).powi(2)
        >= radius2
    {
        return 0.;
    }
    let mut inside = 0;
    for sy in 0..samples {
        for sx in 0..samples {
            let px = dx + (sx as f32 + 0.5) / samples as f32 - 0.5;
            let py = dy + (sy as f32 + 0.5) / samples as f32 - 0.5;
            inside += usize::from(px * px + py * py < radius2);
        }
    }
    inside as f32 / (samples * samples) as f32
}

#[cfg(test)]
mod tests;
