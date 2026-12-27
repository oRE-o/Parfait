//! Pixel-only image insertion. File decoding stays outside the reusable core.
use crate::{Document, PixelClipboard};
use std::sync::Arc;

impl Document {
    /// Create an unbound image document, retaining its alpha over hidden paper.
    pub fn from_rgba_image(
        name: String,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Option<Self> {
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || pixels.len() != width as usize * height as usize * 4
        {
            return None;
        }
        let mut document = Self::new_background(width, height, true);
        document.name = name.clone();
        document.layers[0].visible = false;
        document.layers[0].locked = true;
        document.layers[1].name = name;
        document.layers[1].pixels = Arc::new(pixels);
        Some(document)
    }

    /// Insert an unscaled, centered RGBA image above the active layer.
    /// Oversized images are rejected rather than silently cropped.
    pub fn import_raster_layer(
        &mut self,
        name: String,
        width: u32,
        height: u32,
        pixels: &[u8],
    ) -> bool {
        let origin = [
            self.width.saturating_sub(width) / 2,
            self.height.saturating_sub(height) / 2,
        ];
        self.import_raster_layer_at(name, width, height, pixels, origin)
    }

    /// Insert an entire image at a canvas pixel. Reject clipping before touching the layer stack.
    pub fn import_raster_layer_at(
        &mut self,
        name: String,
        width: u32,
        height: u32,
        pixels: &[u8],
        [x, y]: [u32; 2],
    ) -> bool {
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || width > self.width.saturating_sub(x)
            || height > self.height.saturating_sub(y)
            || pixels.len() != width as usize * height as usize * 4
        {
            return false;
        }
        let count = self.layers.len();
        self.add_layer();
        if self.layers.len() != count + 1 {
            return false;
        }
        let layer = &mut self.layers[self.active];
        layer.name = name;
        layer.clipped = false;
        let destination = Arc::get_mut(&mut layer.pixels).unwrap();
        let left = x as usize;
        let top = y as usize;
        let stride = self.width as usize * 4;
        for y in 0..height as usize {
            let start = (top + y) * stride + left * 4;
            let source = y * width as usize * 4;
            destination[start..start + width as usize * 4]
                .copy_from_slice(&pixels[source..source + width as usize * 4]);
        }
        true
    }
}

impl PixelClipboard {
    /// Shrink straight RGBA without cropping or allocating an intermediate canvas.
    /// Area weights use integer units of 1/destination_dimension source pixels.
    pub fn shrink_to(
        &self,
        width: u32,
        height: u32,
        nearest: bool,
    ) -> Option<Vec<u8>> {
        self.shrink_samples([width, height], [width, height], nearest)
    }

