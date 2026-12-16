use super::*;
use crate::shortcuts::{Chord, Command};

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
        Command::ImportImage,
        Command::ImportImageLayer,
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
