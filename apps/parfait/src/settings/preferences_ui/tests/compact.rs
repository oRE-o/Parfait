use super::*;
use egui::{Context, Id, Rect, vec2};

fn narrow(
    app: &mut Parfait,
    ctx: &Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    frame_at(app, ctx, events, vec2(410., 520.))
}

fn target(ctx: &Context, id: Id) -> Rect {
    let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(rect), "{id:?} {rect:?}");
    rect
}

fn tap(app: &mut Parfait, ctx: &Context, id: Id) {
    let pos = target(ctx, id).center();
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
    narrow(app, ctx, vec![]);
}

fn apply() -> Event {
    let mut event = key(Key::Enter);
    if let Event::Key { modifiers, .. } = &mut event {
        *modifiers = Modifiers::COMMAND;
    }
    event
}

fn release() -> Event {
    let mut event = apply();
    if let Event::Key { pressed, .. } = &mut event {
        *pressed = false;
    }
    event
}

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    (dir, app, ctx)
}

#[test]
fn compact_preferences_all_categories_filter_popup_and_cancel() {
    let (_dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let page = |app: &Parfait| app.settings.dialog.as_ref().unwrap().page;
    assert_eq!(page(&app), Page::Interface);
    let mut overflow = vec![];
    for i in 0..Page::ALL.len() {
        let (expected, name) = Page::ALL[(i + 3) % Page::ALL.len()];
        assert_eq!(page(&app), expected);
        // Wait for solid scrollbars to finish changing the available width.
        for _ in 0..9 {
            narrow(&mut app, &ctx, vec![]);
        }
        let out = narrow(&mut app, &ctx, vec![]);
        for text in ["취소", "확인", expected.sections()[0].title()] {
            assert!(visible(&out, text), "{name} {text}");
        }
        let (used, available) = ctx
            .data(|d| d.get_temp::<(f32, f32)>(Id::new("settings_body_width")))
            .unwrap();
        if used > available + 2. {
            overflow.push((name, used, available));
            for section in expected.sections() {
                app.settings.dialog.as_mut().unwrap().page_search.query =
                    section.title().to_owned();
                for _ in 0..10 {
                    narrow(&mut app, &ctx, vec![]);
                }
                let widths = ctx.data(|d| {
                    d.get_temp::<(f32, f32)>(Id::new("settings_body_width"))
                });
                eprintln!("{section:?} {widths:?}");
            }
            app.settings.dialog.as_mut().unwrap().page_search.query.clear();
            narrow(&mut app, &ctx, vec![]);
        }
        let search = target(&ctx, Id::new("preference_search"));
        let combo = target(&ctx, Id::new("preference_combo"));
        assert!(search.bottom() < combo.top());
        assert!(target(&ctx, Id::new("이전 분류")).right() < combo.left());
        assert!(target(&ctx, Id::new("다음 분류")).left() > combo.right());
        for id in ["settings_cancel", "settings_accept"] {
            target(&ctx, Id::new(id));
        }
        tap(&mut app, &ctx, Id::new("다음 분류"));
    }
    tap(&mut app, &ctx, Id::new("이전 분류"));
    assert_eq!(page(&app), Page::Command);
    tap(&mut app, &ctx, Id::new("preference_combo"));
    assert!(egui::Popup::is_any_open(&ctx));
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.is_some());
    if egui::Popup::is_any_open(&ctx) {
        narrow(&mut app, &ctx, vec![key(Key::Escape)]);
    }
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    narrow(&mut app, &ctx, vec![Event::Text("Font Size".into())]);
    assert_eq!(page(&app), Page::Interface);
    narrow(&mut app, &ctx, vec![key(Key::ArrowDown)]);
    assert_eq!(page(&app), Page::Fonts);
    let out = narrow(&mut app, &ctx, vec![]);
    assert!(visible(&out, "UI 글꼴 크기"));
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    narrow(&mut app, &ctx, vec![Event::Text("Pass Through".into())]);
    narrow(&mut app, &ctx, vec![]);
    tap(&mut app, &ctx, Id::new(("folder_sample", true)));
    assert!(app.settings.dialog.as_ref().unwrap().candidate.folder_through);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, before);
    assert!(overflow.is_empty(), "{overflow:?}");
}

#[test]
fn compact_preferences_preserve_ime_and_apply_only_on_command_enter() {
    let (dir, mut app, ctx) = setup();
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 920;
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    let preedit = Event::Ime(ImeEvent::Preedit {
        text: "필".into(),
        active_range_chars: None,
    });
    narrow(&mut app, &ctx, vec![preedit, apply(), release()]);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    narrow(
        &mut app,
        &ctx,
        vec![Event::Ime(ImeEvent::Commit("필압".into())), apply(), release()],
    );
    narrow(&mut app, &ctx, vec![key(Key::Enter), release()]);
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.page_search.committed, "필압");
    assert_eq!(draft.page, Page::Tablet);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.is_none());
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.autosave_delay_ms, 920);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 895;
    frame(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options.autosave_delay_ms, 895);
}

#[test]
fn compact_preferences_numeric_input_and_no_results_keep_footer() {
    use crate::workspace::Palette;
    let (_dir, mut app, ctx) = setup();
    let footer = target(&ctx, Id::new("settings_accept"));
    for query in ["없는 설정입니다", "Floating Panel"] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(query.into())]);
        narrow(&mut app, &ctx, vec![]);
        let next = target(&ctx, Id::new("settings_accept"));
        assert!((next.top() - footer.top()).abs() < 2., "{footer:?} {next:?}");
    }
    tap(&mut app, &ctx, Id::new(("opacity_number", Palette::Brushes)));
    assert!(ctx.text_edit_focused());
    narrow(&mut app, &ctx, vec![Event::Text("48".into())]);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.workspace.panels[0].inactive_opacity, 0.48);
}

