use super::*;
use Command::*;
use egui::{Context, Id, PointerButton, vec2};

fn narrow(app: &mut Parfait, ctx: &Context, events: Vec<Event>) {
    frame_at(app, ctx, events, vec2(410., 520.));
}

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(ShortcutGuide, &ctx);
    settle(&mut app, &ctx);
    narrow(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
    settle(&mut app, &ctx);
    (dir, app, ctx)
}
fn settle(app: &mut Parfait, ctx: &Context) {
    for _ in 0..5 {
        narrow(app, ctx, vec![]);
    }
}
fn key(app: &mut Parfait, ctx: &Context, key: Key, shift: bool) {
    narrow(
        app,
        ctx,
        [true, false]
            .map(|pressed| Event::Key {
                key,
                physical_key: None,
                modifiers: Modifiers { shift, ..Default::default() },
                repeat: false,
                pressed,
            })
            .to_vec(),
    );
    settle(app, ctx);
}
fn tap(app: &mut Parfait, ctx: &Context, rect: Rect, button: PointerButton) {
    assert!(ctx.content_rect().contains_rect(rect), "{rect:?}");
    let pos = rect.center();
    narrow(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        narrow(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    settle(app, ctx);
}
fn action(ctx: &Context, label: &str) -> Rect {
    ctx.data(|d| d.get_temp(Id::new(("action_button", label)))).unwrap()
}
fn row(ctx: &Context) -> (Rect, Rect) {
    let (name, button, enabled, clip) = ctx
        .data(|d| {
            d.get_temp::<(Rect, Rect, bool, Rect)>(Id::new((
                "guide_quick",
                EditResolution,
            )))
        })
        .unwrap();
    assert!(
        enabled
            && name.right() < button.left()
            && clip.contains_rect(button)
            && clip.contains_rect(name),
        "{name:?} {button:?} {clip:?}"
    );
    (name, button)
}

#[test]
fn guide_quick_add_cancel_restore_and_remove_without_dispatch() {
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let document = app.documents.active_session.document.clone();
    tap(&mut app, &ctx, row(&ctx).1, PointerButton::Primary);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    assert_eq!(app.options, before);
    key(&mut app, &ctx, Key::Escape, false);
    assert_eq!(app.guide_search.query, "Image Size");
    assert!(app.show_help && app.guide_search.pending.is_none());
    assert_eq!(app.options, before);
    tap(&mut app, &ctx, row(&ctx).0, PointerButton::Secondary);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    tap(&mut app, &ctx, action(&ctx, "추가"), PointerButton::Primary);
    assert!(app.guide_search.pending.is_none());
    assert_eq!(app.options.quick.last(), Some(&EditResolution));
    assert!(app.shortcut_editor.is_none() && app.image_edit.dialog.is_none());
    let expected = app.options.clone();
    assert_eq!(app.documents.active_session.document, document);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, expected);
    app.execute_command(ShortcutGuide, &ctx);
    settle(&mut app, &ctx);
    narrow(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
    settle(&mut app, &ctx);
    key(&mut app, &ctx, Key::Enter, true);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    tap(&mut app, &ctx, action(&ctx, "취소"), PointerButton::Primary);
    assert_eq!(app.options, expected);
    assert!(ctx.text_edit_focused());
    key(&mut app, &ctx, Key::Enter, true);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(app.options, before);
    assert!(app.show_help && app.shortcut_editor.is_none());
    drop(app);
    assert_eq!(
        Parfait::open_legacy(dir.path().into()).unwrap().options,
        before
    );
}

#[test]
fn guide_quick_limit_ime_and_save_failures_are_non_destructive() {
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let mut add = press(Key::Enter);
    if let Event::Key { modifiers, .. } = &mut add {
        modifiers.shift = true;
    }
    let mut release = add.clone();
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    narrow(
        &mut app,
        &ctx,
        vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "레".into(),
                active_range_chars: None,
            }),
            add,
            release,
        ],
    );
    assert!(app.guide_search.pending.is_none());
    narrow(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Commit("레이어".into()))],
    );
    assert!(app.show_help && app.guide_search.pending.is_none());
    settle(&mut app, &ctx);
    app.guide_search.query = "Image Size".into();
    settle(&mut app, &ctx);
    app.options.quick = Command::ALL[..16].to_vec();
    let full = app.options.quick.clone();
    tap(&mut app, &ctx, row(&ctx).1, PointerButton::Primary);
    assert_eq!(app.options.quick, full);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    key(&mut app, &ctx, Key::Enter, false);
    assert!(app.guide_search.pending.is_none());
    assert_eq!(app.options.quick, full);
    app.options = before.clone();
    app.persist_preferences(true);
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("before.sqlite");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    tap(&mut app, &ctx, row(&ctx).1, PointerButton::Primary);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    key(&mut app, &ctx, Key::Enter, false);
    assert!(app.error.take().is_some());
    assert_eq!(app.options, before);
    assert_eq!(app.guide_search.pending, Some(EditResolution));
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(app.options.quick.last(), Some(&EditResolution));
    assert!(app.show_help && app.shortcut_editor.is_none());
}

#[test]
fn guide_quick_registers_brush_without_activating_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(ShortcutGuide, &ctx);
    settle(&mut app, &ctx);
    narrow(&mut app, &ctx, vec![Event::Text("점선 펜".into())]);
    settle(&mut app, &ctx);
    key(&mut app, &ctx, Key::Enter, true);
    assert_eq!(app.guide_search.pending, Some(BrushPreset(2)));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(app.options.quick.last(), Some(&BrushPreset(2)));
    assert_eq!(app.tip_name, "Round pen");
    assert!(app.shortcut_editor.is_none());
}
