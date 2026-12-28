use super::*;
use egui::{Id, Key};

fn manage(label: &str) -> Id {
    Id::new(("set_action", label))
}
fn action(label: &str) -> Id {
    Id::new(("action_button", label))
}
fn pin(label: &str) -> Id {
    Id::new(("pin_action", label))
}

#[test]
fn set_names_are_bounded_normalized_and_unique() {
    let mut sets = ColorSets::default();
    sets.remove();
    assert_eq!(sets.len(), 1);
    sets.rename("  Cafe\u{301}  ").unwrap();
    assert_eq!(sets.name(), "Café");
    sets.pins_mut().record(BLUE);
    sets.add(true);
    assert!(sets.rename("CAFÉ").is_err());
    assert!(sets.rename(" \n ").is_err());
    assert!(sets.rename("a\nb").is_err());
    assert!(sets.rename(&"가".repeat(41)).is_err());
    sets.rename(&"가".repeat(40)).unwrap();
    for _ in 0..20 {
        sets.select(1);
        sets.add(true);
        assert!(sets.valid());
    }
    assert_eq!(sets.len(), 16);
    assert_eq!(sets.pins().inks(), [BLUE]);
    let mut broken = serde_json::to_value(&sets).unwrap();
    let entries = broken["entries"].as_array_mut().unwrap();
    entries.push(serde_json::json!({"name":"Extra","colors":[]}));
    assert!(!serde_json::from_value::<ColorSets>(broken).unwrap().valid());
}

#[test]
fn legacy_pins_migrate_in_order_and_damaged_sets_remain_untouched() {
    let (dir, mut app, _) = setup();
    let path = dir.path().join("preferences.sqlite");
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    json["version"] = 61.into();
    json["tools"]["pinned_colors"] = serde_json::json!([BLUE, RED, GOLD]);
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    app.restore_preferences();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.tools.pinned_colors.name(), "기본");
    assert_eq!(app.tools.pinned_colors.pins().inks(), [BLUE, RED, GOLD]);
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(json["version"], crate::preferences::VERSION);
    assert_eq!(
        json["tools"]["pinned_colors"]["entries"][0]["colors"],
        serde_json::json!([BLUE, RED, GOLD])
    );
    for bad in [
        serde_json::json!({"active":1,"entries":[{"name":"a","colors":[]}]}),
        serde_json::json!({"active":0,"entries":[]}),
        serde_json::json!({"active":0,"entries":[{"name":"A","colors":[]},{"name":"a","colors":[]}]}),
        serde_json::json!({"active":0,"entries":[{"name":"a","colors":[BLUE,BLUE]}]}),
    ] {
        json["tools"]["pinned_colors"] = bad;
        let bytes = json.to_string();
        parfait_storage::save_preferences(&path, &bytes).unwrap();
        app.preferences_read_failed = false;
        app.restore_preferences();
        assert!(app.preferences_read_failed);
        app.persist_preferences(true);
        assert_eq!(app.saved_preferences_json(), bytes);
        assert_eq!(app.tools.pinned_colors.pins().inks(), [BLUE, RED, GOLD]);
    }
}

#[test]
fn duplicate_rename_cancel_and_switch_sets_preserve_inks_and_history() {
    let (dir, mut app, ctx) = setup();
    let doc = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    app.tools.pinned_colors.pins_mut().record(RED);
    app.tools.recent_colors.record(BLUE);
    app.brush.color = GOLD;
    app.tools.primary = GOLD;
    let click = |app: &mut Parfait, id| click_editor(app, &ctx, id);
    let select = |app: &mut Parfait, i: usize| {
        click(app, Id::new("set_combo"));
        editor_frame(app, &ctx, vec![]);
        click(app, Id::new(("set_choice", i)));
    };
    let name = |app: &mut Parfait, value: &str| {
        editor_frame(app, &ctx, vec![]);
        editor_frame(app, &ctx, vec![Event::Text(value.into())]);
        press(app, &ctx, Key::Enter);
    };
    open_editor(&mut app, &ctx, Command::ColorSet);
    click(&mut app, manage("세트 복제"));
    name(&mut app, "노을");
    click(&mut app, pin("견본 추가"));
    click(&mut app, action("저장"));
    assert!(!app.dialog_open());
    assert_eq!(app.tools.pinned_colors.name(), "노을");
    assert_eq!(app.tools.pinned_colors.pins().inks(), [RED, GOLD]);
    assert_eq!(app.brush.color, GOLD);
    open_editor(&mut app, &ctx, Command::ColorSet);
    select(&mut app, 0);
    click(&mut app, action("저장"));
    assert_eq!(app.tools.pinned_colors.name(), "기본");
    assert_eq!(app.tools.pinned_colors.pins().inks(), [RED]);
    open_editor(&mut app, &ctx, Command::ColorSet);
    press(&mut app, &ctx, Key::F2);
    name(&mut app, "노을");
    click(&mut app, action("저장"));
    assert!(app.dialog_open(), "duplicate name must not save");
    press(&mut app, &ctx, Key::Escape);
    assert!(app.dialog_open());
    click(&mut app, manage("세트 삭제"));
    press(&mut app, &ctx, Key::Escape);
    assert!(app.dialog_open());
    click(&mut app, manage("세트 삭제"));
    click(&mut app, manage("세트 삭제 확인"));
    press(&mut app, &ctx, Key::Escape);
    assert_eq!(app.tools.pinned_colors.len(), 2);
    assert_eq!(app.tools.pinned_colors.name(), "기본");
    open_editor(&mut app, &ctx, Command::ColorHistory);
    click(&mut app, manage("새 세트"));
    name(&mut app, "바다");
    click(&mut app, pin("견본 추가"));
    app.preferences_read_failed = true;
    click(&mut app, action("색상 사용"));
    assert_eq!(app.tools.pinned_colors.name(), "기본");
    assert_eq!(app.brush.color, GOLD);
    assert!(app.dialog_open());
    app.preferences_read_failed = false;
    click(&mut app, action("저장"));
    assert_eq!(app.tools.pinned_colors.name(), "바다");
    assert_eq!(app.tools.pinned_colors.pins().inks(), [BLUE]);
    assert_eq!(app.tools.recent_colors.inks(), [BLUE]);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.tools.pinned_colors.index(), 2);
    assert_eq!(app.tools.pinned_colors.len(), 3);
    assert_eq!(app.brush.color, GOLD);
    open_editor(&mut app, &ctx, Command::ColorSet);
    select(&mut app, 1);
    click(&mut app, action("색상 사용"));
    assert_eq!(app.brush.color, RED);
    assert_eq!(app.tools.recent_colors.inks(), [BLUE]);
    assert_eq!(app.tools.pinned_colors.name(), "노을");
}

