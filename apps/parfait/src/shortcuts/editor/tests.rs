use super::*;

fn app_frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.shortcut_settings_ui(ui.ctx()),
    );
    output.textures_delta.clear();
}
fn action(app: &mut Parfait, ctx: &egui::Context, label: &str) {
    app_frame(app, ctx, vec![]);
    app_frame(app, ctx, vec![]);
    let rect = ctx
        .data(|data| {
            data.get_temp::<egui::Rect>(egui::Id::new(("action_button", label)))
        })
        .unwrap();
    assert!(ctx.content_rect().contains_rect(rect));
    let event = |pressed| egui::Event::PointerButton {
        pos: rect.center(),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    app_frame(
        app,
        ctx,
        vec![egui::Event::PointerMoved(rect.center()), event(true)],
    );
    app_frame(app, ctx, vec![event(false)]);
}
#[test]
fn apply_cancel_and_failed_save_keep_durable_keymap_and_artwork() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.persist_preferences(true);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let artwork = app.documents.active_session.document.clone();
    let old = app.keymap.clone();
    let chord = Chord::new(Key::F8, false, false, false);
    let draft = |app: &mut Parfait| {
        app.open_shortcut_settings();
        app.shortcut_editor
            .as_mut()
            .unwrap()
            .draft
            .assign(Command::Undo, None, chord, false)
            .unwrap();
    };
    draft(&mut app);
    action(&mut app, &ctx, "취소");
    assert!(app.shortcut_editor.is_none());
    assert!(app.keymap == old);
    draft(&mut app);
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("preferences.backup");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    action(&mut app, &ctx, "적용 후 닫기");
    assert!(app.error.take().is_some());
    assert!(app.shortcut_editor.is_some());
    assert!(app.keymap == old);
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    action(&mut app, &ctx, "적용 후 닫기");
    assert!(app.error.is_none());
    assert!(app.shortcut_editor.is_none());
    assert_eq!(app.keymap.resolve(chord, None), Some(Command::Undo));
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.keymap.resolve(chord, None), Some(Command::Undo));
}
#[test]
fn command_list_and_capture_footer_do_not_expand_each_frame() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.open_shortcut_settings();
    let editor = app.shortcut_editor.as_mut().unwrap();
    editor.begin_capture(Some(Chord::new(Key::Z, true, false, false)));
    editor.capture.as_mut().unwrap().candidate =
        Some(Chord::new(Key::Y, true, false, false));
    let footer = || {
        ctx.data(|data| {
            data.get_temp::<egui::Rect>(egui::Id::new((
                "action_button",
                "적용 후 닫기",
            )))
        })
        .unwrap()
    };
    for _ in 0..10 {
        app_frame(&mut app, &ctx, vec![]);
    }
    let first = footer();
    for _ in 0..40 {
        app_frame(&mut app, &ctx, vec![]);
    }
    let last = footer();
    assert!((first.min - last.min).length() < 0.1, "{first:?} -> {last:?}");
    assert!(ctx.content_rect().contains_rect(last));
}

fn frame(
    editor: &mut ShortcutEditor,
    ctx: &egui::Context,
    key: Key,
    modifiers: egui::Modifiers,
) -> Outcome {
    let mut outcome = Outcome::Keep;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        },
        |ui| {
            outcome = editor.ui(
                ui.ctx(),
                &Keymap::default(),
                &[],
                true,
                std::path::Path::new("unused"),
            );
        },
    );
    output.textures_delta.clear();
    outcome
}

