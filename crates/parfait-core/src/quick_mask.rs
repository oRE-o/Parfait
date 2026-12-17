//! Temporary, history-owned coverage, projected to a selection when persisted.
use crate::{
    BlendMode, Document, Layer, LayerId, LayerKind, LayerMask, MaskCoverage,
};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct QuickMask {
    layer: LayerId,
    return_layer: LayerId,
    original_selection: Option<MaskCoverage>,
}
impl QuickMask {
    pub fn layer(&self) -> LayerId {
        self.layer
    }
    pub(crate) fn original_selection(&self) -> Option<&MaskCoverage> {
        self.original_selection.as_ref()
    }
}
impl Document {
    pub fn quick_mask_creation_reason(&self) -> Option<&'static str> {
        if !self.validate() {
            return Some("그림 데이터가 유효하지 않습니다.");
        }
        if self.quick_mask.is_some() {
            return Some("퀵 마스크를 먼저 확정해 주세요.");
        }
        if self.layers.len() >= 64 || !self.can_allocate_layers(1) {
            return Some("퀵 마스크를 추가할 레이어 공간이 없습니다.");
        }
        if self
            .logical_pixel_bytes()
            .saturating_add(u64::from(self.width) * u64::from(self.height))
            > 512 * 1024 * 1024
        {
            return Some("퀵 마스크가 그림 메모리 한도를 초과합니다.");
        }
        None
    }
    pub fn is_quick_mask_layer(&self, index: usize) -> bool {
        self.quick_mask.as_ref().is_some_and(|q| {
            self.layers.get(index).is_some_and(|l| l.id == q.layer)
        })
    }
    /// The temporary layer is a root, even when the source folder is locked.
    /// Coverage is shared until the first real paint edit.
    pub fn begin_quick_mask(&mut self) -> bool {
        if self.quick_mask_creation_reason().is_some() {
            return false;
        }
        let original_selection = self.selection.clone();
        let return_layer = self.layers[self.active].id;
        let id = self.allocate_layer_id().unwrap();
        self.quick_mask = Some(QuickMask {
            layer: id,
            return_layer,
            original_selection: original_selection.clone(),
        });
        self.layers.push(Layer {
            id,
            name: "퀵 마스크".into(),
            visible: true,
            locked: false,
            alpha_locked: false,
            clipped: false,
            opacity: 1.,
            blend_mode: BlendMode::Normal,
            pixels: Arc::new(Vec::new()),
            mask: Some(LayerMask {
                enabled: true,
                coverage: original_selection
                    .unwrap_or(MaskCoverage::Uniform(0)),
            }),
            reference: false,
            draft: false,
            kind: LayerKind::Selection,
            parent: None,
        });
        self.layer_colors.push((id, [224, 72, 72]));
        self.layer_colors.sort_by_key(|(id, _)| id.0);
        self.active = self.layers.len() - 1;
        self.selection = None;
        self.touch();
        true
    }
    /// Apply painted coverage, or cancel back to the selection at entry.
    pub fn finish_quick_mask(&mut self, apply: bool) -> bool {
        let Some(state) = self.quick_mask.take() else { return false };
        let index = self.layer_index(state.layer);
        self.selection = if apply {
            index
                .and_then(|i| self.selection_layer_coverage(i).cloned())
                .or(state.original_selection)
        } else {
            state.original_selection
        };
        if let Some(index) = index {
            self.layers.remove(index);
        }
        self.active =
            self.layer_index(state.return_layer).unwrap_or_else(|| {
                self.layers
                    .iter()
                    .rposition(|l| !l.kind.is_selection())
                    .unwrap_or(0)
            });
        self.touch();
        true
    }
    /// Metadata-only copy with shared pixel buffers; live editing is unchanged.
    pub fn persistable_projection(&self) -> Option<Self> {
        self.quick_mask.as_ref()?;
        let mut document = self.clone();
        document.finish_quick_mask(true);
        // Projection is not a new live edit or recovery generation.
        document.revision = self.revision;
        Some(document)
    }
    pub(crate) fn quick_mask_valid(&self) -> bool {
        self.quick_mask.as_ref().is_none_or(|q| {
            self.layer_index(q.layer)
                .is_some_and(|i| self.selection_layer_coverage(i).is_some())
                && q.original_selection.as_ref().is_none_or(|s| match s {
                    MaskCoverage::Uniform(_) => true,
                    MaskCoverage::Dense(v) => {
                        v.len() == self.width as usize * self.height as usize
                    }
                })
        })
    }
    pub(crate) fn same_quick_mask_state(&self, other: &Self) -> bool {
        match (&self.quick_mask, &other.quick_mask) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.layer == b.layer
                    && a.return_layer == b.return_layer
                    && match (&a.original_selection, &b.original_selection) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.same_edit_state(b),
                        _ => false,
                    }
            }
            _ => false,
        }
    }
    pub(crate) fn reconcile_quick_mask(&mut self) {
        if self
            .quick_mask
            .as_ref()
            .is_some_and(|q| self.layer_index(q.layer).is_none())
        {
            // Ordinary deletion cancels the mode, never adopting a later ID.
            let state = self.quick_mask.take().unwrap();
            self.selection = state.original_selection;
            if let Some(index) = self.layer_index(state.return_layer) {
                self.active = index;
            }
        }
    }
}

#[cfg(test)]
mod tests;
