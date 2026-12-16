use super::*;
use crate::tools::ToolKind;
use parfait_core::{
    Brush, Document, MaskCoverage, OpacityMode, SelectionAntialias,
    SelectionMode,
};
use std::sync::Arc;

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<Event>) -> bool {
    let texture = app.render_cache.texture.as_ref().map(|t| t.id());
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600., 500.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            app.canvas(ui);
        },
    );
    let uploaded = texture.is_some_and(|id| {
        output.textures_delta.set.iter().any(|(changed, _)| *changed == id)
    });
    output.textures_delta.clear();
    uploaded
}
fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Default::default(),
    }
}
fn point(app: &Parfait, ctx: &egui::Context, x: f32, y: f32) -> Pos2 {
    let rect =
        ctx.data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect"))).unwrap();
    app.documents.active_session.view.screen(
        egui::vec2(x, y),
        rect,
        egui::vec2(32., 24.),
    )
}
fn choose(app: &mut Parfait, kind: ToolKind) {
    let id = app.tools.subtools.iter().find(|t| t.kind == kind).unwrap().id;
    app.choose_subtool(id);
}

#[test]
fn selection_overlay_faint_canvas_stroke_toggle_and_history_do_not_change_artwork()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(32, 24);
    app.documents.active_session.view =
        View { zoom: 5., initialized: true, ..Default::default() };
    choose(&mut app, ToolKind::SelectionPen);
    app.tools.size = 8.;
    app.tools.opacity = 0.2;
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![]);
    let p = point(&app, &ctx, 12., 12.);
    assert!(!frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(p), button(p, true)]
    ));
    let p = point(&app, &ctx, 20., 12.);
    assert!(!frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(p), button(p, false)]
    ));
    let doc = &app.documents.active_session.document;
    assert!(
        (0..32 * 24)
            .map(|i| doc.selection.as_ref().unwrap().value(i))
            .max()
            .unwrap()
            < 128
    );
    assert!(app.render_cache.selection_overlay.retained_bytes() > 0);
    let selected = app.documents.active_session.document.clone();
    app.tools.selection_overlay = false;
    assert!(!frame(&mut app, &ctx, vec![]));
    assert_eq!(app.render_cache.selection_overlay.retained_bytes(), 0);
    assert!(app.documents.active_session.document.same_edit_state(&selected));
    app.tools.selection_overlay = true;
    assert!(!frame(&mut app, &ctx, vec![]));
    assert!(app.render_cache.selection_overlay.retained_bytes() > 0);
    assert!(app.documents.active_session.document.same_edit_state(&selected));
    assert!(Arc::ptr_eq(
        &app.documents.active_session.document.layers[1].pixels,
        &original.layers[1].pixels
    ));
    app.undo();
    frame(&mut app, &ctx, vec![]);
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert_eq!(app.render_cache.selection_overlay.retained_bytes(), 0);
    app.redo();
    frame(&mut app, &ctx, vec![]);
    assert!(app.documents.active_session.document.same_edit_state(&selected));
    assert!(app.render_cache.selection_overlay.retained_bytes() > 0);
    // A refused display allocation leaves selection/history intact.
    app.tools.selection_overlay = false;
    frame(&mut app, &ctx, vec![]);
    app.documents.retained_limit = 0;
    app.tools.selection_overlay = true;
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.render_cache.selection_overlay.retained_bytes(), 0);
    assert!(app.documents.active_session.document.same_edit_state(&selected));
    assert!(app.documents.active_session.history.can_undo());
}