#[test]
fn compact_preferences_gesture_aliases_and_filtered_reset_preserve_other_edits()
{
    let (_dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let candidate = &mut app.settings.dialog.as_mut().unwrap().candidate;
    candidate.middle_pan = false;
    candidate.autosave_delay_ms = 1200;
    for (query, expected) in [
        ("Rotate View", Gesture::Rotate),
        ("⌘⇧ 클릭", Gesture::Layer),
        ("스포이드", Gesture::Pick),
        ("Spacebar + Shift", Gesture::Rotate),
        ("⌃ Space", Gesture::Zoom),
        ("Alt 클릭", Gesture::Pick),
    ] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(query.into())]);
        for _ in 0..3 {
            narrow(&mut app, &ctx, vec![]);
        }
        let out = narrow(&mut app, &ctx, vec![]);
        let dialog = app.settings.dialog.as_ref().unwrap();
        assert_eq!(dialog.page, Page::Tools, "{query}");
        assert_eq!(dialog.page_search.matched_gestures, [expected], "{query}");
        let (name, keys) = expected.labels();
        for label in [name, keys, "검색된 보조키 1개만 초기화", "확인"]
        {
            assert!(visible(&out, label), "{query} · {label}");
        }
        assert!(!visible(&out, "마우스로 이동"));
    }
    tap(&mut app, &ctx, Id::new(("gesture_toggle", Gesture::Pick)));
    assert!(!app.settings.dialog.as_ref().unwrap().candidate.alt_picker);
    tap(&mut app, &ctx, Id::new("gesture_reset"));
    let candidate = &app.settings.dialog.as_ref().unwrap().candidate;
    assert!(candidate.alt_picker && !candidate.middle_pan);
    assert_eq!(candidate.autosave_delay_ms, 1200);
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    narrow(&mut app, &ctx, vec![Event::Text("Space".into())]);
    narrow(&mut app, &ctx, vec![]);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().page_search.matched_gestures,
        [Gesture::Pan, Gesture::Rotate, Gesture::Zoom]
    );
    narrow(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(
        app.settings
            .dialog
            .as_ref()
            .unwrap()
            .page_search
            .matched_gestures
            .is_empty()
    );
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, before);
}

#[test]
fn compact_spring_tools_search_reset_cancel_and_old_profile() {
    let (dir, mut app, ctx) = setup();
    for query in [
        "Tool Shift",
        "길게 누르기",
        "Spring-loaded Tool Shortcuts",
        "독립 팔레트 단축키",
        "palette shortcuts",
    ] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(query.into())]);
        for _ in 0..3 {
            narrow(&mut app, &ctx, vec![]);
        }
        let out = narrow(&mut app, &ctx, vec![]);
        assert!(visible(&out, Section::ToolShift.title()), "{query}");
        assert!(!visible(&out, Section::Modifiers.title()));
    }
    tap(&mut app, &ctx, Id::new("spring_toggle"));
    assert!(!app.settings.dialog.as_ref().unwrap().candidate.spring_tools);
    assert!(app.options.spring_tools);
    app.settings.dialog.as_mut().unwrap().candidate.spring_delay_ms = 900;
    tap(&mut app, &ctx, Id::new("spring_reset"));
    let draft = &app.settings.dialog.as_ref().unwrap().candidate;
    assert!(draft.spring_tools);
    assert_eq!(draft.spring_delay_ms, 300);
    tap(&mut app, &ctx, Id::new("spring_toggle"));
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.options.spring_tools);
    assert!(app.command_tooltip(Command::ToolEraser).contains("300 ms"));
    app.options.spring_delay_ms = 99;
    assert!(!app.options.validate());
    app.options.spring_delay_ms = 720;
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(restored.options.spring_tools);
    assert_eq!(restored.options.spring_delay_ms, 720);
    drop(restored);
    json["version"] = 54.into();
    let options = json["options"].as_object_mut().unwrap();
    options.remove("spring_tools");
    options.remove("spring_delay_ms");
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &json.to_string(),
    )
    .unwrap();
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(
        !restored.preferences_read_failed && !restored.options.spring_tools
    );
    assert_eq!(restored.options.spring_delay_ms, 300);
}

#[test]
fn theme_skin_preview_revert_reset_cancel_and_reopen() {
    use crate::theme::Skin;
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let canvas = app.display;
    let ink = app.brush.color;
    let doc = app.documents.active_session.document.clone();
    let panel = || ctx.style_of(egui::Theme::Dark).visuals.panel_fill;
    let sample = |skin: Skin| Id::new(("skin_sample", skin));
    for query in ["Theme", "UI Skin", "자두", "Lagoon", "클래식"] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(query.into())]);
        let out = narrow(&mut app, &ctx, vec![]);
        assert!(visible(&out, "UI 스킨"), "{query}");
        assert!(!visible(&out, "분리 팔레트"));
    }
    for skin in Skin::ALL {
        tap(&mut app, &ctx, sample(skin));
        assert_eq!(panel(), skin.visuals().panel_fill);
        assert_eq!(app.options, before);
    }
    tap(&mut app, &ctx, Id::new("skin_reset"));
    assert_eq!(panel(), Skin::Graphite.visuals().panel_fill);
    tap(&mut app, &ctx, sample(Skin::Plum));
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(panel(), Skin::Graphite.visuals().panel_fill);
    assert_eq!(app.options, before);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, sample(Skin::Lagoon));
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert_eq!(app.options.skin, Skin::Lagoon);
    assert_eq!(app.display, canvas);
    assert_eq!(app.brush.color, ink);
    assert!(app.documents.active_session.document.same_edit_state(&doc));
    assert_eq!(
        ctx.style_of(egui::Theme::Dark).text_styles[&egui::TextStyle::Body]
            .size,
        24.
    );
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.skin, Skin::Lagoon);
    crate::theme::apply(&ctx);
    app.apply_font_options(&ctx).unwrap();
    assert_eq!(panel(), Skin::Lagoon.visuals().panel_fill);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, sample(Skin::Graphite));
    tap(&mut app, &ctx, Id::new("skin_revert"));
    assert_eq!(panel(), Skin::Lagoon.visuals().panel_fill);
}

#[test]
fn brightness_preview_revert_and_cancel_preserve_document_and_inks() {
    use crate::theme::{Brightness, Skin};
    let (_dir, mut app, ctx) = setup();
    let original = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    let canvas = app.display;
    let ink = app.brush.color;
    let panel = || ctx.style_of(egui::Theme::Dark).visuals.panel_fill;
    let initial = panel();
    let level =
        |brightness: Brightness| Id::new(("skin_brightness", brightness));
    for term in ["패널 밝기", "UI brightness", "화면 명도"] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(term.into())]);
        assert!(visible(&narrow(&mut app, &ctx, vec![]), "패널 밝기"));
    }
    tap(&mut app, &ctx, level(Brightness::Bright));
    assert!(panel().r() > initial.r());
    let bright = panel();
    assert_eq!(app.options, original);
    assert!(visible(&narrow(&mut app, &ctx, vec![]), "변경됨 1"));
    tap(&mut app, &ctx, Id::new(("skin_sample", Skin::Classic)));
    tap(&mut app, &ctx, level(Brightness::Dim));
    assert_eq!(panel(), Skin::Classic.visuals().panel_fill);
    tap(&mut app, &ctx, Id::new(("skin_sample", Skin::Graphite)));
    assert_eq!(panel(), bright);
    tap(&mut app, &ctx, Id::new("skin_revert"));
    assert_eq!(panel(), initial);
    tap(&mut app, &ctx, level(Brightness::Dim));
    assert!(panel().r() < initial.r());
    tap(&mut app, &ctx, Id::new("skin_reset"));
    assert_eq!(panel(), initial);
    tap(&mut app, &ctx, level(Brightness::Bright));
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(panel(), initial);
    assert_eq!(app.options, original);
    assert_eq!(app.brush.color, ink);
    assert_eq!(app.display, canvas);
    assert_eq!(app.documents.active_session.document, artwork);
}