#[test]
fn clipboard_key_capture_keeps_modifiers_and_never_edits_search_or_clipboard() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.documents.active_session.document.clone();
    let keymap = app.keymap.clone();
    app.open_shortcut_settings();
    app.shortcut_editor.as_mut().unwrap().query = "실행 취소".into();
    app_frame(&mut app, &ctx, vec![]);
    for (key, semantic) in [
        (Key::C, egui::Event::Copy),
        (Key::X, egui::Event::Cut),
        (Key::V, egui::Event::Paste("must not enter search".into())),
        (Key::V, egui::Event::Text(String::new())),
    ] {
        let modifiers = egui::Modifiers {
            command: true,
            shift: true,
            alt: true,
            ..Default::default()
        };
        app.shortcut_editor.as_mut().unwrap().begin_capture(None);
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![
                    semantic,
                    egui::Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed: true,
                        repeat: false,
                        modifiers,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                app.shortcuts(ui.ctx());
                app.shortcut_settings_ui(ui.ctx());
            },
        );
        output.textures_delta.clear();
        assert!(output.platform_output.commands.is_empty());
        let editor = app.shortcut_editor.as_ref().unwrap();
        assert_eq!(editor.query, "실행 취소");
        assert_eq!(
            editor.capture.as_ref().unwrap().candidate,
            Some(Chord::from_event(key, modifiers))
        );
        app_frame(
            &mut app,
            &ctx,
            vec![egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: false,
                repeat: false,
                modifiers,
            }],
        );
    }
    assert_eq!(app.documents.active_session.document, original);
    assert!(app.keymap == keymap);
}

#[test]
fn capture_enter_never_replaces_conflicts_and_escape_cancels_child_first() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let active = Keymap::default();
    let mut editor = ShortcutEditor::new(&active);
    editor.begin_capture(Some(Chord::new(Key::Z, true, false, false)));
    let primary = egui::Modifiers { command: true, ..Default::default() };
    frame(&mut editor, &ctx, Key::Y, primary);
    frame(&mut editor, &ctx, Key::Enter, Default::default());
    assert!(editor.capture.is_some());
    assert!(editor.draft == active);
    assert!(matches!(
        frame(&mut editor, &ctx, Key::Escape, Default::default()),
        Outcome::Keep
    ));
    assert!(editor.capture.is_none());
    assert!(matches!(
        frame(&mut editor, &ctx, Key::Escape, Default::default()),
        Outcome::Cancel
    ));
    editor.begin_capture(Some(Chord::new(Key::Z, true, false, false)));
    frame(&mut editor, &ctx, Key::F8, Default::default());
    frame(&mut editor, &ctx, Key::Enter, Default::default());
    assert!(editor.capture.is_none());
    assert_eq!(
        editor.draft.resolve(Chord::new(Key::F8, false, false, false), None),
        Some(Command::Undo)
    );
    assert!(active != editor.draft);
    editor.begin_capture(None);
    assert!(matches!(
        frame(&mut editor, &ctx, Key::ArrowRight, primary),
        Outcome::Keep
    ));
    assert!(matches!(
        frame(&mut editor, &ctx, Key::Enter, Default::default()),
        Outcome::Keep
    ));
    assert!(editor.capture.is_none());
    assert!(ctx.memory(|memory| memory.focused()).is_none());
    assert_eq!(
        editor
            .draft
            .resolve(Chord::new(Key::ArrowRight, true, false, false), None),
        Some(Command::Undo)
    );
}

