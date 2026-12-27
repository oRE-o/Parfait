//! A small, pixel-aligned projection of the target stack for interactive placement.
//! The raster caches (including text and vector caches) and enabled masks must
//! sample exactly the same canvas coordinates as the incoming layer.
use crate::{Document, LayerKind, MaskCoverage, PixelClipboard};
use std::sync::Arc;

pub struct RasterPlacementPreview {
    stack: Document,
    columns: Vec<u32>,
    rows: Vec<u32>,
    canvas: [u32; 2],
}

fn centers(size: u32, count: u32) -> Vec<u32> {
    (0..count).map(|i| (2 * i + 1) * size / (2 * count)).collect()
}

impl RasterPlacementPreview {
    /// Prepare once per placement, using the same insertion point as import.
    /// Sampled RGBA and coverage buffers together use at most 50 MiB, even
    /// with masks on all 64 layers. No full-size destination is allocated.
    pub fn new(doc: &Document, [w, h]: [u32; 2]) -> Option<Self> {
        if w == 0
            || h == 0
            || w > doc.width
            || h > doc.height
            || w > 512
            || h > 320
            || doc.layer_insertion_reason().is_some()
            || doc.logical_pixel_bytes() + u64::from(doc.width * doc.height) * 4
                > 512 * 1024 * 1024
        {
            return None;
        }
        let columns = centers(doc.width, w);
        let rows = centers(doc.height, h);
        let indices = || {
            rows.iter().flat_map(|y| {
                columns.iter().map(move |x| (y * doc.width + x) as usize)
            })
        };
        let mut stack = doc.clone();
        stack.selection = None;
        stack.quick_mask = None;
        stack.width = w;
        stack.height = h;
        if [w, h] != [doc.width, doc.height] {
            for layer in &mut stack.layers {
                if layer.kind == LayerKind::Raster {
                    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
                    for i in indices() {
                        pixels
                            .extend_from_slice(&layer.pixels[i * 4..i * 4 + 4]);
                    }
                    layer.pixels = Arc::new(pixels);
                }
                if let Some(mask) = &mut layer.mask
                    && let MaskCoverage::Dense(values) = &mask.coverage
                {
                    mask.coverage = MaskCoverage::Dense(Arc::new(
                        indices().map(|i| values[i]).collect(),
                    ));
                }
            }
        }
        let count = stack.layers.len();
        stack.add_layer();
        if stack.layers.len() != count + 1 {
            return None;
        }
        stack.layers[stack.active].clipped = false;
        Some(Self { stack, columns, rows, canvas: [doc.width, doc.height] })
    }

