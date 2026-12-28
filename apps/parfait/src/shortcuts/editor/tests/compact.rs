use super::*;
use egui::{Context, Event, Id, Modifiers, Rect, vec2};

fn narrow(
    app: &mut Parfait,
    ctx: &Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(410., 520.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.shortcut_settings_ui(ui.ctx()),
    );
    out.textures_delta.clear();
    out
}

fn setup() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.open_shortcut_settings();
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    (dir, app, ctx)
}

fn target(ctx: &Context, id: Id) -> Rect {
    let rect = ctx
        .data(|d| d.get_temp::<Rect>(id))
        .unwrap_or_else(|| panic!("missing {id:?}"));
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
    for _ in 0..2 {
        narrow(app, ctx, vec![]);
    }
}
fn button(app: &mut Parfait, ctx: &Context, label: &str) {
    tap(app, ctx, Id::new(("action_button", label)));
}

fn press(app: &mut Parfait, ctx: &Context, k: Key, m: Modifiers) {
    let mut released = key(k, m);
    if let Event::Key { pressed, .. } = &mut released {
        *pressed = false;
    }
    narrow(app, ctx, vec![key(k, m), released]);
    narrow(app, ctx, vec![]);
}

fn visible(ctx: &Context, out: &egui::FullOutput, labels: &[&str]) {
    for &needle in labels {
        let found = out.shapes.iter().any(|shape| {
            let egui::Shape::Text(s) = &shape.shape else { return false };
            let rect = Rect::from_min_size(s.pos, s.galley.size());
            s.galley.text().contains(needle)
                && shape.clip_rect.contains_rect(rect)
                && ctx.content_rect().contains_rect(rect)
        });
        assert!(found, "clipped or missing {needle}");
    }
}

#[test]
fn compact_shortcuts_swap_is_explicit_reversible_and_persistent() {
    let (dir, mut app, ctx) = setup();
    let before = app.keymap.clone();
    let z = Chord::new(Key::Z, true, false, false);
    let y = Chord::new(Key::Y, true, false, false);
    let swap = |app: &mut Parfait| {
        button(app, &ctx, "키 변경");
        press(app, &ctx, Key::Y, Modifiers::COMMAND);
        let out = narrow(app, &ctx, vec![]);
        visible(
            &ctx,
            &out,
            &["사용 중", "키 교환", "기존 지정 바꾸기", "키 입력 취소"],
        );
        press(app, &ctx, Key::Enter, Modifiers::NONE);
        assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
        button(app, &ctx, "키 교환");
        let editor = app.shortcut_editor.as_ref().unwrap();
        assert!(!editor.is_capturing());
        assert_eq!(editor.draft.resolve(z, None), Some(Command::Redo));
        assert_eq!(editor.draft.resolve(y, None), Some(Command::Undo));
        assert!(app.keymap == before);
    };
    swap(&mut app);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    swap(&mut app);
    button(&mut app, &ctx, "적용 후 닫기");
    assert!(app.shortcut_editor.is_none());
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.keymap.resolve(z, None), Some(Command::Redo));
    assert_eq!(app.keymap.resolve(y, None), Some(Command::Undo));
}

#[test]
fn compact_shortcuts_keep_conflict_explicit_and_preserve_draft_on_capture_cancel()
 {
    let (_dir, mut app, ctx) = setup();
    let before = app.keymap.clone();
    let out = narrow(&mut app, &ctx, vec![]);
    visible(
        &ctx,
        &out,
        &[
            "모든 분류",
            "키 지정 전체",
            "저장됨",
            "키 변경",
            "키 추가",
            "키 삭제",
            "전체 기본값",
            "선택 기본값",
            "되돌리기",
            "취소",
            "적용 후 닫기",
        ],
    );
    let filter = target(&ctx, Id::new("shortcut_assignment_filter"));
    assert!(
        filter.left()
            > target(&ctx, Id::new("shortcut_category_filter")).right()
    );
    let list = target(&ctx, Id::new("shortcut_list_rect"));
    let row = target(&ctx, Id::new(("shortcut_command", Command::Undo)));
    assert!(list.expand(1.).contains_rect(row), "{list:?} {row:?}");
    button(&mut app, &ctx, "키 변경");
    press(&mut app, &ctx, Key::Y, Modifiers::COMMAND);
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["사용 중", "기존 지정 바꾸기", "키 입력 취소"]);
    press(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    button(&mut app, &ctx, "키 입력 취소");
    assert!(!app.shortcut_editor.as_ref().unwrap().is_capturing());
    button(&mut app, &ctx, "키 변경");
    press(&mut app, &ctx, Key::Y, Modifiers::COMMAND);
    button(&mut app, &ctx, "기존 지정 바꾸기");
    let chord = Chord::new(Key::Y, true, false, false);
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().draft.resolve(chord, None),
        Some(Command::Undo)
    );
    assert!(app.keymap == before);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    button(&mut app, &ctx, "키 삭제");
    button(&mut app, &ctx, "선택 기본값");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft != before);
    button(&mut app, &ctx, "취소");
    assert!(app.shortcut_editor.is_none());
    assert!(app.keymap == before);
}

