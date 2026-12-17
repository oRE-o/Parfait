//! Bounded region selection and raster tool operations shared by desktop inputs.
use crate::{Document, LayerKind, MaskCoverage, SelectionMode, composite_over};
use std::sync::Arc;

mod region;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleSource {
    Composite,
    Active,
    Reference,
    /// Composite the indicated layer subtrees, retaining visibility and ancestors.
    Layers(u64),
}
/// Runtime region options; no artwork or document format changes.
#[derive(Clone, Copy, Debug)]
pub struct RegionOptions {
    pub tolerance: f32,
    pub contiguous: bool,
    pub source: SampleSource,
    /// Radius in pixels. Zero preserves the ordinary color flood.
    pub gap_radius: u8,
    pub fill_narrow_areas: bool,
    /// Reconstruct and sample the binary contour at subpixel positions.
    /// Off by default so pixel-art and existing callers retain exact coverage.
    pub anti_alias: bool,
}
impl Default for RegionOptions {
    fn default() -> Self {
        Self {
            tolerance: 10.,
            contiguous: true,
            source: SampleSource::Composite,
            gap_radius: 0,
            fill_narrow_areas: true,
            anti_alias: false,
        }
    }
}
impl Document {
    pub fn region_at(
        &self,
        x: u32,
        y: u32,
        tolerance: f32,
        contiguous: bool,
        source: SampleSource,
    ) -> Option<MaskCoverage> {
        self.region_at_cancellable(x, y, tolerance, contiguous, source, || {
            false
        })
    }
    /// Compute against immutable pixels. A cancelled calculation returns no mask.
    /// Queued seeds are marked before insertion, bounding their count to pixels.
    pub fn region_at_cancellable(
        &self,
        x: u32,
        y: u32,
        tolerance: f32,
        contiguous: bool,
        source: SampleSource,
        cancelled: impl Fn() -> bool,
    ) -> Option<MaskCoverage> {
        self.region_at_with_options_cancellable(
            x,
            y,
            RegionOptions {
                tolerance,
                contiguous,
                source,
                ..Default::default()
            },
            cancelled,
        )
    }
    pub fn region_at_with_options_cancellable(
        &self,
        x: u32,
        y: u32,
        options: RegionOptions,
        cancelled: impl Fn() -> bool,
    ) -> Option<MaskCoverage> {
        let RegionOptions {
            tolerance,
            contiguous,
            source,
            gap_radius,
            fill_narrow_areas,
            anti_alias,
        } = options;
        if cancelled()
            || gap_radius > 16
            || !self.validate()
            || x >= self.width
            || y >= self.height
            || !tolerance.is_finite()
        {
            return None;
        }
        let count = (self.width * self.height) as usize;
        let mut reference;
        let sampled = if matches!(
            source,
            SampleSource::Reference | SampleSource::Layers(_)
        ) {
            reference = self.clone();
            let selected = match source {
                SampleSource::Layers(selected) => {
                    if selected == 0
                        || (reference.layers.len() < 64
                            && selected >> reference.layers.len() != 0)
                    {
                        return None;
                    }
                    selected
                }
                _ => reference
                    .layers
                    .iter()
                    .enumerate()
                    .fold(0_u64, |bits, (i, layer)| {
                        bits | (u64::from(layer.reference) << i)
                    }),
            };
            let refs: Vec<_> = (0..reference.layers.len())
                .filter(|i| selected & (1_u64 << i) != 0)
                .collect();
            if refs.is_empty() {
                return None;
            }
            for i in 0..reference.layers.len() {
                if cancelled() {
                    return None;
                }
                if reference.layers[i].kind != LayerKind::Folder {
                    reference.layers[i].visible &= refs.iter().any(|r| {
                        *r == i
                            || reference
                                .layer_subtree_mask(*r)
                                .is_some_and(|mask| mask & (1_u64 << i) != 0)
                    });
                }
            }
            &reference
        } else {
            self
        };
        let mut pixels = Vec::with_capacity(count * 4);
        if source == SampleSource::Active {
            for y in 0..self.height {
                if cancelled() {
                    return None;
                }
                for x in 0..self.width {
                    let layer = &self.layers[self.active];
                    let index = (y * self.width + x) as usize;
                    let pixel = if layer.kind.is_selection() {
                        [
                            255,
                            255,
                            255,
                            layer.mask.as_ref().unwrap().coverage.value(index),
                        ]
                    } else {
                        layer.source_pixel(index)
                    };
                    pixels.extend_from_slice(&pixel);
                }
            }
        } else {
            // Bound cold compositing cancellation as well as the flood itself.
            for y in (0..self.height).step_by(16) {
                if cancelled() {
                    return None;
                }
                pixels.extend_from_slice(&sampled.composite_region(
                    crate::PixelRect {
                        x0: 0,
                        y0: y,
                        x1: self.width,
                        y1: (y + 16).min(self.height),
                    },
                ));
            }
        }
        if cancelled() {
            return None;
        }
        let seed = (y * self.width + x) as usize;
        let target = &pixels[seed * 4..seed * 4 + 4];
        let limit = (tolerance.clamp(0., 100.) * 2.55).round() as i16;
        let matches = |i: usize| {
            let p = &pixels[i * 4..i * 4 + 4];
            (target[3] == 0 && p[3] == 0)
                || p.iter().zip(target).all(|(a, b)| {
                    (i16::from(*a) - i16::from(*b)).abs() <= limit
                })
        };
        let coverage = if contiguous && gap_radius > 0 {
            let mut matching = Vec::with_capacity(count);
            for i in 0..count {
                if i.is_multiple_of(4096) && cancelled() {
                    return None;
                }
                matching.push(if matches(i) { 255 } else { 0 });
            }
            // Sampling no longer pins a full RGBA buffer during morphology/labels.
            drop(pixels);
            region::close_gaps(
                [self.width, self.height],
                seed,
                region::coverage(matching, &cancelled)?,
                gap_radius,
                fill_narrow_areas,
                &cancelled,
            )?
        } else {
            let values = region::flood_values(
                self.width as usize,
                self.height as usize,
                seed,
                contiguous,
                matches,
                &cancelled,
            )?;
            // Coverage processing no longer needs the sampled RGBA image.
            // Release it before constructing a second mask for antialiasing.
            drop(pixels);
            region::coverage(values, &cancelled)?
        };
        if anti_alias {
            region::antialias::apply(
                &coverage,
                [self.width, self.height],
                &cancelled,
            )
        } else {
            Some(coverage)
        }
    }
    pub fn combine_selection(
        &mut self,
        source: MaskCoverage,
        mode: SelectionMode,
    ) -> bool {
        self.combine_selection_cancellable(source, mode, || false)
    }
    pub fn combine_selection_cancellable(
        &mut self,
        source: MaskCoverage,
        mode: SelectionMode,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        if cancelled() || !self.validate() {
            return false;
        }
        let n = (self.width * self.height) as usize;
        if matches!(&source,MaskCoverage::Dense(v) if v.len()!=n) {
            return false;
        }
        let coverage = match (mode, self.selection.as_ref()) {
            (SelectionMode::Replace, _) | (_, None) => source,
            (_, Some(before)) => {
                let mut values = Vec::with_capacity(n);
                for i in 0..n {
                    if i.is_multiple_of(4096) && cancelled() {
                        return false;
                    }
                    values.push(mode.combine(before.value(i), source.value(i)));
                }
                MaskCoverage::Dense(Arc::new(values))
            }
        };
        if cancelled() {
            return false;
        }
        let coverage = match coverage {
            MaskCoverage::Dense(values)
                if values.iter().all(|v| *v == values[0]) =>
            {
                MaskCoverage::Uniform(values[0])
            }
            other => other,
        };
        if cancelled() {
            return false;
        }
        // A calculated empty area must still constrain painting. Only an
        // explicit deselect action should remove that constraint altogether.
        self.set_selection(Some(coverage))
    }
    /// Draw into a raster target, respecting both selection and transparent-pixel lock.
    pub fn paint_tool(
        &mut self,
        coverage: Option<&MaskCoverage>,
        color: [u8; 3],
        end_color: Option<[u8; 3]>,
        gradient: Option<([f32; 2], [f32; 2], bool)>,
        opacity: f32,
        erase: bool,
    ) -> bool {
        self.paint_tool_cancellable(
            coverage,
            color,
            end_color,
            gradient,
            opacity,
            erase,
            || false,
        )
    }
    #[allow(clippy::too_many_arguments)] // Preserve the existing paint API plus cancellation.
    pub fn paint_tool_cancellable(
        &mut self,
        coverage: Option<&MaskCoverage>,
        color: [u8; 3],
        end_color: Option<[u8; 3]>,
        gradient: Option<([f32; 2], [f32; 2], bool)>,
        opacity: f32,
        erase: bool,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        if cancelled()
            || !self.validate()
            || !opacity.is_finite()
            || !(0. ..=1.).contains(&opacity)
            || !self.layer_ancestors_unlocked(self.active)
            || self.layers[self.active].kind != LayerKind::Raster
            || self.native_content(self.active).is_some()
        {
            return false;
        }
        if gradient.is_some_and(|(s, e, _)| {
            s.into_iter().chain(e).any(|n| !n.is_finite())
                || (s[0] - e[0]).powi(2) + (s[1] - e[1]).powi(2) < 0.01
        }) {
            return false;
        }
        let n = (self.width * self.height) as usize;
        if matches!(coverage,Some(MaskCoverage::Dense(v)) if v.len()!=n) {
            return false;
        }
        let alpha_locked = self.layers[self.active].alpha_locked;
        let mut output: Option<Vec<u8>> = None;
        for i in 0..n {
            if i.is_multiple_of(self.width as usize) && cancelled() {
                return false;
            }
            let mut amount = opacity
                * coverage.map_or(1., |c| f32::from(c.value(i)) / 255.)
                * self.selection_value(i) as f32
                / 255.;
            if amount == 0. {
                continue;
            }
            let mut rgb = color;
            if let Some((start, end, radial)) = gradient {
                let delta = [end[0] - start[0], end[1] - start[1]];
                let p = [
                    (i % self.width as usize) as f32 + 0.5 - start[0],
                    (i / self.width as usize) as f32 + 0.5 - start[1],
                ];
                let d = delta[0] * delta[0] + delta[1] * delta[1];
                if d < 0.01 {
                    return false;
                }
                let t = if radial {
                    ((p[0] * p[0] + p[1] * p[1]) / d).sqrt()
                } else {
                    (p[0] * delta[0] + p[1] * delta[1]) / d
                }
                .clamp(0., 1.);
                if let Some(end) = end_color {
                    for c in 0..3 {
                        rgb[c] = (f32::from(color[c]) * (1. - t)
                            + f32::from(end[c]) * t)
                            .round() as u8;
                    }
                } else {
                    amount *= 1. - t;
                }
            }
            let old: &[u8] = &self.layers[self.active].pixels[i * 4..i * 4 + 4];
            let mut pixel: [u8; 4] = old.try_into().unwrap();
            if alpha_locked {
                if !erase {
                    crate::brush::recolor_locked(&mut pixel, rgb, amount);
                }
            } else if erase {
                pixel[3] = (f32::from(pixel[3]) * (1. - amount)).round() as u8;
                if pixel[3] == 0 {
                    pixel = [0; 4];
                }
            } else {
                composite_over(&mut pixel, rgb, amount);
            }
            if pixel.as_slice() != old {
                output.get_or_insert_with(|| {
                    self.layers[self.active].pixels.as_ref().clone()
                })[i * 4..i * 4 + 4]
                    .copy_from_slice(&pixel);
            }
        }
        if cancelled() {
            return false;
        }
        if let Some(output) = output {
            self.layers[self.active].pixels = Arc::new(output);
            self.touch();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_region_seeds_match_an_independent_four_neighbor_flood() {
        let mut doc = Document::new(13, 11);
        let pixels = Arc::make_mut(&mut doc.layers[1].pixels);
        for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % 13, i / 13);
            *pixel = if (x * 7 + y * 11) % 9 < 3 {
                [40, 80, 120, 255]
            } else {
                [x as u8, y as u8, 19, 0]
            };
        }
        for seed in [0, 6 + 5 * 13, 142] {
            let target = doc.layers[1].source_pixel(seed);
            let mut expected = vec![0; 143];
            let mut queue = std::collections::VecDeque::from([seed]);
            while let Some(i) = queue.pop_front() {
                let pixel = doc.layers[1].source_pixel(i);
                if expected[i] != 0
                    || !(pixel == target || (pixel[3] == 0 && target[3] == 0))
                {
                    continue;
                }
                expected[i] = 255;
                if i % 13 > 0 {
                    queue.push_back(i - 1);
                }
                if i % 13 < 12 {
                    queue.push_back(i + 1);
                }
                if i >= 13 {
                    queue.push_back(i - 13);
                }
                if i + 13 < 143 {
                    queue.push_back(i + 13);
                }
            }
            let actual = doc
                .region_at(
                    (seed % 13) as u32,
                    (seed / 13) as u32,
                    0.,
                    true,
                    SampleSource::Active,
                )
                .unwrap();
            assert_eq!(
                (0..143).map(|i| actual.value(i)).collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn cancelled_region_sampling_flood_selection_and_fill_publish_nothing() {
        use std::cell::Cell;
        let mut doc = Document::new(128, 128);
        doc.set_selection(Some(MaskCoverage::Uniform(64)));
        let before = doc.clone();
        for (source, threshold) in
            [(SampleSource::Active, 140), (SampleSource::Composite, 3)]
        {
            let calls = Cell::new(0);
            assert!(
                doc.region_at_cancellable(0, 0, 0., true, source, || {
                    calls.set(calls.get() + 1);
                    calls.get() >= threshold
                })
                .is_none()
            );
            assert!(calls.get() >= threshold);
            assert_eq!(doc, before);
        }
        let calls = Cell::new(0);
        assert!(!doc.combine_selection_cancellable(
            MaskCoverage::Uniform(128),
            SelectionMode::Add,
            || {
                calls.set(calls.get() + 1);
                calls.get() >= 3
            }
        ));
        assert_eq!(doc, before);
        let calls = Cell::new(0);
        assert!(!doc.paint_tool_cancellable(
            None,
            [50, 100, 200],
            None,
            None,
            0.7,
            false,
            || {
                calls.set(calls.get() + 1);
                calls.get() >= 5
            }
        ));
        assert_eq!(doc, before);
    }
    #[test]
    fn regions_distinguish_contiguous_global_and_reference_sources() {
        let mut doc = Document::new(5, 2);
        let pixels = Arc::make_mut(&mut doc.layers[1].pixels);
        pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p.copy_from_slice(&[0, 0, 0, 255]));
        for i in [0, 1, 4, 5, 6, 9] {
            pixels[i * 4..i * 4 + 4].copy_from_slice(&[255, 0, 0, 255]);
        }
        let local =
            doc.region_at(0, 0, 0., true, SampleSource::Active).unwrap();
        let global =
            doc.region_at(0, 0, 0., false, SampleSource::Active).unwrap();
        assert_eq!((0..10).filter(|i| local.value(*i) > 0).count(), 4);
        assert_eq!((0..10).filter(|i| global.value(*i) > 0).count(), 6);
        assert!(
            doc.region_at(0, 0, 0., true, SampleSource::Reference).is_none()
        );
        doc.layers[1].reference = true;
        assert_eq!(
            doc.region_at(0, 0, 0., true, SampleSource::Reference).unwrap(),
            local
        );
    }
    #[test]
    fn fill_gradient_erase_obey_selection_alpha_lock_and_undo() {
        let mut doc = Document::new(4, 1);
        doc.set_selection(Some(MaskCoverage::Dense(Arc::new(vec![
            0, 128, 255, 255,
        ]))));
        let mut history = crate::History::default();
        history.begin(&doc, "Fill");
        assert!(doc.paint_tool(None, [255, 0, 0], None, None, 1., false));
        assert!(history.commit(&doc));
        assert_eq!(doc.layers[1].pixels[3], 0);
        assert_eq!(doc.layers[1].pixels[7], 128);
        assert_eq!(doc.layers[1].pixels[11], 255);
        let alpha = doc.layers[1].pixels[7];
        doc.layers[1].alpha_locked = true;
        assert!(doc.paint_tool(
            None,
            [0, 0, 255],
            Some([0, 255, 0]),
            Some(([0.5, 0.], [3.5, 0.], false)),
            1.,
            false
        ));
        assert_eq!(doc.layers[1].pixels[7], alpha);
        let before = doc.clone();
        assert!(!doc.paint_tool(None, [0; 3], None, None, 1., true));
        assert!(doc.same_edit_state(&before));
        doc.layers[1].alpha_locked = false;
        assert!(doc.paint_tool(None, [0; 3], None, None, 1., true));
        assert_eq!(doc.layers[1].pixels[11], 0);
    }
    #[test]
    fn combine_selection_handles_empty_and_fractional_modes() {
        let mut doc = Document::new(2, 1);
        doc.combine_selection(
            MaskCoverage::Dense(Arc::new(vec![255, 128])),
            SelectionMode::Replace,
        );
        doc.combine_selection(
            MaskCoverage::Dense(Arc::new(vec![0, 128])),
            SelectionMode::Intersect,
        );
        assert_eq!(doc.selection_value(0), 0);
        assert_eq!(doc.selection_value(1), 64);
        doc.combine_selection(
            MaskCoverage::Uniform(255),
            SelectionMode::Subtract,
        );
        assert_eq!(doc.selection, Some(MaskCoverage::Uniform(0)));
    }
}
