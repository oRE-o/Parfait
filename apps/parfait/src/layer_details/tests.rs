use super::*;
use parfait_core::{BlendMode, Document, LayerMask, MaskCoverage};

fn fixture(directory: &std::path::Path) -> Parfait {
    let mut app = Parfait::open_legacy(directory.to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.documents.active_session.document.layers[1].opacity = 0.33333334;
    app.documents.active_session.document.layers[1].mask =
        Some(LayerMask { enabled: true, coverage: MaskCoverage::Uniform(128) });
    app
}

fn frame(app: &mut Parfait, context: &egui::Context, events: Vec<egui::Event>) {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            ui.add_enabled_ui(!app.dialog_open(), |ui| app.top_panel(ui));
            app.layer_details_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}

fn click(app: &mut Parfait, context: &egui::Context, name: &str) {
    click_id(app, context, egui::Id::new(name));
}

fn click_id(app: &mut Parfait, context: &egui::Context, id: egui::Id) {
    let target: egui::Rect = context.data(|data| data.get_temp(id)).unwrap();
    assert!(context.content_rect().contains_rect(target), "{target:?}");
    for pressed in [true, false] {
        frame(
            app,
            context,
            vec![
                egui::Event::PointerMoved(target.center()),
                egui::Event::PointerButton {
                    pos: target.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn draft_settings_apply_once_preserve_content_and_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    crate::theme::apply(&context);
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::LayerDetails, &context);
    assert!(app.dialog_open());
    for _ in 0..3 {
        frame(&mut app, &context, vec![]);
    }
    let dialog =
        app.documents.active_session.layer_ui.details.as_mut().unwrap();
    dialog.draft.name = "한글 이름".into();
    dialog.color_text = "#a01bE7".into();
    dialog.draft.reference = true;
    dialog.draft.draft = true;
    dialog.draft.locked = true;
    dialog.draft.alpha_locked = true;
    dialog.draft.opacity = 0.42;
    dialog.draft.blend_mode = BlendMode::Multiply;
    assert_eq!(app.documents.active_session.document, before);
    click(&mut app, &context, "layer_details_accept");
    assert!(!app.dialog_open());
    let layer = &app.documents.active_session.document.layers[1];
    assert_eq!(layer.name, "한글 이름");
    assert_eq!(
        app.documents.active_session.document.layer_color(layer.id),
        Some([160, 27, 231])
    );
    assert!(
        layer.reference && layer.draft && layer.locked && layer.alpha_locked
    );
    assert_eq!(layer.opacity, 0.42);
    assert_eq!(layer.blend_mode, BlendMode::Multiply);
    assert_eq!(layer.mask, before.layers[1].mask);
    assert!(Arc::ptr_eq(&layer.pixels, &before.layers[1].pixels));
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(!app.documents.active_session.history.can_undo());
    app.redo();
    let path = directory.path().join("settings.parfait");
    app.save_project_to(path.clone()).unwrap();
    app.open_project_from(path).unwrap();
    assert!(
        app.documents.active_session.document.layers[1].reference
            && app.documents.active_session.document.layers[1].draft
    );
    let after = &app.documents.active_session.document;
    assert_eq!(after.layer_color(after.layers[1].id), Some([160, 27, 231]));
    assert_eq!(after.layers[1].mask, before.layers[1].mask);
    assert_eq!(after.layers[1].pixels, before.layers[1].pixels);
    assert!(!app.project_is_modified());
}

#[test]
fn unchanged_confirmation_and_cancel_preserve_redo_and_fractional_opacity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    crate::theme::apply(&context);
    app.edit(|document| document.layers[1].visible = false);
    app.undo();
    let before = app.documents.active_session.document.clone();
    for accept in [true, false] {
        app.open_layer_details();
        for _ in 0..3 {
            frame(&mut app, &context, vec![]);
        }
        if !accept {
            app.documents
                .active_session
                .layer_ui
                .details
                .as_mut()
                .unwrap()
                .draft
                .name = "discarded".into();
        }
        click(
            &mut app,
            &context,
            if accept {
                "layer_details_accept"
            } else {
                "layer_details_cancel"
            },
        );
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.history.can_redo());
    }
}

#[test]
fn escape_ime_and_stale_target_do_not_apply_drafts() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    crate::theme::apply(&context);
    let before = app.documents.active_session.document.clone();
    app.open_layer_details();
    frame(&mut app, &context, vec![]);
    frame(
        &mut app,
        &context,
        vec![
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "가".into(),
                active_range_chars: None,
            }),
            key(egui::Key::Enter),
        ],
    );
    assert!(app.documents.active_session.layer_ui.details.is_some());
    frame(
        &mut app,
        &context,
        vec![
            egui::Event::Ime(egui::ImeEvent::Commit("가".into())),
            key(egui::Key::Enter),
        ],
    );
    assert!(app.documents.active_session.layer_ui.details.is_some());
    frame(&mut app, &context, vec![key(egui::Key::Escape)]);
    assert!(app.documents.active_session.layer_ui.details.is_none());
    assert_eq!(app.documents.active_session.document, before);
    app.open_layer_details();
    app.documents.active_session.document.touch();
    frame(&mut app, &context, vec![]);
    assert!(app.documents.active_session.layer_ui.details.is_none());
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn invalid_names_and_minimum_size_keep_actions_visible() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    crate::theme::apply(&context);
    app.open_layer_details();
    for name in ["", " \t", "invalid\nname"] {
        app.documents
            .active_session
            .layer_ui
            .details
            .as_mut()
            .unwrap()
            .draft
            .name = name.into();
        assert!(
            app.documents
                .active_session
                .layer_ui
                .details
                .as_ref()
                .unwrap()
                .error()
                .is_some()
        );
        for _ in 0..3 {
            frame(&mut app, &context, vec![]);
        }
        click(&mut app, &context, "layer_details_accept");
        assert!(app.documents.active_session.layer_ui.details.is_some());
    }
    app.documents
        .active_session
        .layer_ui
        .details
        .as_mut()
        .unwrap()
        .draft
        .name = "정상 이름".into();
    for opacity in [f32::NAN, f32::INFINITY, -0.1, 1.1] {
        app.documents
            .active_session
            .layer_ui
            .details
            .as_mut()
            .unwrap()
            .draft
            .opacity = opacity;
        assert!(
            app.documents
                .active_session
                .layer_ui
                .details
                .as_ref()
                .unwrap()
                .error()
                .is_some()
        );
    }
    app.documents
        .active_session
        .layer_ui
        .details
        .as_mut()
        .unwrap()
        .draft
        .opacity = 0.5;
    app.documents
        .active_session
        .layer_ui
        .details
        .as_mut()
        .unwrap()
        .max_name_bytes = 1;
    assert!(
        app.documents
            .active_session
            .layer_ui
            .details
            .as_ref()
            .unwrap()
            .error()
            .is_some()
    );
    let modal: egui::Rect = context
        .data(|data| data.get_temp(egui::Id::new("layer_details_bounds")))
        .unwrap();
    let accept: egui::Rect = context
        .data(|data| data.get_temp(egui::Id::new("layer_details_accept")))
        .unwrap();
    assert!(modal.contains_rect(accept));
    assert!(
        modal.left() >= 0.
            && modal.right() <= 960.
            && modal.top() >= 0.
            && modal.bottom() <= 640.
    );
}

