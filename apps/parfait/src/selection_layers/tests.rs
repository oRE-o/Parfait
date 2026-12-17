use super::*;
use eframe::egui;
use parfait_core::{Document, MaskCoverage, Point};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(32, 24);
    app.documents.active_session.document.selection =
        Some(MaskCoverage::Dense(Arc::new(
            (0..32 * 24).map(|i| if i % 32 < 8 { 128 } else { 0 }).collect(),
        )));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}
fn frame(app: &mut Parfait, ctx: &egui::Context) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    );
    out.textures_delta.clear();
}
#[test]
fn saved_selection_layer_commands_palette_brush_restore_and_history_preserve_artwork()
 {
    let (_dir, mut app, ctx) = setup();
    let original = app.documents.active_session.document.clone();
    let art = original.composite();
    app.execute_command(Command::SaveSelectionLayer, &ctx);
    assert!(app.editing_selection_layer());
    assert!(app.editing_layer_mask());
    let stored = app.documents.active_session.document.layers[2].id;
    for _ in 0..3 {
        frame(&mut app, &ctx);
    }
    assert_eq!(app.active_mask_overlay(), Some(stored));
    assert!(app.render_cache.mask_previews[2].is_some());
    assert_eq!(app.documents.active_session.document.composite(), art);
    app.execute_command(Command::Deselect, &ctx);
    app.brush.size = 4.;
    app.brush.pressure = false;
    assert!(app.begin_canvas_stroke(Point { x: 22., y: 12., pressure: 1. }));
    assert_eq!(app.documents.active_session.edit_reservation, 32 * 24);
    app.finish_stroke();
    let edited = app
        .documents
        .active_session
        .document
        .selection_layer_coverage(2)
        .unwrap()
        .clone();
    assert!(edited.value(12 * 32 + 22) > 0);
    assert_eq!(
        app.documents.active_session.document.layers[..2],
        original.layers
    );
    app.undo();
    assert_eq!(
        app.documents.active_session.document.selection_layer_coverage(2),
        original.selection.as_ref()
    );
    app.redo();
    assert_eq!(
        app.documents.active_session.document.selection_layer_coverage(2),
        Some(&edited)
    );
    app.execute_command(Command::LoadSelectionLayer, &ctx);
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(edited.clone())
    );
    assert_eq!(app.documents.active_session.document.layers[2].id, stored);
    app.select_layer_target(1, false);
    assert!(!app.editing_selection_layer());
    assert!(app.active_mask_overlay().is_none());
    app.select_layer_target(2, false);
    assert!(app.editing_selection_layer());
    assert!(app.command_disabled_reason(Command::LayerReference).is_some());
    assert!(app.command_disabled_reason(Command::ApplyLayerMask).is_some());
    assert!(app.documents.active_session.document.validate());
    assert_eq!(app.documents.active_session.document.composite(), art);
    let doc = &mut app.documents.active_session.document;
    let folder = doc.create_layer_folder("Selections".into()).unwrap();
    let folder_index = doc.layer_index(folder).unwrap();
    let stored_index = doc.layer_index(stored).unwrap();
    doc.layers[stored_index].parent = Some(folder);
    doc.active = stored_index;
    doc.layers[folder_index].locked = true;
    assert!(doc.validate());
    // Locking prevents edits, while visibility alone controls the overlay.
    assert_eq!(app.active_mask_overlay(), Some(stored));
    app.documents.active_session.document.layers[folder_index].visible = false;
    assert!(app.active_mask_overlay().is_none());
    app.documents.active_session.document.layers[folder_index].visible = true;
    app.documents.active_session.document.layers[stored_index].visible = false;
    assert!(app.active_mask_overlay().is_none());
}

#[test]
fn selection_layer_fill_publication_and_budget_refusal_preserve_owner_redo_and_pixels()
 {
    let (_dir, mut app, ctx) = setup();
    app.execute_command(Command::SaveSelectionLayer, &ctx);
    app.execute_command(Command::Deselect, &ctx);
    let art = app.documents.active_session.document.composite();
    let fill = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::FillAll)
        .unwrap()
        .id;
    app.choose_subtool(fill);
    app.tools.opacity = 0.5;
    app.tool_pointer_down(egui::vec2(16., 12.), egui::Modifiers::NONE);
    app.tool_pointer_up(egui::vec2(16., 12.), false, &ctx);
    assert!(app.region_tools_busy());
    let end = Instant::now() + Duration::from_secs(5);
    while app.region_tools_busy() {
        frame(&mut app, &ctx);
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        app.documents
            .active_session
            .document
            .selection_layer_coverage(2)
            .unwrap()
            .value(12 * 32 + 16),
        128
    );
    assert_eq!(app.documents.active_session.document.composite(), art);
    app.undo();
    let doc = app.documents.active_session.document.clone();
    assert!(app.documents.active_session.history.can_redo());
    app.documents.logical_limit = doc.logical_pixel_bytes();
    // Restoring requires a new logical selection channel; refuse before history.
    app.execute_command(Command::LoadSelectionLayer, &ctx);
    assert!(app.documents.active_session.document.same_edit_state(&doc));
    assert!(app.documents.active_session.history.can_redo());
    app.documents.logical_limit = 512 * 1024 * 1024;
    app.documents.active_session.document.selection =
        Some(MaskCoverage::Uniform(255));
    let doc = app.documents.active_session.document.clone();
    app.documents.retained_limit = 1;
    app.execute_command(Command::SaveSelectionLayer, &ctx);
    assert!(app.documents.active_session.document.same_edit_state(&doc));
    assert!(app.documents.active_session.history.can_redo());
}
