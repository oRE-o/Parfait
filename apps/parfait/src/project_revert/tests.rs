use super::*;
use parfait_core::{Document, LayerMask, MaskCoverage};
use parfait_storage::Store;
use std::sync::Arc;

fn fixture() -> (tempfile::TempDir, Parfait, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    app.edit_named("Fixture", |d| *d = Document::new(8, 8));
    let path = dir.path().join("original.parfait");
    app.save_project_to(path.clone()).unwrap();
    app.wait_source_saves().unwrap();
    let path = app.documents.active_session.project.clone().unwrap();
    (dir, app, path)
}
fn assert_art(actual: &Document, expected: &Document) {
    let mut actual = actual.clone();
    actual.name.clone_from(&expected.name);
    actual.active = expected.active;
    actual.revision = expected.revision;
    actual.next_layer_id = expected.next_layer_id;
    assert_eq!(&actual, expected);
}
fn frame(app: &mut Parfait, ctx: &egui::Context, input: egui::RawInput) {
    let mut output = ctx.run_ui(input, |_ui| app.project_revert_ui(ctx));
    output.textures_delta.clear();
}
fn read(app: &mut Parfait) {
    app.request_project_revert();
    assert!(app.project_revert.prompt.is_some(), "{:?}", app.notice);
    app.start_project_revert().unwrap();
    let loaded = app.tabs.loader.as_ref().unwrap().wait();
    assert_ne!(loaded.thread, std::thread::current().id());
    assert!(app.project_revert.expects(loaded.id));
    app.project_revert.ready = Some(loaded);
}

#[test]
fn reload_reads_external_original_as_one_undo_and_recovers_without_writing_source()
 {
    let (dir, mut app, path) = fixture();
    app.edit_named("Unsaved", |d| {
        d.add_layer();
        d.layers[1].opacity = 0.25;
    });
    let owner = app.documents.active_key().unwrap();
    let before = app.documents.active_session.document.clone();
    let binding = app.documents.active_session.binding_epoch;
    let rows = app.documents.active_session.history.rows().count();
    let mut external = Document::new(6, 4);
    external.revision = before.revision + 10;
    external.layers[1].pixels = Arc::new([20, 40, 60, 255].repeat(24));
    external.layers[1].mask = Some(LayerMask {
        enabled: true,
        coverage: MaskCoverage::Dense(Arc::new(vec![128; 24])),
    });
    external.selection = Some(MaskCoverage::Dense(Arc::new(vec![192; 24])));
    Parfait::write_project_document(&external, &path).unwrap();
    let source = std::fs::read(&path).unwrap();
    read(&mut app);
    assert_eq!(app.documents.active_session.document, before);
    app.finish_project_revert();
    assert!(app.error.is_none(), "{:?}", app.error);
    let s = &app.documents.active_session;
    assert_art(&s.document, &external);
    assert_eq!(s.document.composite(), external.composite());
    assert_eq!(
        s.document.next_layer_id,
        before.next_layer_id.max(external.next_layer_id)
    );
    assert_eq!(s.document.name, before.name);
    assert_eq!(s.binding_epoch, binding + 1);
    assert!(!s.modified());
    assert_eq!(s.history.rows().count(), rows + 1);
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.project_is_modified());
    app.redo();
    assert_art(&app.documents.active_session.document, &external);
    assert!(!app.project_is_modified());
    assert_eq!(std::fs::read(&path).unwrap(), source);
    app.flush_document_recovery(true).unwrap();
    drop(app);
    let app = Parfait::open(dir.path().join("profile")).unwrap();
    let s = app.documents.get(owner.document_id).unwrap();
    assert_art(&s.document, &external);
    assert!(!s.modified());
    assert_eq!(s.project.as_ref(), Some(&path));
    assert_eq!(std::fs::read(&path).unwrap(), source);
}

#[test]
fn cancel_memory_failure_and_noop_preserve_document_history_and_future() {
    let (_dir, mut app, _path) = fixture();
    app.edit_named("Future", |d| d.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let rows = app.documents.active_session.history.rows().count();
    app.request_project_revert();
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 0;
    assert!(app.start_project_revert().is_err());
    assert!(app.project_revert.prompt.is_some());
    assert!(app.tabs.in_flight.is_none());
    app.documents.retained_limit = limit;
    app.cancel_project_revert();
    read(&mut app);
    app.cancel_project_revert();
    assert!(!app.project_revert.dialog_open());
    assert!(app.tabs.in_flight.is_some());
    assert!(app.project_revert.source().is_some());
    app.finish_project_revert();
    assert!(app.tabs.in_flight.is_none());
    assert!(app.project_revert.source().is_none());
    assert_eq!(app.documents.active_session.document, before);
    read(&mut app);
    app.finish_project_revert();
    assert!(app.error.is_none(), "{:?}", app.error);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert_eq!(app.documents.active_session.history.rows().count(), rows);
    assert!(app.documents.active_session.history.can_redo());
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.5);
}

