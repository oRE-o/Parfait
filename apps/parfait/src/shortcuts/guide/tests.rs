use super::*;
use crate::shortcuts::Chord;
use egui::{Event, Key, Pos2, Rect};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    frame_at(app, ctx, events, egui::vec2(960., 640.))
}

fn frame_at(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    size: egui::Vec2,
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            app.settings_ui(ui.ctx());
            app.shortcut_settings_ui(ui.ctx());
            app.shortcut_guide_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
    output
}

fn find_text(output: &egui::FullOutput, text: &str) -> Option<Pos2> {
    fn point(shape: &egui::Shape, text: &str) -> Option<Pos2> {
        match shape {
            egui::Shape::Text(s) if s.galley.text() == text => {
                Some(s.pos + s.galley.size() * 0.5)
            }
            egui::Shape::Vec(shapes) => {
                shapes.iter().find_map(|s| point(s, text))
            }
            _ => None,
        }
    }
    output.shapes.iter().find_map(|s| {
        point(&s.shape, text).filter(|p| s.clip_rect.contains(*p))
    })
}

fn click(app: &mut Parfait, ctx: &egui::Context, text: &str) {
    for _ in 0..2 {
        frame(app, ctx, vec![]);
    }
    let output = frame(app, ctx, vec![]);
    let pos = find_text(&output, text)
        .unwrap_or_else(|| panic!("not visible: {text}"));
    assert!(ctx.content_rect().contains(pos));
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            }],
        );
    }
}

#[test]
fn applied_keys_and_gestures_lead_to_separate_cancellable_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.alt_picker = false;
    app.options.space_pan = false;
    app.options.autosave_delay_ms = 900;
    let before = app.options.clone();
    assert!(!app.options.gesture_hint(app.tools.category).contains("색 추출"));
    assert!(!app.command_tooltip(Command::ToolPicker).contains("클릭"));
    assert!(!app.command_tooltip(Command::ToolHand).contains("드래그"));
    app.keymap
        .assign(
            Command::NewDrawing,
            Some(Chord::new(Key::N, true, false, false)),
            Chord::new(Key::F6, false, false, false),
            false,
        )
        .unwrap();
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..2 {
        frame(&mut app, &ctx, vec![]);
    }
    let output = frame(&mut app, &ctx, vec![]);
    for label in [
        "끔",
        if cfg!(target_os = "macos") {
            "Option + 클릭"
        } else {
            "Alt + 클릭"
        },
        "F6",
        "닫기",
    ] {
        assert!(find_text(&output, label).is_some(), "{label}");
    }
    click(&mut app, &ctx, "F6");
    assert!(!app.show_help);
    frame(&mut app, &ctx, vec![]);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.selected, Command::NewDrawing);
    assert_eq!(editor.query, menu_label(Command::NewDrawing));
    click(&mut app, &ctx, "취소");
    assert!(app.shortcut_editor.is_none());
    for accept in [false, true] {
        app.execute_command(Command::ShortcutGuide, &ctx);
        click(&mut app, &ctx, menu_label(Command::EditModifierSettings));
        assert!(!app.show_help && app.settings.dialog.is_some());
        click(&mut app, &ctx, "보조키만 기본값으로");
        assert_eq!(app.options, before);
        click(&mut app, &ctx, if accept { "확인" } else { "취소" });
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options.alt_picker, accept);
        assert_eq!(app.options.space_pan, accept);
        assert_eq!(app.options.autosave_delay_ms, 900);
        assert_eq!(app.keymap.hint(Command::NewDrawing), "F6");
    }
    assert!(app.command_tooltip(Command::ToolPicker).contains("클릭"));
}

fn press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn search_unassigned_and_four_long_keys_at_large_type() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let command = Command::EditResolution;
    assert!(app.keymap.hint(command).is_empty());
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
    let out = frame(&mut app, &ctx, vec![]);
    for label in [
        menu_label(command),
        "미지정",
        "닫기",
        menu_label(Command::EditModifierSettings),
    ] {
        assert!(
            find_text(&out, label)
                .is_some_and(|p| ctx.content_rect().contains(p)),
            "{label}"
        );
    }
    frame(&mut app, &ctx, vec![press(Key::Escape)]);
    assert!(app.show_help && app.guide_search.query.is_empty());
    frame(&mut app, &ctx, vec![press(Key::Escape)]);
    assert!(!app.show_help);

    for key in [Key::F6, Key::F7, Key::F8, Key::F9] {
        app.keymap
            .assign(command, None, Chord::new(key, true, true, true), false)
            .unwrap();
    }
    let keys = app.keymap.hint(command).replace(" / ", "\n");
    let before = app.keymap.clone();
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let primary = if cfg!(target_os = "macos") { "Command" } else { "Control" };
    frame(
        &mut app,
        &ctx,
        vec![Event::Text(format!("Shift + Alt + {primary} + F9"))],
    );
    let out = frame(&mut app, &ctx, vec![]);
    let full = format!("{}\n{keys}", menu_label(command));
    assert!(out.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(s)
        if s.galley.text()==full && shape.clip_rect.contains_rect(egui::Rect::from_min_size(s.pos,s.galley.size())))),"{full}");
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    assert!(!app.show_help);
    frame(&mut app, &ctx, vec![]);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!((editor.selected, editor.slot), (command, 3));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let out = frame(&mut app, &ctx, vec![]);
    for label in keys.lines().chain([
        "키 변경",
        "키 삭제",
        "전체 기본값",
        "적용 후 닫기",
        "취소",
    ]) {
        assert!(out.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(s)
            if s.galley.text()==label && shape.clip_rect.contains_rect(egui::Rect::from_min_size(s.pos,s.galley.size()))
             && ctx.content_rect().contains_rect(egui::Rect::from_min_size(s.pos,s.galley.size())))), "clipped {label}");
    }
    click(&mut app, &ctx, "취소");
    assert!(app.shortcut_editor.is_none());
    assert!(before == app.keymap);
}

#[test]
fn guide_ime_navigation_and_empty_results_do_not_trigger_commands() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::ShortcutGuide, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(
        &mut app,
        &ctx,
        vec![Event::Text("no-such-command-123".into()), press(Key::Enter)],
    );
    assert!(app.show_help && app.guide_search.results.is_empty());
    frame(&mut app, &ctx, vec![press(Key::Escape)]);
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "레".into(),
                active_range_chars: None,
            }),
            press(Key::ArrowDown),
            press(Key::Enter),
        ],
    );
    assert!(app.show_help && app.guide_search.selected.is_none());
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Ime(egui::ImeEvent::Commit("레이어".into())),
            press(Key::Enter),
        ],
    );
    assert!(app.show_help && app.guide_search.results.len() > 1);
    assert_eq!(app.guide_search.selected, Some(0));
    let Hit::Command(expected) = app.guide_search.results[1] else {
        panic!("broad name search should prefer commands")
    };
    // A distinct Enter after IME commit must be a new press, not auto-repeat.
    let mut release = press(Key::Enter);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    frame(&mut app, &ctx, vec![press(Key::ArrowDown)]);
    assert_eq!(app.guide_search.selected, Some(1));
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    assert!(app.show_help && app.shortcut_editor.is_none());
    frame(&mut app, &ctx, vec![release]);
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    assert_eq!(app.shortcut_editor.as_ref().unwrap().selected, expected);
    assert_eq!(before, app.documents.active_session.document);
}

mod gestures;
mod quick;
