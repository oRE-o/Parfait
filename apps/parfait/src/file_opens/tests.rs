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
    let layout = directory.path().join("layout.PLAYOUT");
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
    drop(&mut app, vec![layout.clone(), path.clone()]);
    assert!(app.notice.as_deref().unwrap().contains("하나만"));
    assert!(!app.dialog_open() && app.file_opens.pending.is_empty());
    drop(&mut app, vec![layout.clone()]);
    assert!(app.layouts.dialog.is_some() && app.file_opens.pending.is_empty());
    drop(&mut app, vec![layout]);
    assert!(app.notice.as_deref().unwrap().contains("편집 창"));
    app.layouts.dialog = None;
    drop(
        &mut app,
        vec![path.clone(), directory.path().join("unsupported.svg")],
    );
    assert!(app.file_opens.pending.is_empty());
    assert!(app.notice.as_ref().unwrap().contains("PNG"));
    assert!(app.notice.as_ref().unwrap().contains("unsupported.svg"));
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

fn ui_frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    full_root: bool,
) -> String {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            if full_root { app.draw_ui(ui) } else { app.file_open_ui(ui.ctx()) }
        },
    );
    fn texts(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    texts(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut labels = String::new();
    for shape in &out.shapes {
        texts(&shape.shape, &mut labels);
    }
    out.textures_delta.clear();
    labels
}
fn button_click(
    app: &mut Parfait,
    ctx: &egui::Context,
    label: &str,
    full_root: bool,
) {
    let rect: egui::Rect = ctx
        .data(|d| d.get_temp(egui::Id::new(("action_button", label))))
        .unwrap();
    for pressed in [true, false] {
        ui_frame(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(rect.center()),
                egui::Event::PointerButton {
                    pos: rect.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            full_root,
        );
    }
}
#[test]
fn mixed_batch_failures_name_the_source_pause_and_explicitly_resume_or_cancel_without_losing_art()
 {
    for extension in ["parfait", "png", "psd"] {
        let (directory, mut app) = app();
        app.edit(|d| *d = Document::new(8, 8));
        app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
        app.undo();
        let original = app.documents.active_id().unwrap();
        let before = app.documents.active_session.document.clone();
        let state = app.documents.active_session.history.state_id();
        let first = directory.path().join("먼저 열린 그림.parfait");
        parfait_storage::Store::open(&first)
            .unwrap()
            .save(&Document::new(6, 4))
            .unwrap();
        let bad = directory.path().join(format!("실패한 파일.{extension}"));
        std::fs::write(&bad, b"deliberately invalid QA source").unwrap();
        let last = directory.path().join("다음 그림.png");
        image(&last, image::ImageFormat::Png);
        let paths = [first.clone(), bad.clone(), last.clone()];
        let bytes: Vec<_> =
            paths.iter().map(|p| std::fs::read(p).unwrap()).collect();
        app.queue_artwork_files(paths.to_vec()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while app.error.is_none() {
            app.poll_project_opens();
            app.poll_image_import();
            app.poll_psd_import();
            app.poll_artwork_opens(&ctx);
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(
            app.error.as_ref().unwrap().contains(&bad.display().to_string())
        );
        assert!(app.error.as_ref().unwrap().contains("나머지 1개"));
        assert!(app.file_opens.paused);
        assert_eq!(app.file_opens.pending.len(), 1);
        assert_eq!(app.documents.tab_order.len(), 2);
        assert_eq!(app.tabs.reserved_pixels(), 0);
        assert_eq!(app.image_import.reserved_bytes(), 0);
        assert_eq!(app.psd_import.reserved_bytes(), 0);
        assert_eq!(app.documents.get(original).unwrap().document, before);
        assert_eq!(
            app.documents.get(original).unwrap().history.state_id(),
            state
        );
        // Actual root order: acknowledging the error must not start the tail.
        ui_frame(&mut app, &ctx, vec![], true);
        ui_frame(&mut app, &ctx, vec![], true);
        button_click(&mut app, &ctx, "확인", true);
        assert!(app.error.is_none());
        for _ in 0..3 {
            ui_frame(&mut app, &ctx, vec![], true);
        }
        let labels = ui_frame(&mut app, &ctx, vec![], true);
        assert!(labels.contains("파일 열기 일시 중지"), "{labels}");
        assert!(labels.contains("다음 그림.png"));
        assert!(app.tabs.pending.is_empty());
        assert_eq!(app.documents.tab_order.len(), 2);
        let cancel = extension == "png";
        button_click(
            &mut app,
            &ctx,
            if cancel { "대기 취소" } else { "계속 열기" },
            true,
        );
        assert!(!app.file_opens.paused);
        drain(&mut app, &ctx);
        assert_eq!(app.documents.tab_order.len(), if cancel { 2 } else { 3 });
        assert!(app.activate_document(original, true));
        app.redo();
        assert_eq!(
            app.documents.active_session.document.layers[1].opacity,
            0.5
        );
        for (path, bytes) in paths.iter().zip(bytes) {
            assert_eq!(std::fs::read(path).unwrap(), bytes);
        }
    }
}
#[test]
fn waiting_cancel_keeps_the_current_reader_and_atomic_validation_keeps_the_existing_queue()
 {
    let (directory, mut app) = app();
    let first = directory.path().join("읽는 중.parfait");
    parfait_storage::Store::open(&first)
        .unwrap()
        .save(&Document::new(6, 4))
        .unwrap();
    let tail = directory.path().join("대기.png");
    image(&tail, image::ImageFormat::Png);
    let original = app.documents.active_id().unwrap();
    let before = app.documents.active_session.document.clone();
    let first_bytes = std::fs::read(&first).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.queue_artwork_files(vec![first.clone(), tail.clone()]).unwrap();
    app.poll_artwork_opens(&ctx);
    let reading = app.tabs.in_flight.unwrap();
    assert_eq!(app.tabs.reserved_pixels(), 512 * 1024 * 1024);
    let missing = directory.path().join("사라진 그림.png");
    let error = app
        .queue_artwork_files(vec![tail.clone(), missing.clone()])
        .unwrap_err();
    assert!(format!("{error:#}").contains(&missing.display().to_string()));
    assert_eq!(app.file_opens.pending.len(), 1);
    // Render this control before publishing the already-running reader. Its
    // result can be ready, but it still owns the same reservation until polled.
    for _ in 0..3 {
        ui_frame(&mut app, &ctx, vec![], false);
    }
    button_click(&mut app, &ctx, "대기 취소", false);
    assert!(app.file_opens.pending.is_empty());
    assert_eq!(app.tabs.in_flight, Some(reading));
    assert!(!app.tabs.pending[0].cancelled);
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), 2);
    assert_eq!(app.tabs.reserved_pixels(), 0);
    assert_eq!(app.documents.get(original).unwrap().document, before);
    assert_eq!(std::fs::read(first).unwrap(), first_bytes);
}

#[test]
fn raster_commands_and_narrow_drop_overlay_share_open_and_recent_routes() {
    use crate::shortcuts::{Command::*, CommandQuery};
    let (directory, mut app) = app();
    for (query, cmd) in [
        ("WebP 열기", OpenProject),
        ("open tif", OpenProject),
        ("BMP 가져오기", ImportImage),
        ("import tga", ImportImage),
        ("레이어로 가져오기", ImportImageLayer),
        ("Open as layer", ImportImageLayer),
        ("Place embedded", PlaceImageLayer),
        ("이미지 배치", PlaceImageLayer),
    ] {
        assert!(CommandQuery::new(query).matches(cmd, &app.keymap), "{query}");
    }
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = directory.path().join("작은 그림.WeBp");
    image(&path, image::ImageFormat::WebP);
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300., 360.));
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(screen),
            hovered_files: vec![egui::HoveredFile {
                path: Some(path.clone()),
                ..Default::default()
            }],
            ..Default::default()
        },
        |ui| app.file_open_ui(ui.ctx()),
    );
    let mut hint = false;
    for shape in &out.shapes {
        if let egui::Shape::Text(label) = &shape.shape
            && label.galley.text().contains("WebP")
        {
            hint = true;
            assert!(screen.contains_rect(label.visual_bounding_rect()));
        }
    }
    assert!(hint);
    out.textures_delta.clear();
    let mut out = ctx.run_ui(
        egui::RawInput {
            dropped_files: vec![std::sync::Arc::new(TestDrop(path.clone()))
                as egui::DroppedFileHandle],
            ..Default::default()
        },
        |ui| app.file_drop_input(ui.ctx()),
    );
    out.textures_delta.clear();
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), 2);
    assert_eq!(
        &app.documents.active_session.document.layers[1].pixels[..4],
        &[24, 72, 128, 255]
    );
    let recent = app.recent_files.clone();
    app.queue_recent_file(path, Kind::Image).unwrap();
    drain(&mut app, &ctx);
    assert_eq!(app.documents.tab_order.len(), 3);
    assert_eq!(app.recent_files, recent);
}