#[test]
fn shortcut_search_uses_menu_names_aliases_exact_keys_and_blocks_empty_results()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let active = app.keymap.clone();
    let artwork = app.documents.active_session.document.clone();
    app.open_shortcut_settings();
    for (query, command) in [
        ("Define Brush Preset", Command::DefineBrush),
        ("선택 영역으로 브러시", Command::DefineBrush),
        ("Export Brush ZIP", Command::ExportBrushSet),
        ("PNG 시트", Command::ExportBrushSet),
        ("GIH 내보내기", Command::ExportBrushSet),
        ("Export GIH", Command::ExportBrushSet),
        ("Export PNG Sheet", Command::ExportBrushSet),
        ("브러시 묶음 가져오기", Command::ImportBrushes),
        ("ABR", Command::ImportBrushes),
        ("PGM 가져오기", Command::ImportBrushes),
        (".PAM", Command::ImportBrushes),
        ("Netpbm", Command::ImportBrushes),
        ("PSD 통합 이미지", Command::ImportBrushes),
        ("PSD tip", Command::ImportBrushes),
        ("ORA tip", Command::ImportBrushes),
        ("KRA 통합 이미지", Command::ImportBrushes),
        ("Open KRA", Command::OpenProject),
        ("Import ORA", Command::ImportImage),
        ("ORA 열기", Command::OpenProject),
        (".VBR", Command::ImportBrushes),
        ("김프 생성 브러시", Command::ImportBrushes),
        (".GBR", Command::ImportBrushes),
        ("GIMP Pattern", Command::ImportBrushes),
        (".PAT", Command::ImportBrushes),
        ("Krita Bundle", Command::ImportBrushes),
        ("브러쉬 불러오기", Command::ImportBrushes),
        ("보조 도구 가져오기", Command::ImportBrushes),
        ("Import Brushes", Command::ImportBrushes),
        ("Brush formats", Command::FormatHub),
        ("환경 설정 프리셋", Command::PreferencePresets),
        ("Settings Profiles", Command::PreferencePresets),
        (".PPREFS", Command::PreferencePresets),
        ("환경 설정 내보내기", Command::PreferencePresets),
        ("Import preferences", Command::PreferencePresets),
        (".pkeys", Command::ShortcutPresets),
        ("단축키 가져오기", Command::ShortcutPresets),
        ("CSP shortcuts", Command::ToolKeyPresets),
        ("포토샵 단축키", Command::ToolKeyPresets),
        ("Image Size", Command::EditResolution),
        ("Canvas Size", Command::EditCanvasSize),
        ("클리핑 마스크", Command::LayerClipping),
        ("Curves", Command::EditToneCurve),
        ("Eyedropper", Command::ToolPicker),
    ] {
        let editor = app.shortcut_editor.as_mut().unwrap();
        editor.query = query.into();
        assert_eq!(editor.filtered_commands(), [command], "{query}");
    }
    for query in ["실행 취소", "Undo", " Command + Z ", "Cmd+Z"] {
        let editor = app.shortcut_editor.as_mut().unwrap();
        editor.query = query.into();
        assert_eq!(editor.filtered_commands(), vec![Command::Undo]);
        app_frame(&mut app, &ctx, vec![]);
        assert_eq!(
            app.shortcut_editor.as_ref().unwrap().selected,
            Command::Undo
        );
    }
    {
        let editor = app.shortcut_editor.as_mut().unwrap();
        if cfg!(target_os = "macos") {
            editor.query = "Control+Z".into();
            assert!(editor.filtered_commands().is_empty());
            let control = Chord::control(Key::Z, false, false);
            editor
                .draft
                .assign(Command::NewLayer, None, control, false)
                .unwrap();
            assert_eq!(editor.filtered_commands(), vec![Command::NewLayer]);
            editor.query = "Cmd+Z".into();
            assert_eq!(editor.filtered_commands(), vec![Command::Undo]);
            editor.draft.remove(Command::NewLayer, control);
        }
        editor.query = "Cmd+S".into();
        assert_eq!(editor.filtered_commands(), vec![Command::SaveProject]);
        editor.query = "Cmd+Shift+S".into();
        assert_eq!(editor.filtered_commands(), vec![Command::SaveAs]);
        editor.query = "Shift+Cmd+Alt+K".into();
        assert_eq!(editor.filtered_commands(), vec![Command::ShortcutSettings]);
        editor.query = "브러시크기줄이기".into();
        assert_eq!(editor.filtered_commands(), vec![Command::BrushSmaller]);
        editor.category = Some(Category::File);
        assert!(editor.filtered_commands().is_empty());
        editor.category = None;
        editor.query = "다시 선택".into();
        editor.assignment = AssignmentFilter::Unassigned;
        assert!(editor.filtered_commands().is_empty());
        editor.assignment = AssignmentFilter::Assigned;
        assert_eq!(editor.filtered_commands(), vec![Command::Reselect]);
    }
    app_frame(&mut app, &ctx, vec![]);
    app_frame(&mut app, &ctx, vec![]);
    let rect = ctx
        .data(|data| {
            data.get_temp::<egui::Rect>(egui::Id::new((
                "action_button",
                "키 추가",
            )))
        })
        .unwrap();
    app.shortcut_editor.as_mut().unwrap().query = "없는 검색어 xyz".into();
    app_frame(&mut app, &ctx, vec![]);
    app_frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(rect.center()),
            egui::Event::PointerButton {
                pos: rect.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    app_frame(
        &mut app,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: rect.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert!(editor.filtered_commands().is_empty());
    assert!(editor.capture.is_none());
    assert!(editor.draft == active);
    assert!(app.keymap == active);
    assert!(app.documents.active_session.document.same_edit_state(&artwork));
    let key = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    app_frame(&mut app, &ctx, vec![key(Key::F, egui::Modifiers::COMMAND)]);
    assert!(ctx.text_edit_focused());
    app_frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "한".into(),
                active_range_chars: None,
            }),
            key(Key::Escape, Default::default()),
        ],
    );
    assert!(app.shortcut_editor.is_some());
    app_frame(
        &mut app,
        &ctx,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("한글".into()))],
    );
    assert!(app.shortcut_editor.is_some());
    app_frame(&mut app, &ctx, vec![key(Key::Escape, Default::default())]);
    assert!(app.shortcut_editor.is_none());
    assert!(app.keymap == active);
}