#[test]
fn theme_skin_preserves_legacy_profile_and_rejects_unknown_values() {
    use crate::theme::Skin;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.options.font_size = 15.;
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    let path = dir.path().join("preferences.sqlite");
    json["version"] = 72.into();
    json["options"].as_object_mut().unwrap().remove("brightness");
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.options.brightness, crate::theme::Brightness::Normal);
    drop(app);
    json["version"] = 58.into();
    json["options"].as_object_mut().unwrap().remove("skin");
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.options.skin, Skin::Classic);
    assert_eq!(app.options.font_size, 15.);
    drop(app);
    json["version"] = crate::preferences::VERSION.into();
    json["options"]["skin"] = "unknown".into();
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(
        parfait_storage::load_preferences(&path).unwrap().unwrap(),
        json.to_string()
    );
}

#[test]
fn accent_samples_search_preview_revert_cancel_persist_and_return_to_auto() {
    use crate::theme::{Accent, Skin};
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let doc = app.documents.active_session.document.clone();
    let ink = app.brush.color;
    let canvas = app.display;
    let sample = |a: Accent| Id::new(("accent_sample", a));
    let selection = || ctx.style_of(egui::Theme::Dark).visuals.selection;
    let search = |app: &mut Parfait, query: &str| {
        narrow(app, &ctx, vec![key(Key::F)]);
        narrow(app, &ctx, vec![Event::Text(query.into())]);
        let out = narrow(app, &ctx, vec![]);
        assert!(visible(&out, "강조색"), "{query}");
        assert!(!visible(&out, "분리 팔레트"));
    };
    for query in ["강조색", "Accent Color", "민트", "Silver"] {
        search(&mut app, query);
    }
    for accent in Accent::ALL {
        tap(&mut app, &ctx, sample(accent));
        let colors = accent.colors(Skin::Graphite);
        assert_eq!((selection().stroke.color, selection().bg_fill), colors);
        assert_eq!(app.options, before);
    }
    tap(&mut app, &ctx, Id::new("accent_revert"));
    assert_eq!(selection(), Skin::Graphite.visuals().selection);
    tap(&mut app, &ctx, sample(Accent::Coral));
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(selection(), Skin::Graphite.visuals().selection);
    assert_eq!(app.options, before);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    search(&mut app, "Amber");
    tap(&mut app, &ctx, sample(Accent::Amber));
    let amber = selection();
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    narrow(&mut app, &ctx, vec![Event::Text("Classic".into())]);
    narrow(&mut app, &ctx, vec![]);
    tap(&mut app, &ctx, Id::new(("skin_sample", Skin::Classic)));
    assert_eq!(selection(), amber);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert_eq!(app.options.skin, Skin::Classic);
    assert_eq!(app.options.accent, Accent::Amber);
    assert_eq!(app.brush.color, ink);
    assert_eq!(app.display, canvas);
    assert!(app.documents.active_session.document.same_edit_state(&doc));
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    crate::theme::apply(&ctx);
    app.apply_font_options(&ctx).unwrap();
    assert_eq!(app.options.accent, Accent::Amber);
    assert_eq!(selection(), amber);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    search(&mut app, "accent");
    tap(&mut app, &ctx, Id::new("accent_reset"));
    assert_eq!(selection(), Skin::Classic.visuals().selection);
    tap(&mut app, &ctx, Id::new("accent_revert"));
    assert_eq!(selection(), amber);
    tap(&mut app, &ctx, Id::new("accent_reset"));
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert_eq!(app.options.accent, Accent::Auto);
    assert_eq!(app.options.skin, Skin::Classic);
}

#[test]
fn accent_missing_in_v59_preserves_skin_and_bad_value_protects_profile() {
    use crate::theme::{Accent, Skin};
    let (dir, mut app, _) = setup();
    app.options.skin = Skin::Plum;
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    let path = dir.path().join("preferences.sqlite");
    json["version"] = 59.into();
    json["options"].as_object_mut().unwrap().remove("accent");
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.options.skin, Skin::Plum);
    assert_eq!(app.options.accent, Accent::Auto);
    drop(app);
    json["version"] = crate::preferences::VERSION.into();
    json["options"]["accent"] = "unknown".into();
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(
        parfait_storage::load_preferences(&path).unwrap().unwrap(),
        json.to_string()
    );
}

#[test]
fn preference_changes_jump_from_empty_results_and_clear_after_revert() {
    use crate::theme::Skin;
    let (_dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    let count = |app: &Parfait| {
        changes::changed_groups(app, app.settings.dialog.as_ref().unwrap())
            .len()
    };
    assert_eq!(count(&app), 0);
    tap(&mut app, &ctx, Id::new(("skin_sample", Skin::Plum)));
    assert_eq!(count(&app), 1);
    for term in ["zzzz", "missing"] {
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text(term.into())]);
        let out = narrow(&mut app, &ctx, vec![]);
        assert!(visible(&out, "일치하는 설정이 없습니다."));
        assert!(visible(&out, "변경됨 1"));
        if term == "zzzz" {
            tap(&mut app, &ctx, Id::new(("preference_suggestion", "필압")));
            let out = narrow(&mut app, &ctx, vec![]);
            assert!(visible(&out, "장치 필압 응답"));
            assert_eq!(
                app.settings.dialog.as_ref().unwrap().page,
                Page::Tablet
            );
        }
    }
    tap(&mut app, &ctx, Id::new("preference_changes"));
    assert!(egui::Popup::is_any_open(&ctx));
    tap(&mut app, &ctx, Id::new(("preference_jump", Section::Skin)));
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    let draft = app.settings.dialog.as_ref().unwrap();
    assert!(draft.page_search.committed.is_empty());
    assert_eq!(draft.page, Page::Interface);
    assert_eq!(draft.candidate.skin, Skin::Plum);
    tap(&mut app, &ctx, Id::new("skin_revert"));
    assert_eq!(count(&app), 0);
    assert!(!visible(&narrow(&mut app, &ctx, vec![]), "변경됨 1"));
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, before);
    assert!(app.documents.active_session.document.same_edit_state(&artwork));
}

