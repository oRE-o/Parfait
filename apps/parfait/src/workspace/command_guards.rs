use super::*;
use crate::shortcuts::{Chord, Command};

#[test]
fn history_palette_body_uses_real_workspace_gestures_while_app_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(4, 4);
    app.edit_named("Layer opacity", |doc| doc.layers[1].opacity = 0.5);
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut workspace = std::mem::take(&mut app.workspace);
    let panel = workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::History)
        .unwrap();
    panel.visible = true;
    panel.location = Location::Floating;
    let frame = |workspace: &mut Workspace, app: &mut Parfait| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(320., 480.),
                )),
                events: [true, false]
                    .map(|pressed| egui::Event::Key {
                        key: egui::Key::Home,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    })
                    .to_vec(),
                ..Default::default()
            },
            |ui| {
                ui.set_width(220.);
                workspace.shell(ui, app, Palette::History);
            },
        );
        out.textures_delta.clear();
    };
    frame(&mut workspace, &mut app);
    let detail = || {
        ctx.data(|d| {
            d.get_temp::<(egui::Id, Rect, Rect, String, bool)>(egui::Id::new((
                "history_row_detail",
                0u64,
            )))
        })
        .unwrap()
    };
    for blocker in 0..3 {
        workspace.dragging = (blocker == 0).then_some(Palette::Color);
        workspace.native_pointer = (blocker == 1).then_some((
            Palette::Color,
            native_drag::Pointer {
                point: egui::pos2(400., 300.),
                released: false,
            },
        ));
        workspace.resizing = blocker == 2;
        assert!(!app.workspace.has_drag() && !app.workspace.resizing);
        let focus = detail().0;
        ctx.memory_mut(|m| m.request_focus(focus));
        frame(&mut workspace, &mut app);
        assert!(!detail().4);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert_eq!(app.documents.active_session.history.state_id(), state);
    }
    workspace.dragging = None;
    workspace.native_pointer = None;
    workspace.resizing = false;
    frame(&mut workspace, &mut app);
    assert!(detail().4);
}

#[test]
fn native_palette_drag_blocks_commands_file_opens_and_both_shortcut_routes() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.tabs.enabled = true;
    app.documents.active_session.document = parfait_core::Document::new(8, 8);
    app.documents.active_session.document.add_layer();
    app.set_layer_selection(6, 1);
    app.edit(|d| d.layers[1].opacity = 0.5);
    app.undo();
    app.set_layer_selection(6, 1);
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let path = dir.path().join("queued.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([1, 2, 3, 255]))
        .save(&path)
        .unwrap();
    app.queue_artwork_files(vec![path.clone()]).unwrap();
    app.workspace.native_pointer = Some((
        Palette::Color,
        native_drag::Pointer { point: egui::pos2(400., 300.), released: false },
    ));
    assert!(app.workspace.dragging.is_none());
    assert!(app.workspace.has_drag());
    let ctx = egui::Context::default();
    for command in [
        Command::ExportJpeg,
        Command::ExportPng,
        Command::ExportPsd,
        Command::ExportPsdFlattened,
        Command::MinimizeWindow,
        Command::ToggleMaximizeWindow,
        Command::BringAllWindowsForward,
        Command::NewLayer,
        Command::NewLayerFolder,
        Command::MoveLayerUp,
        Command::SelectAll,
        Command::EditCanvasSize,
        Command::ConvertToDrawingColor,
        Command::LayerMaskRevealAll,
        Command::ImportBrushes,
        Command::FormatHub,
        Command::ToolKeyPresets,
        Command::ShortcutPresets,
        Command::PreferencePresets,
        Command::ImportImage,
        Command::ImportImageLayer,
        Command::PlaceImageLayer,
        Command::NewFromClipboard,
    ] {
        assert!(app.command_disabled_reason(command).is_some(), "{command:?}");
        app.execute_command(command, &ctx);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert!(!app.dialog_open());
        assert!(app.exports.pending.is_none());
    }
    app.select_layer_target(0, false);
    assert_eq!(app.documents.active_session.document.active, before.active);
    app.execute_tree_collection(Command::DeleteLayer, 2);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.queue_artwork_files(vec![path.clone()]).is_err());
    assert!(
        app.queue_recent_file(path, crate::file_opens::Kind::Image).is_err()
    );
    app.poll_artwork_opens(&ctx);
    assert_eq!(app.image_import.reserved_bytes(), 0);

    app.keymap
        .assign(
            Command::NewDrawing,
            None,
            Chord::new(egui::Key::F8, false, false, false),
            true,
        )
        .unwrap();
    let frame = |app: &mut Parfait, child: bool, key: bool| {
        let viewport = if child {
            Palette::Color.viewport_id()
        } else {
            egui::ViewportId::ROOT
        };
        let mut raw = egui::RawInput {
            viewport_id: viewport,
            events: if key {
                [true, false]
                    .map(|pressed| egui::Event::Key {
                        key: egui::Key::F8,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    })
                    .to_vec()
            } else {
                vec![]
            },
            ..Default::default()
        };
        raw.viewports.entry(Palette::Color.viewport_id()).or_default().parent =
            Some(egui::ViewportId::ROOT);
        let mut output = ctx.run_ui(raw, |ui| {
            if child {
                app.capture_palette_shortcuts(ui.ctx());
            } else {
                app.process_palette_shortcuts(ui.ctx());
                app.shortcuts(ui.ctx());
            }
        });
        output.textures_delta.clear();
    };
    // The root must ignore keys while the header owns the pointer. Native keys
    // already captured before the drag are also discarded at root dispatch.
    frame(&mut app, false, true);
    assert!(!app.dialog_open());
    app.workspace.native_pointer = None;
    frame(&mut app, true, true);
    app.workspace.native_pointer = Some((
        Palette::Color,
        native_drag::Pointer { point: egui::pos2(400., 300.), released: false },
    ));
    frame(&mut app, false, false);
    assert!(!app.dialog_open());
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(app.documents.active_session.history.can_redo());

    app.workspace.native_pointer = None;
    frame(&mut app, false, false);
    assert!(!app.dialog_open(), "blocked keys must not replay after release");
    frame(&mut app, false, true);
    assert!(
        app.new_drawing.is_some(),
        "fresh root keys must work after release"
    );
    app.new_drawing = None;
    app.poll_artwork_opens(&ctx);
    assert!(app.image_import.reserved_bytes() > 0);
}