#[test]
fn preference_file_drop_is_preview_only_and_rejects_mixed_routes() {
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.options.clone();
    let art = app.documents.active_session.document.clone();
    let path = dir.path().join("사용자.PPREFS");
    std::fs::write(
        &path,
        include_str!("../../../../docs/samples/illustration.pprefs"),
    )
    .unwrap();
    drop_files(&ctx, &mut app, vec![path.clone(), path.with_extension("abr")]);
    assert!(!app.dialog_open() && !app.file_opens.waiting());
    assert!(app.notice.as_deref().unwrap().contains("하나만"));
    drop_files(&ctx, &mut app, vec![path]);
    assert!(app.settings.dialog.is_some());
    assert_eq!(app.preview_options(), &original);
    assert_eq!(app.options, original);
    assert!(!app.file_opens.waiting());
    assert_eq!(app.documents.active_session.document, art);
}

fn drop_files(ctx: &egui::Context, app: &mut Parfait, paths: Vec<PathBuf>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            dropped_files: paths
                .into_iter()
                .map(|p| {
                    std::sync::Arc::new(TestDrop(p)) as egui::DroppedFileHandle
                })
                .collect(),
            ..Default::default()
        },
        |ui| app.file_drop_input(ui.ctx()),
    );
    out.textures_delta.clear();
}

