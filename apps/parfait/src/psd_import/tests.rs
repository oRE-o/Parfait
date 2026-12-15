use super::*;
use parfait_core::{LayerMask, MaskCoverage};
fn fixture(path: &std::path::Path) -> Document {
    let mut doc = Document::new(5, 4);
    doc.name = "PSD 원본".into();
    doc.layers[1].name = "한글 🖌".into();
    doc.layers[1].pixels = Arc::new([40, 80, 120, 160].repeat(20));
    // Use a PSD-representable opacity byte so recovery comparisons remain exact.
    doc.layers[1].opacity = 191. / 255.;
    doc.layers[1].mask = Some(LayerMask {
        enabled: true,
        coverage: MaskCoverage::Dense(Arc::new(
            [64, 128, 255, 255, 255].repeat(4),
        )),
    });
    psd::write(
        &doc,
        &mut File::create(path).unwrap(),
        psd::Options::default(),
        || false,
    )
    .unwrap();
    doc
}
fn drain(app: &mut Parfait) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while app.psd_import.job.is_some() {
        app.poll_psd_import();
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
}
#[test]
fn reviewed_layered_psd_preserves_pixels_source_existing_redo_and_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open(profile.clone()).unwrap();
    let path = dir.path().join("한글.psd");
    let original = fixture(&path);
    let bytes = std::fs::read(&path).unwrap();
    let old = app.documents.active_id().unwrap();
    app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    app.queue_artwork_files(vec![path.clone()]).unwrap();
    app.poll_artwork_opens(&egui::Context::default());
    assert!(app.psd_import.dialog_open());
    assert!(app.flush_document_recovery(true).is_err());
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.documents.tab_order.len(), 1);
    let review = app.psd_import.review.as_ref().unwrap();
    assert!(review.layered);
    assert_eq!(
        review.imported.layered.as_ref().unwrap().composite(),
        original.composite()
    );
    app.accept_psd_import().unwrap();
    assert_eq!(app.psd_import.reserved_bytes(), 0);
    let id = app.documents.active_id().unwrap();
    assert_ne!(id, old);
    let session = app.documents.get(id).unwrap();
    assert!(session.project.is_none());
    assert!(session.modified());
    assert_eq!(session.document.name, "한글");
    assert_eq!(session.document.layers[1].name, "한글 🖌");
    assert_eq!(session.document.composite(), original.composite());
    assert!(app.documents.get(old).unwrap().document.same_edit_state(&before));
    app.activate_document(old, true);
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.5);
    app.flush_document_recovery(true).unwrap();
    drop(app);
    let app = Parfait::open(profile).unwrap();
    assert_eq!(
        app.documents.get(id).unwrap().document.composite(),
        original.composite()
    );
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn psd_cancel_error_and_admission_refusal_preserve_review_and_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let path = dir.path().join("test.psd");
    fixture(&path);
    let count = app.documents.tab_order.len();
    app.edit_named("Opacity", |d| d.layers[1].opacity = 0.3);
    app.undo();
    let before = app.documents.active_session.document.clone();
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 1;
    assert!(app.queue_psd_import(path.clone()).is_err());
    assert_eq!(app.psd_import.reserved_bytes(), 0);
    app.documents.retained_limit = limit;
    app.queue_psd_import(path.clone()).unwrap();
    app.psd_import.cancel();
    assert!(app.psd_import.reserved_bytes() > 0);
    drain(&mut app);
    assert!(app.psd_import.review.is_none());
    app.queue_psd_import(path.clone()).unwrap();
    drain(&mut app);
    app.documents.logical_limit = 1;
    assert!(app.accept_psd_import().is_err());
    assert!(app.psd_import.review.is_some());
    app.documents.logical_limit = 512 * 1024 * 1024;
    app.psd_import.review.as_mut().unwrap().layered = false;
    app.accept_psd_import().unwrap();
    assert_eq!(app.documents.active_session.document.layers.len(), 1);
    app.activate_document(app.documents.tab_order[0], true);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.3);
    assert_eq!(app.documents.tab_order.len(), count + 1);
    app.queue_artwork_files(vec![path.clone()]).unwrap();
    app.poll_artwork_opens(&egui::Context::default());
    drain(&mut app);
    let ctx = egui::Context::default();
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
                app.psd_import_ui(ui.ctx())
            });
        output.textures_delta.clear();
    }
    assert!(app.psd_import.review.is_none());
    assert_eq!(app.psd_import.reserved_bytes(), 0);
    assert_eq!(app.documents.tab_order.len(), count + 1);
    let broken = dir.path().join("broken.psd");
    std::fs::write(&broken, b"broken").unwrap();
    app.queue_psd_import(broken).unwrap();
    drain(&mut app);
    assert!(app.error.as_ref().unwrap().contains("PSD"));
    assert_eq!(app.documents.tab_order.len(), count + 1);
}
