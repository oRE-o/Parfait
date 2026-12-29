use crate::{
    app::Parfait,
    shortcuts::{Category, Command},
    widgets::{self, Icon},
};
use eframe::egui;

#[cfg(test)]
mod tests;

impl Parfait {
    fn tree_command_disabled_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        self.tree_flag_reason(command)
    }

    pub(crate) fn command_disabled_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        if matches!(command, Command::QuickMask | Command::CancelQuickMask) {
            return self.quick_mask_reason(command);
        }
        if matches!(
            command,
            Command::SaveSelectionLayer | Command::LoadSelectionLayer
        ) {
            return self.selection_layer_reason(command);
        }
        if command == Command::DefineBrush {
            return self.canvas_brush_reason();
        }
        if command == Command::ExportBrushSet {
            return self.pack_reason();
        }
        if command == Command::ExportBrush {
            return self.brush_export_reason();
        }
        if command == Command::FormatHub {
            return self.brush_exchange_reason();
        }
        if command == Command::ImportBrushes {
            return self.tip_import_reason();
        }
        if command == Command::RevertProject {
            return self.project_revert_reason();
        }
        if command == Command::NewFromClipboard {
            return self.clipboard_import_reason();
        }
        if command.is_window_command()
            || matches!(command, Command::About | Command::Notices)
        {
            if self.dialog_open() {
                return Some("현재 편집 창을 마쳐 주세요.");
            }
            if self.workspace.has_drag() || self.workspace.resizing {
                return Some("팔레트 이동·크기 조절을 마쳐 주세요.");
            }
            if !self.documents.is_empty()
                && (self.documents.active_session.editing.stroke.is_some()
                    || self
                        .documents
                        .active_session
                        .layer_ui
                        .list
                        .owns_pointer())
            {
                return Some("현재 그리기·레이어 이동을 마쳐 주세요.");
            }
            return None;
        }
        if matches!(
            command,
            Command::ImportImage
                | Command::ImportImageLayer
                | Command::PlaceImageLayer
        ) {
            if command != Command::ImportImage && self.documents.is_empty() {
                return Some("열린 그림이 없습니다.");
            }
            return self.image_import_reason(command != Command::ImportImage);
        }
        if command == Command::Quit {
            return self.dialog_open().then_some("현재 편집 창을 마쳐 주세요.");
        }
        if self.documents.is_empty() {
            return if matches!(
                command,
                Command::NewDrawing | Command::OpenProject
            ) {
                None
            } else {
                Some("Open a drawing first.")
            };
        }
        if matches!(
            command,
            Command::ParentPaletteColor | Command::CanvasPaletteColor
        ) {
            return self.palette_display_reason(command);
        }
        if matches!(
            command,
            Command::ShowCommandBar
                | Command::RegisterWorkspace
                | Command::ManageWorkspaces
                | Command::WorkspaceFiles
                | Command::PreviousWorkspace
                | Command::IllustrationWorkspace
                | Command::ComicWorkspace
                | Command::WorkspacePresets
                | Command::LockDockWidth
                | Command::LockDockHeight
                | Command::LockPalettePlacement
                | Command::ResetPaletteLayout
        ) {
            if command == Command::ShowCommandBar
                && (self.settings.reordering_bar()
                    || self
                        .documents
                        .active_session
                        .view
                        .canvas_gesture_active())
            {
                return Some("커맨드 바 또는 캔버스 이동을 마쳐 주세요.");
            }
            return self.workspace_disabled_reason(command);
        }
        if matches!(
            command,
            Command::ColorSettings
                | Command::SwitchInk
                | Command::ToggleTransparentInk
                | Command::ColorSlider
                | Command::ColorMixing
                | Command::SearchLayers
                | Command::ColorSet
                | Command::ColorHistory
                | Command::IntermediateColor
                | Command::ApproximateColor
        ) {
            if self.dialog_open() {
                return Some("현재 편집 창을 마쳐 주세요.");
            }
            if self.workspace.has_drag()
                || self.workspace.resizing
                || self.documents.active_session.layer_ui.list.owns_pointer()
                || self.documents.active_session.editing.stroke.is_some()
            {
                return Some("현재 그리기·팔레트·레이어 이동을 마쳐 주세요.");
            }
            return (command == Command::ColorSettings
                && self.tools.color_slot == 2)
                .then_some("투명색은 색상 값을 변경할 수 없습니다.");
        }
        if matches!(
            command,
            Command::AlwaysShowTabs | Command::CanvasScrollbars
        ) {
            if command == Command::AlwaysShowTabs && !self.tabs.enabled {
                return Some(
                    "여러 그림을 여는 작업 공간에서 사용할 수 있습니다.",
                );
            }
            if self.documents.active_session.view.canvas_gesture_active() {
                return Some("캔버스 이동을 마쳐 주세요.");
            }
            return self.workspace_disabled_reason(command);
        }
        if matches!(
            command,
            Command::NextCanvas
                | Command::PreviousCanvas
                | Command::CloseCanvas
        ) {
            if !self.tabs.enabled {
                return Some(
                    "여러 그림을 여는 작업 공간에서 사용할 수 있습니다.",
                );
            }
            if self.dialog_open() {
                return Some("현재 편집 창을 마쳐 주세요.");
            }
            if command != Command::CloseCanvas
                && self.documents.tab_order.len() < 2
            {
                return Some("열린 그림이 하나뿐입니다.");
            }
            return None;
        }
        if matches!(
            command,
            Command::ExportPng
                | Command::SaveCopyBmp
                | Command::SaveCopyTiff
                | Command::SaveCopyTarga
                | Command::SaveCopyWebP
                | Command::ExportBmp
                | Command::ExportTiff
                | Command::ExportTarga
                | Command::ExportWebP
                | Command::SaveCopyProject
                | Command::SaveCopyPng
                | Command::SaveCopyJpeg
                | Command::ExportJpeg
                | Command::ExportPsd
                | Command::ExportPsdFlattened
        ) {
            if self.exports.pending.is_some() {
                return Some("진행 중인 복제 저장·내보내기를 마쳐 주세요.");
            }
            if command == Command::SaveCopyProject
                && self.has_pending_region_edit()
            {
                return Some("영역 계산이 끝난 뒤 복제 저장해 주세요.");
            }
            if self.dialog_open() {
                return Some("현재 편집 창을 마쳐 주세요.");
            }
            if self.workspace.has_drag() || self.workspace.resizing {
                return Some("팔레트 이동·크기 조절을 마쳐 주세요.");
            }
        }
        if command.is_image_edit() {
            return self.image_edit_reason(command);
        }
        if command.is_pixel_selection() {
            return self.pixel_selection_reason(command);
        }
        if self.documents.active_session.editing.stroke.is_some() {
            return Some("Finish the current stroke first.");
        }
        if let Some(kind) = command.native_kind()
            && self.native_tool_target(kind).is_none()
        {
            return Some("이 종류의 보조 도구가 없습니다.");
        }
        if let Some(reason) = self.tree_command_disabled_reason(command) {
            return Some(reason);
        }
        if let Some(conversion) = command.raster_conversion(self.brush.color) {
            return self.raster_conversion_disabled_reason(conversion);
        }
        if command == Command::ClearEditingTarget {
            return self.command_disabled_reason(
                if self.editing_layer_mask() {
                    Command::ClearLayerMask
                } else {
                    Command::ClearLayer
                },
            );
        }
        if command.category() == Category::Layer {
            let mask = self.selected_layer_mask();
            if !self.documents.active_session.document.has_non_raster_layers()
                && command == Command::LayerClipping
                && !self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .clipped
                && self
                    .documents
                    .active_session
                    .document
                    .layers
                    .iter()
                    .enumerate()
                    .any(|(index, _)| {
                        mask & (1 << index) != 0
                            && !self.documents.active_session.document.layers
                                [..index]
                                .iter()
                                .enumerate()
                                .any(|(below, layer)| {
                                    mask & (1 << below) == 0 && !layer.clipped
                                })
                    })
            {
                return Some(
                    "Keep an unclipped base layer below every selected clipping layer.",
                );
            }
            if mask.count_ones() > 1
                && matches!(
                    command,
                    Command::MoveLayerUp | Command::MoveLayerDown
                )
            {
                if self.documents.active_session.editing.stroke.is_some()
                    || self.dialog_open()
                    || self
                        .documents
                        .active_session
                        .layer_ui
                        .list
                        .owns_pointer()
                    || self.workspace.has_drag()
                    || self.workspace.resizing
                {
                    return Some("Finish the current gesture or dialog first.");
                }
                let can_move =
                    (0..self.documents.active_session.document.layers.len())
                        .any(|index| {
                            if mask & (1 << index) == 0 {
                                return false;
                            }
                            let next = if command == Command::MoveLayerUp {
                                index.checked_add(1).filter(|index| {
                                    *index
                                        < self
                                            .documents
                                            .active_session
                                            .document
                                            .layers
                                            .len()
                                })
                            } else {
                                index.checked_sub(1)
                            };
                            next.is_some_and(|index| mask & (1 << index) == 0)
                        });
                return if can_move {
                    None
                } else {
                    Some("The selected layers are already at this boundary.")
                };
            }
            if let Some(reason) = self.layer_command_disabled_reason(
                command,
                self.documents.active_session.document.active,
            ) {
                return Some(reason);
            }
            match command {
                Command::DeleteLayer
                    if mask.count_ones() as usize
                        >= self
                            .documents
                            .active_session
                            .document
                            .layers
                            .len() =>
                {
                    return Some("Keep at least one layer in the drawing.");
                }
                Command::DuplicateLayer => {
                    return self.layer_copy_error(mask);
                }
                _ => {}
            }
            return None;
        }
        match command {
            Command::Undo
                if !self.documents.active_session.history.can_undo()
                    && !self.has_pending_region_edit()
                    && !self.has_polyline_selection() =>
            {
                Some("There is no earlier edit to undo.")
            }
            Command::Redo
                if !self.documents.active_session.history.can_redo() =>
            {
                Some("There is no later edit to redo.")
            }
            _ => None,
        }
    }

    pub(crate) fn layer_command_disabled_reason(
        &self,
        command: Command,
        layer: usize,
    ) -> Option<&'static str> {
        if self.documents.active_session.editing.stroke.is_some() {
            return Some("Finish the current stroke first.");
        }
        if self.documents.active_session.layer_ui.list.owns_pointer() {
            return Some("Finish the layer drag first.");
        }
        if self.dialog_open() {
            return Some("Close the current dialog before editing layers.");
        }
        if self.workspace.has_drag() || self.workspace.resizing {
            return Some("Finish moving or resizing the palette first.");
        }
        if let Some(action) = command.layer_combine() {
            if matches!(
                action,
                parfait_core::LayerCombine::TransferDown
                    | parfait_core::LayerCombine::MergeDown
            ) && self.selected_layer_mask().count_ones() != 1
            {
                return Some(
                    "Select one active layer, or use Merge selected layers.",
                );
            }
            if action == parfait_core::LayerCombine::CopyVisible
                && let Some(reason) = parfait_storage::layer_growth_error(
                    &self.documents.active_session.document,
                    "Visible copy".len(),
                )
            {
                return Some(reason);
            }
            return self
                .documents
                .active_session
                .document
                .layer_combine_reason(action, self.selected_layer_mask());
        }
        let Some(target) =
            self.documents.active_session.document.layers.get(layer)
        else {
            return Some("The target layer no longer exists.");
        };
        if target.kind.is_selection()
            && matches!(
                command,
                Command::LayerDetails
                    | Command::LayerClipping
                    | Command::LayerReference
                    | Command::LayerDraft
                    | Command::LayerAlphaLock
            )
        {
            return Some(
                "선택 레이어에는 영역 표시·잠금·이름과 표시 색상을 설정할 수 있습니다.",
            );
        }
        if target.kind.is_paper()
            && matches!(
                command,
                Command::LayerDetails
                    | Command::LayerAlphaLock
                    | Command::LayerClipping
                    | Command::LayerReference
                    | Command::LayerDraft
            )
        {
            return Some("용지에는 색과 표시, 잠금만 설정할 수 있습니다.");
        }
        if target.kind != parfait_core::LayerKind::Raster
            && command == Command::LayerAlphaLock
        {
            return Some(
                "투명 픽셀 잠금은 픽셀 레이어에서 사용할 수 있습니다.",
            );
        }
        if self.documents.active_session.document.has_non_raster_layers() {
            if matches!(
                command,
                Command::DeleteLayer
                    | Command::MoveLayerUp
                    | Command::MoveLayerDown
                    | Command::MoveActiveLayerUp
                    | Command::MoveActiveLayerDown
                    | Command::MoveActiveLayerToTop
                    | Command::MoveActiveLayerToBottom
            ) {
                return self.tree_collection_reason(command, 1 << layer);
            }
            if command == Command::LayerAlphaLock
                && target.kind == parfait_core::LayerKind::Folder
            {
                return Some(
                    "투명 픽셀 잠금은 픽셀 레이어에서 사용할 수 있습니다.",
                );
            }
            if command == Command::LayerClipping
                && !target.clipped
                && self
                    .documents
                    .active_session
                    .document
                    .layer_clipping_base_below(layer, 0)
                    .is_none()
            {
                return Some(
                    "같은 폴더 안에 통과 모드가 아닌 클리핑 기반을 남겨 주세요.",
                );
            }
        }
        if command.is_layer_mask() {
            return self.mask_command_disabled_reason(command, layer);
        }
        match command {
            Command::NewLayerFolder
            | Command::GroupLayersInFolder
            | Command::UngroupLayerFolder => {
                self.folder_command_reason(command)
            }
            Command::NewLayer => {
                let parent = if target.kind == parfait_core::LayerKind::Folder {
                    Some(layer)
                } else {
                    target.parent.and_then(|id| {
                        self.documents.active_session.document.layer_index(id)
                    })
                };
                if parent.is_some_and(|index| {
                    !self
                        .documents
                        .active_session
                        .document
                        .layer_ancestors_unlocked(index)
                }) {
                    return Some(
                        "Unlock the parent folder before inserting a layer.",
                    );
                }
                parfait_storage::layer_growth_error(
                    &self.documents.active_session.document,
                    "Layer ".len()
                        + self
                            .documents
                            .active_session
                            .document
                            .layers
                            .len()
                            .ilog10() as usize
                        + 1,
                )
            }
            Command::DuplicateLayer => self.layer_copy_error(1 << layer),
            Command::DeleteLayer
                if self.documents.active_session.document.layers.len() == 1 =>
            {
                Some("Keep at least one layer in the drawing.")
            }
            Command::MoveLayerUp
            | Command::MoveActiveLayerUp
            | Command::MoveActiveLayerToTop
                if layer + 1
                    == self.documents.active_session.document.layers.len() =>
            {
                Some("This layer is already at the top.")
            }
            Command::MoveLayerDown
            | Command::MoveActiveLayerDown
            | Command::MoveActiveLayerToBottom
                if layer == 0 =>
            {
                Some("This layer is already at the bottom.")
            }
            Command::SelectLayerAbove | Command::SelectLayerBelow
                if self.documents.active_session.document.layers.len() == 1 =>
            {
                Some("There is only one layer in the drawing.")
            }
            Command::LayerClipping
                if !target.clipped
                    && !self.documents.active_session.document.layers
                        [..layer]
                        .iter()
                        .any(|layer| !layer.clipped) =>
            {
                Some("There is no unclipped base layer below this layer.")
            }
            _ => None,
        }
    }

    pub(crate) fn execute_layer_command(
        &mut self,
        command: Command,
        layer: usize,
    ) {
        if self.documents.active_session.document.has_non_raster_layers()
            && matches!(
                command,
                Command::DeleteLayer
                    | Command::MoveLayerUp
                    | Command::MoveLayerDown
            )
        {
            self.execute_tree_collection(command, 1 << layer);
            return;
        }
        if let Some(reason) = self.layer_command_disabled_reason(command, layer)
        {
            self.notice = Some(reason.into());
            return;
        }
        if !matches!(
            command,
            Command::DeleteLayer
                | Command::MoveLayerUp
                | Command::MoveLayerDown
                | Command::LayerVisibility
                | Command::LayerLock
                | Command::LayerAlphaLock
                | Command::LayerReference
                | Command::LayerDraft
                | Command::LayerClipping
        ) {
            return;
        }
        let active_before = self.documents.active_session.document.active;
        let revision = self.documents.active_session.document.revision;
        self.edit_named(command.label(), |document| match command {
            Command::DeleteLayer => {
                document.layers.remove(layer);
                if document.active > layer {
                    document.active -= 1;
                } else if document.active == layer {
                    document.active = layer.min(document.layers.len() - 1);
                }
            }
            Command::MoveLayerUp | Command::MoveLayerDown => {
                let destination = if command == Command::MoveLayerUp {
                    layer + 1
                } else {
                    layer - 1
                };
                document.layers.swap(layer, destination);
                if document.active == layer {
                    document.active = destination;
                } else if document.active == destination {
                    document.active = layer;
                }
            }
            Command::LayerVisibility => {
                document.layers[layer].visible = !document.layers[layer].visible
            }
            Command::LayerLock => {
                document.layers[layer].locked = !document.layers[layer].locked
            }
            Command::LayerAlphaLock => {
                document.layers[layer].alpha_locked =
                    !document.layers[layer].alpha_locked
            }
            Command::LayerClipping => {
                document.layers[layer].clipped = !document.layers[layer].clipped
            }
            Command::LayerReference => {
                document.layers[layer].reference =
                    !document.layers[layer].reference
            }
            Command::LayerDraft => {
                document.layers[layer].draft = !document.layers[layer].draft
            }
            _ => unreachable!(),
        });
        if self.documents.active_session.document.active != active_before
            && self.documents.active_session.document.revision == revision
        {
            self.documents.active_session.document.touch();
        }
    }

    pub(crate) fn combine_layer_command(&mut self, command: Command) {
        if let Some(reason) = self.command_disabled_reason(command) {
            self.notice = Some(reason.into());
            return;
        }
        let Some(action) = command.layer_combine() else {
            return;
        };
        let mask = self.selected_layer_mask();
        let revision = self.documents.active_session.document.revision;
        self.edit_named(command.label(), |document| {
            document.combine_layers(action, mask);
        });
        if self.documents.active_session.document.revision != revision {
            self.documents.active_session.layer_ui.list = Default::default();
        }
    }

    pub(crate) fn layer_command_icon(
        &mut self,
        ui: &mut egui::Ui,
        icon: Icon,
        command: Command,
    ) {
        if ui.available_size_before_wrap().x < 22. {
            ui.end_row();
        }
        let reason = self.command_disabled_reason(command);
        let response = ui
            .add_enabled_ui(reason.is_none(), |ui| {
                widgets::flat_icon(
                    ui,
                    icon,
                    self.command_selected(command),
                    self.keymap.tooltip(command),
                    22.,
                )
            })
            .inner;
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new(("layer_command", command)),
                response.rect,
            )
        });
        if command == Command::NewLayer {
            response.context_menu(|ui| self.layer_creation_menu(ui));
            response.clone().on_hover_text(
                "우클릭으로 레이어 종류 선택 · Right-click for layer types",
            );
        }
        if response.clicked() {
            self.execute_command(command, ui.ctx());
        }
        if let Some(reason) = reason {
            response.on_disabled_hover_text(reason);
        }
    }
    pub(crate) fn layer_operations_menu(&mut self, ui: &mut egui::Ui) {
        self.command_menu_item(ui, Command::SearchLayers);
        self.layer_preferences_menu_item(ui);
        ui.separator();
        for command in [
            Command::TransferLayerDown,
            Command::MergeLayerDown,
            Command::MergeSelectedLayers,
            Command::MergeVisibleLayers,
            Command::CopyVisibleLayers,
            Command::FlattenImage,
            Command::ClearLayer,
        ] {
            self.command_menu_item(ui, command);
        }
    }
}
