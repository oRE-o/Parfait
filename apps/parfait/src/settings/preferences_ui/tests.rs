use super::*;
use egui::{Event, ImeEvent, Key, Modifiers};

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
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                size,
            )),
            events,
            ..Default::default()
        },
        |ui| app.settings_ui(ui.ctx()),
    );
    output.textures_delta.clear();
    output
}

fn visible(output: &egui::FullOutput, text: &str) -> bool {
    fn has_text(shape: &egui::Shape, clip: egui::Rect, text: &str) -> bool {
        match shape {
            egui::Shape::Text(s) => {
                s.galley.text() == text
                    && clip.contains_rect(egui::Rect::from_min_size(
                        s.pos,
                        s.galley.size(),
                    ))
            }
            egui::Shape::Vec(shapes) => {
                shapes.iter().any(|s| has_text(s, clip, text))
            }
            _ => false,
        }
    }
    output.shapes.iter().any(|s| has_text(&s.shape, s.clip_rect, text))
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if key == Key::F {
            Modifiers::COMMAND
        } else {
            Modifiers::NONE
        },
    }
}

#[test]
fn preference_results_show_matching_sections_at_large_type_and_preserve_drafts()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.options.clone();
    app.execute_command(Command::EditPreferences, &ctx);
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 1200;
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    for (query, present, absent) in [
        ("Navigator", "하단 조작 바 표시", "눈금자 표시"),
        ("픽셀 격자", "확대할 때 픽셀 격자 표시", "내비게이터"),
        ("Palette Opacity", "분리 팔레트", "UI 글꼴 크기"),
        ("미구현", "메뉴에 미구현 항목도 표시", "분리 팔레트"),
        ("missing result", "일치하는 설정이 없습니다.", "분리 팔레트"),
        ("Font Size", "UI 글꼴 크기", "분리 팔레트"),
    ] {
        frame(&mut app, &ctx, vec![key(Key::F)]);
        frame(&mut app, &ctx, vec![Event::Text(query.into())]);
        let out = frame(&mut app, &ctx, vec![]);
        assert!(visible(&out, present), "{query} -> {present}");
        assert!(!visible(&out, absent), "{query} -> {absent}");
        for id in ["preference_search", "settings_accept", "settings_cancel"] {
            let rect = ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id)))
                .unwrap();
            assert!(ctx.content_rect().contains_rect(rect), "{id} {rect:?}");
        }
    }
    let page = |app: &Parfait| app.settings.dialog.as_ref().unwrap().page;
    assert_eq!(page(&app), Page::Interface);
    for (arrow, expected) in
        [(Key::ArrowDown, Page::Fonts), (Key::ArrowUp, Page::Interface)]
    {
        frame(&mut app, &ctx, vec![key(arrow)]);
        let out = frame(&mut app, &ctx, vec![]);
        assert_eq!(page(&app), expected);
        assert!(ctx.text_edit_focused());
        assert!(visible(&out, "UI 글꼴 크기"));
    }
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.autosave_delay_ms,
        1200
    );
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.settings.dialog.is_some());
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, before);
}

#[test]
fn preference_ime_candidate_navigation_and_escape_leave_results_until_commit() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(Command::EditPreferences, &ctx);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![key(Key::F)]);
    let preedit = |text: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    frame(&mut app, &ctx, vec![preedit("필")]);
    frame(&mut app, &ctx, vec![key(Key::ArrowDown)]);
    frame(&mut app, &ctx, vec![preedit("필아"), key(Key::Escape)]);
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.page, Page::Interface);
    assert!(draft.page_search.committed.is_empty());
    frame(&mut app, &ctx, vec![Event::Ime(ImeEvent::Commit("필압".into()))]);
    let out = frame(&mut app, &ctx, vec![]);
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.page_search.committed, "필압");
    assert_eq!(draft.page, Page::Tablet);
    assert!(visible(&out, "장치 필압 응답"));
}

mod palette_opacity;

#[test]
fn copy_naming_search_preview_cancel_reset_accept_and_reload() {
    use parfait_core::CopyNaming::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let doc = &mut app.documents.active_session.document;
    *doc = parfait_core::Document::new(4, 4);
    doc.layers[0].name = "선화 2".into();
    doc.layers[1].name = "선화".into();
    let before = doc.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let click = |app: &mut Parfait, id: egui::Id| {
        let r = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
        assert!(ctx.content_rect().contains_rect(r), "{r:?}");
        let pos = r.center();
        frame(app, &ctx, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                &ctx,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                }],
            );
        }
        frame(app, &ctx, vec![])
    };
    for commit in [false, true] {
        app.execute_command(Command::EditPreferences, &ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        for query in [
            "Name of Copies",
            "레이어 복제",
            "Add Copy to Copied Layers and Groups",
            "복제 시 레이어명",
        ] {
            frame(&mut app, &ctx, vec![key(Key::F)]);
            frame(&mut app, &ctx, vec![Event::Text(query.into())]);
            let out = frame(&mut app, &ctx, vec![]);
            assert_eq!(
                app.settings.dialog.as_ref().unwrap().page,
                Page::Layers,
                "{query}"
            );
            assert!(visible(&out, "선화  →  선화 copy"), "{query}");
        }
        for (mode, expected) in [
            (Korean, "선화  →  선화 복사"),
            (Keep, "선화  →  선화"),
            (Number, "선화  →  선화 3"),
        ] {
            let out = click(&mut app, egui::Id::new(("copy_name", mode)));
            assert!(visible(&out, expected), "{mode:?}");
            assert_eq!(app.options.copy_naming, Copy);
        }
        let out = click(&mut app, egui::Id::new("copy_name_reset"));
        assert!(visible(&out, "선화  →  선화 copy"));
        click(&mut app, egui::Id::new(("copy_name", Number)));
        click(
            &mut app,
            egui::Id::new(if commit {
                "settings_accept"
            } else {
                "settings_cancel"
            }),
        );
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options.copy_naming, if commit { Number } else { Copy });
        assert_eq!(app.documents.active_session.document, before);
    }
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.copy_naming, Number);
}

