//! Runtime layer-list selection follows stable IDs through accepted history moves.
//! It is not another artwork snapshot and is never written to the file format.
use super::LayerList;
use crate::document_session::DocumentSession;
use parfait_core::LayerId;

pub(crate) struct HistoryLayerSelection {
    active: LayerId,
    selected: Vec<LayerId>,
    anchor: LayerId,
}

impl DocumentSession {
    pub(crate) fn history_layer_selection(&self) -> HistoryLayerSelection {
        let mask = self.selected_layer_mask();
        HistoryLayerSelection {
            active: self.document.layers[self.document.active].id,
            selected: self
                .document
                .layers
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, layer)| layer.id)
                .collect(),
            anchor: self.layer_ui.list.anchor,
        }
    }

    pub(crate) fn restore_history_layer_selection(
        &mut self,
        previous: HistoryLayerSelection,
    ) {
        let document = &self.document;
        let active_index = document.active;
        let active = document.layers[document.active].id;
        let mut mask = 1 << document.active;
        if active == previous.active {
            for (index, layer) in document.layers.iter().enumerate() {
                if previous.selected.contains(&layer.id) {
                    mask |= 1 << index;
                }
            }
        }
        let anchor = document
            .layer_index(previous.anchor)
            .filter(|index| mask & (1 << index) != 0)
            .map_or(active, |index| document.layers[index].id);
        let mut collapsed = std::mem::take(&mut self.layer_ui.list.collapsed);
        collapsed.retain(|id| {
            document.layer_index(*id).is_some_and(|index| {
                document.layers[index].kind == parfait_core::LayerKind::Folder
            })
        });
        // Clear old pointer/rename/solo gestures only after history and its
        // memory preflight succeed. Failed and no-op moves leave the UI intact.
        self.layer_ui.list = LayerList {
            mask,
            active,
            ids: document.layers.iter().map(|layer| layer.id).collect(),
            anchor,
            collapsed,
            ..Default::default()
        };
        self.reveal_layer(active_index);
    }
}

#[cfg(test)]
mod tests;
