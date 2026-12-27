//! One projection per placement and at most one outstanding source reader.
use super::*;
use parfait_core::RasterPlacementPreview;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct PreviewKey {
    size: [u32; 2],
    nearest: bool,
    // A solo image moves by changing the texture rectangle only.
    origin: Option<[u32; 2]>,
}

pub(super) struct PreviewJob {
    key: PreviewKey,
    result: mpsc::Receiver<Option<egui::ColorImage>>,
}

pub(super) struct Scene {
    document: Document,
    projection: OnceLock<Option<RasterPlacementPreview>>,
}

impl Scene {
    pub(super) fn new(mut document: Document, target: Target) -> Self {
        let Target::Layer { layer, .. } = target else {
            unreachable!("only layer imports have a placement dialog")
        };
        // Decoding is asynchronous. The user may have selected another layer.
        document.active =
            document.layer_index(layer).expect("checked import target");
        Self { document, projection: OnceLock::new() }
    }

    pub(super) fn destination(&self) -> String {
        let layer = &self.document.layers[self.document.active];
        let name = crate::ui_text::display_name(&layer.name);
        if layer.kind == parfait_core::LayerKind::Folder {
            format!("‘{name}’ 폴더 안")
        } else {
            format!("‘{name}’ 위")
        }
    }

    fn render(
        &self,
        source: &PixelClipboard,
        key: PreviewKey,
    ) -> Option<egui::ColorImage> {
        let ([w, h], pixels) = if let Some(origin) = key.origin {
            let canvas = [self.document.width, self.document.height];
            let size = fit(canvas, [512, 320]);
            let stack = self
                .projection
                .get_or_init(|| {
                    RasterPlacementPreview::new(&self.document, size)
                })
                .as_ref()?;
            (size, stack.composite(source, key.size, origin, key.nearest)?)
        } else {
            let size = fit(key.size, [512, 320]);
            (size, source.shrink_samples(key.size, size, key.nearest)?)
        };
        Some(egui::ColorImage::from_rgba_unmultiplied(
            [w as usize, h as usize],
            &pixels,
        ))
    }
}

impl Placement {
    fn preview_key(&self) -> PreviewKey {
        PreviewKey {
            size: self.fitted,
            nearest: self.nearest,
            origin: self.composite.then_some(self.origin),
        }
    }

    pub(in crate::image_import) fn waiting(&self) -> bool {
        !self.preview_failed
            && !self
                .thumbnail
                .as_ref()
                .is_some_and(|(key, _)| *key == self.preview_key())
    }

    pub(super) fn texture(&self) -> Option<&TextureHandle> {
        self.thumbnail
            .as_ref()
            .filter(|(key, _)| key.origin.is_some() == self.composite)
            .map(|(_, texture)| texture)
    }

    fn publish(
        &mut self,
        ctx: &egui::Context,
        key: PreviewKey,
        image: Option<egui::ColorImage>,
    ) {
        if self.preview_key() != key || self.pending.is_some() {
            return;
        }
        if let Some(image) = image {
            self.thumbnail = Some((
                key,
                ctx.load_texture(
                    "placed_image",
                    image,
                    egui::TextureOptions::NEAREST,
                ),
            ));
        } else {
            self.preview_failed = true;
        }
    }

    pub(super) fn poll_preview(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.preview_job else { return };
        match job.result.try_recv() {
            Ok(image) => self.publish(ctx, job.key, image),
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => self.preview_failed = true,
        }
        self.preview_job = None;
    }

    pub(super) fn request_preview(&mut self, ctx: &egui::Context) {
        if !self.waiting()
            || self.preview_job.is_some()
            || self.pending.is_some()
        {
            return;
        }
        let key = self.preview_key();
        let cost = if self.composite {
            self.canvas[0]
                * self.canvas[1]
                * self.scene.document.layers.len() as u32
        } else {
            0
        };
        if cost + self.source.width * self.source.height <= 16_384 {
            self.publish(ctx, key, self.scene.render(&self.source, key));
            return;
        }
        let source = Arc::clone(&self.source);
        let scene = Arc::clone(&self.scene);
        let (send, result) = mpsc::sync_channel(1);
        let wake = ctx.clone();
        if std::thread::Builder::new()
            .name("parfait-placement-preview".into())
            .spawn(move || {
                let image = scene.render(&source, key);
                drop(scene);
                drop(source);
                let _ = send.send(image);
                wake.request_repaint();
            })
            .is_ok()
        {
            self.preview_job = Some(PreviewJob { key, result });
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else {
            self.preview_failed = true;
        }
    }
}
