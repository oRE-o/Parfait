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