    /// Sample pixel centers from the final reduced image, with the exact same
    /// integer weights as shrink_to. No full-size intermediate is required.
    pub fn shrink_samples(
        &self,
        [width, height]: [u32; 2],
        [tw, th]: [u32; 2],
        nearest: bool,
    ) -> Option<Vec<u8>> {
        if !self.validate()
            || tw == 0
            || th == 0
            || tw > width
            || th > height
            || width > self.width
            || height > self.height
        {
            return None;
        }
        let mut pixels = Vec::with_capacity((tw * th * 4) as usize);
        let area = u64::from(self.width * self.height);
        for row in 0..th {
            let y = (2 * row + 1) * height / (2 * th);
            let top = y * self.height;
            let bottom = top + self.height;
            for column in 0..tw {
                let x = (2 * column + 1) * width / (2 * tw);
                let left = x * self.width;
                let right = left + self.width;
                if nearest {
                    let sx = (left + right) / (2 * width);
                    let sy = (top + bottom) / (2 * height);
                    let i = ((sy * self.width + sx) * 4) as usize;
                    pixels.extend_from_slice(&self.pixels[i..i + 4]);
                    continue;
                }
                let mut sum = [0u64; 4];
                for sy in top / height..bottom.div_ceil(height) {
                    let h =
                        bottom.min((sy + 1) * height) - top.max(sy * height);
                    for sx in left / width..right.div_ceil(width) {
                        let w =
                            right.min((sx + 1) * width) - left.max(sx * width);
                        let i = ((sy * self.width + sx) * 4) as usize;
                        let weight =
                            u64::from(h * w) * u64::from(self.pixels[i + 3]);
                        for (total, &byte) in
                            sum[..3].iter_mut().zip(&self.pixels[i..i + 3])
                        {
                            *total += weight * u64::from(byte);
                        }
                        sum[3] += weight;
                    }
                }
                let a = sum[3];
                if a == 0 {
                    pixels.extend_from_slice(&[0; 4]);
                } else {
                    pixels.extend(
                        sum[..3]
                            .iter()
                            .map(|channel| ((channel + a / 2) / a) as u8),
                    );
                    pixels.push(((a + area / 2) / area) as u8);
                }
            }
        }
        Some(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_document_preserves_alpha_without_allocating_paper_pixels() {
        let pixels = vec![40, 80, 120, 128, 0, 0, 0, 0];
        let doc =
            Document::from_rgba_image("Image".into(), 2, 1, pixels.clone())
                .unwrap();
        assert!(doc.validate());
        assert_eq!(*doc.layers[1].pixels, pixels);
        assert!(doc.layers[0].pixels.is_empty());
        assert!(!doc.layers[0].visible);
        assert_eq!(doc.logical_pixel_bytes(), 8);
        assert_eq!(doc.composite_for_export(), pixels);
        assert!(
            Document::from_rgba_image("Bad".into(), 0, 1, vec![]).is_none()
        );
        assert!(
            Document::from_rgba_image("Bad".into(), 4097, 1, vec![]).is_none()
        );
        assert!(
            Document::from_rgba_image("Bad".into(), 1, 1, vec![0; 3]).is_none()
        );
    }
    #[test]
    fn insertion_centers_exact_rgba_and_preserves_existing_pixels() {
        let mut doc = Document::new(6, 4);
        let before = doc.clone();
        let pixels = [90, 60, 30, 128].repeat(4);
        assert!(doc.import_raster_layer("Imported".into(), 2, 2, &pixels));
        assert!(doc.validate());
        assert_eq!(&doc.layers[..2], &before.layers);
        let layer = &doc.layers[doc.active];
        assert_eq!(layer.name, "Imported");
        for y in 0..4 {
            for x in 0..6 {
                let at = (y * 6 + x) * 4;
                let expected = if (2..4).contains(&x) && (1..3).contains(&y) {
                    [90, 60, 30, 128]
                } else {
                    [0; 4]
                };
                assert_eq!(layer.pixels[at..at + 4], expected);
            }
        }
    }
    #[test]
    fn placed_layer_rejects_overflow_and_keeps_transparent_margins() {
        let mut doc = Document::new(5, 4);
        let before = doc.clone();
        let pixels = [1, 2, 3, 108, 9, 8, 7, 0];
        for origin in [[u32::MAX, 0], [0, u32::MAX], [4, 2], [3, 4]] {
            assert!(!doc.import_raster_layer_at(
                "bad".into(),
                2,
                1,
                &pixels,
                origin
            ));
            assert_eq!(doc, before);
        }
        assert!(doc.import_raster_layer_at(
            "edge".into(),
            2,
            1,
            &pixels,
            [3, 3]
        ));
        let layer = &doc.layers[doc.active];
        assert_eq!(&layer.pixels[72..], pixels);
        assert!(layer.pixels[..72].iter().all(|p| *p == 0));
    }

    #[test]
    fn preview_samples_match_final_pixels_in_both_modes() {
        let clip = PixelClipboard {
            width: 17,
            height: 11,
            origin: [0; 2],
            pixels: (0..17 * 11 * 4).map(|i| (i * 23) as u8).collect(),
        };
        for nearest in [false, true] {
            let reduced = clip.shrink_to(9, 7, nearest).unwrap();
            let preview = clip.shrink_samples([9, 7], [4, 3], nearest).unwrap();
            for (i, pixel) in preview.chunks_exact(4).enumerate() {
                let x = [1, 3, 5, 7][i % 4];
                let y = [1, 3, 5][i / 4];
                let offset = (y * 9 + x) * 4;
                assert_eq!(pixel, &reduced[offset..offset + 4]);
            }
        }
        assert!(clip.shrink_samples([9, 7], [10, 3], false).is_none());
        assert!(clip.shrink_samples([0, 7], [0, 3], false).is_none());
    }

    #[test]
    fn invalid_oversized_and_locked_folder_insertions_are_atomic() {
        let mut doc = Document::new(4, 4);
        for (w, h, pixels) in
            [(5, 1, vec![0; 20]), (1, 0, vec![]), (2, 2, vec![0; 15])]
        {
            let before = doc.clone();
            assert!(!doc.import_raster_layer("Bad".into(), w, h, &pixels));
            assert_eq!(doc, before);
        }
        doc.create_layer_folder("Locked".into());
        doc.layers[doc.active].locked = true;
        let before = doc.clone();
        assert!(!doc.import_raster_layer("Bad".into(), 1, 1, &[0; 4]));
        assert_eq!(doc, before);
    }
}
