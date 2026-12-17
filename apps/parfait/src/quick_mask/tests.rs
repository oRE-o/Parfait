use super::*;
use parfait_core::{Document, MaskCoverage, Point};
use parfait_storage::Store;
use std::sync::Arc;

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.edit_named("Fixture", |doc| {
        *doc = Document::new(32, 24);
        doc.selection = Some(MaskCoverage::Dense(Arc::new(
            (0..768).map(|i| if i % 32 < 8 { 128 } else { 0 }).collect(),
        )));
    });
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}
fn controls(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(180., 80.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            ui.set_max_width(156.);
            app.quick_mask_controls(ui);
        },
    )
    .textures_delta
    .clear();
}
fn click(app: &mut Parfait, ctx: &egui::Context, pos: egui::Pos2) {
    for pressed in [true, false] {
        controls(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}
fn paint(app: &mut Parfait) {
    app.brush.size = 4.;
    app.brush.pressure = false;
    assert!(app.begin_canvas_stroke(Point { x: 22., y: 12., pressure: 1. }));
    app.finish_stroke();
}

#[test]
fn quick_mask_commands_brush_palette_buttons_history_and_refusal_preserve_art()
{
    let (_dir, mut app, ctx) = setup();
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::QuickMask, &ctx);
    assert!(app.editing_layer_mask());
    assert!(app.editing_selection_layer());
    let id = app
        .documents
        .active_session
        .document
        .quick_mask
        .as_ref()
        .unwrap()
        .layer();
    assert_eq!(app.active_mask_overlay(), Some(id));
    paint(&mut app);
    let doc = &app.documents.active_session.document;
    assert!(
        doc.selection_layer_coverage(doc.active).unwrap().value(12 * 32 + 22)
            > 0
    );
    assert_eq!(doc.composite(), before.composite());
    let edited = doc.clone();
    controls(&mut app, &ctx, vec![]);
    controls(&mut app, &ctx, vec![]);
    let apply = ctx.data(|d| {
        d.get_temp::<egui::Rect>(egui::Id::new((
            "quick_mask_control",
            Command::QuickMask,
        )))
        .unwrap()
    });
    let cancel = ctx.data(|d| {
        d.get_temp::<egui::Rect>(egui::Id::new((
            "quick_mask_control",
            Command::CancelQuickMask,
        )))
        .unwrap()
    });
    assert!(apply.right() <= 156. && cancel.right() <= 156.);
    click(&mut app, &ctx, cancel.center());
    assert!(app.documents.active_session.document.quick_mask.is_none());
    assert_eq!(
        app.documents.active_session.document.selection,
        before.selection
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&edited));
    app.execute_command(Command::QuickMask, &ctx);
    assert!(app.documents.active_session.document.quick_mask.is_none());
    assert_eq!(
        app.documents.active_session.document.selection.as_ref(),
        edited.selection_layer_coverage(edited.active)
    );
    app.undo();
    app.redo();
    assert!(app.documents.active_session.document.quick_mask.is_none());
    app.undo();
    app.execute_command(Command::CancelQuickMask, &ctx);
    let state = app.documents.active_session.history.state_id();
    let doc = app.documents.active_session.document.clone();
    app.documents.logical_limit = app.documents.logical_bytes();
    app.execute_command(Command::QuickMask, &ctx);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    app.documents.logical_limit += 32 * 24;
    app.execute_command(Command::QuickMask, &ctx);
    let index = app.documents.active_session.document.active;
    // These are two deliberate clicks after the earlier Cancel click, not a
    // sub-millisecond three-click sequence across two different test layouts.
    let mut time = ctx.input(|i| i.time) + 1.;
    let mut rows = |app: &mut Parfait, events| {
        time += 1. / 60.;
        ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300., 260.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.layer_rows(ui, 240.),
        )
        .textures_delta
        .clear();
    };
    rows(&mut app, vec![]);
    rows(&mut app, vec![]);
    let thumbnail = ctx.data(|d| {
        d.get_temp::<egui::Rect>(egui::Id::new(("layer_target", index, true)))
            .unwrap()
    });
    for _ in 0..2 {
        for pressed in [true, false] {
            let pos = thumbnail.center();
            rows(
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
    }
    assert!(
        app.documents.active_session.document.quick_mask.is_none(),
        "double-click must apply after the layer list finishes painting: notice={:?}, error={:?}, reason={:?}, detected={:?}",
        app.notice,
        app.error,
        app.quick_mask_reason(Command::QuickMask),
        ctx.data(|d| d.get_temp::<bool>(egui::Id::new((
            "quick_mask_thumbnail_double_click",
            app.documents.active_session.key
        ))))
    );
}

#[test]
fn quick_mask_saved_selection_and_background_source_save_use_the_captured_owner()
 {
    let (dir, mut app, ctx) = setup();
    let a = app.documents.active_key().unwrap();
    app.execute_command(Command::QuickMask, &ctx);
    paint(&mut app);
    let working = app.documents.active_session.document.clone();
    app.execute_command(Command::SaveSelectionLayer, &ctx);
    let doc = &app.documents.active_session.document;
    assert!(doc.quick_mask.is_none());
    assert_eq!(doc.layers.len(), 3);
    assert_eq!(
        doc.selection_layer_coverage(doc.active),
        working.selection_layer_coverage(working.active)
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&working));
    let b_id = app.new_document_tab(Document::new(8, 8)).unwrap();
    app.execute_command(Command::QuickMask, &ctx);
    let b = app.documents.active_key().unwrap();
    let b_before = app.documents.active_session.document.clone();
    let b_state = app.documents.active_session.history.state_id();
    let fill = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::FillAll)
        .unwrap()
        .id;
    app.choose_subtool(fill);
    app.tool_pointer_down(egui::vec2(4., 4.), egui::Modifiers::NONE);
    app.tool_pointer_up(egui::vec2(4., 4.), false, &ctx);
    assert!(app.has_pending_region_edit());
    let path = dir.path().join("background.parfait");
    app.save_project_to_for(a, path.clone()).unwrap();
    assert!(
        app.has_pending_region_edit(),
        "saving A must not cancel B's pending coverage fill"
    );
    assert!(app.documents.get_by_key(a).unwrap().document.quick_mask.is_none());
    app.wait_source_saves().unwrap();
    app.poll_source_saves();
    assert_eq!(app.documents.active_id(), Some(b_id));
    assert_eq!(app.documents.get_by_key(b).unwrap().document, b_before);
    assert_eq!(
        app.documents.get_by_key(b).unwrap().history.state_id(),
        b_state
    );
    let disk =
        Store::open_read_only(&path).unwrap().load().unwrap().unwrap().document;
    let expected = working.persistable_projection().unwrap();
    assert_eq!(disk.selection, expected.selection);
    assert_eq!(disk.layers, expected.layers);
    assert!(disk.quick_mask.is_none());
    assert!(!app.documents.get_by_key(a).unwrap().modified());
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.region_tools_busy() {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        )
        .textures_delta
        .clear();
        assert!(std::time::Instant::now() < end);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let doc = &app.documents.active_session.document;
    assert_eq!(
        doc.selection_layer_coverage(doc.active).unwrap().value(4 * 8 + 4),
        255
    );
    assert!(app.activate_document(a.document_id, true));
    app.undo();
    assert!(app.documents.active_session.document.quick_mask.is_some());
    assert!(app.documents.active_session.modified());
}

#[test]
fn quick_mask_restart_recovers_latest_selection_without_touching_saved_source()
{
    for clean in [false, true] {
        let (dir, mut app, ctx) = setup();
        let source = dir.path().join("source.parfait");
        app.save_project_to(source.clone()).unwrap();
        let bytes = std::fs::read(&source).unwrap();
        let id = app.documents.active_id().unwrap();
        app.execute_command(Command::QuickMask, &ctx);
        paint(&mut app);
        let expected = app
            .documents
            .active_session
            .document
            .persistable_projection()
            .unwrap();
        let state = app.documents.active_session.history.state_id();
        app.flush_document_recovery(clean).unwrap();
        assert!(app.documents.active_session.document.quick_mask.is_some());
        drop(app);
        let app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let session = app.documents.get(id).unwrap();
        assert_eq!(session.document, expected);
        assert_eq!(session.history.state_id(), state);
        assert!(session.document.quick_mask.is_none());
        assert!(session.modified());
        assert!(!session.overwrite_required);
        assert_eq!(std::fs::read(&source).unwrap(), bytes);
    }
}