#[test]
fn invalid_or_stale_results_do_not_replace_art_and_inactive_result_keeps_active_tab()
 {
    let (_dir, mut app, path) = fixture();
    app.edit_named("Unsaved", |d| d.layers[1].opacity = 0.5);
    read(&mut app);
    app.documents.active_session.binding_epoch += 1;
    let before = app.documents.active_session.document.clone();
    app.finish_project_revert();
    assert!(app.error.take().is_some());
    assert_eq!(app.documents.active_session.document, before);
    read(&mut app);
    app.project_revert.ready.as_mut().unwrap().fell_back = true;
    app.finish_project_revert();
    assert!(app.error.take().is_some());
    assert_eq!(app.documents.active_session.document, before);
    read(&mut app);
    let limit = app.documents.logical_limit;
    app.documents.logical_limit = 0;
    app.finish_project_revert();
    assert!(app.error.take().is_some());
    assert_eq!(app.documents.active_session.document, before);
    app.documents.logical_limit = limit;
    let owner = app.documents.active_key().unwrap();
    let b = app.new_document_tab(Document::new(3, 2)).unwrap();
    assert!(app.activate_document(owner.document_id, true));
    read(&mut app);
    // Simulate focus changing while I/O was pending; never retarget the result.
    app.documents.activate(b);
    let other = app.documents.active_session.document.clone();
    app.finish_project_revert();
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.documents.active_id(), Some(b));
    assert_eq!(app.documents.active_session.document, other);
    assert_eq!(
        app.documents.get_by_key(owner).unwrap().document.layers[1].opacity,
        1.
    );
    assert!(app.activate_document(owner.document_id, true));
    std::fs::write(&path, b"not a project").unwrap();
    let before = app.documents.active_session.document.clone();
    read(&mut app);
    app.finish_project_revert();
    assert!(app.error.is_some());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(std::fs::read(&path).unwrap(), b"not a project");
}

#[test]
fn escape_cancellation_wins_over_a_ready_result_in_the_same_frame() {
    let (_dir, mut app, path) = fixture();
    app.edit_named("Unsaved", |d| d.layers[1].opacity = 0.5);
    let before = app.documents.active_session.document.clone();
    read(&mut app);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, egui::RawInput::default());
    // First draw consumes a ready result, so read again and send Escape on its
    // modal's established layer rather than allowing it to reach the canvas.
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.request_project_revert();
    frame(&mut app, &ctx, egui::RawInput::default());
    app.start_project_revert().unwrap();
    app.project_revert.ready = Some(app.tabs.loader.as_ref().unwrap().wait());
    frame(
        &mut app,
        &ctx,
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        },
    );
    assert!(!app.project_revert.dialog_open());
    assert!(app.tabs.in_flight.is_none());
    assert!(app.tabs.input_barrier);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    assert!(Store::open_read_only(&path).unwrap().load().unwrap().is_some());
}

#[test]
fn compact_prompt_can_revert_or_cancel_without_changing_the_original() {
    let (_dir, mut app, path) = fixture();
    app.edit_named("Opacity", |doc| doc.layers[1].opacity = 0.32);
    let bytes = std::fs::read(&path).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(410., 520.));
    let draw = |app: &mut Parfait, events| {
        frame(
            app,
            &ctx,
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
        )
    };
    for choice in ["취소", "되돌리기"] {
        app.request_project_revert();
        for _ in 0..3 {
            draw(&mut app, vec![]);
        }
        let r = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "action_button",
                    choice,
                )))
            })
            .unwrap();
        assert!(screen.contains_rect(r), "{choice}: {r:?}");
        let pos = r.center();
        for pressed in [true, false] {
            draw(
                &mut app,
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
        assert!(app.project_revert.prompt.is_none());
        if choice == "취소" {
            assert!(app.project_revert.reading.is_none());
        }
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.32
        );
    }
    assert!(app.project_revert.reading.is_some());
    app.project_revert.ready = Some(app.tabs.loader.as_ref().unwrap().wait());
    draw(&mut app, vec![]);
    assert!(!app.project_is_modified());
    app.undo();
    assert_eq!(app.documents.active_session.document.layers[1].opacity, 0.32);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
