use super::*;
use egui::{Context, Id, vec2};

fn narrow(
    app: &mut Parfait,
    ctx: &Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    frame_at(app, ctx, events, vec2(410., 520.))
}

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.options.alt_picker = false;
    app.options.middle_pan = false;
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..5 {
        narrow(&mut app, &ctx, vec![]);
    }
    (dir, app, ctx)
}

fn input(app: &mut Parfait, ctx: &Context, key: Key, modifiers: Modifiers) {
    let keys = [true, false].map(|pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    });
    narrow(app, ctx, keys.to_vec());
    narrow(app, ctx, vec![]);
}

fn search(app: &mut Parfait, ctx: &Context, text: &str) -> egui::FullOutput {
    input(app, ctx, Key::F, Modifiers::COMMAND);
    narrow(app, ctx, vec![Event::Text(text.into())]);
    for _ in 0..3 {
        narrow(app, ctx, vec![]);
    }
    narrow(app, ctx, vec![])
}

fn visible(ctx: &Context, out: &egui::FullOutput, labels: &[&str]) {
    fn collect<'a>(
        shape: &'a egui::Shape,
        clip: Rect,
        items: &mut Vec<(&'a str, Rect, Rect)>,
    ) {
        match shape {
            egui::Shape::Text(text) => {
                items.push((
                    text.galley.text(),
                    Rect::from_min_size(text.pos, text.galley.size()),
                    clip,
                ));
            }
            egui::Shape::Vec(shapes) => {
                for child in shapes {
                    collect(child, clip, items);
                }
            }
            _ => {}
        }
    }
    let mut items = Vec::new();
    for shape in &out.shapes {
        collect(
            &shape.shape,
            shape.clip_rect.intersect(ctx.content_rect()),
            &mut items,
        );
    }
    for &label in labels {
        assert!(
            items
                .iter()
                .any(|&(name, rect, clip)| name == label
                    && clip.contains_rect(rect)),
            "clipped or missing {label}: {items:?}"
        );
    }
}

fn tap(app: &mut Parfait, ctx: &Context, id: Id) {
    let r = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    let pos = r.center();
    narrow(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        narrow(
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
    for _ in 0..4 {
        narrow(app, ctx, vec![]);
    }
}

#[test]
fn gesture_guide_matches_terms_and_keeps_commands_distinct() {
    let (_dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let out = narrow(&mut app, &ctx, vec![]);
    visible(
        &ctx,
        &out,
        &[
            "캔버스 조작",
            "닫기",
            menu_label(Command::EditModifierSettings),
            menu_label(Command::ShortcutSettings),
        ],
    );
    let (rect, size) = ctx
        .data(|d| d.get_temp::<(Rect, egui::Vec2)>(Id::new("guide_body")))
        .unwrap();
    assert!(size.x <= rect.width() + 1., "{size:?} {rect:?}");
    for (term, gesture) in [
        ("색 추출", Gesture::Pick),
        ("Alt 클릭", Gesture::Pick),
        ("Option + Click", Gesture::Pick),
        ("Rotate View", Gesture::Rotate),
        ("Shift + Space", Gesture::Rotate),
        ("Ctrl Space", Gesture::Zoom),
        ("⌘⇧ 클릭", Gesture::Layer),
        ("가운데 버튼", Gesture::Middle),
        ("Space", Gesture::Pan),
        ("Pan", Gesture::Pan),
    ] {
        let out = search(&mut app, &ctx, term);
        assert_eq!(
            app.guide_search.results.first(),
            Some(&Hit::Gesture(gesture)),
            "{term}"
        );
        let (name, keys) = gesture.labels();
        visible(
            &ctx,
            &out,
            &[name, keys, if gesture.enabled(&before) { "켬" } else { "끔" }],
        );
        if term == "Space" {
            assert_eq!(
                app.guide_search
                    .results
                    .iter()
                    .filter(|r| matches!(r, Hit::Gesture(_)))
                    .count(),
                3
            );
        }
    }
    assert!(
        app.guide_search.results.contains(&Hit::Command(Command::ToolHand))
    );
    let out = search(&mut app, &ctx, "Mouse wheel");
    visible(&ctx, &out, &["휠 확대·축소 · 마우스 휠"]);
    input(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert!(app.show_help);
    search(&mut app, &ctx, "Image Size");
    input(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().selected,
        Command::EditResolution
    );
    assert_eq!(app.options, before);
}

#[test]
fn gesture_guide_opens_the_target_toggle_and_commits_only_on_confirmation() {
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let keys = app.keymap.clone();
    let artwork = app.documents.active_session.document.clone();
    search(&mut app, &ctx, "보조키");
    for _ in 0..5 {
        input(&mut app, &ctx, Key::ArrowDown, Modifiers::NONE);
    }
    assert_eq!(app.guide_search.selected, Some(5));
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["마우스로 이동", "가운데 버튼 + 드래그", "끔"]);
    input(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    for _ in 0..5 {
        narrow(&mut app, &ctx, vec![]);
    }
    assert!(!app.show_help && app.shortcut_editor.is_none());
    assert!(app.settings.dialog.is_some());
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["마우스로 이동", "취소", "확인"]);
    input(&mut app, &ctx, Key::Space, Modifiers::NONE);
    assert_eq!(app.options, before);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, before);
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    search(&mut app, &ctx, "Alt click");
    tap(&mut app, &ctx, Id::new(("guide_gesture", Gesture::Pick)));
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["캔버스 색 추출", "확인"]);
    input(&mut app, &ctx, Key::Space, Modifiers::NONE);
    assert_eq!(app.options, before);
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert!(app.options.alt_picker && !app.options.middle_pan);
    assert!(app.keymap == keys);
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.options.alt_picker && !app.options.middle_pan);
}