#[test]
fn compact_shortcuts_filter_add_search_and_reopen() {
    let (dir, mut app, ctx) = setup();
    tap(&mut app, &ctx, Id::new("shortcut_assignment_filter"));
    tap(&mut app, &ctx, Id::new(("assignment_filter", "미지정 명령")));
    assert!(
        app.shortcut_editor.as_ref().unwrap().assignment
            == AssignmentFilter::Unassigned
    );
    press(&mut app, &ctx, Key::F, Modifiers::COMMAND);
    narrow(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
    narrow(&mut app, &ctx, vec![]);
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().selected,
        Command::EditResolution
    );
    button(&mut app, &ctx, "키 추가");
    press(&mut app, &ctx, Key::F8, Modifiers::NONE);
    button(&mut app, &ctx, "지정");
    let out = narrow(&mut app, &ctx, vec![]);
    visible(
        &ctx,
        &out,
        &["조건에 맞는 명령이 없습니다.", "변경됨", "적용 후 닫기"],
    );
    tap(&mut app, &ctx, Id::new("shortcut_assignment_filter"));
    tap(&mut app, &ctx, Id::new(("assignment_filter", "키 지정 전체")));
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["F8", "키 추가"]);
    button(&mut app, &ctx, "전체 기본값");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == app.keymap);
    button(&mut app, &ctx, "되돌리기");
    button(&mut app, &ctx, "적용 후 닫기");
    assert!(app.shortcut_editor.is_none());
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.keymap.hint(Command::EditResolution), "F8");
}

#[test]
fn compact_shortcuts_keep_long_key_and_selection_across_layouts() {
    let (_dir, mut app, ctx) = setup();
    let command = Command::EditResolution;
    let editor = app.shortcut_editor.as_mut().unwrap();
    for k in [Key::F6, Key::F7, Key::F8, Key::F9] {
        editor
            .draft
            .assign(command, None, Chord::new(k, true, true, true), false)
            .unwrap();
    }
    let chord = Chord::new(Key::F9, true, true, true);
    editor.query = chord.label();
    editor.reset_scroll = true;
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    let out = narrow(&mut app, &ctx, vec![]);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!((editor.selected, editor.slot), (command, 3));
    visible(&ctx, &out, &[&chord.label(), "키 변경", "적용 후 닫기"]);
    tap(&mut app, &ctx, Id::new(("shortcut_slot", 3usize)));
    button(&mut app, &ctx, "키 변경");
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().capture.as_ref().unwrap().old,
        Some(chord)
    );
    for _ in 0..3 {
        app_frame(&mut app, &ctx, vec![]);
    }
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!((editor.selected, editor.slot), (command, 3));
    assert!(!editor.is_capturing());
    press(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    assert!(app.shortcut_editor.is_none());
    assert_eq!(app.keymap.resolve(chord, None), Some(command));
}