#[test]
fn large_type_long_set_names_keep_actions_visible() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.tools.pinned_colors.rename(&"가".repeat(40)).unwrap();
    for i in 0..24 {
        app.tools.pinned_colors.pins_mut().record([i, 0, 5]);
        app.tools.recent_colors.record([i, 0, 8]);
    }
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(410., 520.));
    for command in [Command::ColorSet, Command::ColorHistory] {
        app.open_swatches(command, &ctx);
        for _ in 0..6 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.swatches_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        }
        let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        let combo = rect(Id::new("set_combo"));
        assert!(screen.contains_rect(combo), "{combo:?}");
        let mut x = combo.right();
        for label in ["새 세트", "세트 복제", "이름 변경 · F2", "세트 삭제"]
        {
            let r = ctx
                .data(|d| d.get_temp::<(Rect, bool)>(manage(label)))
                .unwrap()
                .0;
            assert!(
                screen.contains_rect(r) && r.left() >= x,
                "{label} {r:?} combo {combo:?}"
            );
            x = r.right();
        }
        let mut previous = 0.;
        for label in ["가져오기…", "내보내기…"] {
            let (r, enabled) = ctx
                .data(|d| d.get_temp::<(Rect, bool)>(manage(label)))
                .unwrap();
            assert!(
                enabled
                    && screen.contains_rect(r)
                    && r.left() >= previous
                    && r.top() >= combo.bottom(),
                "{label} {r:?}"
            );
            previous = r.right();
        }
        let format = rect(Id::new("export_format"));
        assert!(
            screen.contains_rect(format) && format.left() >= previous,
            "{format:?}"
        );
        let mut left = screen.right();
        let top = rect(action("취소")).top();
        for label in ["취소", "저장", "색상 사용"] {
            let rect = rect(action(label));
            assert!(
                screen.contains_rect(rect)
                    && (rect.top() - top).abs() <= 1.
                    && rect.right() <= left
                    && !rect.intersects(combo),
                "{label} {rect:?} top {top:?}"
            );
            left = rect.left();
        }
        app.settings.swatches = None;
    }
}

#[test]
fn starter_colors_are_opt_in_and_ime_commit_does_not_close_or_apply() {
    let (_dir, mut app, ctx) = setup();
    let ink = app.brush.color;
    open_editor(&mut app, &ctx, Command::ColorSet);
    click_editor(&mut app, &ctx, Id::new("set_starter"));
    assert!(app.tools.pinned_colors.pins().inks().is_empty());
    press(&mut app, &ctx, Key::F2);
    let enter = |pressed| Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    editor_frame(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "ㅎ".into(),
            active_range_chars: None,
        })],
    );
    editor_frame(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Commit("해".into())), enter(true)],
    );
    editor_frame(&mut app, &ctx, vec![enter(false)]);
    assert!(app.dialog_open());
    assert_eq!(app.tools.pinned_colors.name(), "기본");
    press(&mut app, &ctx, Key::Escape);
    assert!(app.dialog_open());
    click_editor(&mut app, &ctx, action("저장"));
    assert_eq!(
        app.tools.pinned_colors.pins().inks(),
        super::super::mixing::STARTERS
    );
    assert_eq!(app.brush.color, ink);
}
