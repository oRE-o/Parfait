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
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
        (0..20).map(|i| i * 12).collect(),
    ))));
    doc.save_selection_layer("저장 영역 🖌".into()).unwrap();
    doc.layers[doc.active].visible = false;
    doc.active = 1;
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
    let saved = &session.document.layers[2];
    assert_eq!(saved.name, "저장 영역 🖌");
    assert!(saved.kind == LayerKind::Selection && !saved.visible);
    assert_eq!(saved.mask, original.layers[2].mask);
    assert_eq!(session.document.active, 1);
    assert!(app.documents.get(old).unwrap().document.same_edit_state(&before));
    app.activate_document(old, true);
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.5);
    app.flush_document_recovery(true).unwrap();
    drop(app);
    let app = Parfait::open(profile).unwrap();
    let restored = &app.documents.get(id).unwrap().document;
    assert_eq!(restored.layers[2].mask, original.layers[2].mask);
    assert!(!restored.layers[2].visible && restored.selection.is_none());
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
    let merged = &app.documents.active_session.document;
    assert_eq!(merged.layers.len(), 2);
    assert_eq!(merged.active, 0);
    assert_eq!(saved_count(merged), 1);
    assert!(!merged.layers[1].visible);
    assert_eq!(merged.layers[1].name, "저장 영역 🖌");
    app.activate_document(app.documents.tab_order[0], true);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.3);
    assert_eq!(app.documents.tab_order.len(), count + 1);
    app.queue_artwork_files(vec![path.clone()]).unwrap();
    app.poll_artwork_opens(&egui::Context::default());
    drain(&mut app);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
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

#[test]
fn compact_review_switches_cached_previews_and_opens_only_the_selected_version()
{
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("그림.psd");
    fixture(&path);
    let before = std::fs::read(&path).unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    app.queue_psd_import(path.clone()).unwrap();
    drain(&mut app);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(410., 520.));
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.psd_import_ui(ui.ctx()),
        );
        out.textures_delta.clear();
    };
    let rect = |id| ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
    let click = |app: &mut Parfait, id| {
        for _ in 0..3 {
            frame(app, vec![]);
        }
        let r = rect(id);
        assert!(screen.contains_rect(r), "{id:?}: {r:?}");
        let pos = r.center();
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    click(&mut app, egui::Id::new(("psd_mode", false)));
    let review = app.psd_import.review.as_ref().unwrap();
    assert!(!review.layered);
    assert!(review.merged_preview.as_ref().unwrap().texture.is_some());
    assert!(review.layered_preview.as_ref().unwrap().texture.is_some());
    let expected = review.imported.merged.as_ref().unwrap().clone();
    let id = egui::Id::new("psd_preview_rect");
    let small = rect(id);
    click(
        &mut app,
        egui::Id::new(("flat_icon", "미리보기 확대 · Enlarge preview")),
    );
    frame(&mut app, vec![]);
    assert!(rect(id).height() > small.height());
    assert!(app.psd_import.review.as_ref().unwrap().large);
    click(&mut app, egui::Id::new(("action_button", "열기")));
    assert!(app.psd_import.review.is_none());
    assert_eq!(app.documents.active_session.document, expected);
    assert_eq!(std::fs::read(path).unwrap(), before);
}