#[test]
fn selection_brush_canvas_modes_rotated_drag_eraser_undo_redo_and_recovery_keep_artwork()
 {
    for rotated in [false, true] {
        for mode in 0..4 {
            let dir = tempfile::tempdir().unwrap();
            let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
            app.documents.active_session.document = Document::new(32, 24);
            app.documents.active_session.document.selection =
                Some(MaskCoverage::Dense(Arc::new(
                    (0..32 * 24)
                        .map(
                            |i| {
                                if (12..26).contains(&(i % 32)) {
                                    128
                                } else {
                                    0
                                }
                            },
                        )
                        .collect(),
                )));
            app.documents.active_session.document.layers[1].locked = true;
            app.documents.active_session.document.layers[1].visible = false;
            app.documents.active_session.view = View {
                zoom: 5.,
                initialized: true,
                angle: if rotated { 0.7 } else { 0. },
                flip_horizontal: rotated,
                flip_vertical: rotated,
                ..Default::default()
            };
            choose(&mut app, ToolKind::SelectionPen);
            app.tools.size = 8.;
            app.tools.selection_mode = mode;
            app.tools.selection_antialias = SelectionAntialias::Strong;
            // Painting a selection must ignore the transparent drawing color too.
            app.tools.color_slot = 2;
            let before = app.documents.active_session.document.clone();
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            frame(&mut app, &ctx, vec![]);
            let mut expected = before.clone();
            let core_mode = match mode {
                1 => SelectionMode::Add,
                2 => SelectionMode::Subtract,
                3 => SelectionMode::Intersect,
                _ => SelectionMode::Replace,
            };
            let mut stroke = Stroke::begin_selection(
                &mut expected,
                Brush {
                    size: 8.,
                    pressure: false,
                    opacity_mode: OpacityMode::PerStroke,
                    ..Brush::default()
                },
                Point { x: 9.25, y: 10.25, pressure: 1. },
                core_mode,
                SelectionAntialias::Strong,
            )
            .unwrap();
            let p = point(&app, &ctx, 9.25, 10.25);
            assert!(
                !frame(
                    &mut app,
                    &ctx,
                    vec![Event::PointerMoved(p), button(p, true)],
                ),
                "a selection dab must not reupload the artwork texture"
            );
            assert!(
                app.documents
                    .active_session
                    .editing
                    .stroke
                    .as_ref()
                    .unwrap()
                    .edits_selection()
            );
            let texture = app.render_cache.texture.as_ref().unwrap().id();
            let p = point(&app, &ctx, 20.25, 10.25);
            assert!(!frame(&mut app, &ctx, vec![Event::PointerMoved(p)]));
            stroke.extend(
                &mut expected,
                Point { x: 20.25, y: 10.25, pressure: 1. },
            );
            assert!(!frame(&mut app, &ctx, vec![button(p, false)]));
            assert_eq!(
                app.documents.active_session.document.selection,
                expected.selection
            );
            assert_eq!(
                app.render_cache.rendered,
                app.documents.active_session.document.revision
            );
            assert_eq!(
                app.render_cache.texture.as_ref().unwrap().id(),
                texture
            );
            assert!(Arc::ptr_eq(
                &app.documents.active_session.document.layers[1].pixels,
                &before.layers[1].pixels
            ));
            app.undo();
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
            app.redo();
            assert_eq!(
                app.documents.active_session.document.selection,
                expected.selection
            );
            choose(&mut app, ToolKind::SelectionEraser);
            app.tools.size = 4.;
            // Subtract already cleared the middle. Erase a still-selected part.
            let p = point(&app, &ctx, if mode == 2 { 25.5 } else { 18. }, 10.);
            frame(
                &mut app,
                &ctx,
                vec![Event::PointerMoved(p), button(p, true)],
            );
            frame(&mut app, &ctx, vec![button(p, false)]);
            assert_ne!(
                app.documents.active_session.document.selection,
                expected.selection
            );
            assert_eq!(
                app.documents.active_session.document.layers,
                before.layers
            );
            let mut store = parfait_storage::Store::open(
                &dir.path().join("selection-paint.parfait"),
            )
            .unwrap();
            store.save(&app.documents.active_session.document).unwrap();
            let reopened = store.load().unwrap().unwrap().document;
            assert_eq!(reopened, app.documents.active_session.document);
            assert_eq!(reopened.composite(), before.composite());
        }
    }
}

#[test]
fn selection_brush_escape_noop_and_memory_refusal_preserve_the_redo_branch() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(32, 24);
    app.documents.active_session.view =
        View { zoom: 5., initialized: true, ..Default::default() };
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![]);
    choose(&mut app, ToolKind::SelectionEraser);
    let p = point(&app, &ctx, 12., 12.);
    frame(&mut app, &ctx, vec![Event::PointerMoved(p), button(p, true)]);
    frame(&mut app, &ctx, vec![button(p, false)]);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    choose(&mut app, ToolKind::SelectionPen);
    app.tools.size = 8.;
    frame(&mut app, &ctx, vec![button(p, true)]);
    assert!(app.documents.active_session.editing.stroke.is_some());
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(app.documents.active_session.editing.stroke.is_none());
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    frame(&mut app, &ctx, vec![button(p, false)]);
    app.tools.opacity = 0.;
    frame(&mut app, &ctx, vec![button(p, true)]);
    frame(&mut app, &ctx, vec![button(p, false)]);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    app.tabs.enabled = true;
    let retained_limit = app.documents.retained_limit;
    app.documents.retained_limit = 0;
    app.tools.opacity = 1.;
    frame(&mut app, &ctx, vec![button(p, true)]);
    frame(&mut app, &ctx, vec![button(p, false)]);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    assert!(app.documents.active_session.editing.stroke.is_none());
    app.documents.retained_limit = retained_limit;
    app.tools.selection_mode = 0;
    frame(&mut app, &ctx, vec![button(p, true)]);
    frame(&mut app, &ctx, vec![button(p, false)]);
    let selected = app.documents.active_session.document.clone();
    app.new_layer();
    app.undo();
    frame(&mut app, &ctx, vec![button(p, true)]);
    frame(&mut app, &ctx, vec![button(p, false)]);
    assert!(app.documents.active_session.document.same_edit_state(&selected));
    assert!(app.documents.active_session.history.can_redo());
}
