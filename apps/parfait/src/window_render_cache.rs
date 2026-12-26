//! One window-owned cache, never serialized or retained per inactive document.
use crate::canvas_render::Overlay;
use crate::{document_session::SessionKey, pixel_selection::BoundaryCache};
use eframe::egui;

pub(crate) struct WindowRenderCache {
    pub key: Option<SessionKey>,
    pub composite_job: Option<crate::canvas_render::CompositeJob>,
    pub thumbnail_sources: Vec<parfait_core::Layer>,
    pub layer_previews: Vec<egui::TextureHandle>,
    pub mask_previews: Vec<Option<egui::TextureHandle>>,
    pub rendered_overlay: Option<Overlay>,
    pub preview_revision: u64,
    pub selection_boundary: BoundaryCache,
    pub selection_overlay: crate::pixel_selection::SelectionOverlay,
    pub texture: Option<egui::TextureHandle>,
    pub rendered: u64,
}

impl Default for WindowRenderCache {
    fn default() -> Self {
        Self {
            key: None,
            composite_job: None,
            thumbnail_sources: Vec::new(),
            layer_previews: Vec::new(),
            mask_previews: Vec::new(),
            rendered_overlay: None,
            preview_revision: u64::MAX,
            selection_boundary: BoundaryCache::default(),
            selection_overlay: Default::default(),
            texture: None,
            rendered: 0,
        }
    }
}

impl WindowRenderCache {
    pub fn ensure_session(&mut self, key: SessionKey) {
        if self.key != Some(key) {
            let composite_job = self.composite_job.take();
            *self = Self { key: Some(key), composite_job, ..Self::default() };
        }
    }
}