#[test]
fn preference_changes_group_shared_fields_and_reveal_hidden_opacity_row() {
    use crate::workspace::Palette;
    let (_dir, mut app, ctx) = setup();
    let d = app.settings.dialog.as_mut().unwrap();
    d.workspace.panels.swap(0, 1);
    d.workspace.panels[1].window_rect = Some([40., 50., 300., 300.]);
    d.candidate.autosave_delay_ms = 750;
    d.candidate.font_size = 16.;
    d.workspace.panels[1].inactive_opacity = 0.4;
    let groups =
        changes::changed_groups(&app, app.settings.dialog.as_ref().unwrap());
    assert_eq!(
        groups.iter().map(|g| g.2).collect::<Vec<_>>(),
        [Section::Floating, Section::Recovery, Section::Typeface]
    );
    for _ in 0..3 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("preference_changes"));
    tap(&mut app, &ctx, Id::new(("preference_jump", Section::Floating)));
    for _ in 0..8 {
        narrow(&mut app, &ctx, vec![]);
    }
    let row = target(&ctx, Id::new(("opacity_number", Palette::Brushes)));
    let body = target(&ctx, Id::new("settings_body_rect"));
    assert!(body.contains_rect(row), "{body:?} {row:?}");
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.workspace.panels[0].inactive_opacity, 1.);
}

#[test]
fn wide_preferences_fit_all_opacity_rows_and_keep_sidebar_labels_left_aligned()
{
    use crate::workspace::Palette;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(Command::EditPreferences, &ctx);
    let wide =
        |app: &mut Parfait| frame_at(app, &ctx, vec![], vec2(1440., 920.));
    for _ in 0..8 {
        wide(&mut app);
    }
    let out = wide(&mut app);
    let body = target(&ctx, Id::new("settings_body_rect"));
    for palette in Palette::ALL {
        let row = target(&ctx, Id::new(("opacity_number", palette)));
        assert!(body.contains_rect(row), "{palette:?} {row:?} {body:?}");
    }
    for command in [
        Command::LockDockWidth,
        Command::LockDockHeight,
        Command::LockPalettePlacement,
    ] {
        assert!(
            body.contains_rect(target(&ctx, Id::new(("dock_lock", command))))
        );
    }
    let (track, number) = ctx
        .data(|d| {
            d.get_temp::<(Rect, Rect)>(Id::new((
                "numeric_slider",
                "UI 글꼴 크기",
            )))
        })
        .unwrap();
    assert!(track.width() <= 220. && track.right() < number.left());
    for label in ["태블릿", "인터페이스", "개인정보"] {
        let rect = target(&ctx, Id::new(("preference_page", label)));
        let icon = target(&ctx, Id::new(("preference_icon", label)));
        assert!(rect.contains_rect(icon) && icon.left() - rect.left() < 10.);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if t.galley.text() == label && rect.contains(t.pos) && (0. ..=9.).contains(&(t.pos.x - icon.right())))), "{label} {rect:?} {icon:?}");
    }
}

#[test]
fn dock_locks_can_be_found_changed_cancelled_and_saved_at_large_type() {
    let (dir, mut app, ctx) = setup();
    let original = app.options.dock_locks;
    for save in [false, true] {
        if save {
            app.execute_command(Command::EditPreferences, &ctx);
            for _ in 0..4 {
                narrow(&mut app, &ctx, vec![]);
            }
        }
        narrow(&mut app, &ctx, vec![key(Key::F)]);
        narrow(&mut app, &ctx, vec![Event::Text("Lock Dock Width".into())]);
        for _ in 0..3 {
            narrow(&mut app, &ctx, vec![]);
        }
        tap(&mut app, &ctx, Id::new(("dock_lock", Command::LockDockWidth)));
        let dialog = app.settings.dialog.as_ref().unwrap();
        assert!(dialog.candidate.dock_locks.width);
        assert_eq!(changes::changed_groups(&app, dialog).len(), 1);
        assert_eq!(app.options.dock_locks, original);
        tap(
            &mut app,
            &ctx,
            Id::new(if save { "settings_accept" } else { "settings_cancel" }),
        );
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options.dock_locks.width, save);
    }
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.options.dock_locks.width);
    assert!(
        !app.options.dock_locks.height && !app.options.dock_locks.placement
    );
}

#[test]
fn start_guide_routes_open_drafts_without_changing_preferences_or_art() {
    use Command::*;
    for command in [
        WorkspacePresets,
        ToolKeyPresets,
        EditPreferences,
        EditPressure,
        FormatHub,
        ShortcutGuide,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = Context::default();
        crate::theme::apply(&ctx);
        let before = app.documents.active_session.document.clone();
        app.persist_preferences(true);
        let prefs = app.saved_preferences_json();
        app.settings.start_open = true;
        for _ in 0..4 {
            narrow(&mut app, &ctx, vec![]);
        }
        tap(&mut app, &ctx, Id::new(("start_route", command)));
        assert!(
            !app.settings.start_open && app.dialog_open(),
            "{command:?} start={} {:?}",
            app.settings.start_open,
            app.notice
        );
        match command {
            WorkspacePresets => assert!(app.layouts.dialog.is_some()),
            ToolKeyPresets => {
                assert!(app.shortcut_editor.is_some());
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    app.shortcut_settings_ui(ui.ctx())
                });
                out.textures_delta.clear();
                assert!(
                    ctx.data(|d| d.get_temp::<Rect>(Id::new((
                        "preset_tab",
                        "Photoshop"
                    ))))
                    .is_some()
                );
            }
            EditPreferences => assert_eq!(
                app.settings.dialog.as_ref().unwrap().page,
                Page::Interface
            ),
            EditPressure => assert!(app.calibration_dialog.is_some()),
            FormatHub => assert!(app.tip_import.browsing_formats()),
            ShortcutGuide => assert!(app.show_help),
            _ => unreachable!(),
        }
        assert_eq!(app.saved_preferences_json(), prefs);
        assert_eq!(app.documents.active_session.document, before);
    }
    let (_dir, mut app, ctx) = setup();
    app.settings.dialog = None;
    app.settings.start_open = true;
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    target(&ctx, Id::new(("action_button", "닫기")));
    narrow(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(!app.dialog_open());
}

