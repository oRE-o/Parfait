use crate::{app::Parfait, shortcuts::Command};
use parfait_core::{Document, MaskCoverage};
use std::sync::Arc;

#[test]
fn history_layer_selection_keeps_group_anchor_folds_and_artwork_across_routes()
{
    for tabs in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let mut document = Document::new(8, 8);
        document.add_layer();
        document.add_layer();
        document.layers[1].pixels = Arc::new([90, 130, 40, 170].repeat(64));
        document.create_layer_mask(1, 128);
        document.selection = Some(MaskCoverage::Uniform(64));
        document.create_layer_folder("Unrelated folder".into()).unwrap();
        let folder = document.layers[document.active].id;
        document.active = 3;
        app.documents.active_session.document = document;
        if tabs {
            app.enable_document_tabs().unwrap();
        }
        app.set_layer_selection(0b1010, 1);
        let anchor = app.documents.active_session.document.layers[1].id;
        app.documents.active_session.layer_ui.list.collapsed.push(folder);
        let before = app.documents.active_session.document.clone();
        let pixels = before.composite();
        // Empty Undo/Redo and a missing history row must not reduce selection.
        app.undo();
        app.redo();
        app.select_history(u64::MAX);
        assert_eq!(app.selected_layer_mask(), 0b1010);
        assert_eq!(app.documents.active_session.layer_ui.list.anchor, anchor);
        app.execute_command(
            Command::LayerLock,
            &eframe::egui::Context::default(),
        );
        assert!(app.documents.active_session.document.layers[1].locked);
        assert!(app.documents.active_session.document.layers[3].locked);
        let ids: Vec<_> =
            app.documents.active_session.history.rows().map(|r| r.id).collect();
        assert_eq!(ids.len(), 2);
        for route in 0..3 {
            if route == 2 {
                app.select_history(ids[0]);
            } else {
                app.undo();
            }
            let session = &app.documents.active_session;
            assert!(session.document.same_edit_state(&before));
            assert_eq!(session.selected_layer_mask(), 0b1010);
            assert_eq!(session.layer_ui.list.anchor, anchor);
            assert!(session.layer_ui.list.collapsed.contains(&folder));
            assert_eq!(session.document.composite(), pixels);
            for (a, b) in session.document.layers.iter().zip(&before.layers) {
                assert!(Arc::ptr_eq(&a.pixels, &b.pixels));
            }
            if route == 1 {
                app.select_history(ids[1]);
            } else {
                app.redo();
            }
            assert_eq!(app.selected_layer_mask(), 0b1010);
            assert!(app.documents.active_session.document.layers[1].locked);
        }
        let row = app
            .documents
            .active_session
            .history
            .rows()
            .find(|r| r.current)
            .unwrap()
            .id;
        app.select_history(row);
        assert_eq!(app.selected_layer_mask(), 0b1010);
        assert_eq!(app.documents.active_session.layer_ui.list.anchor, anchor);
    }
}

#[test]
fn history_layer_selection_rebases_ids_at_64_layers_and_preserves_refused_moves()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let mut document = Document::new(1, 1);
    while document.layers.len() < 64 {
        document.add_layer();
    }
    app.documents.active_session.document = document;
    app.enable_document_tabs().unwrap();
    let original = app.documents.active_session.document.clone();
    let active = original.layers[63].id;
    let group = (1u64 << 63) | 2;
    app.set_layer_selection(group, 1);
    app.reorder_layer_mask(group, 1);
    assert_eq!(app.selected_layer_mask(), 6);
    app.undo();
    assert_eq!(app.documents.active_session.document.layers, original.layers);
    assert_eq!(app.selected_layer_mask(), group);
    assert_eq!(app.documents.active_session.layer_ui.list.anchor, active);
    app.redo();
    assert_eq!(app.selected_layer_mask(), 6);
    // Removing an unselected layer leaves the same active ID and group.
    app.edit_named("Remove unselected", |doc| {
        doc.layers.remove(4);
        doc.touch();
    });
    app.undo();
    assert_eq!(app.selected_layer_mask(), 6);
    app.redo();
    assert_eq!(app.selected_layer_mask(), 6);
    app.new_layer();
    let added_index = app.documents.active_session.document.active;
    let added = app.documents.active_session.document.layers[added_index].id;
    assert_ne!(added, active);
    let pending_group = group | (1 << added_index);
    app.set_layer_selection(pending_group, 1);
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let limit = app.documents.logical_limit;
    app.documents.logical_limit = 0;
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert_eq!(app.selected_layer_mask(), pending_group);
    app.documents.logical_limit = limit;
    app.undo();
    assert_eq!(
        app.documents.active_session.document.layers
            [app.documents.active_session.document.active]
            .id,
        active
    );
    assert_eq!(
        app.selected_layer_mask(),
        1 << app.documents.active_session.document.active
    );
    app.redo();
    assert_eq!(
        app.documents.active_session.document.layers
            [app.documents.active_session.document.active]
            .id,
        added
    );
    assert_eq!(app.selected_layer_mask(), 1u64 << added_index);
    assert!(app.documents.active_session.document.validate());
}