fn key(key: Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn keyboard_search_row_actions_and_cancel_are_draft_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let active = app.keymap.clone();
    let artwork = app.documents.active_session.document.clone();
    app.open_shortcut_settings();
    let press = |app: &mut Parfait, k| {
        let mut released = key(k, egui::Modifiers::NONE);
        if let egui::Event::Key { pressed, .. } = &mut released {
            *pressed = false;
        }
        app_frame(app, &ctx, vec![key(k, egui::Modifiers::NONE), released])
    };
    for _ in 0..3 {
        app_frame(&mut app, &ctx, vec![]);
    }
    app_frame(&mut app, &ctx, vec![egui::Event::Text("Image Size".into())]);
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().selected,
        Command::EditResolution
    );
    press(&mut app, Key::Enter);
    assert!(app.shortcut_editor.as_ref().unwrap().is_capturing());
    press(&mut app, Key::F6);
    press(&mut app, Key::Enter);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.draft.hint(editor.selected), "F6");
    assert_eq!(ctx.memory(|m| m.focused()), editor.row_id);
    app_frame(&mut app, &ctx, vec![key(Key::Enter, egui::Modifiers::SHIFT)]);
    assert!(app.shortcut_editor.as_ref().unwrap().is_capturing());
    press(&mut app, Key::F8);
    press(&mut app, Key::Enter);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.draft.hint(editor.selected), "F6 / F8");
    assert_eq!(editor.slot, 1);
    press(&mut app, Key::ArrowLeft);
    press(&mut app, Key::Enter);
    press(&mut app, Key::F7);
    press(&mut app, Key::Enter);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.draft.hint(editor.selected), "F7 / F8");
    app_frame(&mut app, &ctx, vec![key(Key::F, egui::Modifiers::COMMAND)]);
    app_frame(&mut app, &ctx, vec![egui::Event::Text("F8".into())]);
    assert_eq!(app.shortcut_editor.as_ref().unwrap().slot, 1);
    press(&mut app, Key::Backspace);
    assert_eq!(app.shortcut_editor.as_ref().unwrap().query, "F");
    app_frame(&mut app, &ctx, vec![egui::Event::Text("8".into())]);
    press(&mut app, Key::Tab);
    press(&mut app, Key::Delete);
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.draft.hint(Command::EditResolution), "F7");
    press(&mut app, Key::Escape);
    assert!(app.shortcut_editor.is_none());
    assert!(app.keymap == active);
    assert_eq!(app.documents.active_session.document, artwork);
}

