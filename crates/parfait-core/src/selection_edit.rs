//! Local coverage edits. Artwork and layer masks are never changed.
use crate::{Document, MaskCoverage};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionShape {
    Square,
    Round,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionEdit {
    Expand { radius: u32, shape: SelectionShape },
    Shrink { radius: u32, shape: SelectionShape, preserve_edges: bool },
    Feather { radius: u32 },
}
impl SelectionEdit {
    fn radius(self) -> u32 {
        match self {
            Self::Expand { radius, .. }
            | Self::Shrink { radius, .. }
            | Self::Feather { radius } => radius,
        }
    }
}
impl Document {
    pub fn selection_edit_reason(
        &self,
        edit: SelectionEdit,
    ) -> Option<&'static str> {
        if !self.validate() {
            return Some("이미지 데이터가 유효하지 않습니다.");
        }
        if self.selection.is_none() {
            return Some("먼저 선택 범위를 만들어 주세요.");
        }
        (!(1..=256).contains(&edit.radius()))
            .then_some("반경은 1~256 px이어야 합니다.")
    }
    pub fn edit_selection_cancellable(
        &mut self,
        edit: SelectionEdit,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        if self.selection_edit_reason(edit).is_some() || cancelled() {
            return false;
        }
        let Some(coverage) = self
            .selection
            .as_ref()
            .unwrap()
            .edited_cancellable([self.width, self.height], edit, cancelled)
        else {
            return false;
        };
        self.set_selection(Some(coverage))
    }
}

impl MaskCoverage {
    /// Edit a standalone region without cloning or changing artwork/selection.
    /// Uniform zero remains an empty mask, distinct from no selection constraint.
    pub fn edited_cancellable(
        &self,
        [width, height]: [u32; 2],
        edit: SelectionEdit,
        cancelled: impl Fn() -> bool,
    ) -> Option<Self> {
        if !(1..=4096).contains(&width)
            || !(1..=4096).contains(&height)
            || !(1..=256).contains(&edit.radius())
            || matches!(self, Self::Dense(values) if values.len() != width as usize * height as usize)
            || cancelled()
        {
            return None;
        }
        let source = self;
        let (w, h) = (width as usize, height as usize);
        let radius = edit.radius() as usize;
        let shrink = matches!(edit, SelectionEdit::Shrink { .. });
        let preserve = !matches!(
            edit,
            SelectionEdit::Shrink { preserve_edges: false, .. }
        );
        if let MaskCoverage::Uniform(value) = source
            && (*value == 0 || !shrink || preserve)
        {
            return Some(source.clone());
        }
        let values = (|| -> Option<Vec<u8>> {
            Some(match edit {
                SelectionEdit::Feather { .. } => {
                    let mut values: Vec<_> =
                        (0..w * h).map(|i| source.value(i)).collect();
                    // Three running-sum box kernels with total support == radius.
                    // Edge extension preserves a selection touching the canvas edge.
                    for r in [radius / 3, (radius + 1) / 3, radius.div_ceil(3)]
                    {
                        if r == 0 {
                            continue;
                        }
                        values = box_pass(&values, w, h, r, false, &cancelled)?;
                        values = box_pass(&values, w, h, r, true, &cancelled)?;
                    }
                    values
                }
                SelectionEdit::Expand {
                    shape: SelectionShape::Round, ..
                }
                | SelectionEdit::Shrink {
                    shape: SelectionShape::Round, ..
                } => {
                    let mut levels = [false; 256];
                    for y in 0..h {
                        if cancelled() {
                            return None;
                        }
                        for x in 0..w {
                            levels[source.value(y * w + x) as usize] = true;
                        }
                    }
                    let levels: Vec<_> = levels
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &has)| has.then_some(i as u8))
                        .collect();
                    if levels.len() <= 2 {
                        round_two_levels(
                            source,
                            (w, h),
                            radius,
                            shrink,
                            preserve,
                            &levels,
                            &cancelled,
                        )?
                    } else {
                        round_gray(
                            source, w, h, radius, shrink, preserve, &cancelled,
                        )?
                    }
                }
                _ => {
                    let mut horizontal = vec![0; w * h];
                    let mut values = vec![0; w * h];
                    for y in 0..h {
                        if cancelled() {
                            return None;
                        }
                        extrema(
                            w,
                            radius,
                            shrink,
                            preserve,
                            |x| source.value(y * w + x),
                            |x, v| horizontal[y * w + x] = v,
                        );
                    }
                    for x in 0..w {
                        if cancelled() {
                            return None;
                        }
                        extrema(
                            h,
                            radius,
                            shrink,
                            preserve,
                            |y| horizontal[y * w + x],
                            |y, v| values[y * w + x] = v,
                        );
                    }
                    values
                }
            })
        })();
        let values = values?;
        if cancelled() {
            return None;
        }
        let first = values[0];
        let coverage = if values.iter().all(|v| *v == first) {
            MaskCoverage::Uniform(first)
        } else {
            MaskCoverage::Dense(Arc::new(values))
        };
        Some(coverage)
    }
}