#[test]
fn compact_shortcuts_preset_select_share_undo_cancel_and_reopen() {
    let (dir, mut app, ctx) = setup();
    let before = app.keymap.clone();
    let show = |app: &mut Parfait| {
        button(app, &ctx, "도구 키…");
        tap(app, &ctx, Id::new(("preset_tab", "CSP")));
    };
    show(&mut app);
    let out = narrow(&mut app, &ctx, vec![]);
    visible(
        &ctx,
        &out,
        &[
            "도구 단축키 묶음",
            "Parfait",
            "CSP",
            "Photoshop",
            "지정됨 숨기기",
            "선택 추가",
            "돌아가기",
            "연필",
            "순환",
        ],
    );
    tap(&mut app, &ctx, Id::new(("preset_check", Command::ToolSketch)));
    press(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    let draft = &app.shortcut_editor.as_ref().unwrap().draft;
    assert!(draft.chords(Command::ToolSketch).any(|c| c.key == Key::P));
    assert_eq!(draft.hint(Command::ToolRotate), "R");
    assert!(app.keymap == before);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    show(&mut app);
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(app.shortcut_editor.as_ref().unwrap().presets.is_none());
    show(&mut app);
    button(&mut app, &ctx, "선택 추가");
    button(&mut app, &ctx, "취소");
    assert!(app.shortcut_editor.is_none() && app.keymap == before);
    app.open_shortcut_settings();
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    button(&mut app, &ctx, "도구 키…");
    tap(&mut app, &ctx, Id::new(("preset_tab", "Photoshop")));
    button(&mut app, &ctx, "선택 추가");
    button(&mut app, &ctx, "적용 후 닫기");
    assert!(app.shortcut_editor.is_none());
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.keymap.hint(Command::ToolMoveLayer), "V");
    assert_eq!(app.keymap.hint(Command::ToolText), "");
    assert_eq!(app.keymap.hint(Command::CycleTools), "T");
    assert_eq!(app.keymap.hint(Command::ToolZoomIn), "Z");
}

#[test]
fn compact_shortcuts_preset_conflict_opens_owner_and_drops_pending_choices() {
    let (_dir, mut app, ctx) = setup();
    let editor = app.shortcut_editor.as_mut().unwrap();
    editor
        .draft
        .assign(
            Command::Undo,
            None,
            Chord::new(Key::V, false, false, false),
            false,
        )
        .unwrap();
    let before = editor.draft.clone();
    button(&mut app, &ctx, "도구 키…");
    tap(&mut app, &ctx, Id::new(("preset_tab", "Photoshop")));
    tap(&mut app, &ctx, Id::new(("preset_conflict", Command::ToolMoveLayer)));
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert!(editor.draft == before);
    assert_eq!(editor.selected, Command::Undo);
    assert_eq!(
        editor.draft.chords(editor.selected).nth(editor.slot).unwrap().key,
        Key::V
    );
}

#[test]
fn shortcut_review_distinguishes_unsaved_and_custom_keys_across_skins() {
    let (_dir, mut app, ctx) = setup();
    let command = Command::EditResolution;
    let old = Chord::new(Key::F8, false, false, false);
    let new = Chord::new(Key::F9, false, false, false);
    app.keymap.assign(command, None, old, false).unwrap();
    app.open_shortcut_settings();
    let baseline = app.keymap.clone();
    let filter = |app: &mut Parfait, name: &str| {
        tap(app, &ctx, Id::new("shortcut_assignment_filter"));
        tap(app, &ctx, Id::new(("assignment_filter", name)));
    };
    for skin in crate::theme::Skin::ALL {
        app.options.skin = skin;
        app.apply_font_options(&ctx).unwrap();
        for _ in 0..4 {
            narrow(&mut app, &ctx, vec![]);
        }
        let ok = target(&ctx, Id::new(("action_button", "적용 후 닫기")));
        let cancel = target(&ctx, Id::new(("action_button", "취소")));
        assert!(ok.right() < cancel.left());
    }
    filter(&mut app, "기본값과 다름");
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.results(&baseline), [command]);
    filter(&mut app, "저장 전 변경");
    let editor = app.shortcut_editor.as_mut().unwrap();
    assert!(editor.results(&baseline).is_empty());
    editor.draft.assign(command, Some(old), new, false).unwrap();
    assert_eq!(editor.results(&baseline), [command]);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    button(&mut app, &ctx, "선택 기본값");
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.results(&baseline), [command]);
    filter(&mut app, "기본값과 다름");
    assert!(
        app.shortcut_editor.as_ref().unwrap().results(&baseline).is_empty()
    );
    button(&mut app, &ctx, "되돌리기");
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().results(&baseline),
        [command]
    );
    button(&mut app, &ctx, "취소");
    assert!(app.keymap == baseline);
}