#[test]
fn flags_are_independent_of_locks_and_recovery_does_not_clear_file_marker() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    app.documents.active_session.document.layers[1].locked = true;
    app.save_project_to(directory.path().join("flags.parfait")).unwrap();
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::LayerReference, &context);
    app.execute_command(Command::LayerDraft, &context);
    assert!(
        app.documents.active_session.document.layers[1].reference
            && app.documents.active_session.document.layers[1].draft
    );
    assert!(app.project_is_modified());
    app.documents.active_session.recovery.saved =
        app.documents.active_session.document.revision;
    assert!(app.project_is_modified());
    app.undo();
    app.undo();
    assert!(!app.project_is_modified());
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn selected_set_flags_use_active_value_and_one_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    let context = egui::Context::default();
    app.documents.active_session.document.layers[0].draft = true;
    app.set_layer_selection(3, 1);
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::LayerDraft, &context);
    assert!(
        app.documents
            .active_session
            .document
            .layers
            .iter()
            .all(|layer| layer.draft)
    );
    assert!(app.documents.active_session.document.layers[0].locked);
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(!app.documents.active_session.history.can_undo());
    app.set_layer_selection(3, 1);
    app.execute_command(Command::LayerReference, &context);
    assert!(
        app.documents
            .active_session
            .document
            .layers
            .iter()
            .all(|layer| layer.reference)
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn previous_keymap_ownership_survives_and_new_layer_keys_reopen() {
    use crate::shortcuts::Chord;
    let directory = tempfile::tempdir().unwrap();
    let mut app = fixture(directory.path());
    app.keymap
        .assign(
            Command::LayerLock,
            None,
            Chord::new(egui::Key::F6, false, false, false),
            false,
        )
        .unwrap();
    app.persist_preferences(true);
    let mut legacy: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    legacy["version"] = 18.into();
    let expected = app.keymap.clone();
    parfait_storage::save_preferences(
        &directory.path().join("preferences.sqlite"),
        &legacy.to_string(),
    )
    .unwrap();
    drop(app);
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.keymap == expected);
    assert_eq!(app.keymap.hint(Command::LayerLock), "F6");
    for (command, key) in [
        (Command::LayerReference, egui::Key::F7),
        (Command::LayerDraft, egui::Key::F8),
        (Command::LayerDetails, egui::Key::F9),
    ] {
        assert!(app.keymap.hint(command).is_empty());
        app.keymap
            .assign(command, None, Chord::new(key, false, false, false), false)
            .unwrap();
    }
    app.persist_preferences(true);
    assert_eq!(
        app.preferences_saved.as_ref().unwrap().version,
        crate::preferences::VERSION
    );
    drop(app);
    let app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    assert_eq!(app.keymap.hint(Command::LayerReference), "F7");
    assert_eq!(app.keymap.hint(Command::LayerDraft), "F8");
    assert_eq!(app.keymap.hint(Command::LayerDetails), "F9");
}