#[test]
fn filtered_rows_reveal_selection_and_ime_owns_candidate_keys() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.open_shortcut_settings();
    let press = |app: &mut Parfait, k| {
        let mut released = key(k, egui::Modifiers::NONE);
        if let egui::Event::Key { pressed, .. } = &mut released {
            *pressed = false;
        }
        app_frame(app, &ctx, vec![key(k, egui::Modifiers::NONE), released])
    };
    for _ in 0..3 {
        app_frame(&mut app, &ctx, vec![]);
    }
    app_frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "레".into(),
                active_range_chars: None,
            }),
            key(Key::ArrowDown, Default::default()),
            key(Key::Enter, Default::default()),
        ],
    );
    app_frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::Ime(egui::ImeEvent::Commit("레이어".into())),
            key(Key::Enter, Default::default()),
        ],
    );
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert!(!editor.is_capturing());
    let results = editor.filtered_commands();
    assert!(results.len() > 10);
    assert_eq!(editor.selected, results[0]);
    press(&mut app, Key::ArrowDown);
    assert_eq!(app.shortcut_editor.as_ref().unwrap().selected, results[1]);
    assert!(ctx.text_edit_focused());
    press(&mut app, Key::Tab);
    for (key, expected) in
        [(Key::End, *results.last().unwrap()), (Key::Home, results[0])]
    {
        press(&mut app, key);
        for _ in 0..3 {
            app_frame(&mut app, &ctx, vec![]);
        }
        assert_eq!(app.shortcut_editor.as_ref().unwrap().selected, expected);
        let rect = |id| ctx.data(|d| d.get_temp::<egui::Rect>(id).unwrap());
        let list = rect(egui::Id::new("shortcut_list_rect"));
        let row = rect(egui::Id::new(("shortcut_command", expected)));
        assert!(list.contains(row.center()), "{list:?} {row:?}");
    }
    app_frame(&mut app, &ctx, vec![key(Key::F, egui::Modifiers::COMMAND)]);
    app_frame(
        &mut app,
        &ctx,
        vec![egui::Event::Text("no-such-item-123".into())],
    );
    press(&mut app, Key::Enter);
    assert!(!app.shortcut_editor.as_ref().unwrap().is_capturing());
}

#[test]
fn large_type_conflict_and_footer_fit_short_screen() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.open_shortcut_settings();
    let editor = app.shortcut_editor.as_mut().unwrap();
    editor.begin_capture(None);
    editor.capture.as_mut().unwrap().candidate =
        Some(Chord::new(Key::Y, true, false, false));
    for pass in 0..4 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 520.),
                )),
                ..Default::default()
            },
            |ui| app.shortcut_settings_ui(ui.ctx()),
        );
        output.textures_delta.clear();
        if pass < 3 {
            continue;
        }
        for text in [
            "사용 중",
            "기존 지정 바꾸기",
            "키 입력 취소",
            "취소",
            "적용 후 닫기",
            "선택 기본값",
            "되돌리기",
            "전체 기본값",
        ] {
            let (bounds, clip) = output
                .shapes
                .iter()
                .find_map(|shape| {
                    let egui::Shape::Text(s) = &shape.shape else {
                        return None;
                    };
                    let label = s.galley.text();
                    let found = if text == "사용 중" {
                        label.contains(text)
                    } else {
                        label == text
                    };
                    found.then(|| {
                        (
                            egui::Rect::from_min_size(s.pos, s.galley.size()),
                            shape.clip_rect,
                        )
                    })
                })
                .unwrap_or_else(|| panic!("missing {text}"));
            assert!(
                clip.contains_rect(bounds)
                    && ctx.content_rect().contains_rect(bounds),
                "clipped {text}: {bounds:?} vs {clip:?}"
            );
        }
    }
}

