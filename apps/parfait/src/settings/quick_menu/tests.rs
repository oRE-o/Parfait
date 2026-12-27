use super::*;
use Command::*;
use egui::{Context, Modifiers, Pos2, Rect, vec2};

fn frame(app: &mut Parfait, ctx: &Context, events: Vec<Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(410., 520.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            app.settings_ui(ui.ctx());
        },
    );
    out.textures_delta.clear();
}

fn setup(items: Vec<Command>) -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.options.quick = items;
    app.execute_command(ShowQuickMenu, &ctx);
    for _ in 0..10 {
        frame(&mut app, &ctx, vec![]);
    }
    (dir, app, ctx)
}

fn key(app: &mut Parfait, ctx: &Context, k: Key) {
    let events = [true, false].map(|pressed| Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    frame(app, ctx, events.to_vec());
    frame(app, ctx, vec![]);
}

fn target(ctx: &Context, i: usize) -> (Rect, bool) {
    ctx.data(|d| d.get_temp(Id::new(("quick_action", i)))).unwrap()
}

fn click(app: &mut Parfait, ctx: &Context, index: usize) {
    let pos = target(ctx, index).0.center();
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

#[test]
fn empty_list_opens_registration_and_escape_cancels() {
    let (_dir, mut app, ctx) = setup(vec![]);
    assert_eq!(app.settings.quick_focus, Some(0));
    click(&mut app, &ctx, 0);
    assert!(!app.settings.quick_open);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().command,
        EditQuickSettings
    );
    key(&mut app, &ctx, Key::Escape);
    assert!(app.settings.dialog.is_none());
    assert!(app.options.quick.is_empty());
}

#[test]
fn compact_full_menu_scrolls_through_long_names_and_pins_footer() {
    let (_dir, mut app, ctx) = setup(vec![
        ToolInk,
        ToolEraser,
        ToolSketch,
        ToolBlend,
        ToolAirbrush,
        ToolPaint,
        ToolPicker,
        ToolHand,
        NewLayer,
        EditPreferences,
        EditCommandBarSettings,
        EditToolCycleSettings,
        EditResolution,
        EditModifierSettings,
        ParentPaletteColor,
        EditQuickSettings,
    ]);
    let bounds =
        ctx.data(|d| d.get_temp::<Rect>(Id::new("quick_bounds"))).unwrap();
    assert!(ctx.content_rect().contains_rect(bounds), "{bounds:?}");
    let (viewport, content, columns) = ctx
        .data(|d| {
            d.get_temp::<(Rect, egui::Vec2, usize)>(Id::new("quick_grid"))
        })
        .unwrap();
    assert_eq!(columns, 1);
    assert!(content.x <= viewport.width() + 1., "{content:?} {viewport:?}");
    assert!(content.y > viewport.height());
    let settings = target(&ctx, 16).0;
    let close = target(&ctx, 17).0;
    assert!(
        settings.left() < close.left()
            && settings.right() < close.left()
            && settings.top() > viewport.bottom(),
        "{settings:?} {close:?} {viewport:?}"
    );
    key(&mut app, &ctx, Key::End);
    assert_eq!(app.settings.quick_focus, Some(17));
    key(&mut app, &ctx, Key::ArrowUp);
    key(&mut app, &ctx, Key::ArrowUp);
    assert_eq!(app.settings.quick_focus, Some(15));
    assert!(
        viewport.expand(1.).contains_rect(target(&ctx, 15).0),
        "{viewport:?} {:?}",
        target(&ctx, 15)
    );
    assert_eq!(target(&ctx, 17).0, close);
    key(&mut app, &ctx, Key::Home);
    assert!(viewport.expand(1.).contains_rect(target(&ctx, 0).0));
    key(&mut app, &ctx, Key::Escape);
    assert!(!app.dialog_open());
}

#[test]
fn disabled_actions_cannot_fire_and_keyboard_dispatches_once() {
    let (_dir, mut app, ctx) =
        setup(vec![ShowQuickMenu, Undo, ToolEraser, Redo, ToolInk]);
    assert_eq!(app.settings.quick_focus, Some(2));
    assert!(!target(&ctx, 0).1 && !target(&ctx, 1).1);
    let before = app.documents.active_session.document.clone();
    click(&mut app, &ctx, 1);
    assert!(app.settings.quick_open);
    key(&mut app, &ctx, Key::ArrowDown);
    assert_eq!(app.settings.quick_focus, Some(4));
    key(&mut app, &ctx, Key::ArrowUp);
    assert_eq!(app.settings.quick_focus, Some(2));
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(app.active_tool_command(), Some(ToolEraser));
    assert!(!app.dialog_open());
    assert_eq!(app.documents.active_session.document, before);
}

#[test]
fn wide_quick_menu_keeps_long_labels_inside_their_columns() {
    let (_dir, mut app, ctx) = setup(vec![
        ParentPaletteColor,
        CanvasPaletteColor,
        EditCommandBarSettings,
        ToolInk,
    ]);
    app.options.font_size = 12.;
    app.apply_font_options(&ctx).unwrap();
    for _ in 0..7 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| app.settings_ui(ui.ctx()),
        );
        output.textures_delta.clear();
    }
    let (viewport, content, columns) = ctx
        .data(|d| {
            d.get_temp::<(Rect, egui::Vec2, usize)>(Id::new("quick_grid"))
        })
        .unwrap();
    assert_eq!(columns, 3);
    assert!(content.x <= viewport.width() + 1., "{content:?} {viewport:?}");
    let first = target(&ctx, 0).0;
    assert!(first.right() < target(&ctx, 1).0.left());
    assert!((first.width() - target(&ctx, 2).0.width()).abs() < 1.);
    assert!(first.bottom() < target(&ctx, 3).0.top());
}

#[test]
fn brush_button_switches_category_and_keeps_current_ink() {
    let (_dir, mut app, ctx) = setup(vec![BrushPreset(1), BrushPreset(2)]);
    let artwork = app.documents.active_session.document.clone();
    app.brush.color = [7, 22, 99];
    click(&mut app, &ctx, 0);
    assert!(!app.settings.quick_open);
    assert_eq!(app.tip_name, "Soft airbrush");
    assert_eq!(app.brush.color, [7, 22, 99]);
    assert_eq!(app.documents.active_session.document, artwork);
}