#[test]
fn label_hex_restore_cancel_and_shortcut_apply_preserve_pixels_and_redo() {
    use egui::{Event, Id, Key, Modifiers};
    let dir = tempfile::tempdir().unwrap();
    let mut app = fixture(dir.path());
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for query in [
        "레이어 속성",
        "Layer Properties",
        "레이어 구분 색상",
        "Blending options",
    ] {
        assert!(
            crate::shortcuts::CommandQuery::new(query)
                .matches(Command::LayerDetails, &app.keymap),
            "{query}"
        );
    }
    let doc = &mut app.documents.active_session.document;
    let id = doc.layers[1].id;
    doc.set_layer_color(id, Some([2, 3, 4]));
    doc.group_layers_in_folder(2, "얼굴".into()).unwrap();
    doc.active = 1;
    app.edit(|d| d.layers[1].visible = false);
    app.undo();
    let before = app.documents.active_session.document.clone();
    let open = |app: &mut Parfait| {
        app.open_layer_details();
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
    };
    let command = |app: &mut Parfait, k| {
        let mut event = key(k);
        if let Event::Key { modifiers, .. } = &mut event {
            *modifiers = Modifiers::COMMAND;
        }
        frame(app, &ctx, vec![event.clone()]);
        if let Event::Key { pressed, .. } = &mut event {
            *pressed = false;
        }
        frame(app, &ctx, vec![event]);
    };
    let replace = |app: &mut Parfait, value: &str| {
        click(app, &ctx, "details_hex");
        command(app, Key::A);
        frame(app, &ctx, vec![Event::Text(value.into())]);
        frame(app, &ctx, vec![]);
    };
    open(&mut app);
    let state = app.documents.active_session.layer_ui.details.as_ref().unwrap();
    assert_eq!(state.identity.2, "얼굴");
    assert_eq!(state.color_text, "#020304");
    click(&mut app, &ctx, "details_picker");
    frame(&mut app, &ctx, vec![]);
    assert!(egui::Popup::is_any_open(&ctx));
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    frame(&mut app, &ctx, vec![]);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.dialog_open());
    replace(&mut app, "#ABCDEF0");
    assert!(
        app.documents
            .active_session
            .layer_ui
            .details
            .as_ref()
            .unwrap()
            .error()
            .is_some()
    );
    replace(&mut app, "#ZZ00");
    assert!(
        app.documents
            .active_session
            .layer_ui
            .details
            .as_ref()
            .unwrap()
            .error()
            .is_some()
    );
    command(&mut app, Key::Enter);
    click(&mut app, &ctx, "layer_details_accept");
    assert!(app.dialog_open());
    click_id(&mut app, &ctx, Id::new(("details_swatch", "빨강")));
    let draft = app.documents.active_session.layer_ui.details.as_mut().unwrap();
    assert_eq!(draft.color_text, "#D86060");
    draft.draft.opacity = 0.5;
    draft.draft.name = "변경".into();
    draft.draft.locked = true;
    click(&mut app, &ctx, "layer_details_restore");
    frame(&mut app, &ctx, vec![]);
    let draft = app.documents.active_session.layer_ui.details.as_ref().unwrap();
    assert_eq!(draft.color_text, "#020304");
    assert_eq!(draft.draft, before.layers[1]);
    click_id(&mut app, &ctx, Id::new(("details_swatch", "없음")));
    assert_eq!(
        app.documents
            .active_session
            .layer_ui
            .details
            .as_ref()
            .unwrap()
            .color_text,
        ""
    );
    click(&mut app, &ctx, "layer_details_cancel");
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.active_session.history.can_redo());
    open(&mut app);
    replace(&mut app, "#Aa77f1");
    command(&mut app, Key::Enter);
    assert!(!app.dialog_open());
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layer_color(id), Some([170, 119, 241]));
    assert_eq!(doc.layers, before.layers);
    assert_eq!(doc.composite(), before.composite());
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn adding_or_removing_the_last_color_changes_exact_name_budget() {
    let mut doc = Document::new(4, 4);
    let id = doc.layers[1].id;
    let len = doc.layers[1].name.len();
    let original = parfait_storage::snapshot_size(&doc).unwrap();
    doc.set_layer_color(id, Some([0; 3]));
    let labeled = parfait_storage::snapshot_size(&doc).unwrap();
    assert_eq!(name_budget(&doc, 1, labeled), len);
    assert_eq!(name_budget(&doc, 1, labeled - 1), len - 1);
    assert!(name_budget(&doc, 1, original) < len);
    doc.set_layer_color(id, None);
    assert_eq!(name_budget(&doc, 1, original), len);
    assert!(name_budget(&doc, 1, labeled) > len);
}