#[test]
fn selected_reset_preserves_other_commands_and_undo_restores_displaced_keys() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.keymap.clone();
    app.open_shortcut_settings();
    let editor = app.shortcut_editor.as_mut().unwrap();
    let undo = Chord::new(Key::Z, true, false, false);
    let custom = Chord::new(Key::F6, false, false, false);
    let other = Chord::new(Key::F7, false, false, false);
    editor.draft.assign(Command::Undo, Some(undo), custom, false).unwrap();
    editor.draft.assign(Command::EditResolution, None, other, false).unwrap();
    let changed = editor.draft.clone();
    action(&mut app, &ctx, "선택 기본값");
    let editor = app.shortcut_editor.as_ref().unwrap();
    assert_eq!(editor.draft.resolve(undo, None), Some(Command::Undo));
    assert_eq!(
        editor.draft.resolve(other, None),
        Some(Command::EditResolution)
    );
    assert_eq!(editor.draft.resolve(custom, None), None);
    action(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == changed);
    action(&mut app, &ctx, "전체 기본값");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    action(&mut app, &ctx, "되돌리기");
    let editor = app.shortcut_editor.as_mut().unwrap();
    assert!(editor.draft == changed);
    editor.draft.assign(Command::EditCanvasSize, None, undo, false).unwrap();
    let conflict = editor.draft.clone();
    action(&mut app, &ctx, "선택 기본값");
    let editor = app.shortcut_editor.as_mut().unwrap();
    assert!(
        editor
            .message
            .as_deref()
            .unwrap()
            .contains(crate::menus::menu_label(Command::EditCanvasSize))
    );
    assert!(editor.draft == conflict);
    editor.begin_capture(Some(custom));
    editor.capture.as_mut().unwrap().candidate = Some(undo);
    action(&mut app, &ctx, "기존 지정 바꾸기");
    assert_eq!(
        app.shortcut_editor.as_ref().unwrap().draft.resolve(undo, None),
        Some(Command::Undo)
    );
    action(&mut app, &ctx, "되돌리기");
    assert!(app.shortcut_editor.as_ref().unwrap().draft == conflict);
    action(&mut app, &ctx, "취소");
    assert!(app.keymap == before);
}

mod compact;

#[test]
fn brush_editor_search_conflicts_cancel_and_persistent_assignment() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut lookup = ShortcutEditor::new(&app.keymap);
    for alias in ["둥근펜", "ROUND PEN", "Star decoration", "별장식"] {
        lookup.query = alias.into();
        let expected = if alias == "별장식" || alias.starts_with("Star") {
            14
        } else {
            0
        };
        assert_eq!(
            lookup.filtered_commands(),
            [Command::BrushPreset(expected)]
        );
    }
    app.tip_name = "작은 잉크 펜".into();
    app.save_current_preset();
    let index = app.presets.len() - 1;
    let command = Command::BrushPreset(index as u8);
    let chord = Chord::new(Key::F8, false, false, false);
    let undo = Chord::new(Key::Z, true, false, false);
    for save in [false, true] {
        app.open_tool_shortcut(command);
        let editor = app.shortcut_editor.as_mut().unwrap();
        assert_eq!(editor.filtered_commands(), [command]);
        assert!(editor.query.contains("작은 잉크 펜"));
        assert!(editor.draft.assign(command, None, undo, false).is_err());
        assert_eq!(editor.draft.resolve(undo, None), Some(Command::Undo));
        editor.draft.assign(command, None, chord, false).unwrap();
        editor.query = "작은잉크".into();
        assert_eq!(editor.filtered_commands(), [command]);
        action(&mut app, &ctx, if save { "적용 후 닫기" } else { "취소" });
        assert_eq!(app.keymap.resolve(chord, None), save.then_some(command));
    }
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.keymap.resolve(chord, None), Some(command));
    assert!(app.keymap.valid_presets(index + 1));
    assert!(!app.keymap.valid_presets(index));
    assert!(app.keymap.tooltip(command).contains("작은 잉크 펜"));
    assert!(app.keymap.tooltip(command).contains("F8"));
}

#[test]
fn direct_preset_commands_open_distinct_shortcut_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let saved = app.keymap.clone();
    for cmd in [Command::ShortcutPresets, Command::ToolKeyPresets] {
        app.execute_command(cmd, &ctx);
        app_frame(&mut app, &ctx, vec![]);
        let draft = app.shortcut_editor.as_ref().unwrap();
        assert_eq!(draft.exchange.is_some(), cmd == Command::ShortcutPresets);
        assert_eq!(draft.presets.is_some(), cmd == Command::ToolKeyPresets);
        assert!(draft.draft == saved && app.keymap == saved);
        assert!(
            app.command_disabled_reason(Command::PreferencePresets).is_some()
        );
        app.shortcut_editor = None;
    }
}