#[test]
fn custom_accent_hex_preview_invalid_save_revert_cancel_and_restart() {
    use crate::theme::{Accent, Skin};
    let (dir, mut app, ctx) = setup();
    let artwork = app.documents.active_session.document.clone();
    let old = app.options.clone();
    let ink = app.brush.color;
    let canvas = app.display;
    let select = || ctx.style_of(egui::Theme::Dark).visuals.selection;
    let search = |app: &mut Parfait, query: &str| {
        narrow(app, &ctx, vec![key(Key::F)]);
        narrow(app, &ctx, vec![Event::Text(query.into())]);
        for _ in 0..3 {
            narrow(app, &ctx, vec![]);
        }
    };
    let field = Id::new("accent_hex");
    search(&mut app, "Custom Accent");
    tap(&mut app, &ctx, field);
    narrow(&mut app, &ctx, vec![Event::Text("#0436aB".into())]);
    let custom = Accent::Custom([4, 54, 171]);
    let expected = custom.colors(Skin::Graphite);
    assert_eq!((select().stroke.color, select().bg_fill), expected);
    assert_eq!(app.options, old);
    narrow(&mut app, &ctx, vec![Event::Text("FF".into())]);
    search(&mut app, "필압");
    narrow(&mut app, &ctx, vec![apply(), release()]);
    for _ in 0..5 {
        narrow(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.settings.dialog.as_ref().unwrap().page, Page::Interface);
    assert_eq!(app.options, old);
    tap(&mut app, &ctx, Id::new("accent_revert"));
    assert_eq!(select(), Skin::Graphite.visuals().selection);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, old);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    search(&mut app, "hex");
    tap(&mut app, &ctx, field);
    narrow(&mut app, &ctx, vec![Event::Text("0436ab".into())]);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert_eq!(app.options.accent, custom);
    assert_eq!(app.brush.color, ink);
    assert_eq!(app.display, canvas);
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.accent, custom);
    app.apply_font_options(&ctx).unwrap();
    assert_eq!((select().stroke.color, select().bg_fill), expected);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    search(&mut app, "강조색 직접 지정");
    tap(&mut app, &ctx, Id::new("accent_reset"));
    assert_eq!(select(), Skin::Graphite.visuals().selection);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options.accent, custom);
    assert_eq!((select().stroke.color, select().bg_fill), expected);
}

#[test]
fn skin_exchange_preview_undo_cancel_export_and_restart() {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    use crate::theme::{Accent, Skin};
    let (dir, mut app, ctx) = setup();
    let artwork = app.documents.active_session.document.clone();
    let before = app.options.clone();
    let layout = app.workspace.clone();
    let ink = app.brush.color;
    let canvas = app.display;
    let mut expected = before.clone();
    expected.skin = Skin::Lagoon;
    expected.accent = Accent::Custom([17, 25, 98]);
    expected.brightness = crate::theme::Brightness::Dim;
    let path = dir.path().join("demo.pskin");
    let export = dir.path().join("out.pskin");
    std::fs::write(
        &path,
        r#"{"version":2,"skin":"lagoon","brightness":"dim","accent":{"custom":[17,25,98]}}"#,
    )
    .unwrap();
    mock(
        &ctx,
        vec![
            Some(vec![path.clone()]),
            None,
            Some(vec![export.with_extension("")]),
            Some(vec![dir.path().join("missing.pskin")]),
            Some(vec![path]),
            Some(vec![export.clone()]),
        ],
    );
    let import = Id::new("skin_import");
    let settle = |app: &mut Parfait| {
        for _ in 0..5 {
            narrow(app, &ctx, vec![]);
        }
    };
    narrow(&mut app, &ctx, vec![key(Key::F)]);
    narrow(&mut app, &ctx, vec![Event::Text("pskin".into())]);
    settle(&mut app);
    tap(&mut app, &ctx, import);
    settle(&mut app);
    assert_eq!(app.options, before);
    let selection = ctx.style_of(egui::Theme::Dark).visuals.selection;
    assert_eq!(
        (selection.stroke.color, selection.bg_fill),
        expected.accent.colors(expected.skin)
    );
    tap(&mut app, &ctx, import);
    tap(&mut app, &ctx, Id::new("skin_export"));
    assert!(export.exists());
    tap(&mut app, &ctx, import);
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, expected);
    tap(&mut app, &ctx, Id::new("skin_undo"));
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, before);
    settle(&mut app);
    tap(&mut app, &ctx, import);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, before);
    app.execute_command(Command::EditPreferences, &ctx);
    settle(&mut app);
    tap(&mut app, &ctx, import);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert_eq!(
        calls(&ctx),
        [
            Kind::File,
            Kind::File,
            Kind::Save,
            Kind::File,
            Kind::File,
            Kind::File
        ]
    );
    assert_eq!(app.options, expected);
    assert_eq!(app.brush.color, ink);
    assert_eq!(app.display, canvas);
    assert!(app.workspace.same_preferences(&layout));
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(restored.options, expected);
}

#[test]
fn list_density_independent_preview_cancel_save_and_legacy_defaults() {
    use crate::settings::{BrushSamples, Density};
    let (dir, mut app, ctx) = setup();
    let old = app.options.clone();
    let customize = |app: &mut Parfait| {
        for (word, layers, label) in [
            ("Layer Thumbnail", true, "크게"),
            ("보조 도구 밀도", false, "좁게"),
        ] {
            narrow(app, &ctx, vec![key(Key::F)]);
            narrow(app, &ctx, vec![Event::Text(word.into())]);
            for _ in 0..4 {
                narrow(app, &ctx, vec![]);
            }
            tap(app, &ctx, Id::new(("density", layers, label)));
        }
        tap(app, &ctx, Id::new(("brush_samples", "끝 모양과 이름")));
        assert_eq!(app.preview_options().brush_samples, BrushSamples::Tip);
        assert_eq!(app.preview_options().layer_density, Density::Large);
        assert_eq!(app.preview_options().subtool_density, Density::Compact);
        assert_eq!(app.options, old);
    };
    customize(&mut app);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.preview_options(), &old);
    app.execute_command(Command::EditPreferences, &ctx);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    customize(&mut app);
    narrow(&mut app, &ctx, vec![apply(), release()]);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.layer_density, Density::Large);
    assert_eq!(app.options.subtool_density, Density::Compact);
    assert_eq!(app.options.brush_samples, BrushSamples::Tip);
    let mut saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    saved["version"] = 67.into();
    for field in ["layer_density", "subtool_density", "brush_samples"] {
        saved["options"].as_object_mut().unwrap().remove(field);
    }
    let path = dir.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.options, old);
}

