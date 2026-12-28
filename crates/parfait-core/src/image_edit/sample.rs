//! Read one raster layer off-thread without copying a document or a full crop.
use crate::{
    Document, LayerKind, MaskCoverage, PixelRect, layer_mask::masked_alpha,
};
use std::sync::Arc;

pub struct LayerSample {
    width: u32,
    height: u32,
    pixels: Arc<Vec<u8>>,
    mask: Option<MaskCoverage>,
    selection: Option<MaskCoverage>,
}

impl Document {
    /// Mirror Copy's source semantics. Mask and selection affect coverage,
    /// visibility, blend mode, clipping and display opacity do not.
    pub fn sample_layer(&self, index: usize) -> Option<LayerSample> {
        let layer = self.layers.get(index)?;
        if layer.kind != LayerKind::Raster
            || !(1..=4096).contains(&self.width)
            || !(1..=4096).contains(&self.height)
        {
            return None;
        }
        let size = (self.width * self.height) as usize;
        let mask =
            layer.mask.as_ref().filter(|m| m.enabled).map(|m| &m.coverage);
        if layer.pixels.len() != size * 4
            || mask
                .into_iter()
                .chain(&self.selection)
                .any(|m| matches!(m, MaskCoverage::Dense(v) if v.len() != size))
        {
            return None;
        }
        Some(LayerSample {
            width: self.width,
            height: self.height,
            pixels: layer.pixels.clone(),
            mask: mask.cloned(),
            selection: self.selection.clone(),
        })
    }
}

impl LayerSample {
    fn alpha(&self, i: usize) -> u8 {
        let a = self.pixels[4 * i + 3];
        self.mask.as_ref().map_or(a, |m| masked_alpha(a, m.value(i)))
    }

    /// Preserve intentional margins in a selection, otherwise trim empty ink.
    /// Empty selections never fall back to sampling unrelated art.
    pub fn bounds(&self, cancelled: impl Fn() -> bool) -> Option<PixelRect> {
        let (w, h) = (self.width, self.height);
        if let Some(MaskCoverage::Uniform(a)) = self.selection.as_ref() {
            return (*a > 0 && !cancelled()).then_some(PixelRect {
                x0: 0,
                y0: 0,
                x1: w,
                y1: h,
            });
        }
        let mut rect = PixelRect { x0: w, y0: h, x1: 0, y1: 0 };
        for y in 0..h {
            if cancelled() {
                return None;
            }
            let inside = |x: &u32| {
                let i = (w * y + x) as usize;
                self.selection
                    .as_ref()
                    .map_or_else(|| self.alpha(i), |s| s.value(i))
                    > 0
            };
            if let Some(left) = (0..w).find(inside) {
                let right = (left..w).rfind(inside).unwrap();
                rect.x0 = rect.x0.min(left);
                rect.x1 = rect.x1.max(right + 1);
                rect.y0 = rect.y0.min(y);
                rect.y1 = y + 1;
            }
        }
        (rect.x0 < rect.x1).then_some(rect)
    }

    /// Straight RGBA at canvas coordinates, transparent outside the canvas.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0; 4];
        }
        let i = (self.width * y + x) as usize;
        let a = self.alpha(i);
        let a =
            self.selection.as_ref().map_or(a, |s| masked_alpha(a, s.value(i)));
        [self.pixels[4 * i], self.pixels[4 * i + 1], self.pixels[4 * i + 2], a]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_keeps_copy_coverage_and_shared_pixels_without_referencing_other_layers()
     {
        let mut doc = Document::new(4, 2);
        let values = Arc::make_mut(&mut doc.layers[1].pixels);
        values[4..12].copy_from_slice(&[1, 2, 3, 128, 4, 5, 6, 254]);
        assert!(doc.create_layer_mask(1, 128));
        doc.layers[1].opacity = 0.1;
        doc.selection = Some(MaskCoverage::Dense(Arc::new(vec![
            0, 128, 0, 255, 0, 0, 0, 0,
        ])));
        let s = doc.sample_layer(1).unwrap();
        assert!(Arc::ptr_eq(&s.pixels, &doc.layers[1].pixels));
        assert_eq!(
            s.bounds(|| false),
            Some(PixelRect { x0: 1, x1: 4, y0: 0, y1: 1 })
        );
        assert!(s.bounds(|| true).is_none());
        let clip = doc.copy_layer_pixels(1).unwrap();
        assert_eq!(
            clip.pixels,
            (1..4).flat_map(|x| s.pixel(x, 0)).collect::<Vec<_>>()
        );
        doc.selection = None;
        doc.layers[1].mask.as_mut().unwrap().enabled = false;
        assert_eq!(doc.sample_layer(1).unwrap().pixel(1, 0), [1, 2, 3, 128]);
        Arc::make_mut(&mut doc.layers[1].pixels).fill(0);
        assert_eq!(s.pixel(1, 0), [1, 2, 3, 32]);
        assert_eq!(s.pixel(4, 0), [0; 4]);
        assert!(doc.sample_layer(1).unwrap().bounds(|| false).is_none());
        doc.selection = Some(MaskCoverage::Dense(Arc::new(vec![0])));
        assert!(doc.sample_layer(1).is_none());
    }
}
