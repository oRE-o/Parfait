use super::*;
use egui::{Context, Event, Id, Modifiers, PointerButton, Rect};

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.tools.category = ToolCategory::Pen;
    app.documents.active_session.document = parfait_core::Document::new(8, 8);
    (dir, app, ctx)
}

fn frame(app: &mut Parfait, ctx: &Context, events: Vec<Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 740.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.settings_ui(ui.ctx()),
    );
    out.textures_delta.clear();
}

fn tap(app: &mut Parfait, ctx: &Context, id: Id) {
    let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(rect), "{id:?} {rect:?}");
    let pos = rect.center();
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
}

#[test]
fn category_toggle_cancel_inherit_and_reload_keep_other_tools_and_common_switches()
 {
    let (dir, mut app, ctx) = setup();
    let initial = app.options.clone();
    let open = |app: &mut Parfait| {
        app.execute_command(Command::EditModifierSettings, &ctx);
        for _ in 0..6 {
            frame(app, &ctx, vec![]);
        }
        tap(app, &ctx, Id::new("gesture_current"));
    };
    let toggle = Id::new(("gesture_toggle", Gesture::Pick));
    open(&mut app);
    tap(&mut app, &ctx, toggle);
    let draft = &app.settings.dialog.as_ref().unwrap().candidate;
    assert!(
        draft.alt_picker && !draft.gesture(ToolCategory::Pen, Gesture::Pick)
    );
    assert_eq!(app.options, initial);
    tap(&mut app, &ctx, Id::new(("gesture_inherit", Gesture::Pick)));
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, initial);
    tap(&mut app, &ctx, toggle);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, initial);
    open(&mut app);
    tap(&mut app, &ctx, toggle);
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert!(!app.gesture_enabled(Gesture::Pick));
    assert!(!app.command_tooltip(Command::ToolPicker).contains("클릭"));
    assert!(app.options.alt_picker);
    assert!(app.options.gesture(ToolCategory::Brush, Gesture::Pick));
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!restored.preferences_read_failed);
    assert!(restored.options.alt_picker);
    assert!(!restored.options.gesture(ToolCategory::Pen, Gesture::Pick));
    assert!(restored.options.gesture(ToolCategory::Brush, Gesture::Pick));
}

#[test]
fn override_validation_inheritance_and_alt_picker_dispatch_follow_category() {
    let (_dir, mut app, _ctx) = setup();
    let modifiers = egui::Modifiers::ALT;
    let pick = crate::tools::eyedropper::Pick::start;
    assert!(pick(&app, modifiers).is_some());
    for gesture in Gesture::ALL {
        app.options.modifier_overrides.set(
            ToolCategory::Pen,
            gesture,
            Some(false),
        );
        assert!(!app.gesture_enabled(gesture));
        assert!(app.options.gesture(ToolCategory::Brush, gesture));
    }
    assert!(pick(&app, modifiers).is_none());
    app.tools.category = ToolCategory::Brush;
    assert!(pick(&app, modifiers).is_some());
    app.options.alt_picker = false;
    assert!(pick(&app, modifiers).is_none());
    app.options.modifier_overrides.set(
        ToolCategory::Brush,
        Gesture::Pick,
        Some(true),
    );
    assert!(pick(&app, modifiers).is_some());
    assert!(app.options.validate());
    let mut old = serde_json::to_value(&app.options).unwrap();
    old.as_object_mut().unwrap().remove("modifier_overrides");
    let restored: Options = serde_json::from_value(old).unwrap();
    assert!(!restored.gesture(ToolCategory::Brush, Gesture::Pick));
    assert!(restored.gesture(ToolCategory::Pen, Gesture::Pan));
    let row = app.options.modifier_overrides.0[0];
    app.options.modifier_overrides.0.push(row);
    assert!(!app.options.validate());
}