#[test]
fn portable_file_preview_cancel_undo_export_and_reload() {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    let (dir, mut app, ctx) = setup();
    let document = app.documents.active_session.document.clone();
    let before = app.keymap.clone();
    let mut source = before.clone();
    let f8 = Chord::new(Key::F8, false, false, false);
    source.assign(Command::BrushPreset(0), None, f8, false).unwrap();
    let file = dir.path().join("in.pkeys");
    source.export_file(file.clone(), &app.presets).unwrap();
    let out = dir.path().join("out.pkeys");
    mock(
        &ctx,
        vec![
            Some(vec![file.clone()]),
            None,
            Some(vec![file.clone()]),
            Some(vec![out.clone()]),
            Some(vec![file]),
        ],
    );
    let open = |app: &mut Parfait| {
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
        tap(app, &ctx, Id::new("shortcut_files"));
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
    };
    open(&mut app);
    let frame = narrow(&mut app, &ctx, vec![]);
    visible(
        &ctx,
        &frame,
        &["가져오기…", "초안 내보내기…", "돌아가기", "초안 교체"],
    );
    press(&mut app, &ctx, Key::O, Modifiers::COMMAND);
    button(&mut app, &ctx, "가져오기…");
    let frame = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &frame, &["변경 1개", "전체 보기", "초안 교체"]);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_none());
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    open(&mut app);
    button(&mut app, &ctx, "가져오기…");
    press(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == source);
    assert!(app.keymap == before);
    open(&mut app);
    button(&mut app, &ctx, "초안 내보내기…");
    assert!(Keymap::import_file(&out, &app.presets).unwrap() == source);
    button(&mut app, &ctx, "돌아가기");
    for _ in 0..3 {
        narrow(&mut app, &ctx, vec![]);
    }
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    open(&mut app);
    button(&mut app, &ctx, "가져오기…");
    button(&mut app, &ctx, "초안 교체");
    for _ in 0..3 {
        narrow(&mut app, &ctx, vec![]);
    }
    button(&mut app, &ctx, "적용 후 닫기");
    assert_eq!(
        calls(&ctx),
        [Kind::File, Kind::File, Kind::File, Kind::Save, Kind::File]
    );
    assert!(app.keymap == source);
    assert_eq!(app.documents.active_session.document, document);
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(restored.keymap == source);
}

#[test]
fn local_shortcut_presets_preview_undo_switch_reopen_and_delete() {
    let (dir, mut app, ctx) = setup();
    let original = app.keymap.clone();
    let art = app.documents.active_session.document.clone();
    let f8 = Chord::new(Key::F8, false, false, false);
    let mut custom = original.clone();
    custom.assign(Command::BrushPreset(0), None, f8, false).unwrap();
    let open = |app: &mut Parfait| {
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
        tap(app, &ctx, Id::new("shortcut_files"));
        for _ in 0..4 {
            narrow(app, &ctx, vec![]);
        }
    };
    let save = |app: &mut Parfait, name: &str| {
        tap(app, &ctx, Id::new("new_set_name"));
        narrow(app, &ctx, vec![Event::Text(name.to_string())]);
        button(app, &ctx, "초안 저장");
    };
    let choose = |app: &mut Parfait, i: usize| {
        tap(app, &ctx, Id::new("named_sets"));
        tap(app, &ctx, Id::new(("named_set", i)));
    };
    open(&mut app);
    save(&mut app, "기본");
    button(&mut app, &ctx, "돌아가기");
    app.shortcut_editor.as_mut().unwrap().draft = custom.clone();
    open(&mut app);
    save(&mut app, "나의 펜");
    let path = dir.path().join("shortcut-presets.json");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("나의 펜")
            && text.contains("Round pen")
            && !text.contains("brush_preset")
    );
    choose(&mut app, 0);
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["변경 1개", "초안 저장", "초안 교체", "돌아가기"]);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == custom);
    button(&mut app, &ctx, "초안 교체");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == original);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == custom);
    button(&mut app, &ctx, "취소");
    assert!(app.keymap == original);
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.open_shortcut_settings();
    open(&mut app);
    choose(&mut app, 1);
    button(&mut app, &ctx, "초안 교체");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == custom);
    assert!(app.keymap == original);
    button(&mut app, &ctx, "적용 후 닫기");
    assert!(app.keymap == custom);
    app.open_shortcut_settings();
    open(&mut app);
    choose(&mut app, 0);
    tap(&mut app, &ctx, Id::new("remove_set"));
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    tap(&mut app, &ctx, Id::new("remove_set"));
    button(&mut app, &ctx, "삭제 확인");
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(!saved.contains("기본") && saved.contains("나의 펜"));
    assert!(app.keymap == custom);
}

