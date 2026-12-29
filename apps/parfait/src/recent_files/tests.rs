use super::*;
use parfait_core::Document;
fn drain(app: &mut Parfait) {
    let ctx = egui::Context::default();
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !app.tabs.pending.is_empty() || app.image_import.reserved_bytes() != 0
    {
        app.poll_project_opens();
        app.poll_image_import();
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    app.poll_artwork_opens(&ctx);
}
#[test]
fn successful_open_and_save_record_local_history_that_restarts_and_reopens_without_source_changes()
 {
    let directory = tempfile::tempdir().unwrap();
    let profile = directory.path().join("profile");
    let mut app = Parfait::open(profile.clone()).unwrap();
    let original = app.documents.active_session.document.clone();
    let source = directory.path().join("작업.parfait");
    let mut document = Document::new(3, 2);
    document.name = "작업".into();
    parfait_storage::Store::open(&source).unwrap().save(&document).unwrap();
    let before = std::fs::read(&source).unwrap();
    app.open_project_from(source.clone()).unwrap();
    drain(&mut app);
    assert_eq!(app.recent_files.entries.len(), 1);
    app.open_project_from(source.clone()).unwrap();
    assert_eq!(app.recent_files.entries.len(), 1);
    let bad = directory.path().join("bad.png");
    std::fs::write(&bad, b"invalid").unwrap();
    app.queue_image_import(bad, false).unwrap();
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.image_import.reserved_bytes() != 0 {
        app.poll_image_import();
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(app.error.take().is_some());
    assert_eq!(app.recent_files.entries.len(), 1);
    let saved = directory.path().join("다른 이름.parfait");
    app.save_project_to(saved.clone()).unwrap();
    assert_eq!(
        app.recent_files.entries[0].path.decode().unwrap(),
        saved.canonicalize().unwrap()
    );
    assert_eq!(app.recent_files.entries.len(), 2);
    assert_eq!(std::fs::read(&source).unwrap(), before);
    assert!(
        app.documents.sessions().any(|s| s.document.same_edit_state(&original))
    );
    // A decoded image may have no extension (e.g. an alias target). Its saved
    // format hint must allow reopening it through Recent rather than guessing
    // from a changed path extension.
    let image_path = directory.path().join("한글");
    image::save_buffer_with_format(
        &image_path,
        &[2, 4, 8, 16],
        1,
        1,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .unwrap();
    let image_bytes = std::fs::read(&image_path).unwrap();
    app.queue_image_import(image_path.clone(), false).unwrap();
    drain(&mut app);
    assert_eq!(app.recent_files.entries[0].kind, Kind::Image);
    app.persist_preferences(true);
    eframe::App::on_exit(&mut app, None);
    drop(app);
    let mut app = Parfait::open(profile).unwrap();
    assert_eq!(app.recent_files.entries.len(), 3);
    let entry = app.recent_files.entries[0].clone();
    app.queue_recent_file(entry.path.decode().unwrap(), entry.kind).unwrap();
    app.poll_artwork_opens(&egui::Context::default());
    drain(&mut app);
    assert_eq!(app.recent_files.entries.len(), 3);
    assert_eq!(app.documents.active_session.title(), "한글");
    assert_eq!(
        app.documents.active_session.document.layers[1].pixels.as_slice(),
        &[2, 4, 8, 16]
    );
    assert_eq!(std::fs::read(&image_path).unwrap(), image_bytes);
    let entry = app.recent_files.entries[1].clone();
    app.queue_recent_file(entry.path.decode().unwrap(), entry.kind).unwrap();
    app.poll_artwork_opens(&egui::Context::default());
    drain(&mut app);
    assert_eq!(
        app.documents.active_session.project.as_ref(),
        Some(&saved.canonicalize().unwrap())
    );
    std::fs::remove_file(&source).unwrap();
    let owner = app.documents.active_key();
    assert!(app.queue_recent_file(source, Kind::Project).is_err());
    assert_eq!(app.documents.active_key(), owner);
    app.clear_recent_files();
    assert!(app.recent_files.entries.is_empty());
    app.persist_preferences(true);
    drop(app);
    assert!(
        Parfait::open(directory.path().join("profile"))
            .unwrap()
            .recent_files
            .entries
            .is_empty()
    );
}
#[test]
fn history_is_bounded_and_disabled_and_normalized_labels_leave_native_paths_and_document_bytes_intact()
 {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(directory.path().join("profile")).unwrap();
    for i in 0..25 {
        app.remember_file(
            &directory.path().join(format!("{i}.parfait")),
            Kind::Project,
        );
    }
    assert_eq!(app.recent_files.entries.len(), LIMIT);
    app.options.remember_recent_files = false;
    app.remember_file(&directory.path().join("private.parfait"), Kind::Project);
    assert_eq!(app.recent_files.entries.len(), LIMIT);
    let text = "한글";
    let path = directory.path().join(format!("{text}.png"));
    app.options.remember_recent_files = true;
    app.remember_file(&path, Kind::Image);
    assert_eq!(
        app.recent_files.entries[0].path.decode().unwrap(),
        crate::project_paths::resolved(&path).unwrap()
    );
    app.documents.active_session.document.name = text.into();
    let before = app.documents.active_session.document.clone();
    assert_eq!(app.documents.active_session.title(), "한글");
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(crate::ui_text::display_name(text), "한글");
}

#[test]
fn empty_workspace_opens_by_kind_and_removes_one_entry_without_touching_the_source()
 {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open(profile.clone()).unwrap();
    let path = dir.path().join("그림.parfait");
    parfait_storage::Store::open(&path)
        .unwrap()
        .save(&Document::new(7, 9))
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    app.remember_file(&path, Kind::Project);
    app.remember_file(&dir.path().join("두 번째.psd"), Kind::Psd);
    app.remember_file(&dir.path().join("첫 번째.png"), Kind::Image);
    assert!(app.close_document_tab(app.documents.active_id().unwrap()));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(530., 480.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        out.textures_delta.clear();
    };
    let click = |app: &mut Parfait, key: &str, index: usize| {
        for _ in 0..3 {
            frame(app, vec![]);
        }
        let r = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new((key, index))))
            .unwrap();
        assert!(ctx.content_rect().contains_rect(r));
        let pos = r.center();
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    click(&mut app, "forget_file", 1);
    assert_eq!(app.recent_files.entries.len(), 2);
    assert_eq!(app.recent_files.entries[0].kind, Kind::Image);
    assert_eq!(app.recent_files.entries[1].kind, Kind::Project);
    assert!(app.documents.is_empty());
    click(&mut app, "recent_file", 1);
    frame(&mut app, vec![]);
    drain(&mut app);
    assert_eq!(app.documents.active_session.document.width, 7);
    app.remove_recent(Some(0));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    eframe::App::on_exit(&mut app, None);
    drop(app);
    let mut restored = Parfait::open(profile.clone()).unwrap();
    assert_eq!(restored.recent_files.entries.len(), 1);
    assert_eq!(restored.recent_files.entries[0].kind, Kind::Image);
    let history = restored.recent_files.clone();
    let prefs = profile.join("preferences.sqlite");
    std::fs::rename(&prefs, profile.join("previous")).unwrap();
    std::fs::create_dir(&prefs).unwrap();
    restored.remove_recent(Some(0));
    assert!(restored.error.is_some());
    assert_eq!(restored.recent_files, history);
}

#[test]
fn recent_search_filters_stored_kinds_and_opens_only_the_chosen_result() {
    use egui::{Event, Id, Key, Modifiers};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let path = dir.path().join("한글 02.parfait");
    parfait_storage::Store::open(&path)
        .unwrap()
        .save(&Document::new(7, 9))
        .unwrap();
    app.remember_file(&path, Kind::Project);
    app.remember_file(&dir.path().join("한글 01.parfait"), Kind::Project);
    app.remember_file(&dir.path().join("한글 그림"), Kind::Psd);
    assert!(app.close_document_tab(app.documents.active_id().unwrap()));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        out.textures_delta.clear();
    };
    let rows = || {
        ctx.data(|d| d.get_temp::<Vec<usize>>(Id::new("recent_results")))
            .unwrap()
    };
    let press = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if key == Key::F {
            Modifiers::COMMAND
        } else {
            Modifiers::NONE
        },
    };
    let click = |app: &mut Parfait, filter: &str| {
        let r = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(Id::new(("recent_filter", filter)))
            })
            .unwrap();
        assert!(ctx.content_rect().contains_rect(r));
        let pos = r.center();
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        frame(app, vec![]);
    };
    for _ in 0..4 {
        frame(&mut app, vec![]);
    }
    click(&mut app, "PSD");
    assert_eq!(rows(), [0]);
    click(&mut app, "Parfait");
    assert_eq!(rows(), [1, 2]);
    frame(&mut app, vec![press(Key::F)]);
    frame(
        &mut app,
        vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "한".into(),
                active_range_chars: None,
            }),
            press(Key::Enter),
        ],
    );
    assert!(!app.file_opens.waiting() && app.error.is_none());
    frame(&mut app, vec![Event::Ime(egui::ImeEvent::Commit("한글".into()))]);
    frame(&mut app, vec![]);
    assert_eq!(rows(), [1, 2]);
    let mut release = press(Key::Enter);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    frame(&mut app, vec![release, press(Key::ArrowDown)]);
    frame(&mut app, vec![press(Key::Enter)]);
    assert!(app.file_opens.waiting(), "{:?}", app.error);
    frame(&mut app, vec![]);
    drain(&mut app);
    assert_eq!(app.documents.active_session.document.width, 7);
}
