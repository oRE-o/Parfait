use crate::{app::Parfait, shortcuts::Command};
use parfait_core::SelectionMode;

impl Parfait {
    pub(crate) fn editing_selection_layer(&self) -> bool {
        !self.documents.is_empty()
            && self.documents.active_session.document.layers
                [self.documents.active_session.document.active]
                .kind
                .is_selection()
    }
    fn next_selection_layer_name(&self) -> String {
        let doc = &self.documents.active_session.document;
        (1..=65)
            .map(|i| format!("선택 범위 {i}"))
            .find(|name| !doc.layers.iter().any(|l| &l.name == name))
            .unwrap()
    }
    pub(crate) fn selection_layer_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("그림을 먼저 열어 주세요.");
        }
        if self.dialog_open()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
        {
            return Some("현재 그리기·대화상자·레이어 이동을 마쳐 주세요.");
        }
        let doc = &self.documents.active_session.document;
        if command == Command::SaveSelectionLayer {
            let name = self.next_selection_layer_name();
            let mut proposed =
                doc.persistable_projection().unwrap_or_else(|| doc.clone());
            if let Some(reason) =
                proposed.selection_layer_creation_reason(&name)
            {
                return Some(reason);
            }
            if proposed.save_selection_layer(name).is_none() {
                return Some("선택 레이어를 만들 수 없습니다.");
            }
            if parfait_storage::snapshot_size(&proposed)
                .is_none_or(|n| n > 512 * 1024 * 1024)
            {
                return Some("선택 레이어가 저장 파일 한도를 초과합니다.");
            }
            if self
                .documents
                .logical_bytes()
                .saturating_sub(doc.logical_pixel_bytes())
                .saturating_add(proposed.logical_pixel_bytes())
                > self.documents.logical_limit
            {
                return Some(
                    "열린 그림의 선택 레이어 메모리 한도를 초과합니다.",
                );
            }
        } else {
            if doc.selection_layer_coverage(doc.active).is_none()
                || self.selected_layer_mask().count_ones() != 1
            {
                return Some("복구할 선택 레이어 하나를 선택해 주세요.");
            }
            let extra = if doc.selection.is_none() {
                u64::from(doc.width) * u64::from(doc.height)
            } else {
                0
            };
            if self.documents.logical_bytes().saturating_add(extra)
                > self.documents.logical_limit
            {
                return Some("열린 그림의 선택 범위 메모리 한도를 초과합니다.");
            }
            return parfait_storage::selection_update_error(doc, true);
        }
        None
    }
    pub(crate) fn execute_selection_layer(&mut self, command: Command) {
        if let Some(reason) = self.selection_layer_reason(command) {
            self.notice = Some(reason.into());
            return;
        }
        if !self.can_reserve_pixel_headroom(0) {
            self.notice =
                Some("선택 레이어를 편집할 메모리가 부족합니다.".into());
            return;
        }
        let name = self.next_selection_layer_name();
        self.edit_named(command.label(), |doc| {
            if command == Command::SaveSelectionLayer {
                doc.finish_quick_mask(true);
                doc.save_selection_layer(name);
            } else {
                doc.load_selection_layer(doc.active, SelectionMode::Replace);
            }
        });
        if command == Command::SaveSelectionLayer {
            let active = self.documents.active_session.document.active;
            self.set_layer_selection(1 << active, active);
            self.documents.active_session.editing.mask_target =
                Some(self.documents.active_session.document.layers[active].id);
            self.reveal_layer(active);
        } else {
            self.notice = Some(
                "선택 범위를 불러왔습니다. 칠할 그림 레이어를 선택해 주세요."
                    .into(),
            );
        }
    }
}

#[cfg(test)]
mod tests;