    /// The sampled layer's edges are determined in canvas coordinates first.
    /// Rounding a scaled origin and then sampling the layer would shift pixels.
    pub fn composite(
        &self,
        source: &PixelClipboard,
        [w, h]: [u32; 2],
        [left, top]: [u32; 2],
        nearest: bool,
    ) -> Option<Vec<u8>> {
        if !source.validate()
            || w == 0
            || h == 0
            || w > source.width
            || h > source.height
            || w > self.canvas[0].saturating_sub(left)
            || h > self.canvas[1].saturating_sub(top)
        {
            return None;
        }
        let mut scene = self.stack.clone();
        let pixels = Arc::make_mut(&mut scene.layers[scene.active].pixels);
        for (&y, row) in self
            .rows
            .iter()
            .zip(pixels.chunks_exact_mut(self.columns.len() * 4))
        {
            if !(top..top + h).contains(&y) {
                continue;
            }
            for (&x, pixel) in self.columns.iter().zip(row.chunks_exact_mut(4))
            {
                if (left..left + w).contains(&x) {
                    pixel.copy_from_slice(&source.shrink_pixel(
                        [w, h],
                        [x - left, y - top],
                        nearest,
                    ));
                }
            }
        }
        Some(scene.composite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlendMode, LayerMask};

    fn pattern(width: u32, height: u32) -> PixelClipboard {
        PixelClipboard {
            width,
            height,
            origin: [0; 2],
            pixels: (0..width * height)
                .flat_map(|i| {
                    [(i * 23) as u8, (i * 73) as u8, 135, (i * 47) as u8]
                })
                .collect(),
        }
    }

    fn compare(
        doc: &Document,
        source: &PixelClipboard,
        preview: &RasterPlacementPreview,
        [w, h]: [u32; 2],
        origin: [u32; 2],
        nearest: bool,
    ) {
        let mut placed = doc.clone();
        let pixels = source.shrink_to(w, h, nearest).unwrap();
        assert!(placed.import_raster_layer_at(
            "New".into(),
            w,
            h,
            &pixels,
            origin
        ));
        let expected = placed.composite();
        let actual =
            preview.composite(source, [w, h], origin, nearest).unwrap();
        let [tw, th] = [preview.stack.width, preview.stack.height];
        assert_eq!(actual.len(), (tw * th * 4) as usize);
        for (i, pixel) in actual.chunks_exact(4).enumerate() {
            let x = (i as u32 % tw * 2 + 1) * doc.width / (2 * tw);
            let y = (i as u32 / tw * 2 + 1) * doc.height / (2 * th);
            let start = ((y * doc.width + x) * 4) as usize;
            assert_eq!(pixel, &expected[start..start + 4], "at {x},{y}");
        }
    }

    #[test]
    fn sampled_stack_matches_real_insert_with_clips_masks_and_folders() {
        let mut doc = Document::new_background(19, 13, true);
        let source = pattern(17, 11);
        doc.layers[1].pixels = Arc::new(pattern(19, 13).pixels);
        doc.add_layer();
        doc.layers[2].pixels = Arc::new([54, 25, 237, 166].repeat(19 * 13));
        doc.layers[2].clipped = true;
        doc.layers[2].blend_mode = BlendMode::Multiply;
        doc.add_layer();
        doc.layers[3].pixels = Arc::new([119, 55, 21, 102].repeat(19 * 13));
        doc.layers[3].blend_mode = BlendMode::Screen;
        doc.group_layers_in_folder(6, "Group".into()).unwrap();
        doc.layers[3].opacity = 0.79;
        doc.layers[3].mask = Some(LayerMask {
            enabled: true,
            coverage: MaskCoverage::Dense(Arc::new(
                (0..19 * 13).map(|i| (i * 13) as u8).collect(),
            )),
        });
        doc.active = 4;
        doc.selection = Some(MaskCoverage::Uniform(172));
        doc.save_selection_layer("Selection".into()).unwrap();
        for mode in [BlendMode::Normal, BlendMode::Through] {
            doc.layers[3].blend_mode = mode;
            for active in [1, 3, 4] {
                doc.active = active;
                let before = doc.clone();
                for size in [[19, 13], [7, 5], [1, 1]] {
                    let preview =
                        RasterPlacementPreview::new(&doc, size).unwrap();
                    for nearest in [false, true] {
                        compare(
                            &doc,
                            &source,
                            &preview,
                            [11, 8],
                            [3, 4],
                            nearest,
                        );
                        compare(
                            &doc,
                            &source,
                            &preview,
                            [17, 11],
                            [2, 2],
                            nearest,
                        );
                        compare(
                            &doc,
                            &source,
                            &preview,
                            [1, 1],
                            [0, 0],
                            nearest,
                        );
                    }
                }
                assert_eq!(doc, before);
            }
        }
    }

    #[test]
    fn reject_unbounded_or_invalid_projections() {
        let doc = Document::new(520, 321);
        for size in [[513, 320], [512, 321], [0, 1], [1, 0]] {
            assert!(RasterPlacementPreview::new(&doc, size).is_none());
        }
        let preview = RasterPlacementPreview::new(&doc, [512, 320]).unwrap();
        let source = pattern(3, 3);
        for (size, origin) in [
            ([0, 1], [0, 0]),
            ([4, 1], [0, 0]),
            ([1, 1], [u32::MAX, 0]),
            ([2, 3], [518, 319]),
        ] {
            assert!(preview.composite(&source, size, origin, false).is_none());
        }
    }

    #[test]
    #[ignore = "release CPU workload"]
    fn placement_timing_workload() {
        use std::{hint::black_box, time::Instant};
        assert!(!cfg!(debug_assertions), "Run with --release");
        let mut doc = Document::new(1600, 1000);
        for i in 1..6 {
            if i > 1 {
                doc.add_layer();
            }
            doc.layers[i].pixels = Arc::new(pattern(1600, 1000).pixels);
            doc.layers[i].opacity = 0.57;
        }
        doc.active = 2;
        doc.create_layer_mask(4, 143);
        let source = pattern(1024, 768);
        let start = Instant::now();
        let preview = RasterPlacementPreview::new(&doc, [512, 320]).unwrap();
        let setup = start.elapsed();
        compare(&doc, &source, &preview, [743, 557], [437, 327], false);
        let mut times = Vec::new();
        for i in 0..21 {
            let start = Instant::now();
            black_box(
                preview
                    .composite(&source, [743, 557], [437 + i, 327], false)
                    .unwrap(),
            );
            times.push(start.elapsed());
        }
        times.sort_unstable();
        eprintln!(
            "1600x1000, 6 layers, 512x320 preview: setup {setup:?}, 21 moves p50 {:?}, p95 {:?}",
            times[10], times[19]
        );
    }
}
