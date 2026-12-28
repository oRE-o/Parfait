//! Compare only editable preferences, never transient dialog or window state.
use super::{Gesture, Page, Parfait, Section, SettingsDialog, egui};

impl Section {
    pub(super) fn changed(
        self,
        app: &Parfait,
        dialog: &SettingsDialog,
    ) -> bool {
        let (a, b) = (&app.options, &dialog.candidate);
        let (old, new) = (&app.display, &dialog.display);
        match self {
            Self::Modifiers => {
                a.modifier_overrides != b.modifier_overrides
                    || Gesture::ALL.iter().any(|g| g.enabled(a) != g.enabled(b))
            }
            Self::ToolShift => {
                a.spring_tools != b.spring_tools
                    || a.spring_delay_ms != b.spring_delay_ms
            }
            Self::Pressure => app.calibration != dialog.calibration,
            Self::Toolbar => {
                a.show_command_bar != b.show_command_bar
                    || a.toolbar != b.toolbar
                    || a.toolbar_groups != b.toolbar_groups
                    || a.toolbar_dividers != b.toolbar_dividers
            }
            Self::Skin => a.skin != b.skin || a.brightness != b.brightness,
            Self::Accent => a.accent != b.accent,
            Self::Appearance => {
                a.font_size != b.font_size
                    || a.show_planned_menu_items != b.show_planned_menu_items
            }
            Self::DockLocks => a.dock_locks != b.dock_locks,
            Self::Floating => dialog
                .workspace
                .panels
                .iter()
                .any(|p| p.inactive_opacity != app.workspace.opacity_for(p)),
            Self::Memory => false,
            Self::Delay | Self::Recovery => {
                a.autosave_delay_ms != b.autosave_delay_ms
            }
            Self::BrushCursor => old.brush_cursor != new.brush_cursor,
            Self::LayerDensity => a.layer_density != b.layer_density,
            Self::SubtoolDensity => {
                a.subtool_density != b.subtool_density
                    || a.brush_samples != b.brush_samples
            }
            Self::CopyName => a.copy_naming != b.copy_naming,
            Self::FolderBlend => a.folder_through != b.folder_through,
            Self::Mask => {
                a.mask_color != b.mask_color
                    || a.mask_opacity != b.mask_opacity
                    || a.show_new_masks != b.show_new_masks
            }
            Self::Grid => old.grid != new.grid || old.rulers != new.rulers,
            Self::Display => {
                old.pixel_grid != new.pixel_grid
                    || old.scrollbars != new.scrollbars
                    || old.background != new.background
            }
            Self::Rotation => old.rotation_step != new.rotation_step,
            Self::Zoom => old.zoom_levels != new.zoom_levels,
            Self::Navigator => {
                old.navigator_controls != new.navigator_controls
                    || old.navigator_frame != new.navigator_frame
            }
            Self::Typeface => {
                a.font_path != b.font_path || a.font_size != b.font_size
            }
            Self::History => {
                a.remember_recent_files != b.remember_recent_files
                    || a.clipboard_read != b.clipboard_read
                    || a.clipboard_write != b.clipboard_write
            }
        }
    }
}

pub(super) fn changed_groups(
    app: &Parfait,
    dialog: &SettingsDialog,
) -> Vec<(Page, &'static str, Section)> {
    let mut groups = Vec::new();
    for (page, name) in Page::ALL {
        for &section in page.sections() {
            // The autosave delay and font size each have two editors.
            if section == Section::Delay
                || (section == Section::Appearance
                    && app.options.show_planned_menu_items
                        == dialog.candidate.show_planned_menu_items)
            {
                continue;
            }
            if section.changed(app, dialog) {
                groups.push((page, name, section));
            }
        }
    }
    groups
}

impl Parfait {
    pub(in crate::settings) fn preference_changes(
        &self,
        ui: &mut egui::Ui,
        dialog: &mut SettingsDialog,
    ) {
        let groups = changed_groups(self, dialog);
        if groups.is_empty() {
            return;
        }
        let label = format!("변경됨 {}", groups.len());
        let id = egui::Id::new("changes_dropdown");
        let arrow = egui::Atom::custom(id, egui::vec2(10., 8.));
        let button = egui::Button::new((label, arrow)).atom_ui(ui);
        if let Some(rect) = button.rect(id) {
            crate::widgets::dropdown_mark(
                ui,
                rect.center(),
                ui.style().interact(&button).fg_stroke.color,
            );
        }
        let response = button
            .response
            .on_hover_text("아직 저장하지 않은 설정으로 이동 · Review changes");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("preference_changes"), response.rect)
        });
        egui::Popup::menu(&response).show(|ui| {
            ui.set_width(
                (ui.ctx().content_rect().width() - 56.).clamp(150., 310.),
            );
            ui.weak("저장 전 변경 사항");
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(ui.ctx().content_rect().height() * 0.44)
                .show(ui, |ui| {
                    for (page, name, section) in groups {
                        let item = ui.add(
                            egui::Button::new(format!(
                                "{name} · {}",
                                section.title()
                            ))
                            .wrap(),
                        );
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("preference_jump", section)),
                                item.rect,
                            )
                        });
                        if item.clicked() {
                            dialog.page = page;
                            dialog.page_search.clear();
                            dialog.page_search.reveal = Some(section);
                            ui.close();
                            ui.ctx().request_repaint();
                        }
                    }
                });
        });
    }
}
