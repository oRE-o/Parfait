//! Persistent selection layers store one coverage channel and never enter the
//! artwork composite. Existing mask buffers provide bounded copy-on-write edits.
use crate::{
    BlendMode, Document, Layer, LayerId, LayerKind, LayerMask, MaskCoverage,
    SelectionMode,
};
use std::sync::Arc;

impl Document {
    pub fn has_selection_layers(&self) -> bool {
        self.layers.iter().any(|layer| layer.kind.is_selection())
    }
    pub fn selection_layer_creation_reason(
        &self,
        name: &str,
    ) -> Option<&'static str> {
        if !self.validate() {
            return Some("그림 데이터가 유효하지 않습니다.");
        }
        if self.selection.is_none() {
            return Some("저장할 선택 범위를 먼저 만들어 주세요.");
        }
        if name.trim().is_empty()
            || name.chars().count() > 128
            || name.chars().any(char::is_control)
        {
            return Some("선택 레이어 이름은 1~128자로 입력해 주세요.");
        }
        if self.layers.len() >= 64 || !self.can_allocate_layers(1) {
            return Some("그림의 레이어 한도를 초과합니다.");
        }
        if self
            .logical_pixel_bytes()
            .saturating_add(u64::from(self.width) * u64::from(self.height))
            > 512 * 1024 * 1024
        {
            return Some("선택 레이어가 그림 메모리 한도를 초과합니다.");
        }
        self.layer_insertion_reason()
    }
    pub fn save_selection_layer(&mut self, name: String) -> Option<LayerId> {
        if self.selection_layer_creation_reason(&name).is_some() {
            return None;
        }
        let coverage = self.selection.clone()?;
        let parent = if self.layers[self.active].kind == LayerKind::Folder {
            Some(self.layers[self.active].id)
        } else {
            self.layers[self.active].parent
        };
        let position = self.active
            + usize::from(self.layers[self.active].kind != LayerKind::Folder);
        let id = self.allocate_layer_id()?;
        self.layers.insert(
            position,
            Layer {
                id,
                name,
                visible: true,
                locked: false,
                alpha_locked: false,
                clipped: false,
                opacity: 1.,
                blend_mode: BlendMode::Normal,
                pixels: Arc::new(Vec::new()),
                mask: Some(LayerMask { enabled: true, coverage }),
                reference: false,
                draft: false,
                kind: LayerKind::Selection,
                parent,
            },
        );
        self.active = position;
        self.touch();
        Some(id)
    }
    pub fn selection_layer_coverage(
        &self,
        index: usize,
    ) -> Option<&MaskCoverage> {
        self.layers
            .get(index)
            .filter(|l| l.kind.is_selection())?
            .mask
            .as_ref()
            .map(|m| &m.coverage)
    }
    pub fn load_selection_layer(
        &mut self,
        index: usize,
        mode: SelectionMode,
    ) -> bool {
        let Some(coverage) = self.selection_layer_coverage(index).cloned()
        else {
            return false;
        };
        self.combine_selection(coverage, mode)
    }
    pub fn clear_selection_layer(&mut self, index: usize) -> bool {
        if !self.validate()
            || !self.layer_ancestors_unlocked(index)
            || self.selection_layer_coverage(index).is_none()
        {
            return false;
        }
        let mask = self.layers[index].mask.as_mut().unwrap();
        let unchanged = match &mask.coverage {
            MaskCoverage::Uniform(v) => *v == 0,
            MaskCoverage::Dense(v) => v.iter().all(|b| *b == 0),
        };
        if unchanged {
            return false;
        }
        mask.coverage = MaskCoverage::Uniform(0);
        self.touch();
        true
    }
    pub fn fill_selection_layer_cancellable(
        &mut self,
        coverage: &MaskCoverage,
        opacity: f32,
        erase: bool,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        let i = self.active;
        if !self.validate()
            || !self.layers[i].kind.is_selection()
            || !self.layer_ancestors_allow_edit(i)
            || !opacity.is_finite()
            || opacity <= 0.
        {
            return false;
        }
        let count = (self.width * self.height) as usize;
        if matches!(coverage, MaskCoverage::Dense(v) if v.len()!=count) {
            return false;
        }
        let original = &self.layers[i].mask.as_ref().unwrap().coverage;
        let mode =
            if erase { SelectionMode::Subtract } else { SelectionMode::Add };
        let mut values = Vec::with_capacity(count);
        let mut changed = false;
        let selection = self
            .is_quick_mask_layer(i)
            .then_some(self.selection.as_ref())
            .flatten();
        for index in 0..count {
            if index.is_multiple_of(4096) && cancelled() {
                return false;
            }
            let before = original.value(index);
            let clip =
                selection.map_or(1., |s| f32::from(s.value(index)) / 255.);
            let strength =
                (f32::from(coverage.value(index)) * opacity.min(1.) * clip)
                    .round() as u8;
            let value = mode.combine(before, strength);
            changed |= before != value;
            values.push(value);
        }
        if !changed || cancelled() {
            return false;
        }
        let next = if values.iter().all(|v| *v == values[0]) {
            MaskCoverage::Uniform(values[0])
        } else {
            MaskCoverage::Dense(Arc::new(values))
        };
        self.layers[i].mask.as_mut().unwrap().coverage = next;
        self.touch();
        true
    }
    /// Remove coverage-only nodes before entering either compositor, preserving
    /// the original art ordering and clipping chains without allocating pixels.
    pub(crate) fn artwork_projection(
        &self,
        selected: u64,
    ) -> Option<(Self, u64)> {
        if !self.has_selection_layers() {
            return None;
        }
        let active = self.layers.get(self.active).map(|l| l.id);
        let mut out = self.clone();
        out.quick_mask = None;
        let mut mask = 0_u64;
        let mut index = 0;
        let mut art_index = 0;
        out.layers.retain(|layer| {
            let keep = !layer.kind.is_selection();
            if keep {
                if selected & (1_u64 << index) != 0 {
                    mask |= 1_u64 << art_index;
                }
                art_index += 1;
            }
            index += 1;
            keep
        });
        out.active = active.and_then(|id| out.layer_index(id)).unwrap_or(0);
        out.prune_layer_colors();
        Some((out, mask))
    }
}

#[cfg(test)]
mod tests;
