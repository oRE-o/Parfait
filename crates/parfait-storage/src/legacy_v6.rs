use parfait_core::{BlendMode, Document, Layer, LayerId, LayerKind, LayerMask};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
pub(crate) struct LegacyLayer {
    pub id: LayerId,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub alpha_locked: bool,
    pub clipped: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    #[serde(deserialize_with = "parfait_core::deserialize_pixel_buffer")]
    pub pixels: Arc<Vec<u8>>,
    pub mask: Option<LayerMask>,
    pub reference: bool,
    pub draft: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct LegacyDocument {
    pub width: u32,
    pub height: u32,
    pub name: String,
    pub layers: Vec<LegacyLayer>,
    pub active: usize,
    pub revision: u64,
    pub next_layer_id: u64,
}

impl From<LegacyDocument> for Document {
    fn from(old: LegacyDocument) -> Self {
        Self {
            contents: Vec::new(),
            layer_colors: Vec::new(),
            quick_mask: None,
            width: old.width,
            height: old.height,
            name: old.name,
            selection: None,
            active: old.active,
            revision: old.revision,
            next_layer_id: old.next_layer_id,
            layers: old
                .layers
                .into_iter()
                .map(|layer| Layer {
                    id: layer.id,
                    name: layer.name,
                    visible: layer.visible,
                    locked: layer.locked,
                    alpha_locked: layer.alpha_locked,
                    clipped: layer.clipped,
                    opacity: layer.opacity,
                    blend_mode: layer.blend_mode,
                    pixels: layer.pixels,
                    mask: layer.mask,
                    reference: layer.reference,
                    draft: layer.draft,
                    kind: LayerKind::Raster,
                    parent: None,
                })
                .collect(),
        }
    }
}
