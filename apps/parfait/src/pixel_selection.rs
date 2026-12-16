use crate::{app::Parfait, shortcuts::Command};
use parfait_core::SelectionMode;
mod boundary;
mod overlay;
mod recall;
pub(crate) use boundary::BoundaryCache;
pub(crate) use overlay::SelectionOverlay;
pub(crate) use recall::{SelectionRecall, SelectionState};

impl Parfait {
    pub(crate) fn retain_selection_render(&mut self, previous: u64) {
        let revision = self.documents.active_session.document.revision;
        if self.render_cache.rendered == previous {
            self.render_cache.rendered = revision;
        }
        if self.render_cache.preview_revision == previous {
            self.render_cache.preview_revision = revision;
        }
    }
    pub(crate) fn pixel_selection_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        if self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
            || self.dialog_open()
            || self.workspace.dragging.is_some()
            || self.workspace.resizing
        {
            return Some("그리기와 창 조작을 마친 뒤 선택 범위를 바꿔 주세요.");
        }
        if command == Command::Reselect {
            let session = &self.documents.active_session;
            let document = &session.document;
            if document.selection.is_some() {
                return Some("현재 선택 범위를 먼저 해제해 주세요.");
            }
            let Some(coverage) = session.selection_recall.coverage(document)
            else {
                return Some("이 그림에서 다시 선택할 영역이 없습니다.");
            };
            let canvas = u64::from(document.width) * u64::from(document.height);
            if self.tabs.enabled
                && self.documents.logical_bytes().saturating_add(canvas)
                    > self.documents.logical_limit
            {
                return Some("열린 그림의 선택 범위 메모리 한도를 초과합니다.");
            }
            return parfait_storage::selection_update_error(
                document,
                matches!(coverage, parfait_core::MaskCoverage::Dense(_)),
            );
        }
        if matches!(
            command,
            Command::Deselect
                | Command::InvertSelection
                | Command::LayerSelectionAdd
                | Command::LayerSelectionSubtract
                | Command::LayerSelectionIntersect
        ) && self.documents.active_session.document.selection.is_none()
        {
            return Some("먼저 선택 범위를 만들어 주세요.");
        }
        if matches!(
            command,
            Command::LayerMaskOutsideSelection | Command::LayerMaskSelection
        ) {
            if self.selected_layer_mask().count_ones() != 1 {
                return Some("마스크를 만들 레이어 하나를 선택해 주세요.");
            }
            return parfait_storage::layer_mask_creation_error(
                &self.documents.active_session.document,
                self.documents.active_session.document.active,
            );
        }
        if command == Command::Deselect {
            return None;
        }
        parfait_storage::selection_update_error(
            &self.documents.active_session.document,
            command != Command::SelectAll,
        )
    }

    pub(crate) fn execute_pixel_selection(&mut self, command: Command) {
        if let Some(reason) = self.pixel_selection_reason(command) {
            self.notice = Some(reason.into());
            return;
        }
        if command == Command::SelectAll {
            self.reset_selection_launcher_position();
        }
        let selected = self.selected_layer_mask();
        let revision = self.documents.active_session.document.revision;
        let recalled = if command == Command::Reselect {
            self.documents
                .active_session
                .selection_recall
                .coverage(&self.documents.active_session.document)
                .cloned()
        } else {
            None
        };
        self.edit_named(command.label(), |document| {
            if let Some(mode) = command.selection_mode() {
                document.selection_from_layers(selected, mode);
            } else {
                match command {
                    Command::SelectAll => {
                        document.select_all_pixels();
                    }
                    Command::Deselect => {
                        document.deselect_pixels();
                    }
                    Command::Reselect => {
                        document.set_selection(recalled);
                    }
                    Command::InvertSelection => {
                        document.invert_pixel_selection();
                    }
                    Command::LayerMaskOutsideSelection
                    | Command::LayerMaskSelection => {
                        document.create_mask_from_selection(
                            document.active,
                            command == Command::LayerMaskOutsideSelection,
                        );
                    }
                    _ => unreachable!(),
                }
            }
        });
        if !matches!(
            command,
            Command::LayerMaskOutsideSelection | Command::LayerMaskSelection
        ) {
            self.retain_selection_render(revision);
        }
        if matches!(
            command,
            Command::LayerMaskOutsideSelection | Command::LayerMaskSelection
        ) {
            self.documents.active_session.editing.mask_target = Some(
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .id,
            );
            self.documents.active_session.editing.mask_overlay = None;
        } else if self.documents.active_session.document.selection.is_none()
            && command != Command::Deselect
        {
            self.notice = Some("선택 범위가 작성되지 않았습니다.".into());
        } else if command.selection_mode() == Some(SelectionMode::Replace) {
            self.notice = None;
        }
    }
}

#[cfg(test)]
mod tests;
