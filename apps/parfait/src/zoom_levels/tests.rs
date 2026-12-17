use super::*;
use crate::{app::Parfait, shortcuts::Command};
use parfait_core::Document;

#[test]
fn scale_lists_are_bounded_unique_roundtrip_and_directional() {
    let mut levels: ZoomLevels =
        serde_json::from_str("[25,50,100,125,200,400]").unwrap();
    assert_eq!(
        serde_json::from_str::<ZoomLevels>(
            &serde_json::to_string(&levels).unwrap()
        )
        .unwrap(),
        levels
    );
    for (zoom, delta, expected) in [
        (1., 1, Some(1.25)),
        (1., -1, Some(0.5)),
        (1.1, 1, Some(1.25)),
        (1.1, -1, Some(1.)),
        (1.2500001, 1, Some(2.)),
        (1.3, 2, Some(4.)),
        (1., i32::MAX, Some(4.)),
        (1., i32::MIN, Some(0.25)),
        (0.1, -1, None),
        (0.1, 1, Some(0.25)),
        (5., 1, None),
        (5., -1, Some(4.)),
        (1.37, 0, Some(1.37)),
        (f32::NAN, 1, None),
        (f32::INFINITY, -1, None),
        (0., 1, None),
        (-1., 1, None),
    ] {
        assert_eq!(levels.step(zoom, delta), expected, "{zoom} {delta}");
    }
    let default = ZoomLevels::default();
    assert!(default.validate());
    assert_eq!(default.step(crate::canvas::View::MIN_ZOOM, -1), None);
    assert_eq!(default.step(crate::canvas::View::MAX_ZOOM, 1), None);
    assert_eq!(default.step(1., 1), Some(1.5));
    assert_eq!(default.step(1., -1), Some(0.667));
    for invalid in [
        "[]",
        "[100]",
        "[100,50]",
        "[100,100]",
        "[100,100.001,200]",
        "[0.77,100]",
        "[100,3200.1]",
        "[100,null]",
        "[100,\"NaN\"]",
    ] {
        assert!(
            serde_json::from_str::<ZoomLevels>(invalid).is_err(),
            "{invalid}"
        );
    }
    assert!(
        serde_json::from_value::<ZoomLevels>(serde_json::json!(
            (1..=33).collect::<Vec<_>>()
        ))
        .is_err()
    );
    let before = levels;
    assert!(levels.insert(f32::NAN).is_err());
    assert!(levels.change(0, 100.).is_err());
    assert_eq!(levels, before);
    levels = serde_json::from_str("[25,400]").unwrap();
    assert!(levels.remove(0).is_err());
    assert_eq!(levels.change(0, 0.78), Ok(0));
    assert!(levels.validate());
    for value in 26..56 {
        levels.insert(value as f32).unwrap();
    }
    assert_eq!(levels.len(), 32);
    let before = levels;
    assert!(levels.insert(100.).is_err());
    assert_eq!(levels, before);
    let legacy: crate::display::DisplaySettings =
        serde_json::from_str("{}").unwrap();
    assert_eq!(legacy.zoom_levels, default);
}

fn component(
    editor: &mut Editor,
    levels: &mut ZoomLevels,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) {
    ctx.run_ui(
        egui::RawInput {
            time: Some(
                ctx.input(|i| i.time)
                    + if events.is_empty() { 0.1 } else { 0.025 },
            ),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(280., 240.),
            )),
            events,
            ..Default::default()
        },
        |ui| editor.ui(ui, levels),
    )
    .textures_delta
    .clear();
}
fn click(
    editor: &mut Editor,
    levels: &mut ZoomLevels,
    ctx: &egui::Context,
    id: egui::Id,
) {
    let rect = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
    assert!(rect.right() <= 280. && rect.bottom() <= 240., "{rect:?}");
    component(
        editor,
        levels,
        ctx,
        vec![egui::Event::PointerMoved(rect.center())],
    );
    for pressed in [true, false] {
        component(
            editor,
            levels,
            ctx,
            vec![egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            }],
        );
    }
}
#[test]
fn compact_scale_editor_add_change_delete_reset_and_minimum_are_atomic() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut editor = Editor::default();
    let mut levels = ZoomLevels::default();
    component(&mut editor, &mut levels, &ctx, vec![]);
    component(&mut editor, &mut levels, &ctx, vec![]);
    editor.input = 125.;
    click(
        &mut editor,
        &mut levels,
        &ctx,
        egui::Id::new(("zoom_level_action", "추가")),
    );
    assert_eq!(levels.step(1., 1), Some(1.25));
    // Add is handled after the list is laid out. Allow the following frames
    // to request, animate and then render the selected row in the viewport.
    for _ in 0..4 {
        component(&mut editor, &mut levels, &ctx, vec![]);
    }
    let selected = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "zoom_level",
                editor.selected.unwrap(),
            )))
        })
        .unwrap();
    let viewport = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new("zoom_level_viewport"))
        })
        .unwrap();
    assert!(
        viewport.contains(selected.center()),
        "new selected scale must be visible: {selected:?} in {viewport:?}"
    );
    editor.input = 133.33;
    click(
        &mut editor,
        &mut levels,
        &ctx,
        egui::Id::new(("zoom_level_action", "변경")),
    );
    assert_eq!(levels.step(1., 1), Some(1.3333));
    click(
        &mut editor,
        &mut levels,
        &ctx,
        egui::Id::new(("zoom_level_action", "삭제")),
    );
    assert_eq!(levels, ZoomLevels::default());
    editor.input = 100.;
    click(
        &mut editor,
        &mut levels,
        &ctx,
        egui::Id::new(("zoom_level_action", "추가")),
    );
    assert!(editor.error.is_some());
    click(&mut editor, &mut levels, &ctx, egui::Id::new("zoom_level_reset"));
    assert!(editor.error.is_none());
    assert_eq!(levels, ZoomLevels::default());
    levels = serde_json::from_str("[25,100]").unwrap();
    editor.selected = Some(0);
    component(&mut editor, &mut levels, &ctx, vec![]);
    let before = levels;
    click(
        &mut editor,
        &mut levels,
        &ctx,
        egui::Id::new(("zoom_level_action", "삭제")),
    );
    assert_eq!(levels, before);
}

