use super::*;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    );
    out.textures_delta.clear();
}
fn click(app: &mut Parfait, ctx: &egui::Context, pos: egui::Pos2) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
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
}
fn rect(ctx: &egui::Context, name: &str) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(name))).unwrap()
}
fn drain(app: &mut Parfait, ctx: &egui::Context) {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        frame(app, ctx, vec![]);
        let draft = app.image_edit.dialog.as_ref().unwrap();
        if app.image_edit.local_job.is_none()
            && draft.local_preview.cached.as_ref().is_some_and(|(op, _)| {
                Some(op) == draft.local_operation(app).as_ref()
            })
        {
            break;
        }
        assert!(Instant::now() < end, "{:?}", draft.error);
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let mut doc = Document::new(128, 96);
    doc.layers[1].pixels = Arc::new(
        (0..128 * 96)
            .flat_map(|i| match i % 128 / 32 {
                0 | 3 => [200, 32, 32, 255],
                1 => [30, 40, 200, 255],
                _ => [32, 190, 32, 255],
            })
            .collect(),
    );
    // Selection operations remain usable on locked drawing layers.
    doc.layers[1].locked = true;
    app.documents.active_session.document = doc;
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    (dir, app, ctx)
}

#[test]
fn color_gamut_canvas_click_preview_cancel_apply_history_and_reopen_preserve_pixels()
 {
    let (dir, mut app, ctx) = setup();
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::SelectColorGamut, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(app.image_edit.local_job.is_none());
    assert!(
        app.image_edit.dialog.as_ref().unwrap().local_preview.cached.is_none()
    );
    let canvas = rect(&ctx, "canvas_rect");
    let point = app.documents.active_session.view.screen(
        egui::vec2(12.5, 12.5),
        canvas,
        egui::vec2(128., 96.),
    );
    let window = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "image_edit_window",
                Command::SelectColorGamut,
            )))
        })
        .unwrap();
    assert!(!window.contains(point), "{window:?} {point:?}");
    click(&mut app, &ctx, point);
    assert_eq!(
        app.image_edit.dialog.as_ref().unwrap().gamut.point,
        Some([12, 12])
    );
    drain(&mut app, &ctx);
    assert!(app.local_canvas_texture().is_some());
    let expected = app.local_preview_cached().unwrap().clone();
    for i in 0..128 * 96 {
        assert_eq!(
            expected.selection_value(i),
            if (i % 128 < 32) || (i % 128 >= 96) { 255 } else { 0 }
        );
    }
    assert!(app.documents.active_session.document.same_edit_state(&before));
    let cancel = rect(&ctx, "image_edit_cancel").center();
    click(&mut app, &ctx, cancel);
    assert!(app.image_edit.dialog.is_none());
    assert!(!app.documents.active_session.history.can_undo());
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.execute_command(Command::SelectColorGamut, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    click(&mut app, &ctx, point);
    app.image_edit.dialog.as_mut().unwrap().local_preview.enabled = false;
    drain(&mut app, &ctx);
    assert!(app.local_canvas_texture().is_none());
    // A separate calculation has equal coverage but its own Arc. Verify values
    // against the first result, then check that Confirm reuses this exact cache.
    let confirmed = app.local_preview_cached().unwrap().clone();
    assert_eq!(confirmed.selection, expected.selection);
    let expected = confirmed;
    let accept = rect(&ctx, "image_edit_accept").center();
    click(&mut app, &ctx, accept);
    assert!(app.image_edit.dialog.is_none());
    assert!(app.documents.active_session.document.same_edit_state(&expected));
    assert_eq!(app.documents.active_session.history.rows().count(), 2);
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert!(app.documents.active_session.document.same_edit_state(&expected));
    let mut store =
        parfait_storage::Store::open(&dir.path().join("gamut.parfait"))
            .unwrap();
    store.save(&app.documents.active_session.document).unwrap();
    let reopened = store.load().unwrap().unwrap().document;
    assert_eq!(reopened, app.documents.active_session.document);
    assert_eq!(reopened.composite(), before.composite());
    for (a, b) in reopened.layers.iter().zip(&before.layers) {
        assert_eq!(a, b);
    }
}