#[test]
fn copy_naming_upgrades_legacy_defaults_and_protects_unknown_values() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.options.autosave_delay_ms = 875;
    app.persist_preferences(true);
    let mut saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    saved["version"] = 47.into();
    saved["options"].as_object_mut().unwrap().remove("copy_naming");
    let path = dir.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.copy_naming, parfait_core::CopyNaming::Copy);
    assert_eq!(app.options.autosave_delay_ms, 875);
    app.persist_preferences(true);
    let mut saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(saved["version"], crate::preferences::VERSION);
    drop(app);
    saved["options"]["copy_naming"] = "unknown".into();
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), saved.to_string());
}

#[test]
fn copy_naming_layer_menu_opens_the_preferences_page_and_preserves_the_selection()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(4, 4);
    app.set_layer_selection(3, 1);
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut render = |events| {
        ctx.run_ui(
            egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(260., 512.),
                )),
                ..Default::default()
            },
            |ui| app.layer_operations_menu(ui),
        )
        .textures_delta
        .clear();
    };
    render(vec![]);
    render(vec![]);
    let rect = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "menu_item",
                "레이어 환경설정…",
            )))
        })
        .unwrap();
    assert!(ctx.content_rect().contains_rect(rect));
    let pos = rect.center();
    for pressed in [true, false] {
        render(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    assert_eq!(app.settings.dialog.as_ref().unwrap().page, Page::Layers);
    assert_eq!(app.selected_layer_mask(), 3);
    assert_eq!(app.documents.active_session.document, before);
}

fn click(app: &mut Parfait, ctx: &egui::Context, id: egui::Id) {
    let r = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    let pos = r.center();
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    frame(app, ctx, vec![]);
}

mod compact;
mod folder_blend;
mod mask;

#[test]
fn font_preset_keeps_saved_sizes_until_confirmed() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    assert_eq!(app.options.font_size, 11.);
    let spacing = ctx.style_of(egui::Theme::Dark).spacing.interact_size;
    for (saved, action) in [(24., "settings_cancel"), (12., "settings_accept")]
    {
        app.options =
            serde_json::from_value(serde_json::json!({"font_size": saved}))
                .unwrap();
        app.apply_font_options(&ctx).unwrap();
        app.execute_command(Command::EditFontSettings, &ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        click(&mut app, &ctx, egui::Id::new(("font_preset", 11u8)));
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.font_size,
            11.
        );
        assert_eq!(app.options.font_size, saved);
        click(&mut app, &ctx, egui::Id::new(action));
        assert!(app.settings.dialog.is_none());
        let expected = if action == "settings_cancel" { saved } else { 11. };
        assert_eq!(app.options.font_size, expected);
        let style = ctx.style_of(egui::Theme::Dark);
        for kind in [
            egui::TextStyle::Body,
            egui::TextStyle::Button,
            egui::TextStyle::Monospace,
        ] {
            assert_eq!(style.text_styles[&kind].size, expected);
        }
        assert_eq!(style.spacing.interact_size, spacing);
    }
}

#[test]
fn preference_sidebar_jumps_from_filtered_opacity_to_full_page_without_losing_a_draft()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.options.clone();
    app.execute_command(Command::EditPreferences, &ctx);
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 1200;
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![key(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("Floating Panel".into())]);
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, egui::Id::new(("section_link", Section::Floating)));
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    let draft = app.settings.dialog.as_ref().unwrap();
    assert!(
        draft.page_search.committed.is_empty()
            && draft.page_search.query.is_empty()
    );
    assert_eq!(draft.page, Page::Interface);
    assert_eq!(draft.candidate.autosave_delay_ms, 1200);
    let bounds = |id| ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
    let area = bounds(egui::Id::new("settings_body_rect"));
    let panel =
        bounds(egui::Id::new(("preference_section", Section::Floating)));
    assert!(area.contains(panel.center_top()), "{area:?} {panel:?}");
    click(&mut app, &ctx, egui::Id::new("settings_cancel"));
    assert_eq!(app.options, before);
}
