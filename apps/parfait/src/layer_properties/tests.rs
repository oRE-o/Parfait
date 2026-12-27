use super::*;
use crate::workspace::Palette;

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            ui.set_width(170.);
            ui.add_enabled_ui(!app.dialog_open(), |ui| {
                app.palette(ui, Palette::LayerProperties, 220.)
            });
            app.layer_details_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
}

fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    id: impl std::hash::Hash + std::fmt::Debug,
) {
    frame(app, ctx, vec![]);
    let rect: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new(id))).unwrap();
    assert!(rect.right() <= 170., "{rect:?}");
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(rect.center()),
                egui::Event::PointerButton {
                    pos: rect.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn mask_switches_use_active_target_and_settings_cancel_preserves_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 8);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    click(&mut app, &ctx, ("layer_command", Command::LayerMaskRevealAll));
    assert!(app.editing_layer_mask());
    click(&mut app, &ctx, ("flat_icon", "레이어 편집 · Edit layer"));
    assert!(!app.editing_layer_mask());
    click(&mut app, &ctx, ("flat_icon", "마스크 편집 · Edit mask"));
    assert!(app.editing_layer_mask());
    let before = app.documents.active_session.document.clone();
    let overlay = app.active_mask_overlay();
    click(&mut app, &ctx, ("layer_command", Command::ShowMaskArea));
    assert_ne!(app.active_mask_overlay(), overlay);
    assert_eq!(app.documents.active_session.document, before);
    click(&mut app, &ctx, ("layer_command", Command::LayerMaskEnabled));
    assert!(!app.command_selected(Command::LayerMaskEnabled));
    app.undo();
    assert!(app.command_selected(Command::LayerMaskEnabled));
    click(&mut app, &ctx, "properties_details");
    assert!(app.dialog_open());
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![egui::Event::Text("보류".into())]);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(!app.dialog_open());
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert!(!app.command_selected(Command::LayerMaskEnabled));
}

#[test]
fn multi_lock_is_one_edit_and_switching_target_cannot_collapse_selection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 8);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(Command::NewLayer, &ctx);
    app.execute_command(Command::LayerMaskRevealAll, &ctx);
    app.set_layer_selection(6, 2);
    click(&mut app, &ctx, ("flat_icon", "레이어 편집 · Edit layer"));
    assert!(app.editing_layer_mask());
    assert_eq!(app.selected_layer_mask(), 6);
    let before = app.documents.active_session.document.clone();
    click(&mut app, &ctx, ("layer_command", Command::LayerLock));
    assert!(
        app.documents.active_session.document.layers[1..]
            .iter()
            .all(|l| l.locked)
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn distinct_mask_icons_render_at_small_sizes_with_bilingual_labels() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let keys = crate::shortcuts::Keymap::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let font =
            egui::FontId::new(11., egui::FontFamily::Name("icons".into()));
        ui.ctx().fonts_mut(|fonts| {
            let mut glyph = |s: &str| {
                fonts
                    .layout_no_wrap(
                        s.into(),
                        font.clone(),
                        egui::Color32::WHITE,
                    )
                    .rows[0]
                    .glyphs[0]
                    .uv_rect
            };
            let missing = glyph("\u{10ffff}");
            let enable = glyph(Icon::MaskEnabled.glyph());
            let overlay = glyph(Icon::MaskOverlay.glyph());
            assert_ne!(enable, missing);
            assert_ne!(overlay, missing);
            assert_ne!(enable, overlay);
        });
    });
    output.textures_delta.clear();
    for cmd in [
        Command::LayerMaskEnabled,
        Command::ShowMaskArea,
        Command::PaletteLayerProperties,
        Command::LayerDetails,
    ] {
        assert!(keys.tooltip(cmd).contains(cmd.label()), "{cmd:?}");
        assert!(
            keys.tooltip(cmd).contains(crate::menus::menu_label(cmd)),
            "{cmd:?}"
        );
    }
}

#[test]
fn selection_shortcuts_create_complementary_masks_and_undo_preserves_pixels() {
    for (command, value) in [
        (Command::LayerMaskOutsideSelection, 78),
        (Command::LayerMaskSelection, 177),
        (Command::LayerMaskHideAll, 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(8, 8);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.documents
            .active_session
            .document
            .set_selection(Some(parfait_core::MaskCoverage::Uniform(78)));
        let before = app.documents.active_session.document.clone();
        click(&mut app, &ctx, ("layer_command", command));
        let result = &app.documents.active_session.document.layers[1];
        assert_eq!(result.mask.as_ref().unwrap().coverage.value(0), value);
        assert!(std::sync::Arc::ptr_eq(
            &before.layers[1].pixels,
            &result.pixels
        ));
        assert!(app.editing_layer_mask());
        app.undo();
        assert!(app.documents.active_session.document.same_edit_state(&before));
    }
}