fn extrema(
    n: usize,
    r: usize,
    min: bool,
    preserve: bool,
    get: impl Fn(usize) -> u8,
    mut put: impl FnMut(usize, u8),
) {
    let mut queue = VecDeque::new();
    let mut next = 0;
    for i in 0..n {
        let end = i.saturating_add(r).min(n - 1);
        while next <= end {
            let value = get(next);
            while queue.back().is_some_and(|&j| {
                if min { get(j) >= value } else { get(j) <= value }
            }) {
                queue.pop_back();
            }
            queue.push_back(next);
            next += 1;
        }
        let start = i.saturating_sub(r);
        while queue.front().is_some_and(|&j| j < start) {
            queue.pop_front();
        }
        put(
            i,
            if min && !preserve && (i < r || i + r >= n) {
                0
            } else {
                get(*queue.front().unwrap())
            },
        );
    }
}
fn box_pass(
    source: &[u8],
    w: usize,
    h: usize,
    r: usize,
    vertical: bool,
    cancelled: &impl Fn() -> bool,
) -> Option<Vec<u8>> {
    let mut out = vec![0; w * h];
    let (lines, length) = if vertical { (w, h) } else { (h, w) };
    for line in 0..lines {
        if cancelled() {
            return None;
        }
        let index =
            |i: usize| if vertical { i * w + line } else { line * w + i };
        let sample = |i: isize| {
            u32::from(source[index(i.clamp(0, length as isize - 1) as usize)])
        };
        let mut sum: u32 = (-(r as isize)..=r as isize).map(sample).sum();
        let divisor = (r * 2 + 1) as u32;
        for i in 0..length {
            out[index(i)] = ((sum + divisor / 2) / divisor) as u8;
            sum = sum - sample(i as isize - r as isize)
                + sample(i as isize + r as isize + 1);
        }
    }
    Some(out)
}
fn round_gray(
    source: &MaskCoverage,
    w: usize,
    h: usize,
    r: usize,
    min: bool,
    preserve: bool,
    cancelled: &impl Fn() -> bool,
) -> Option<Vec<u8>> {
    let mut out = vec![if min { 255 } else { 0 }; w * h];
    for dy in -(r as isize)..=r as isize {
        let span = ((r * r) as f64 - (dy * dy) as f64).sqrt().floor() as usize;
        for y in 0..h {
            if cancelled() {
                return None;
            }
            let sy = y as isize + dy;
            if !(0..h as isize).contains(&sy) {
                if min && !preserve {
                    out[y * w..(y + 1) * w].fill(0);
                }
                continue;
            }
            extrema(
                w,
                span,
                min,
                preserve,
                |x| source.value(sy as usize * w + x),
                |x, v| {
                    let current = &mut out[y * w + x];
                    *current =
                        if min { (*current).min(v) } else { (*current).max(v) };
                },
            );
        }
    }
    Some(out)
}
// Exact squared Euclidean distance transform for the common hard selection.
// Horizontal nearest seeds, then lower envelopes of vertical parabolas: O(w*h).
fn round_two_levels(
    source: &MaskCoverage,
    dimensions: (usize, usize),
    r: usize,
    min: bool,
    preserve: bool,
    levels: &[u8],
    cancelled: &impl Fn() -> bool,
) -> Option<Vec<u8>> {
    let (w, h) = dimensions;
    let low = levels[0];
    let high = *levels.last().unwrap();
    let seed = if min { low } else { high };
    let other = if min { high } else { low };
    let infinity = 100_000_000_u32;
    let mut distance = vec![infinity; w * h];
    for y in 0..h {
        if cancelled() {
            return None;
        }
        let mut last = None;
        for x in 0..w {
            if source.value(y * w + x) == seed {
                last = Some(x);
            }
            if let Some(last) = last {
                distance[y * w + x] = ((x - last) * (x - last)) as u32;
            }
        }
        last = None;
        for x in (0..w).rev() {
            if source.value(y * w + x) == seed {
                last = Some(x);
            }
            if let Some(last) = last {
                distance[y * w + x] =
                    distance[y * w + x].min(((last - x) * (last - x)) as u32);
            }
        }
    }
    let mut sites = vec![0; h];
    let mut cuts = vec![0.; h + 1];
    let mut out = vec![other; w * h];
    for x in 0..w {
        if cancelled() {
            return None;
        }
        let mut k = 0;
        cuts[0] = f64::NEG_INFINITY;
        cuts[1] = f64::INFINITY;
        sites[0] = 0;
        for q in 1..h {
            let cross = |p: usize| {
                (f64::from(distance[q * w + x]) + (q * q) as f64
                    - f64::from(distance[p * w + x])
                    - (p * p) as f64)
                    / (2. * (q - p) as f64)
            };
            let mut cut = cross(sites[k]);
            while cut <= cuts[k] {
                k -= 1;
                cut = cross(sites[k]);
            }
            k += 1;
            sites[k] = q;
            cuts[k] = cut;
            cuts[k + 1] = f64::INFINITY;
        }
        k = 0;
        for y in 0..h {
            while cuts[k + 1] < y as f64 {
                k += 1;
            }
            let delta = y.abs_diff(sites[k]);
            let d = distance[sites[k] * w + x] + (delta * delta) as u32;
            let edge = (x + 1).min(w - x).min(y + 1).min(h - y);
            out[y * w + x] = if min && !preserve && edge <= r {
                0
            } else if d <= (r * r) as u32 {
                seed
            } else {
                other
            };
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
