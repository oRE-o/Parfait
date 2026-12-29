//! Keep a two-row toolbar in narrow docks. Secondary commands stay in More.
use crate::{
    app::Parfait,
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui::{self, Ui};

impl Parfait {
    pub(crate) fn layer_toolbars(&mut self, ui: &mut Ui) {
        use Command::*;
        // 22-point targets separated by 2-point gaps. Add the most
        // frequently used editing actions first; never split movement pairs.
        let slots = ((ui.available_width() + 2.) / 24.).floor() as usize;
        ui.horizontal_wrapped(|ui| {
            self.layer_flag_buttons(ui);
            self.layer_command_icon(ui, Icon::LayerDetails, LayerDetails);
            if slots >= 9 {
                self.layer_command_icon(ui, Icon::Up, MoveLayerUp);
                self.layer_command_icon(ui, Icon::Down, MoveLayerDown);
            }
            if slots >= 10 {
                self.layer_command_icon(ui, Icon::Transfer, TransferLayerDown);
            }
            if slots >= 7 {
                self.layer_command_icon(ui, Icon::Search, SearchLayers);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            let button = widgets::flat_icon(
                ui,
                Icon::More,
                false,
                "레이어 조작 · Layer actions",
                22.,
            );
            if ui
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("capture_layer_menu"))
                })
                .unwrap_or(false)
            {
                egui::Popup::open_id(
                    ui.ctx(),
                    egui::Popup::default_response_id(&button),
                );
            }
            egui::Popup::menu(&button).show(|ui| {
                let size = ui.ctx().content_rect().size();
                ui.set_width(
                    (size.x - 30.).clamp(
                        104.,
                        (egui::TextStyle::Button.resolve(ui.style()).size
                            * 17.)
                            .max(246.),
                    ),
                );
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                ui.spacing_mut().item_spacing.y = 2.;
                egui::ScrollArea::vertical()
                    .max_height((size.y - 34.).clamp(38., 522.))
                    .min_scrolled_height(32.)
                    .show(ui, |ui| {
                        ui.menu_button("새 레이어", |ui| {
                            self.layer_creation_menu(ui)
                        });
                        ui.separator();
                        self.command_menu_item(ui, DuplicateLayer);
                        self.command_menu_item(ui, MoveLayerUp);
                        self.command_menu_item(ui, MoveLayerDown);
                        self.layer_operations_menu(ui);
                        ui.separator();
                        self.command_menu_item(ui, GroupLayersInFolder);
                        self.command_menu_item(ui, UngroupLayerFolder);
                        ui.menu_button("레이어 마스크", |ui| {
                            self.layer_mask_menu(ui)
                        });
                    });
            });
            self.layer_command_icon(ui, Icon::NewLayer, NewLayer);
            if slots >= 8 {
                self.layer_command_icon(ui, Icon::Vector, NewVectorLayer);
            }
            if slots >= 9 {
                self.layer_command_icon(ui, Icon::Text, NewTextLayer);
            }
            self.layer_command_icon(ui, Icon::FolderPlus, NewLayerFolder);
            if slots >= 7 {
                self.layer_command_icon(ui, Icon::Copy, DuplicateLayer);
            }
            if slots >= 6 {
                self.layer_command_icon(ui, Icon::Merge, MergeLayerDown);
            }
            self.layer_command_icon(ui, Icon::LayerMask, LayerMaskRevealAll);
            self.layer_command_icon(ui, Icon::Trash, DeleteLayer);
        });
    }

    pub(crate) fn layer_creation_menu(&mut self, ui: &mut Ui) {
        use Command::*;
        for command in [NewLayer, NewVectorLayer, NewTextLayer, NewLayerFolder]
        {
            self.command_menu_item(ui, command);
        }
        ui.separator();
        self.solid_layer_creation_menu(ui);
        self.command_menu_item(ui, SaveSelectionLayer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Id, PointerButton, Pos2, Rect, vec2};

    #[test]
    fn narrow_toolbar_keeps_creation_context_and_search_without_editing() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let original = app.documents.active_session.document.clone();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(180.);
                    app.palette(ui, crate::workspace::Palette::Layers, 490.);
                },
            );
            out.textures_delta.clear();
        };
        let click = |app: &mut Parfait, pos, button| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            frame(app, vec![]);
        };
        let target = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        let control =
            |command: Command| target(Id::new(("layer_command", command)));
        for _ in 0..2 {
            frame(&mut app, vec![]);
        }
        let new = control(Command::NewLayer);
        let search = control(Command::SearchLayers);
        let delete = control(Command::DeleteLayer);
        assert!(
            search.bottom() < new.top()
                && new.top() == delete.top()
                && delete.right() <= 180.
        );
        click(&mut app, new.center(), PointerButton::Secondary);
        frame(&mut app, vec![]);
        for command in [
            Command::NewTextLayer,
            Command::NewVectorLayer,
            Command::SaveSelectionLayer,
        ] {
            let item = target(Id::new(("menu_item", command.label())));
            assert!(screen.contains_rect(item), "{item:?}");
        }
        click(&mut app, egui::pos2(850., 500.), PointerButton::Primary);
        click(&mut app, search.center(), PointerButton::Primary);
        assert!(app.settings.layer_search.is_some());
        assert_eq!(app.documents.active_session.document, original);
    }
}