#[test]
fn large_type_keeps_color_controls_and_footer_in_the_viewport() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = fixture(dir.path());
    app.options.font_size = 24.;
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.apply_font_options(&ctx).unwrap();
    app.open_layer_details();
    for size in
        [egui::vec2(960., 512.), egui::vec2(410., 520.), egui::vec2(960., 640.)]
    {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        for _ in 0..5 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.layer_details_ui(ui.ctx()),
            )
            .textures_delta
            .clear();
        }
        let r = |id| ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
        let modal = r(egui::Id::new("layer_details_bounds"));
        assert!(screen.contains_rect(modal), "{screen:?} {modal:?}");
        let mut right = modal.right();
        for name in [
            "layer_details_cancel",
            "layer_details_accept",
            "layer_details_restore",
        ] {
            let rect = r(egui::Id::new(name));
            assert!(
                modal.contains_rect(rect) && rect.right() <= right,
                "{name} {rect:?}"
            );
            right = rect.left();
        }
        for name in ["layer_details_name", "layer_details_blend", "details_hex"]
        {
            let rect = r(egui::Id::new(name));
            assert!(modal.contains_rect(rect), "{name} {rect:?} {modal:?}");
        }
        let mut x = modal.left();
        for (name, _) in crate::layer_controls::LAYER_COLORS {
            let rect = r(egui::Id::new(("details_swatch", name)));
            assert!(
                modal.contains_rect(rect)
                    && rect.left() >= x
                    && rect.width() >= 20.,
                "{name} {rect:?}"
            );
            x = rect.right();
        }
    }
}