fn workspace(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::Rect {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    )
    .textures_delta
    .clear();
    ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_rect")))
        .unwrap()
}
#[test]
fn configured_scales_reach_commands_click_tools_and_local_preferences_without_editing_art()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.edit_named("Fixture", |d| *d = Document::new(64, 48));
    let configured: ZoomLevels =
        serde_json::from_str("[25,50,100,125,200,400]").unwrap();
    app.display.zoom_levels = configured;
    let a = app.documents.active_key().unwrap();
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let rect = workspace(&mut app, &ctx, vec![]);
    workspace(&mut app, &ctx, vec![]);
    app.documents.active_session.view.pan = egui::vec2(7., -4.);
    app.documents.active_session.view.angle = 0.4;
    app.documents.active_session.view.flip_horizontal = true;
    let size = egui::vec2(64., 48.);
    let center =
        app.documents.active_session.view.document(rect.center(), rect, size);
    app.execute_command(Command::ZoomIn, &ctx);
    workspace(&mut app, &ctx, vec![]);
    assert!((app.documents.active_session.view.zoom - 1.25).abs() < 1e-6);
    assert!(
        (app.documents.active_session.view.document(rect.center(), rect, size)
            - center)
            .length()
            < 1e-4
    );
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(1.3));
    workspace(&mut app, &ctx, vec![]);
    assert!(
        (app.documents.active_session.view.zoom - 1.3).abs() < 1e-6,
        "numeric input remains continuous"
    );
    app.execute_command(Command::ZoomIn, &ctx);
    app.execute_command(Command::ZoomIn, &ctx);
    workspace(&mut app, &ctx, vec![]);
    assert!((app.documents.active_session.view.zoom - 4.).abs() < 1e-6);
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(1.));
    workspace(&mut app, &ctx, vec![]);
    let tool = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::ZoomIn)
        .unwrap()
        .id;
    app.choose_subtool(tool);
    app.tools.zoom_drag = false;
    let pointer = rect.center() + egui::vec2(8., 3.);
    let anchor =
        app.documents.active_session.view.document(pointer, rect, size);
    workspace(&mut app, &ctx, vec![egui::Event::PointerMoved(pointer)]);
    for pressed in [true, false] {
        workspace(
            &mut app,
            &ctx,
            vec![egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
        );
    }
    assert!((app.documents.active_session.view.zoom - 1.25).abs() < 1e-6);
    assert!(
        (app.documents.active_session.view.document(pointer, rect, size)
            - anchor)
            .length()
            < 1e-4
    );
    let zoom = app.documents.active_session.view.zoom;
    let b = app.new_document_tab(Document::new(64, 48)).unwrap();
    workspace(&mut app, &ctx, vec![]);
    app.execute_command(Command::ZoomOut, &ctx);
    workspace(&mut app, &ctx, vec![]);
    assert!((app.documents.active_session.view.zoom - 0.5).abs() < 1e-6);
    assert_eq!(app.documents.get_by_key(a).unwrap().document, before);
    assert_eq!(app.documents.get_by_key(a).unwrap().history.state_id(), state);
    assert_eq!(app.documents.get_by_key(a).unwrap().view.zoom, zoom);
    assert_eq!(app.documents.active_id(), Some(b));
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    assert_eq!(app.display.zoom_levels, configured);
}