#[test]
fn local_shortcut_presets_reject_missing_or_ambiguous_brush_before_replacing() {
    let (dir, mut app, ctx) = setup();
    let original = app.keymap.clone();
    let f8 = Chord::new(Key::F8, false, false, false);
    app.shortcut_editor
        .as_mut()
        .unwrap()
        .draft
        .assign(Command::BrushPreset(0), None, f8, false)
        .unwrap();
    tap(&mut app, &ctx, Id::new("shortcut_files"));
    tap(&mut app, &ctx, Id::new("new_set_name"));
    narrow(&mut app, &ctx, vec![Event::Text("펜 모음".into())]);
    press(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    let path = dir.path().join("shortcut-presets.json");
    let saved = std::fs::read(&path).unwrap();
    button(&mut app, &ctx, "돌아가기");
    button(&mut app, &ctx, "취소");
    let first = app.presets[0].clone();
    app.presets[0].name = "이름 바뀜".into();
    for duplicate in [false, true] {
        if duplicate {
            app.presets[0] = first.clone();
            app.presets[1] = first.clone();
        }
        app.keymap.set_presets(&app.presets);
        app.open_shortcut_settings();
        for _ in 0..4 {
            narrow(&mut app, &ctx, vec![]);
        }
        tap(&mut app, &ctx, Id::new("shortcut_files"));
        tap(&mut app, &ctx, Id::new("named_sets"));
        tap(&mut app, &ctx, Id::new(("named_set", 0usize)));
        let frame = narrow(&mut app, &ctx, vec![]);
        visible(&ctx, &frame, &["Round pen"]);
        button(&mut app, &ctx, "초안 교체");
        assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
        assert!(app.shortcut_editor.as_ref().unwrap().draft == original);
        tap(&mut app, &ctx, Id::new(("link_to", 0usize)));
        if duplicate {
            tap(&mut app, &ctx, Id::new(("link", 0usize, 0u8)));
            assert!(egui::Popup::is_any_open(&ctx));
            press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
            assert!(!egui::Popup::is_any_open(&ctx));
            button(&mut app, &ctx, "초안 교체");
            assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
            button(&mut app, &ctx, "돌아가기");
        } else {
            tap(&mut app, &ctx, Id::new(("link", 0usize, 0u8)));
            button(&mut app, &ctx, "초안 교체");
            assert_eq!(
                app.shortcut_editor.as_ref().unwrap().draft.resolve(f8, None),
                Some(Command::BrushPreset(0))
            );
        }
        button(&mut app, &ctx, "취소");
        assert!(app.keymap == original);
        assert_eq!(std::fs::read(&path).unwrap(), saved);
    }
}

#[test]
fn missing_file_brush_relinks_all_its_keys_without_overwriting_source() {
    use crate::file_dialog::tests::mock;
    let (dir, mut app, ctx) = setup();
    let before = app.keymap.clone();
    let mut source = before.clone();
    let mut old = app.presets.clone();
    old[0].name = "이전 붓".into();
    let keys = [Key::F8, Key::F9].map(|k| Chord::new(k, false, false, false));
    for key in keys {
        source.assign(Command::BrushPreset(0), None, key, false).unwrap();
    }
    let path = dir.path().join("ink.pkeys");
    source.export_file(path.clone(), &old).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    mock(&ctx, vec![Some(vec![path.clone()]); 3]);
    for cancel in [true, false] {
        tap(&mut app, &ctx, Id::new("shortcut_files"));
        button(&mut app, &ctx, "가져오기…");
        let frame = narrow(&mut app, &ctx, vec![]);
        visible(
            &ctx,
            &frame,
            &["이전 붓", "브러시 연결 필요", "F8", "브러시 선택"],
        );
        tap(&mut app, &ctx, Id::new(("link_to", 0usize)));
        tap(&mut app, &ctx, Id::new(("link", 0usize, 1u8)));
        let frame = narrow(&mut app, &ctx, vec![]);
        visible(&ctx, &frame, &["변경 1개"]);
        assert!(app.keymap_drop_reason(&ctx).is_some());
        app.preview_keymap_drop(&ctx, &path.with_extension("bad"));
        assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
        if cancel {
            tap(&mut app, &ctx, Id::new(("link_to", 0usize)));
            tap(&mut app, &ctx, Id::new(("unlink", 0usize)));
            button(&mut app, &ctx, "초안 교체");
            assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
            button(&mut app, &ctx, "돌아가기");
        }
    }
    button(&mut app, &ctx, "초안 교체");
    for key in keys {
        assert_eq!(
            app.shortcut_editor.as_ref().unwrap().draft.resolve(key, None),
            Some(Command::BrushPreset(1))
        );
    }
    assert!(app.keymap == before);
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    tap(&mut app, &ctx, Id::new("shortcut_files"));
    button(&mut app, &ctx, "가져오기…");
    tap(&mut app, &ctx, Id::new(("link_to", 0usize)));
    tap(&mut app, &ctx, Id::new(("link", 0usize, 1u8)));
    button(&mut app, &ctx, "초안 교체");
    button(&mut app, &ctx, "적용 후 닫기");
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    for key in keys {
        assert_eq!(
            restored.keymap.resolve(key, None),
            Some(Command::BrushPreset(1))
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn brush_link_search_filters_aliases_and_keeps_ime_and_escape_local() {
    use crate::file_dialog::tests::mock;
    let (dir, mut app, ctx) = setup();
    let before = app.keymap.clone();
    let mut old = app.presets.clone();
    old[0].name = "옛 펜".into();
    let mut source = before.clone();
    let key = Chord::new(Key::F8, false, false, false);
    source.assign(Command::BrushPreset(0), None, key, false).unwrap();
    let path = dir.path().join("missing.pkeys");
    source.export_file(path.clone(), &old).unwrap();
    mock(&ctx, vec![Some(vec![path])]);
    tap(&mut app, &ctx, Id::new("shortcut_files"));
    button(&mut app, &ctx, "가져오기…");
    let open = |app: &mut Parfait| tap(app, &ctx, Id::new(("link_to", 0usize)));
    open(&mut app);
    narrow(&mut app, &ctx, vec![Event::Text("xyz".into())]);
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["일치하는 브러시가 없습니다."]);
    press(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert!(egui::Popup::is_any_open(&ctx));
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
    open(&mut app);
    narrow(&mut app, &ctx, vec![Event::Text("rOund Pen".into())]);
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["둥근 펜"]);
    press(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    open(&mut app);
    narrow(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "페".into(),
            active_range_chars: None,
        })],
    );
    let mut release = super::key(Key::Enter, Modifiers::NONE);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    narrow(
        &mut app,
        &ctx,
        vec![
            Event::Ime(egui::ImeEvent::Commit("펜".into())),
            super::key(Key::Enter, Modifiers::NONE),
            release,
        ],
    );
    assert!(egui::Popup::is_any_open(&ctx));
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["둥근 펜", "점선 펜"]);
    press(&mut app, &ctx, Key::ArrowDown, Modifiers::NONE);
    press(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert!(!egui::Popup::is_any_open(&ctx));
    button(&mut app, &ctx, "초안 교체");
    let slot =
        app.presets.iter().position(|p| p.name == "Dotted pen").unwrap() as u8;
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().draft.resolve(key, None),
        Some(Command::BrushPreset(slot))
    );
    button(&mut app, &ctx, "취소");
    assert!(app.keymap == before);
}