#[test]
fn color_gamut_tolerance_modes_and_reference_subtrees_are_exact_and_cancellable()
 {
    let (_dir, app, _) = setup();
    let mut source = Document::new(6, 1);
    source.layers[1].pixels = Arc::new(
        [
            [200, 30, 30, 255],
            [208, 30, 30, 255],
            [30, 30, 200, 255],
            [200, 30, 30, 255],
            [10, 20, 30, 0],
            [200, 150, 80, 0],
        ]
        .concat(),
    );
    let original = source.clone();
    let mut options = ColorGamut::new(&app);
    options.source = 1;
    options.point = Some([0, 0]);
    options.tolerance = 0.;
    assert!(options.apply(&mut source, || false));
    assert_eq!(
        (0..6).map(|i| source.selection_value(i)).collect::<Vec<_>>(),
        [255, 0, 0, 255, 0, 0]
    );
    options.tolerance = 4.;
    assert!(options.apply(&mut source, || false));
    assert_eq!(source.selection_value(1), 255);
    options.mode = SelectionMode::Add;
    options.point = Some([2, 0]);
    assert!(options.apply(&mut source, || false));
    assert_eq!(
        (0..6).map(|i| source.selection_value(i)).collect::<Vec<_>>(),
        [255, 255, 255, 255, 0, 0]
    );
    options.mode = SelectionMode::Subtract;
    options.point = Some([0, 0]);
    assert!(options.apply(&mut source, || false));
    assert_eq!(
        (0..6).map(|i| source.selection_value(i)).collect::<Vec<_>>(),
        [0, 0, 255, 0, 0, 0]
    );
    let before = source.clone();
    assert!(!options.apply(&mut source, || true));
    assert_eq!(source, before);
    options.mode = SelectionMode::Replace;
    options.point = Some([4, 0]);
    options.tolerance = 0.;
    options.apply(&mut source, || false);
    assert_eq!(
        (0..6).map(|i| source.selection_value(i)).collect::<Vec<_>>(),
        [0, 0, 0, 0, 255, 255]
    );
    assert_eq!(source.layers, original.layers);

    source = original.clone();
    let folder = source.create_layer_folder("Colors".into()).unwrap();
    // Nest the painted layer under the folder without changing its pixels.
    source.layers[1].parent = Some(folder);
    assert!(source.validate());
    let folder_index = source.layer_index(folder).unwrap();
    let subtree = source.layer_subtree_mask(folder_index).unwrap();
    for sample in [SampleSource::Layers(subtree), SampleSource::Layers(1 << 1)]
    {
        let actual = source.region_at(0, 0, 0., false, sample).unwrap();
        let expected =
            original.region_at(0, 0, 0., false, SampleSource::Active).unwrap();
        for i in 0..6 {
            assert_eq!(actual.value(i), expected.value(i));
        }
    }
    source.layers[folder_index].reference = true;
    let referenced =
        source.region_at(0, 0, 0., false, SampleSource::Reference).unwrap();
    let selected = source
        .region_at(0, 0, 0., false, SampleSource::Layers(subtree))
        .unwrap();
    for i in 0..6 {
        assert_eq!(referenced.value(i), selected.value(i));
    }
    assert!(
        source.region_at(0, 0, 0., false, SampleSource::Layers(0)).is_none()
    );
    assert!(
        source
            .region_at(0, 0, 0., false, SampleSource::Layers(1 << 63))
            .is_none()
    );
    source.layers[folder_index].visible = false;
    let hidden = source
        .region_at(0, 0, 0., false, SampleSource::Layers(subtree))
        .unwrap();
    for i in 0..6 {
        assert_eq!(hidden.value(i), 255);
    }
}

#[test]
fn color_gamut_superseded_results_memory_refusal_and_stale_owner_preserve_redo()
{
    let (_dir, mut app, ctx) = setup();
    app.edit_named("Opacity", |doc| doc.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    app.execute_command(Command::SelectColorGamut, &ctx);
    app.image_edit.dialog.as_mut().unwrap().gamut.point = Some([12, 12]);
    frame(&mut app, &ctx, vec![]);
    assert!(app.image_edit.local_job.is_some());
    app.image_edit.dialog.as_mut().unwrap().gamut.point = Some([40, 12]);
    drain(&mut app, &ctx);
    let cached = app.local_preview_cached().unwrap();
    assert_eq!(cached.selection_value(12), 0);
    assert_eq!(cached.selection_value(40), 255);
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    // A revision change rejects even a completed exact preview.
    let draft = app.image_edit.dialog.take().unwrap();
    app.documents.active_session.document.touch();
    assert!(!app.apply_image_edit(&draft));
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert!(app.documents.active_session.history.can_redo());
    app.execute_command(Command::SelectColorGamut, &ctx);
    app.image_edit.dialog.as_mut().unwrap().gamut.point = Some([12, 12]);
    app.documents.retained_limit = 1;
    frame(&mut app, &ctx, vec![]);
    assert!(app.image_edit.local_job.is_none());
    assert!(
        app.image_edit
            .dialog
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .contains("메모리")
    );
    assert!(app.documents.active_session.history.can_redo());
    assert!(app.documents.active_session.document.same_edit_state(&before));
}