#[test]
fn shortcut_drop_routes_one_file_and_protects_other_dialogs() {
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let art = app.documents.active_session.document.clone();
    let before = app.keymap.clone();
    let path = dir.path().join("단축키.PKEYS");
    std::fs::write(&path, r#"{"version":1,"bindings":[]}"#).unwrap();
    for ext in ["png", "pkeys", "pprefs", "abr", "playout"] {
        drop_files(
            &ctx,
            &mut app,
            vec![path.clone(), path.with_extension(ext)],
        );
        assert!(!app.dialog_open() && !app.file_opens.waiting());
        assert!(app.notice.as_deref().unwrap().contains("하나만"));
    }
    app.execute_command(Command::EditPreferences, &ctx);
    drop_files(&ctx, &mut app, vec![path.clone()]);
    assert!(app.settings.dialog.is_some() && app.shortcut_editor.is_none());
    app.settings.dialog = None;
    drop_files(&ctx, &mut app, vec![path]);
    assert!(app.shortcut_editor.as_ref().unwrap().draft == before);
    assert!(app.keymap == before && !app.file_opens.waiting());
    assert_eq!(app.documents.active_session.document, art);
}

#[test]
fn skin_drop_rejects_mixed_files_and_only_previews_appearance() {
    use crate::theme::{Accent, Brightness, Skin};
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let art = app.documents.active_session.document.clone();
    let before = app.options.clone();
    let path = dir.path().join("유리.PSKIN");
    std::fs::write(
        &path,
        include_str!("../../../../docs/samples/sea-glass.pskin"),
    )
    .unwrap();
    for ext in ["abr", "pkeys", "pskin", "pprefs", "playout", "png"] {
        drop_files(
            &ctx,
            &mut app,
            vec![path.clone(), path.with_extension(ext)],
        );
        assert!(!app.dialog_open() && !app.file_opens.waiting());
        assert!(app.notice.as_deref().unwrap().contains("하나만"));
    }
    app.execute_command(Command::PreferencePresets, &ctx);
    drop_files(&ctx, &mut app, vec![path.clone()]);
    assert_eq!(app.preview_options(), &before);
    app.settings.dialog = None;
    app.execute_command(Command::ShortcutPresets, &ctx);
    drop_files(&ctx, &mut app, vec![path.clone()]);
    assert!(app.settings.dialog.is_none() && app.shortcut_editor.is_some());
    app.shortcut_editor = None;
    drop_files(&ctx, &mut app, vec![path]);
    assert!(app.settings.dialog.is_some());
    let mut expected = before.clone();
    expected.skin = Skin::Lagoon;
    expected.brightness = Brightness::Dim;
    expected.accent = Accent::Custom([110, 220, 194]);
    assert_eq!(app.preview_options(), &expected);
    assert_eq!(
        ctx.style_of(egui::Theme::Dark).visuals.panel_fill,
        crate::theme::Appearance {
            skin: expected.skin,
            brightness: expected.brightness,
            accent: expected.accent
        }
        .visuals()
        .panel_fill
    );
    assert_eq!(app.options, before);
    assert!(!app.file_opens.waiting());
    assert_eq!(app.documents.active_session.document, art);
}

#[test]
fn skin_drop_hover_routes_share_bilingual_hints_without_opening_files() {
    let (_dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(290., 360.));
    for suffix in ["pskin", "pkeys", "pprefs", "playout"] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                hovered_files: vec![egui::HoveredFile {
                    path: Some(format!("test.{suffix}").into()),
                    ..Default::default()
                }],
                ..Default::default()
            },
            |ui| app.file_open_ui(ui.ctx()),
        );
        let mut hint = false;
        for shape in &out.shapes {
            if let egui::Shape::Text(label) = &shape.shape
                && label.galley.text().contains(suffix)
            {
                assert!(screen.contains_rect(label.visual_bounding_rect()));
                hint = true;
            }
        }
        out.textures_delta.clear();
        assert!(hint, "{suffix}");
        assert!(!app.dialog_open() && !app.file_opens.waiting());
    }
}

#[test]
fn swatch_drop_is_single_and_routes_to_a_draft_without_opening_art() {
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("Light.HEX");
    std::fs::write(&path, "FFFFFF\n000000").unwrap();
    let old = app.tools.clone();
    drop_files(&ctx, &mut app, vec![path.clone(), path.with_extension("abr")]);
    assert!(
        !app.dialog_open() && app.notice.as_deref().unwrap().contains("하나만")
    );
    for ext in ["gpl", "ACO", "Act", "pal", "HEX"] {
        assert!(Parfait::swatch_file(&path.with_extension(ext)));
    }
    drop_files(&ctx, &mut app, vec![path]);
    assert!(app.settings.swatches.is_some() && app.tools == old);
    assert!(!app.file_opens.waiting() && !app.tip_import.is_open());
}