#[test]
fn guide_reflects_custom_pen_gesture_and_returns_to_its_override_in_narrow_window()
 {
    let (_dir, mut app, ctx) = setup();
    app.tools.category = crate::tools::ToolCategory::Pen;
    app.show_help = false;
    app.execute_command(Command::EditModifierSettings, &ctx);
    for _ in 0..6 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("gesture_current"));
    tap(&mut app, &ctx, Id::new(("gesture_toggle", Gesture::Pan)));
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert!(app.options.space_pan);
    assert!(!app.gesture_enabled(Gesture::Pan));
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    let out = search(&mut app, &ctx, "Pan");
    visible(&ctx, &out, &["캔버스 조작 · 펜", "캔버스 이동", "끔"]);
    tap(&mut app, &ctx, Id::new(("guide_gesture", Gesture::Pan)));
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().modifier_scope,
        Some(app.tools.category)
    );
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["캔버스 이동", "공통으로", "확인"]);
    tap(&mut app, &ctx, Id::new(("gesture_inherit", Gesture::Pan)));
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert!(app.gesture_enabled(Gesture::Pan));
    assert!(!app.options.modifier_overrides.custom(app.tools.category));
}

#[test]
fn native_tool_english_and_korean_names_open_shortcut_editor_from_guide() {
    let (_dir, mut app, ctx) = setup();
    for (term, command) in [
        ("Rectangular Marquee Tool", Command::ToolRectangleSelect),
        ("다각형 올가미", Command::ToolPolylineSelect),
        ("Magic Wand", Command::ToolAutoAll),
        ("Paint Bucket", Command::ToolFillAll),
        ("문자 도구", Command::ToolText),
    ] {
        let out = search(&mut app, &ctx, term);
        assert_eq!(
            app.guide_search.results.first(),
            Some(&Hit::Command(command)),
            "{term}"
        );
        // At 24 pt these longer labels wrap with their key on a second line.
        let label = menu_label(command);
        let stacked = format!("{label}\n{}", app.keymap.hint(command));
        let text = if super::find_text(&out, label).is_some() {
            label
        } else {
            &stacked
        };
        visible(&ctx, &out, &[text]);
    }
    input(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().selected,
        Command::ToolText
    );
    assert!(app.native_dialog.is_none());
}