#[test]
fn grid_draft_preview_cancel_apply_restart_and_toggle_leave_artwork_untouched()
{
    let (dir, mut app, ctx) = setup();
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    let before = app.display;
    let artwork = app.documents.active_session.document.clone();
    let open = |app: &mut Parfait| {
        app.execute_command(Command::GridSettings, &ctx);
        for _ in 0..6 {
            narrow(app, &ctx, vec![]);
        }
        assert_eq!(app.settings.dialog.as_ref().unwrap().page, Page::Canvas);
        tap(app, &ctx, Id::new("drawing_grid_visible"));
        let dialog = app.settings.dialog.as_mut().unwrap();
        dialog.display.grid.toggle_snap();
        dialog.display.grid.snap_center = true;
        dialog.display.grid.snap_edges = true;
        dialog.display.grid.show_guides = false;
        dialog.display.grid.spacing = 144;
        dialog.display.grid.origin = 4;
        dialog.display.grid.divisions = 3;
        dialog.display.rulers = false;
        narrow(app, &ctx, vec![]);
        assert!(app.canvas_display().grid.visible);
        assert!(!app.canvas_display().rulers);
        assert_eq!(app.display, before);
        let (used, width) = ctx
            .data(|d| d.get_temp::<(f32, f32)>(Id::new("settings_body_width")))
            .unwrap();
        assert!(used <= width + 2., "{used} / {width}");
    };
    open(&mut app);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.canvas_display(), before);
    open(&mut app);
    let draft = app.canvas_display();
    tap(&mut app, &ctx, Id::new("settings_accept"));
    assert_eq!(app.display, draft);
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.display, draft);
    assert!(app.command_selected(Command::DrawingGrid));
    assert!(app.command_selected(Command::SnapGrid));
    app.execute_command(Command::DrawingGrid, &ctx);
    assert!(!app.display.grid.visible);
    assert!(!app.command_selected(Command::SnapGrid));
    app.execute_command(Command::SnapGrid, &ctx);
    assert!(app.display.grid.visible && app.display.grid.snap);
    app.execute_command(Command::SnapGrid, &ctx);
    assert!(app.display.grid.visible && !app.display.grid.snap);
    assert_eq!(app.display.grid.spacing, 144);
    assert_eq!(app.display.pixel_grid, before.pixel_grid);
}

#[test]
fn about_report_copy_excludes_local_path_and_honors_privacy() {
    for enabled in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().into()).unwrap();
        let ctx = Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.options.clipboard_write = enabled;
        app.apply_font_options(&ctx).unwrap();
        let art = app.documents.active_session.document.clone();
        app.execute_command(Command::About, &ctx);
        for _ in 0..4 {
            narrow(&mut app, &ctx, vec![]);
        }
        target(&ctx, Id::new("about_window"));
        tap(&mut app, &ctx, Id::new("about_path"));
        assert!(app.settings.about_path);
        for _ in 0..4 {
            narrow(&mut app, &ctx, vec![]);
        }
        target(&ctx, Id::new("about_window"));
        let pos =
            target(&ctx, Id::new(("action_button", "기본 정보 복사"))).center();
        let mut texts = Vec::new();
        for pressed in [true, false] {
            let out = narrow(
                &mut app,
                &ctx,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for command in out.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    texts.push(text);
                }
            }
        }
        assert_eq!(texts.len(), usize::from(enabled));
        if enabled {
            assert_eq!(
                texts[0],
                format!(
                    "Parfait {}\n{} · {}\n설정 형식 {} · {} · 글자 24.0 pt",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    crate::preferences::VERSION,
                    app.options.skin.name()
                )
            );
        }
        narrow(&mut app, &ctx, vec![key(Key::Escape)]);
        assert!(!app.dialog_open());
        app.execute_command(Command::About, &ctx);
        assert!(
            app.settings.about_open
                && !app.settings.about_path
                && !app.settings.about_copied
        );
        assert_eq!(app.documents.active_session.document, art);
    }
}

#[test]
fn preference_profiles_save_compare_scope_restore_cancel_and_apply() {
    use crate::theme::{Accent, Skin};
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let view = app.display;
    let art = app.documents.active_session.document.clone();
    let open = |app: &mut Parfait| {
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
        tap(app, &ctx, Id::new("preference_profiles"));
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
        assert!(app.settings.dialog.as_ref().unwrap().profiles.is_some());
    };
    let button = |app: &mut Parfait, name: &str| {
        tap(app, &ctx, Id::new(("action_button", name)))
    };
    let choose = |app: &mut Parfait| {
        tap(app, &ctx, Id::new("named_sets"));
        narrow(app, &ctx, vec![]);
        tap(app, &ctx, Id::new(("named_set", 0usize)));
        narrow(app, &ctx, vec![]);
    };
    let d = app.settings.dialog.as_mut().unwrap();
    d.candidate.skin = Skin::Lagoon;
    d.candidate.accent = Accent::Custom([3, 65, 127]);
    d.candidate.font_size = 16.;
    d.candidate.subtool_density = Density::Compact;
    d.candidate.brush_samples = crate::settings::BrushSamples::Name;
    d.candidate.copy_naming = parfait_core::CopyNaming::Korean;
    d.candidate.space_pan = !before.space_pan;
    d.candidate.spring_delay_ms = 402;
    d.candidate.mask_color = [255, 180, 8];
    d.candidate.remember_recent_files = false;
    d.candidate.clipboard_read = false;
    d.candidate.autosave_delay_ms = 810;
    d.candidate.font_path = Some("private/path.ttf".into());
    d.display.rulers = !view.rulers;
    open(&mut app);
    tap(&mut app, &ctx, Id::new("new_set_name"));
    narrow(&mut app, &ctx, vec![Event::Text("펜 작업".into())]);
    button(&mut app, "초안 저장");
    let file =
        std::fs::read_to_string(dir.path().join("preference-presets.json"))
            .unwrap();
    assert!(file.contains("펜 작업"));
    for secret in [
        "private",
        "font_path",
        "autosave",
        "clipboard",
        "recent",
        "calibration",
        "toolbar",
        "controller",
        "recovery",
    ] {
        assert!(!file.contains(secret), "{secret}");
    }
    button(&mut app, "돌아가기");
    for _ in 0..3 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, before);
    app.execute_command(Command::EditPreferences, &ctx);
    open(&mut app);
    choose(&mut app);
    let out = narrow(&mut app, &ctx, vec![]);
    assert!(visible(&out, "초안 반영"));
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, before);
    tap(&mut app, &ctx, Id::new(("preset_scope", 1usize)));
    button(&mut app, "초안 반영");
    let d = app.settings.dialog.as_ref().unwrap();
    assert_eq!(d.candidate.skin, Skin::Lagoon);
    assert_eq!(d.candidate.brush_samples, crate::settings::BrushSamples::Name);
    assert_eq!(d.candidate.space_pan, before.space_pan);
    assert_eq!(d.display.rulers, !view.rulers);
    assert_eq!(d.candidate.font_path, before.font_path);
    assert_eq!(app.options, before);
    open(&mut app);
    button(&mut app, "복원");
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, before);
    assert_eq!(app.settings.dialog.as_ref().unwrap().display, view);
    open(&mut app);
    choose(&mut app);
    button(&mut app, "초안 반영");
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.is_none(), "{:?}", app.error);
    assert_eq!(app.options.skin, Skin::Lagoon);
    assert_eq!(app.options.space_pan, !before.space_pan);
    assert_eq!(app.options.clipboard_read, before.clipboard_read);
    assert_eq!(app.options.autosave_delay_ms, before.autosave_delay_ms);
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.skin, Skin::Lagoon);
    assert_eq!(app.options.font_size, 16.);
    assert_eq!(app.options.mask_color, [255, 180, 8]);
    assert_eq!(app.options.brush_samples, crate::settings::BrushSamples::Name);
    assert_eq!(app.display.rulers, !view.rulers);
}

