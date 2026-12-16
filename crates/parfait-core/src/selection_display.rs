//! Bounded, read-only selection samples for a viewport overlay. Not artwork.
use crate::{MaskCoverage, PixelRect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionDisplayGrid {
    dimensions: [u32; 2],
    bounds: PixelRect,
    step: u32,
    size: [u32; 2],
}
impl SelectionDisplayGrid {
    /// Preserve every source pixel when it fits. Otherwise use power-of-two
    /// cells, retaining their maximum so a thin, faint selection does not vanish.
    pub fn new(
        dimensions: [u32; 2],
        bounds: PixelRect,
        max_texels: u32,
    ) -> Option<Self> {
        if !dimensions.into_iter().all(|v| (1..=4096).contains(&v))
            || !(1..=1_048_576).contains(&max_texels)
            || bounds.x0 >= bounds.x1
            || bounds.y0 >= bounds.y1
            || bounds.x1 > dimensions[0]
            || bounds.y1 > dimensions[1]
        {
            return None;
        }
        let mut step = 1;
        loop {
            let size = [
                (bounds.x1 - bounds.x0).div_ceil(step),
                (bounds.y1 - bounds.y0).div_ceil(step),
            ];
            if size[0] * size[1] <= max_texels {
                return Some(Self { dimensions, bounds, step, size });
            }
            step *= 2;
        }
    }
    pub fn bounds(self) -> PixelRect {
        self.bounds
    }
    pub fn step(self) -> u32 {
        self.step
    }
    pub fn size(self) -> [u32; 2] {
        self.size
    }
    pub fn full_patch(self) -> PixelRect {
        PixelRect { x0: 0, y0: 0, x1: self.size[0], y1: self.size[1] }
    }
    /// Image-cell rectangle covering a changed source rectangle, clipped to view.
    pub fn patch(self, damage: PixelRect) -> Option<PixelRect> {
        let x0 = damage.x0.max(self.bounds.x0);
        let y0 = damage.y0.max(self.bounds.y0);
        let x1 = damage.x1.min(self.bounds.x1);
        let y1 = damage.y1.min(self.bounds.y1);
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        Some(PixelRect {
            x0: (x0 - self.bounds.x0) / self.step,
            y0: (y0 - self.bounds.y0) / self.step,
            x1: (x1 - self.bounds.x0).div_ceil(self.step),
            y1: (y1 - self.bounds.y0).div_ceil(self.step),
        })
    }
    /// Visit row-major cells with no intermediate image allocation. Cancellation
    /// may leave a caller's temporary output incomplete; discard it on false.
    pub fn visit(
        self,
        coverage: &MaskCoverage,
        patch: PixelRect,
        cancelled: impl Fn() -> bool,
        mut sample: impl FnMut(u8),
    ) -> bool {
        if patch.x0 >= patch.x1
            || patch.y0 >= patch.y1
            || patch.x1 > self.size[0]
            || patch.y1 > self.size[1]
            || matches!(coverage,MaskCoverage::Dense(v) if v.len()!=self.dimensions[0] as usize*self.dimensions[1] as usize)
            || cancelled()
        {
            return false;
        }
        for y in patch.y0..patch.y1 {
            if cancelled() {
                return false;
            }
            for x in patch.x0..patch.x1 {
                let value = match coverage {
                    MaskCoverage::Uniform(v) => *v,
                    MaskCoverage::Dense(values) => {
                        let first = [
                            self.bounds.x0 + x * self.step,
                            self.bounds.y0 + y * self.step,
                        ];
                        let last = [
                            (first[0] + self.step).min(self.bounds.x1),
                            (first[1] + self.step).min(self.bounds.y1),
                        ];
                        let mut maximum = 0;
                        'cell: for sy in first[1]..last[1] {
                            if self.step > 32
                                && sy.is_multiple_of(32)
                                && cancelled()
                            {
                                return false;
                            }
                            let row = sy as usize * self.dimensions[0] as usize;
                            for sx in first[0]..last[0] {
                                maximum =
                                    maximum.max(values[row + sx as usize]);
                                if maximum == 255 {
                                    break 'cell;
                                }
                            }
                        }
                        maximum
                    }
                };
                sample(value);
            }
        }
        !cancelled()
    }
}

#[cfg(test)]
mod tests;