#[test]
fn shortcut_drop_preserves_unsaved_keys_rejects_capture_and_invalidates_failed_review()
 {
    let (dir, mut app, ctx) = setup();
    let path = dir.path().join("연필.PKEYS");
    let bad = dir.path().join("broken.pkeys");
    std::fs::write(&bad, b"bad").unwrap();
    let before = app.keymap.clone();
    before.export_file(path.clone(), &app.presets).unwrap();
    let editor = app.shortcut_editor.as_mut().unwrap();
    editor
        .draft
        .assign(
            Command::BrushPreset(0),
            None,
            Chord::new(Key::F8, false, false, false),
            false,
        )
        .unwrap();
    let draft = editor.draft.clone();
    editor.begin_capture(None);
    app.preview_keymap_drop(&ctx, &path);
    assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_none());
    app.shortcut_editor.as_mut().unwrap().capture = None;
    app.preview_keymap_drop(&ctx, &path);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    let out = narrow(&mut app, &ctx, vec![]);
    visible(&ctx, &out, &["연필.PKEYS", "변경 1개", "초안 교체"]);
    app.preview_keymap_drop(&ctx, &bad);
    for _ in 0..3 {
        narrow(&mut app, &ctx, vec![]);
    }
    press(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    assert!(app.shortcut_editor.as_ref().unwrap().exchange.is_some());
    assert!(app.shortcut_editor.as_ref().unwrap().draft == draft);
    tap(&mut app, &ctx, Id::new("pkeys_clear"));
    visible(&ctx, &narrow(&mut app, &ctx, vec![]), &["현재 초안"]);
    app.preview_keymap_drop(&ctx, &path);
    press(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    for _ in 0..4 {
        narrow(&mut app, &ctx, vec![]);
    }
    button(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == draft);
    assert!(app.keymap == before);
}
