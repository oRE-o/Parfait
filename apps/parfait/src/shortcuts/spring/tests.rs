use super::*;
use crate::shortcuts::Chord;
use egui::{Context, Event, Id, Modifiers, Pos2, Rect, Vec2};
use parfait_core::Document;

fn key(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn frame(app: &mut Parfait, ctx: &Context, time: f64, events: Vec<Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            time: Some(time),
            events,
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::splat(400.),
            )),
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
            app.update_spring_tool(ui.ctx());
        },
    );
    out.textures_delta.clear();
}

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    app.documents.active_session.document = Document::new(16, 16);
    app.select_brush_group(BrushGroup::Ink);
    frame(&mut app, &ctx, 0., vec![]);
    (dir, app, ctx)
}

#[test]
fn tap_shared_key_hold_repeat_configured_threshold_and_manual_override() {
    let (_dir, mut app, ctx) = setup();
    let shared = Chord::new(Key::E, false, false, false);
    app.keymap.assign(Command::ToolInk, None, shared, false).unwrap();
    app.options.spring_delay_ms = 540;
    frame(&mut app, &ctx, 1., vec![key(Key::E, true)]);
    frame(&mut app, &ctx, 1.49, vec![key(Key::E, false)]);
    assert!(app.brush.erase && app.spring_tool.is_none());
    frame(&mut app, &ctx, 2., vec![key(Key::E, true)]);
    assert!(!app.brush.erase);
    frame(&mut app, &ctx, 2.6, vec![key(Key::E, true)]);
    assert!(!app.brush.erase);
    assert!(app.spring_hint(&ctx).unwrap().contains("지우개"));
    frame(&mut app, &ctx, 2.7, vec![key(Key::E, false)]);
    assert!(app.brush.erase);
    frame(&mut app, &ctx, 3., vec![key(Key::H, true)]);
    app.select_brush_group(BrushGroup::Sketch);
    frame(&mut app, &ctx, 4., vec![key(Key::H, false)]);
    assert_eq!(app.tools.category, ToolCategory::Pencil);
    app.options.spring_tools = false;
    frame(&mut app, &ctx, 5., vec![key(Key::I, true)]);
    frame(&mut app, &ctx, 8., vec![key(Key::I, false)]);
    assert_eq!(app.tools.category, ToolCategory::Picker);
}

fn click(ctx: &Context, pressed: bool) -> Vec<Event> {
    let pos = ctx
        .data(|d| d.get_temp::<Rect>(Id::new("canvas_rect")))
        .unwrap()
        .center();
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

#[test]
fn spring_eraser_finishes_stroke_and_remembers_edits_before_returning_to_custom_pen()
 {
    let (_dir, mut app, ctx) = setup();
    app.brush.size = 21.;
    app.tip_name = "마이 펜".into();
    app.brush_library.query = "pen".into();
    app.brush_library.favorites_only = true;
    app.tools.category = ToolCategory::Move;
    app.documents.active_session.document.layers[1].pixels =
        std::sync::Arc::new(vec![255; 16 * 16 * 4]);
    let state = app.documents.active_session.history.state_id();
    frame(&mut app, &ctx, 1., vec![key(Key::E, true)]);
    app.brush.size = 9.;
    frame(&mut app, &ctx, 1.5, click(&ctx, true));
    frame(&mut app, &ctx, 1.6, vec![key(Key::E, false)]);
    assert!(
        app.brush.erase
            && app.documents.active_session.editing.stroke.is_some()
    );
    frame(&mut app, &ctx, 1.7, click(&ctx, false));
    assert!(!app.brush.erase && app.spring_tool.is_none());
    assert_eq!(app.brush.size, 21.);
    assert_eq!(app.tip_name, "마이 펜");
    assert_eq!(app.tools.category, ToolCategory::Move);
    assert_eq!(app.brush_library.query, "pen");
    assert!(app.brush_library.favorites_only);
    assert_ne!(state, app.documents.active_session.history.state_id());
    app.select_brush_group(BrushGroup::Eraser);
    assert_eq!(app.brush.size, 9.);
}

#[test]
fn spring_picker_keeps_ink_and_native_selection_settings_and_never_persists_temporary_tool()
 {
    let (dir, mut app, ctx) = setup();
    app.documents.active_session.document.layers[1].pixels =
        std::sync::Arc::new([12, 34, 56, 255].repeat(256));
    app.choose_tool_category(ToolCategory::Selection);
    let id = app.tools.active_id.unwrap();
    app.tools.tolerance = 36.;
    frame(&mut app, &ctx, 1., vec![key(Key::I, true)]);
    frame(&mut app, &ctx, 1.4, click(&ctx, true));
    frame(&mut app, &ctx, 1.6, vec![key(Key::I, false)]);
    assert_eq!(app.tools.category, ToolCategory::Picker);
    frame(&mut app, &ctx, 1.7, click(&ctx, false));
    assert_eq!(app.tools.active_id, Some(id));
    assert_eq!(app.tools.tolerance, 36.);
    assert_eq!(app.brush.color, [12, 34, 56]);
    frame(&mut app, &ctx, 2., vec![key(Key::E, true)]);
    assert!(app.brush.erase);
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.tools.active_id, Some(id));
    assert_eq!(app.tools.tolerance, 36.);
    assert_eq!(app.brush.color, [12, 34, 56]);
    assert!(!app.brush.erase);
}

#[test]
fn spring_focus_loss_modal_and_tab_change_clear_pending_return() {
    let (_dir, mut app, ctx) = setup();
    frame(&mut app, &ctx, 1., vec![key(Key::H, true)]);
    assert_eq!(app.navigation_tool, 1);
    frame(&mut app, &ctx, 1.1, vec![Event::WindowFocused(false)]);
    assert_eq!(app.navigation_tool, 0);
    frame(
        &mut app,
        &ctx,
        1.2,
        vec![Event::WindowFocused(true), key(Key::H, false)],
    );
    frame(&mut app, &ctx, 2., vec![key(Key::E, true)]);
    app.execute_command(Command::EditPreferences, &ctx);
    frame(&mut app, &ctx, 2.4, vec![key(Key::E, false)]);
    assert!(app.settings.dialog.is_some());
    assert!(!app.brush.erase && app.spring_tool.is_none());
    app.settings.dialog = None;
    app.enable_document_tabs().unwrap();
    frame(&mut app, &ctx, 3., vec![key(Key::E, true)]);
    assert!(app.brush.erase);
    app.new_document_tab(Document::new(6, 6)).unwrap();
    assert!(!app.brush.erase && app.spring_tool.is_none());
    frame(&mut app, &ctx, 3.4, vec![key(Key::E, false)]);
    assert!(!app.brush.erase);
}
