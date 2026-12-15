use super::*;
use parfait_core::Document;
#[derive(Debug)]
struct TestDrop(PathBuf);
impl egui::DroppedFile for TestDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("File contents must be decoded by the bounded worker, not the UI"
            .into())
    }
}
fn app() -> (tempfile::TempDir, Parfait) {
    let directory = tempfile::tempdir().unwrap();
    let app = Parfait::open(directory.path().join("profile")).unwrap();
    (directory, app)
}
fn image(path: &Path, format: image::ImageFormat) {
    image::save_buffer_with_format(
        path,
        &[24, 72, 128, 255].repeat(6),
        2,
        3,
        image::ColorType::Rgba8,
        format,
    )
    .unwrap();
}
fn drain(app: &mut Parfait, ctx: &egui::Context) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !app.file_opens.pending.is_empty()
        || !app.tabs.pending.is_empty()
        || app.image_import.reserved_bytes() != 0
    {
        app.poll_project_opens();
        app.poll_image_import();
        app.poll_artwork_opens(ctx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(
            !(app.image_import.reserved_bytes() != 0
                && app.tabs.in_flight.is_some())
        );
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
}
#[test]
fn mixed_open_submission_uses_serial_readers_and_preserves_sources_and_existing_canvas()
 {
    let (directory, mut app) = app();
    let owner = app.documents.active_id().unwrap();
    let before = app.documents.active_session.document.clone();
    let project = directory.path().join("그림.parfait");
    let mut source = Document::new(6, 4);
    source.name = "작업 파일".into();
    parfait_storage::Store::open(&project).unwrap().save(&source).unwrap();
    let png = directory.path().join("투명.PNG");
    image(&png, image::ImageFormat::Png);
    let jpeg = directory.path().join("사진.jpeg");
    image::save_buffer_with_format(
        &jpeg,
        &[30, 60, 90].repeat(6),
        2,
        3,
        image::ColorType::Rgb8,
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    let paths = vec![project.clone(), png, jpeg];
    let files: Vec<_> =
        paths.iter().map(|p| std::fs::read(p).unwrap()).collect();
    app.queue_artwork_files(paths.clone()).unwrap();
    let ctx = egui::Context::default();
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), 4);
    assert!(
        app.documents.get(owner).unwrap().document.same_edit_state(&before)
    );
    let imported: Vec<_> = app
        .documents
        .sessions()
        .filter(|s| s.key.document_id != owner)
        .collect();
    assert_eq!(imported.iter().filter(|s| s.project.is_some()).count(), 1);
    assert!(imported.iter().any(|s| s.document.name == "투명"
        && s.project.is_none()
        && s.document.layers[1].pixels[..4] == [24, 72, 128, 255]));
    for (path, bytes) in paths.iter().zip(files) {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
    // Reopening the native source focuses its existing tab without a duplicate.
    app.queue_artwork_files(vec![project]).unwrap();
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), 4);
    assert_eq!(app.documents.active_session.document.name, "작업 파일");
}
#[test]
fn dropped_files_validate_together_respect_dialogs_and_bound_memory_without_discarding_redo()
 {
    let (directory, mut app) = app();
    let path = directory.path().join("image.png");
    image(&path, image::ImageFormat::Png);
    let ctx = egui::Context::default();
    let drop = |app: &mut Parfait, paths: Vec<PathBuf>| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                dropped_files: paths
                    .into_iter()
                    .map(|path| {
                        std::sync::Arc::new(TestDrop(path))
                            as egui::DroppedFileHandle
                    })
                    .collect(),
                ..Default::default()
            },
            |ui| app.file_drop_input(ui.ctx()),
        );
        output.textures_delta.clear();
    };
    drop(
        &mut app,
        vec![path.clone(), directory.path().join("unsupported.psd")],
    );
    assert!(app.file_opens.pending.is_empty());
    assert!(app.notice.as_ref().unwrap().contains("PNG"));
    app.request_new_drawing();
    drop(&mut app, vec![path.clone()]);
    assert!(app.new_drawing.is_some());
    assert!(app.file_opens.pending.is_empty());
    app.new_drawing = None;
    assert!(app.queue_artwork_files(vec![path.clone(); 9]).is_err());
    app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    let count = app.documents.tab_order.len();
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 1;
    drop(&mut app, vec![path]);
    app.poll_artwork_opens(&ctx);
    assert!(app.error.is_some());
    assert!(app.file_opens.pending.is_empty());
    assert_eq!(app.documents.tab_order.len(), count);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.documents.retained_limit = limit;
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.5);
}
#[test]
fn cancelling_the_current_image_also_cancels_remaining_open_requests() {
    let (directory, mut app) = app();
    let a = directory.path().join("a.png");
    let b = directory.path().join("b.png");
    image(&a, image::ImageFormat::Png);
    image(&b, image::ImageFormat::Png);
    let before = app.documents.active_session.document.clone();
    let count = app.documents.tab_order.len();
    let ctx = egui::Context::default();
    app.queue_artwork_files(vec![a, b]).unwrap();
    app.poll_artwork_opens(&ctx);
    assert_eq!(app.file_opens.pending.len(), 1);
    // Register the modal before sending Escape, as in a displayed native frame.
    for events in [
        vec![],
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    ] {
        let mut output = ctx
            .run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                app.image_import_ui(ui.ctx())
            });
        output.textures_delta.clear();
    }
    assert!(app.file_opens.pending.is_empty());
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), count);
    assert!(app.documents.active_session.document.same_edit_state(&before));
}