#[test]
fn preference_profile_invalid_file_does_not_change_draft_or_artwork() {
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let document = app.documents.active_session.document.clone();
    let button = |app: &mut Parfait, name: &str| {
        tap(app, &ctx, Id::new(("action_button", name)))
    };
    tap(&mut app, &ctx, Id::new("preference_profiles"));
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("new_set_name"));
    narrow(&mut app, &ctx, vec![Event::Text("Test".into())]);
    button(&mut app, "초안 저장");
    button(&mut app, "돌아가기");
    let path = dir.path().join("preference-presets.json");
    let mut file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    file["items"][0]["value"]["font_size"] = serde_json::json!(3000.);
    let invalid = serde_json::to_vec(&file).unwrap();
    std::fs::write(&path, &invalid).unwrap();
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("preference_profiles"));
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    tap(&mut app, &ctx, Id::new("named_sets"));
    narrow(&mut app, &ctx, vec![]);
    tap(&mut app, &ctx, Id::new(("named_set", 0usize)));
    button(&mut app, "초안 반영");
    assert!(app.settings.dialog.as_ref().unwrap().profiles.is_some());
    narrow(&mut app, &ctx, vec![key(Key::Escape)]);
    let dialog = app.settings.dialog.as_ref().unwrap();
    assert!(dialog.profiles.is_none());
    assert_eq!(dialog.candidate, before);
    assert_eq!(std::fs::read(&path).unwrap(), invalid);
    assert_eq!(app.documents.active_session.document, document);
}

#[test]
fn preference_profile_file_review_export_scope_cancel_and_restore() {
    use crate::file_dialog::tests::mock;
    use crate::theme::Skin;
    let (dir, mut app, ctx) = setup();
    let before = app.options.clone();
    let body = app.documents.active_session.document.clone();
    let file = dir.path().join("내 설정.pprefs");
    let bad = dir.path().join("bad.pprefs");
    std::fs::write(&bad, b"{}").unwrap();
    mock(
        &ctx,
        vec![
            Some(vec![file.with_extension("")]),
            Some(vec![file.clone()]),
            Some(vec![file.clone()]),
            None,
            Some(vec![bad]),
            Some(vec![file.clone()]),
        ],
    );
    let settle = |app: &mut Parfait| {
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
    };
    let button = |app: &mut Parfait, s: &str| {
        tap(app, &ctx, Id::new(("action_button", s)))
    };
    let open = |app: &mut Parfait| {
        settle(app);
        tap(app, &ctx, Id::new("preference_profiles"));
        settle(app);
    };
    let d = app.settings.dialog.as_mut().unwrap();
    d.candidate.skin = Skin::Lagoon;
    d.candidate.font_size = 18.;
    d.candidate.spring_delay_ms = 477;
    d.candidate.mask_color = [11, 52, 71];
    d.display.rulers = !d.display.rulers;
    d.candidate.font_path = Some("private/font.ttf".into());
    d.candidate.autosave_delay_ms = 1700;
    d.candidate.clipboard_read = false;
    open(&mut app);
    tap(&mut app, &ctx, Id::new("pprefs_export"));
    let contents = std::fs::read_to_string(&file).unwrap();
    for key in [
        "private",
        "font_path",
        "clipboard",
        "autosave",
        "calibration",
        "recent",
        "recovery",
        "toolbar",
        "controller",
        "keymap",
        "workspace",
    ] {
        assert!(!contents.contains(key), "{key}");
    }
    button(&mut app, "돌아가기");
    settle(&mut app);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    app.execute_command(Command::EditPreferences, &ctx);
    open(&mut app);
    tap(&mut app, &ctx, Id::new("pprefs_export"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), contents);
    tap(&mut app, &ctx, Id::new("pprefs_import"));
    settle(&mut app);
    let out = narrow(&mut app, &ctx, vec![]);
    for label in ["내 설정.pprefs", "초안 반영", "돌아가기", "복원"]
    {
        assert!(visible(&out, label), "{label}");
    }
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, before);
    tap(&mut app, &ctx, Id::new("pprefs_import"));
    assert!(visible(&narrow(&mut app, &ctx, vec![]), "내 설정.pprefs"));
    tap(&mut app, &ctx, Id::new("pprefs_clear"));
    settle(&mut app);
    assert!(visible(&narrow(&mut app, &ctx, vec![]), "현재 초안"));
    tap(&mut app, &ctx, Id::new("pprefs_import"));
    button(&mut app, "초안 반영");
    assert!(app.settings.dialog.as_ref().unwrap().profiles.is_some());
    let mut open_key = apply();
    if let Event::Key { key, .. } = &mut open_key {
        *key = Key::O;
    }
    narrow(&mut app, &ctx, vec![open_key]);
    settle(&mut app);
    let a = target(&ctx, Id::new(("action_button", "초안 반영")));
    let b = target(&ctx, Id::new(("action_button", "돌아가기")));
    assert!((a.center().y - b.center().y).abs() < 1.);
    tap(&mut app, &ctx, Id::new("pprefs_all"));
    narrow(&mut app, &ctx, vec![apply(), release()]);
    assert!(app.settings.dialog.as_ref().unwrap().profiles.is_some());
    tap(&mut app, &ctx, Id::new("pprefs_all"));
    tap(&mut app, &ctx, Id::new(("preset_scope", 1usize)));
    narrow(&mut app, &ctx, vec![apply(), release()]);
    let draft = app.settings.dialog.as_ref().unwrap();
    assert!(draft.profiles.is_none());
    assert_eq!(draft.candidate.skin, Skin::Lagoon);
    assert_eq!(draft.candidate.spring_delay_ms, before.spring_delay_ms);
    assert_eq!(draft.candidate.font_path, before.font_path);
    assert_eq!(draft.candidate.mask_color, [11, 52, 71]);
    assert_eq!(app.options, before);
    open(&mut app);
    button(&mut app, "복원");
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate, before);
    settle(&mut app);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, before);
    assert!(!dir.path().join("preference-presets.json").exists());
    assert_eq!(app.documents.active_session.document, body);
}

