//! Active-layer settings and selection-wide switches share the same commands
//! as the Layers palette. Only the settings dialog owns a transient draft.
use crate::{
    app::Parfait,
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui;

impl Parfait {
    pub(crate) fn layer_flag_buttons(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.x = 2.;
        for (icon, command) in [
            (Icon::Clipping, Command::LayerClipping),
            (Icon::Reference, Command::LayerReference),
            (Icon::LayerDraft, Command::LayerDraft),
            (Icon::Lock, Command::LayerLock),
            (Icon::AlphaLock, Command::LayerAlphaLock),
        ] {
            self.layer_command_icon(ui, icon, command);
        }
    }

    pub(crate) fn layer_properties(&mut self, ui: &mut egui::Ui) {
        let doc = &self.documents.active_session.document;
        let active = doc.active;
        let layer = &doc.layers[active];
        let (kind, icon, path) = crate::layers::layer_identity(doc, active);
        let name = crate::ui_text::display_name(&layer.name);
        let count = self.selected_layer_mask().count_ones();
        let has_mask = layer.mask.is_some();
        let has_selection = doc.selection.is_some();
        let special = layer.kind.is_selection() || layer.kind.is_paper();
        let summary = format!(
            "{}  ·  {:.0}%",
            crate::layer_controls::blend_label(layer.blend_mode),
            layer.opacity * 100.
        );
        ui.spacing_mut().item_spacing = egui::vec2(3., 3.);
        ui.horizontal(|ui| {
            let (rect, r) = ui.allocate_exact_size(
                egui::Vec2::splat(22.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(ui, rect, icon, false, 22.);
            r.on_hover_text(kind);
            let info = if path.is_empty() {
                format!("{kind}\n{name}")
            } else {
                format!("{kind}\n{path} / {name}")
            };
            ui.add(
                egui::Label::new(egui::RichText::new(name).strong()).truncate(),
            )
            .on_hover_text(info);
        });
        ui.horizontal(|ui| {
            self.layer_color_menu(ui, active);
            if count > 1 {
                ui.label(format!("{count}개 선택")).on_hover_text(
                    "스위치와 구분 색상은 선택 전체에 적용합니다.\n설정과 마스크는 활성 레이어만 변경합니다.",
                );
            } else if special {
                ui.label(kind);
            } else {
                ui.add(egui::Label::new(summary).truncate());
            }
        });
        ui.horizontal_wrapped(|ui| {
            self.layer_command_icon(ui, Icon::Eye, Command::LayerVisibility);
            self.layer_flag_buttons(ui);
        });
        if special {
            return;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let command = Command::LayerDetails;
            let reason = self.command_disabled_reason(command);
            let response = ui
                .add_enabled(
                    reason.is_none(),
                    egui::Button::new(if count > 1 {
                        "활성 레이어 설정…"
                    } else {
                        "기본 설정…"
                    }),
                )
                .on_hover_text(self.keymap.tooltip(command));
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("properties_details"),
                    response.rect,
                )
            });
            if response.clicked() {
                self.execute_command(command, ui.ctx());
            }
            if let Some(reason) = reason {
                response.on_disabled_hover_text(reason);
            }
            ui.menu_button("마스크", |ui| self.layer_mask_menu(ui));
        });
        if !has_mask {
            ui.horizontal_wrapped(|ui| {
                self.layer_command_icon(
                    ui,
                    Icon::LayerMask,
                    Command::LayerMaskRevealAll,
                );
                self.layer_command_icon(
                    ui,
                    Icon::MaskHideAll,
                    Command::LayerMaskHideAll,
                );
                if has_selection {
                    ui.separator();
                    self.layer_command_icon(
                        ui,
                        Icon::MaskOutside,
                        Command::LayerMaskOutsideSelection,
                    );
                    self.layer_command_icon(
                        ui,
                        Icon::MaskInside,
                        Command::LayerMaskSelection,
                    );
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                let masking = self.editing_layer_mask();
                ui.add_enabled_ui(count == 1, |ui| {
                    for (target, icon, label) in [
                        (false, Icon::Layers, "레이어 편집 · Edit layer"),
                        (true, Icon::LayerMask, "마스크 편집 · Edit mask"),
                    ] {
                        if widgets::flat_icon(
                            ui,
                            icon,
                            masking == target,
                            label,
                            22.,
                        )
                        .clicked()
                        {
                            self.select_layer_target(active, target);
                        }
                    }
                })
                .response
                .on_disabled_hover_text(
                    "편집 대상을 바꾸려면 레이어 하나만 선택하세요.",
                );
                self.layer_command_icon(
                    ui,
                    Icon::MaskEnabled,
                    Command::LayerMaskEnabled,
                );
                self.layer_command_icon(
                    ui,
                    Icon::MaskOverlay,
                    Command::ShowMaskArea,
                );
                ui.small(if masking {
                    "마스크 편집"
                } else {
                    "레이어 편집"
                });
            });
        }
    }
}
#[cfg(test)]
mod tests;
