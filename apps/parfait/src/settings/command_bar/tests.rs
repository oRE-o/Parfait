use super::*;
use Command::*;
use egui::{Event::PointerMoved, Modifiers};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    events: Vec<Event>,
) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(width, 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.top_panel(ui),
    );
    out.textures_delta.clear();
}

fn rect(ctx: &egui::Context, command: Command) -> Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(("command_icon", command)))).unwrap()
}

fn button(pos: Pos2, pressed: bool, modified: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: if modified { Modifiers::COMMAND } else { Modifiers::NONE },
    }
}

fn setup(width: f32) -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, width, vec![]);
    }
    (dir, app, ctx)
}

#[test]
fn command_bar_direct_moves_disabled_command_and_persists_actual_button_order()
{
    let (dir, mut app, ctx) = setup(960.);
    let original = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    let from = rect(&ctx, Undo).center();
    let first = rect(&ctx, NewDrawing);
    let to = first.left_center() + egui::vec2(4., 0.);
    assert!(app.command_disabled_reason(Undo).is_some());
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(from), button(from, true, true)],
    );
    assert!(app.settings.reordering_bar());
    frame(&mut app, &ctx, 960., vec![PointerMoved(to)]);
    let hint = ctx
        .data(|d| d.get_temp::<(usize, f32, Rect)>(egui::Id::new("bar_slot")))
        .unwrap();
    assert_eq!(hint.0, 0);
    assert!((hint.1 - first.left()).abs() < 2.);
    assert_eq!(app.options, original);
    frame(&mut app, &ctx, 960., vec![button(to, false, false)]);
    assert_eq!(
        app.options.toolbar,
        [Undo, NewDrawing, OpenProject, SaveProject, Redo, FitCanvas]
    );
    assert!(!app.confirm_new);
    assert_eq!(app.documents.active_session.document, artwork);
    // A protected settings file must not be overwritten by direct moves.
    app.preferences_read_failed = true;
    let before = app.options.clone();
    app.reorder_bar(0, 2);
    assert_eq!(app.options, before);
    assert!(app.error.take().is_some());
    app.preferences_read_failed = false;
    let saved = app.options.clone();
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, saved);
    app.execute_command(EditCommandBarSettings, &ctx);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.toolbar,
        saved.toolbar
    );
}

#[test]
fn command_bar_direct_cancels_without_replaying_click_then_plain_click_executes()
 {
    let (_dir, mut app, ctx) = setup(960.);
    let original = app.options.clone();
    let first = rect(&ctx, NewDrawing).center();
    let last = rect(&ctx, FitCanvas).center();
    let outside = egui::pos2(200., 330.);
    let escape = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for (events, end) in [
        (vec![escape.clone()], first),
        (vec![PointerMoved(last), escape], last),
        (vec![PointerMoved(outside)], outside),
        (vec![PointerMoved(last), Event::PointerGone], last),
        (vec![PointerMoved(last), Event::WindowFocused(false)], last),
        (vec![], first),
    ] {
        frame(
            &mut app,
            &ctx,
            960.,
            vec![PointerMoved(first), button(first, true, true)],
        );
        frame(&mut app, &ctx, 960., events);
        frame(&mut app, &ctx, 960., vec![button(end, false, false)]);
        assert_eq!(app.options, original);
        assert!(!app.confirm_new);
        assert!(!app.settings.reordering_bar());
    }
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(first), button(first, true, false)],
    );
    frame(&mut app, &ctx, 960., vec![button(first, false, false)]);
    assert!(app.confirm_new);
}

#[test]
fn command_bar_wrapped_mixed_buttons_use_release_row_and_restore_after_write_failure()
 {
    let (dir, mut app, ctx) = setup(188.);
    app.options.toolbar = vec![
        NewDrawing,
        Undo,
        OpenProject,
        EditResolution,
        EditToneCurve,
        Redo,
        FitCanvas,
        SelectAll,
    ];
    for _ in 0..3 {
        frame(&mut app, &ctx, 188., vec![]);
    }
    let first = rect(&ctx, NewDrawing);
    let last = rect(&ctx, SelectAll);
    assert!(last.top() > first.bottom(), "{last:?} {first:?}");
    let to = last.right_center() - egui::vec2(4., 0.);
    let events = || {
        vec![
            PointerMoved(first.center()),
            button(first.center(), true, true),
            PointerMoved(to),
            button(to, false, false),
        ]
    };
    app.persist_preferences(true);
    let before = app.options.clone();
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("preferences.saved");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    frame(&mut app, &ctx, 188., events());
    assert!(app.error.take().is_some());
    assert_eq!(app.options, before);
    assert!(!app.confirm_new);
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    frame(&mut app, &ctx, 188., events());
    assert!(app.error.is_none());
    assert_eq!(app.options.toolbar.last(), Some(&NewDrawing));
    assert!(!app.confirm_new);
    assert!(app.preferences_saved.as_ref().unwrap().matches(&app));
}

#[test]
fn command_bar_root_drag_across_canvas_does_not_draw_or_change_polyline() {
    let (_dir, mut app, _) = setup(960.);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let draw = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1340., 860.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        out.textures_delta.clear();
    };
    for _ in 0..3 {
        draw(&mut app, vec![]);
    }
    let id = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(id);
    app.tool_pointer_down(egui::vec2(5., 6.), Default::default());
    let draft = app.tools.drag.clone();
    let original = app.documents.active_session.document.clone();
    let p = rect(&ctx, NewDrawing).center();
    let canvas = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect")))
        .unwrap()
        .center();
    draw(&mut app, vec![PointerMoved(p), button(p, true, true)]);
    assert!(app.settings.reordering_bar());
    draw(&mut app, vec![PointerMoved(canvas)]);
    draw(&mut app, vec![button(canvas, false, false)]);
    assert!(app.has_polyline_selection() && app.tools.drag == draft);
    draw(&mut app, vec![PointerMoved(p), button(p, true, true)]);
    draw(
        &mut app,
        vec![
            PointerMoved(canvas),
            Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    draw(&mut app, vec![button(canvas, false, false)]);
    assert!(app.has_polyline_selection() && app.tools.drag == draft);
    assert_eq!(app.documents.active_session.document, original);
    assert!(!app.confirm_new);
}
