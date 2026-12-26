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
            outcome = editor.ui(ui.ctx(), &Keymap::default(), true);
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
