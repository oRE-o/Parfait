use super::*;
use egui::{Event, ImeEvent, Key, Modifiers};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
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
        ("픽셀 격자", "눈금자 표시", "내비게이터"),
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