#[test]
fn skin_drop_compare_keeps_other_drafts_and_rejects_invalid_accent() {
    use crate::theme::{Accent, Brightness, Skin};
    let (dir, mut app, ctx) = setup();
    let art = app.documents.active_session.document.clone();
    let before = app.options.clone();
    let path = dir.path().join("유리.pskin");
    let old = dir.path().join("v1.pskin");
    std::fs::write(
        &path,
        include_str!("../../../../../../docs/samples/sea-glass.pskin"),
    )
    .unwrap();
    std::fs::write(&old, r#"{"version":1,"skin":"plum","accent":"coral"}"#)
        .unwrap();
    let d = app.settings.dialog.as_mut().unwrap();
    d.candidate.spring_delay_ms = 512;
    d.candidate.accent = Accent::Custom([2, 4, 6]);
    d.accent_hex = Some("not-a-color".into());
    let edited = d.candidate.clone();
    app.preview_skin_drop(&ctx, &path);
    assert_eq!(app.preview_options(), &edited);
    let d = app.settings.dialog.as_mut().unwrap();
    d.accent_hex = Some("020406".into());
    d.page = Page::Canvas;
    d.page_search.query = "zoom".into();
    let settle = |app: &mut Parfait| {
        for _ in 0..5 {
            narrow(app, &ctx, vec![]);
        }
    };
    app.preview_skin_drop(&ctx, &path);
    settle(&mut app);
    let mut expected = edited.clone();
    expected.skin = Skin::Lagoon;
    expected.brightness = Brightness::Dim;
    expected.accent = Accent::Custom([110, 220, 194]);
    assert_eq!(app.preview_options(), &expected);
    assert_eq!(app.options, before);
    assert_eq!(app.settings.dialog.as_ref().unwrap().page, Page::Interface);
    let compare = |app: &mut Parfait, label: &str| {
        tap(app, &ctx, Id::new(("skin_compare", label)))
    };
    compare(&mut app, "이전");
    assert_eq!(app.preview_options(), &edited);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().accent_hex.as_deref(),
        Some("020406")
    );
    compare(&mut app, "파일");
    assert_eq!(app.preview_options(), &expected);
    app.preview_skin_drop(&ctx, &path.with_extension("bad"));
    settle(&mut app);
    assert_eq!(app.preview_options(), &expected);
    app.preview_skin_drop(&ctx, &old);
    settle(&mut app);
    assert_eq!(app.preview_options().skin, Skin::Plum);
    assert_eq!(app.preview_options().brightness, Brightness::Normal);
    assert_eq!(app.preview_options().accent, Accent::Coral);
    tap(&mut app, &ctx, Id::new("skin_undo"));
    assert_eq!(app.preview_options(), &expected);
    tap(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.preview_options(), &before);
    assert_eq!(app.documents.active_session.document, art);
}

#[test]
fn start_guide_shows_user_bindings_and_opens_editors_without_switching_tools() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    let tool = app.tools.category;
    let before = app.documents.active_session.document.clone();
    let command = Command::ToolEraser;
    let old = app.keymap.chords(command).next().unwrap();
    let custom = crate::shortcuts::Chord::new(Key::F7, false, false, false);
    app.keymap.assign(command, Some(old), custom, true).unwrap();
    app.settings.start_open = true;
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    let output = frame(&mut app, &ctx, vec![]);
    assert!(visible(&output, "F7"));
    click(&mut app, &ctx, Id::new(("start_key", command)));
    assert!(!app.settings.start_open);
    assert_eq!(app.shortcut_editor.as_ref().unwrap().selected, command);
    assert_eq!(app.keymap.hint(command), "F7");
    assert_eq!(app.tools.category, tool);
    assert_eq!(app.documents.active_session.document, before);
}

#[test]
fn start_guide_numbers_respect_repeats_ime_modifiers_and_escape() {
    let (_dir, mut app, ctx) = setup();
    app.settings.dialog = None;
    app.settings.start_open = true;
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    // egui computes repeat from the pressed-key set. Hold 1 while releasing Cmd.
    let mut modified = key(Key::Num1);
    if let Event::Key { modifiers, .. } = &mut modified {
        *modifiers = Modifiers::COMMAND;
    }
    for events in [
        vec![modified],
        vec![key(Key::Num1)],
        vec![Event::Ime(ImeEvent::Commit("가".into())), key(Key::Num2)],
    ] {
        narrow(&mut app, &ctx, events);
        assert!(app.settings.start_open);
    }
    narrow(&mut app, &ctx, vec![key(Key::Num4), key(Key::Escape)]);
    assert!(!app.dialog_open());
    app.settings.start_open = true;
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    narrow(&mut app, &ctx, vec![key(Key::Num5)]);
    assert!(app.tip_import.browsing_formats() && !app.settings.start_open);
}

#[test]
fn compact_preferences_icon_picker_opens_tablet_and_preserves_edits() {
    let (_dir, mut app, ctx) = setup();
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 1200;
    tap(&mut app, &ctx, Id::new("preference_combo"));
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    let row = target(&ctx, Id::new(("preference_page", "태블릿")));
    let icon = target(&ctx, Id::new(("preference_icon", "태블릿")));
    assert!(row.contains_rect(icon));
    tap(&mut app, &ctx, Id::new(("preference_icon", "태블릿")));
    assert!(!egui::Popup::is_any_open(&ctx));
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.page, Page::Tablet);
    assert_eq!(draft.candidate.autosave_delay_ms, 1200);
}
