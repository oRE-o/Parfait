use super::*;
use crate::{
    app::Parfait,
    document_session::DocumentSession,
    shortcuts::{Chord, Command},
};
use eframe::egui::{self, Event, Key, Modifiers};
use parfait_core::{CanvasEdit, History};
use std::sync::Arc;

#[test]
fn reselect_restores_fractional_coverage_after_edits_without_undoing_artwork() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    let mut document = Document::new(8, 4);
    let values = Arc::new((0..32).map(|i| (i * 7) as u8).collect::<Vec<_>>());
    document.set_selection(Some(MaskCoverage::Dense(values.clone())));
    app.documents.active_session.document = document;
    let ctx = egui::Context::default();
    assert!(app.command_disabled_reason(Command::Reselect).is_some());
    app.execute_command(Command::Deselect, &ctx);
    app.new_layer();
    let layers = app.documents.active_session.document.layers.clone();
    let composite = app.documents.active_session.document.composite();
    let modifiers = Modifiers {
        command: true,
        ctrl: !cfg!(target_os = "macos"),
        mac_cmd: cfg!(target_os = "macos"),
        shift: true,
        ..Default::default()
    };
    let mut output = ctx.run_ui(
        egui::RawInput {
            events: vec![
                Event::ModifiersChanged(modifiers),
                Event::Key {
                    key: Key::D,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                },
            ],
            ..Default::default()
        },
        |ui| app.shortcuts(ui.ctx()),
    );
    output.textures_delta.clear();
    let Some(MaskCoverage::Dense(restored)) =
        &app.documents.active_session.document.selection
    else {
        panic!("dense selection was not restored")
    };
    assert!(Arc::ptr_eq(restored, &values));
    assert_eq!(restored.as_slice(), values.as_slice());
    assert_eq!(app.documents.active_session.document.layers, layers);
    assert_eq!(app.documents.active_session.document.composite(), composite);
    app.undo();
    assert!(app.documents.active_session.document.selection.is_none());
    assert_eq!(app.documents.active_session.document.layers, layers);
    app.redo();
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(MaskCoverage::Dense(values.clone()))
    );
    let rows = app.documents.active_session.history.rows().count();
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::Reselect, &ctx);
    assert_eq!(app.documents.active_session.history.rows().count(), rows);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    let path = directory.path().join("selected.parfait");
    {
        let mut store = parfait_storage::Store::open(&path).unwrap();
        store.save(&before).unwrap();
    }
    let reopened = parfait_storage::Store::open(&path)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(reopened, before);
    let fresh = DocumentSession::new(reopened).unwrap();
    assert!(fresh.selection_recall.coverage(&fresh.document).is_none());

    // A v31 user assignment wins over the new fresh-default chord.
    let chord = Chord::new(Key::D, true, true, false);
    app.keymap.assign(Command::Deselect, None, chord, true).unwrap();
    app.persist_preferences(true);
    let expected = app.keymap.clone();
    let mut legacy: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    legacy["version"] = 31.into();
    parfait_storage::save_preferences(
        &directory.path().join("preferences.sqlite"),
        &legacy.to_string(),
    )
    .unwrap();
    drop(app);
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.keymap == expected);
    assert_eq!(app.keymap.resolve(chord, None), Some(Command::Deselect));
    assert_eq!(app.keymap.chords(Command::Reselect).count(), 0);
    app.persist_preferences(true);
    let saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(saved["version"], crate::preferences::VERSION);
}

#[test]
fn reselect_is_per_document_counted_after_history_eviction_and_cleared_on_resize()
 {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 4);
    let ctx = egui::Context::default();
    let owner = app.documents.active_id().unwrap();
    app.execute_command(Command::SelectAll, &ctx);
    app.execute_command(Command::Deselect, &ctx);
    let other = app
        .documents
        .insert(DocumentSession::new(Document::new(4, 3)).unwrap(), 1)
        .unwrap();
    assert!(app.documents.activate(other));
    assert!(app.command_disabled_reason(Command::Reselect).is_some());
    assert!(app.documents.activate(owner));
    app.execute_command(Command::Reselect, &ctx);
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(MaskCoverage::Uniform(255))
    );
    let values =
        Arc::new((0..32).map(|i| (255 - i * 3) as u8).collect::<Vec<_>>());
    app.edit_named("fractional selection", |doc| {
        doc.set_selection(Some(MaskCoverage::Dense(values.clone())));
    });
    app.execute_command(Command::Deselect, &ctx);
    app.documents.active_session.history = History::default();
    let mut expected = BufferCensus::default();
    for session in app.documents.sessions() {
        expected.add_document(&session.document);
    }
    expected.add_buffer(&values);
    assert_eq!(app.documents.buffers().bytes(), expected.bytes());
    app.documents.retained_limit = expected.bytes();
    assert!(app.can_reserve_pixel_headroom(0));
    app.documents.retained_limit -= 1;
    assert!(!app.can_reserve_pixel_headroom(0));
    app.documents.retained_limit = 1024 * 1024 * 1024;
    app.tabs.enabled = true;
    app.new_layer();
    app.undo();
    let rows: Vec<_> = app
        .documents
        .active_session
        .history
        .rows()
        .map(|r| (r.id, r.future))
        .collect();
    app.documents.logical_limit = app.documents.logical_bytes() + 31;
    assert!(app.command_disabled_reason(Command::Reselect).is_some());
    app.execute_command(Command::Reselect, &ctx);
    assert!(app.documents.active_session.document.selection.is_none());
    assert!(app.documents.active_session.history.can_redo());
    assert_eq!(
        app.documents
            .active_session
            .history
            .rows()
            .map(|r| (r.id, r.future))
            .collect::<Vec<_>>(),
        rows
    );
    app.documents.logical_limit = 512 * 1024 * 1024;
    app.execute_command(Command::Reselect, &ctx);
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(MaskCoverage::Dense(values))
    );
    app.execute_command(Command::Deselect, &ctx);
    app.edit_named("resize canvas", |doc| {
        assert!(
            doc.edit_canvas(CanvasEdit::ResizeNearest { width: 6, height: 3 })
        );
    });
    assert!(app.command_disabled_reason(Command::Reselect).is_some());
    app.undo();
    assert_eq!(
        (
            app.documents.active_session.document.width,
            app.documents.active_session.document.height
        ),
        (8, 4)
    );
    assert!(app.documents.active_session.document.selection.is_none());
    assert!(app.command_disabled_reason(Command::Reselect).is_some());
}
