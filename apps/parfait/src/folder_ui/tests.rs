use super::*;
use eframe::egui;
use parfait_core::Document;

#[test]
fn folder_commands_preserve_selection_history_and_project_roundtrip() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.documents.active_session.document.add_layer();
    app.set_layer_selection(0b110, 2);
    let before = app.documents.active_session.document.clone();
    let context = egui::Context::default();
    app.execute_command(Command::GroupLayersInFolder, &context);
    let folder = app.documents.active_session.document.layers[3].id;
    assert_eq!(
        app.documents.active_session.document.layers[1].parent,
        Some(folder)
    );
    assert_eq!(app.selected_layer_mask(), 1 << 3);
    assert_eq!(app.documents.active_session.history.rows().count(), 2);
    let grouped = app.documents.active_session.document.clone();
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert!(app.documents.active_session.document.same_edit_state(&grouped));
    app.execute_command(Command::DuplicateLayer, &context);
    assert_eq!(app.documents.active_session.document.layers.len(), 7);
    assert!(app.documents.active_session.document.validate());
    app.execute_command(Command::DeleteLayer, &context);
    assert!(app.documents.active_session.document.same_edit_state(&grouped));
    app.execute_command(Command::UngroupLayerFolder, &context);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.undo();
    app.execute_command(Command::NewLayerFolder, &context);
    assert_eq!(
        app.documents.active_session.document.layers
            [app.documents.active_session.document.active]
            .parent,
        Some(folder)
    );
    let path = directory.path().join("tree.parfait");
    app.save_project_to(path.clone()).unwrap();
    let loaded = parfait_storage::Store::open(&path)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(loaded.layers, app.documents.active_session.document.layers);
}

#[test]
fn locked_folder_protects_structure_and_descendants() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.documents
        .active_session
        .document
        .group_layers_in_folder(2, "Folder".into())
        .unwrap();
    app.select_layer(1);
    app.documents.active_session.document.layers[2].locked = true;
    assert!(app.command_disabled_reason(Command::NewLayerFolder).is_some());
    assert!(
        app.command_disabled_reason(Command::GroupLayersInFolder).is_some()
    );
    assert!(app.command_disabled_reason(Command::DeleteLayer).is_some());
}

#[test]
fn previous_preferences_keep_existing_keys_and_new_folder_bindings_roundtrip() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.keymap
        .assign(
            Command::LayerLock,
            None,
            crate::shortcuts::Chord::new(egui::Key::F6, false, false, false),
            false,
        )
        .unwrap();
    app.persist_preferences(true);
    let mut legacy: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    legacy["version"] = 19.into();
    let path = directory.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &legacy.to_string()).unwrap();
    drop(app);
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.keymap.hint(Command::LayerLock), "F6");
    for (command, key) in [
        (Command::NewLayerFolder, egui::Key::F7),
        (Command::GroupLayersInFolder, egui::Key::F8),
        (Command::UngroupLayerFolder, egui::Key::F9),
    ] {
        assert!(app.keymap.hint(command).is_empty());
        app.keymap
            .assign(
                command,
                None,
                crate::shortcuts::Chord::new(key, false, false, false),
                false,
            )
            .unwrap();
    }
    app.persist_preferences(true);
    assert_eq!(
        app.preferences_saved.as_ref().unwrap().version,
        crate::preferences::VERSION
    );
    let keys = app.keymap.clone();
    drop(app);
    let app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    assert!(app.keymap == keys);
}

#[test]
fn folder_blend_default_applies_once_to_new_groups_and_roundtrips() {
    use parfait_core::BlendMode::{Multiply, Normal, Through};
    use parfait_storage::psd;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(2, 2);
    doc.layers[0].pixels = [100, 180, 250, 255].repeat(4).into();
    doc.layers[1].pixels = [245, 180, 30, 255].repeat(4).into();
    doc.layers[1].blend_mode = Multiply;
    let original = doc.clone();
    app.select_layer(1);
    app.options.folder_through = true;
    app.execute_command(Command::GroupLayersInFolder, &ctx);
    let grouped = app.documents.active_session.document.clone();
    assert_eq!(grouped.layers[2].blend_mode, Through);
    assert_eq!(grouped.composite(), original.composite());
    assert_eq!(app.selected_layer_mask(), 4);
    app.options.folder_through = false;
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&original));
    app.redo();
    assert!(app.documents.active_session.document.same_edit_state(&grouped));
    let path = dir.path().join("through.parfait");
    app.save_project_to(path.clone()).unwrap();
    let loaded = parfait_storage::Store::open(&path)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(loaded.layers, grouped.layers);
    let mut bytes = Vec::new();
    psd::write(&loaded, &mut bytes, psd::Options::default(), || false).unwrap();
    let imported = psd::read(&mut std::io::Cursor::new(bytes), || false)
        .unwrap()
        .layered
        .unwrap();
    assert_eq!(imported.layers[2].blend_mode, Through);
    assert_eq!(imported.composite(), original.composite());
    app.execute_command(Command::NewLayerFolder, &ctx);
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layers[doc.active].blend_mode, Normal);
    assert_eq!(doc.layers[doc.active].parent, Some(grouped.layers[2].id));
    app.options.folder_through = true;
    app.execute_command(Command::NewLayerFolder, &ctx);
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layers[doc.active].blend_mode, Through);
    assert_eq!(doc.layers[doc.active + 1].blend_mode, Normal);
    app.undo();
    assert_eq!(app.documents.active_session.document.layers.len(), 4);
}

#[test]
fn folder_blend_drop_guards_and_clipping_preserve_output() {
    use parfait_core::BlendMode::{Normal, Through};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.options.folder_through = true;
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(2, 2);
    doc.add_layer();
    doc.layers[1].pixels = [192, 180, 150, 255].repeat(4).into();
    doc.layers[2].pixels = [19, 80, 155, 255].repeat(4).into();
    doc.layers[2].clipped = true;
    let original = doc.clone();
    app.select_layer(1);
    for cmd in [Command::NewLayerFolder, Command::GroupLayersInFolder] {
        app.execute_folder_command(cmd);
        let doc = &app.documents.active_session.document;
        assert_eq!(doc.composite(), original.composite());
        let empty = cmd == Command::NewLayerFolder;
        assert_eq!(
            doc.layers[2].blend_mode,
            if empty { Through } else { Normal }
        );
        assert_eq!(doc.layers[2].clipped, empty);
        assert!(app.notice.as_deref().unwrap().contains("클리핑"));
        app.undo();
        assert!(
            app.documents.active_session.document.same_edit_state(&original)
        );
        app.select_layer(1);
    }
    app.group_layer_drop(2, 2);
    let doc = &mut app.documents.active_session.document;
    assert_eq!(doc.layers[3].blend_mode, Through);
    assert_eq!(doc.composite(), original.composite());
    doc.layers[3].locked = true;
    let locked = doc.clone();
    app.select_layer(1);
    app.group_layer_drop(2, 2);
    app.execute_folder_command(Command::NewLayerFolder);
    assert!(app.documents.active_session.document.same_edit_state(&locked));
}
