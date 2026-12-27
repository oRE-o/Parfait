use super::*;
use crate::shortcuts::{Command::*, CommandQuery};
use egui::{Id, Rect};

#[test]
fn copy_search_and_compact_options_keep_footer_visible_and_cancel() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.export_ui(ui.ctx()),
        );
        out.textures_delta.clear();
    };
    for (query, command) in [
        ("Save a Copy Parfait", SaveCopyProject),
        ("작업 파일 사본", SaveCopyProject),
        ("Save a Copy PNG", SaveCopyPng),
        ("사본 저장 JPEG", SaveCopyJpeg),
        ("Save Duplicate PSD", ExportPsd),
        ("export jpg", ExportJpeg),
        ("export webp", ExportWebP),
        ("export tif", ExportTiff),
        ("export tga", ExportTarga),
        ("export bmp", ExportBmp),
        ("Save a Copy WebP", SaveCopyWebP),
        ("사본 저장 TIFF", SaveCopyTiff),
        ("TGA 사본 저장", SaveCopyTarga),
        ("복제 저장 BMP", SaveCopyBmp),
    ] {
        assert!(CommandQuery::new(query).matches(command, &app.keymap));
        app.execute_command(command, &ctx);
        for _ in 0..8 {
            frame(&mut app, vec![]);
        }
        let dialog = app.exports.dialog.as_ref().unwrap();
        assert_eq!(
            dialog.copy,
            !matches!(
                command,
                ExportJpeg | ExportWebP | ExportTiff | ExportTarga | ExportBmp
            )
        );
        assert_eq!(
            dialog.options.layered,
            matches!(command, ExportPsd | SaveCopyProject)
        );
        assert_eq!(dialog.options.include_drafts, command == SaveCopyProject);
        let ext = dialog.format.extension();
        assert!(dialog.extensions().contains(&ext));
        if dialog.copy {
            assert_eq!(
                dialog.filename("시안.02.PNG"),
                format!("시안.02 복사본.{ext}")
            );
            assert!(!dialog.filename("../a\\b").contains(['/', '\\']));
        }
        let modal =
            ctx.data(|d| d.get_temp::<Rect>(Id::new("output_modal"))).unwrap();
        let (view, size) = ctx
            .data(|d| d.get_temp::<(Rect, egui::Vec2)>(Id::new("output_body")))
            .unwrap();
        assert!(
            ctx.content_rect().contains_rect(modal),
            "{command:?} {modal:?}"
        );
        assert!(size.x <= view.width() + 2., "{command:?} {size:?} {view:?}");
        for label in ["저장 위치…", "취소"] {
            let r = ctx
                .data(|d| d.get_temp::<Rect>(Id::new(("action_button", label))))
                .unwrap();
            assert!(
                r.top() > view.bottom() && modal.contains_rect(r),
                "{command:?} {label} {r:?} {view:?}"
            );
        }
        if command != SaveCopyProject {
            let button = |label: &'static str| {
                ctx.data(|d| {
                    d.get_temp::<Rect>(Id::new(("action_button", label)))
                })
                .unwrap()
            };
            let reset = button("초기화");
            assert!(modal.contains_rect(reset) && reset.top() > view.bottom());
            assert!(reset.right() < button("저장 위치…").left());
            let dialog = app.exports.dialog.as_mut().unwrap();
            dialog.options.include_drafts = true;
            if let Format::Flat(flat) = &mut dialog.format {
                flat.alpha = !flat.alpha;
                flat.background = [19, 26, 202];
            }
            if let Format::Jpeg(jpeg) = &mut dialog.format {
                jpeg.quality = 17;
                jpeg.background = [24, 30, 67];
            }
            for pressed in [true, false] {
                frame(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(reset.center()),
                        egui::Event::PointerButton {
                            pos: reset.center(),
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            let dialog = app.exports.dialog.as_ref().unwrap();
            assert!(!dialog.options.include_drafts);
            if let Format::Flat(flat) = dialog.format {
                assert!(flat == Flat::new(flat.codec));
            }
            assert_eq!(dialog.options.layered, command == ExportPsd);
            if let Format::Jpeg(jpeg) = dialog.format {
                assert_eq!(jpeg, JpegOptions::default());
            }
        }
        frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(app.exports.dialog.is_none() && app.exports.pending.is_none());
    }
}

#[test]
fn image_copies_keep_source_binding_unsaved_edits_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    let source = dir.path().join("시안.parfait");
    app.documents.active_session.document = Document::new(16, 16);
    app.documents.active_session.document.layers[0].visible = false;
    app.save_project_to(source.clone()).unwrap();
    let original = std::fs::read(&source).unwrap();
    app.edit(|doc| {
        doc.layers[1].pixels = Arc::new([240, 30, 12, 128].repeat(256));
        doc.layers[1].draft = true;
        doc.touch();
    });
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let recent = app.recent_files.clone();
    for (command, drafts) in [
        (SaveCopyPng, false),
        (SaveCopyPng, true),
        (SaveCopyJpeg, true),
        (SaveCopyBmp, true),
        (SaveCopyTiff, true),
        (SaveCopyTarga, true),
        (SaveCopyWebP, true),
        (SaveCopyTiff, false),
        (SaveCopyWebP, false),
    ] {
        app.execute_command(command, &ctx);
        let mut dialog = app.exports.dialog.take().unwrap();
        assert!(dialog.copy && !dialog.options.include_drafts);
        dialog.options.include_drafts = drafts;
        if let Format::Flat(flat) = &mut dialog.format {
            flat.alpha = true;
        }
        let path = dir.path().join(dialog.filename(&before.name));
        app.queue_output(
            path.clone(),
            dialog.format,
            dialog.options,
            dialog.copy,
            &ctx,
        )
        .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while app.exports.pending.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.poll_exports(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.notice.as_deref().unwrap().contains("복제 저장 완료"));
        let image = image::open(&path).unwrap();
        if command != SaveCopyJpeg {
            assert_eq!(
                image.to_rgba8().into_raw(),
                if drafts {
                    before.composite()
                } else {
                    before.composite_for_export()
                }
            );
        } else {
            let rgb = image.to_rgb8();
            for (actual, expected) in
                rgb.get_pixel(0, 0).0.into_iter().zip([247i16, 142, 133])
            {
                assert!((i16::from(actual) - expected).abs() <= 4);
            }
        }
        let session = &app.documents.active_session;
        assert_eq!(session.project.as_ref(), Some(&source));
        assert!(session.modified());
        assert_eq!(session.history.state_id(), state);
        assert_eq!(session.document, before);
        assert_eq!(app.recent_files, recent);
        assert_eq!(std::fs::read(&source).unwrap(), original);
    }
}

#[test]
fn cancel_after_file_commit_reports_completed_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(2, 2);
    let ctx = egui::Context::default();
    let path = dir.path().join("late.png");
    app.execute_command(SaveCopyPng, &ctx);
    let dialog = app.exports.dialog.take().unwrap();
    app.queue_output(
        path.clone(),
        dialog.format,
        dialog.options,
        dialog.copy,
        &ctx,
    )
    .unwrap();
    let job = app.exports.pending.as_mut().unwrap();
    job.thread.take().unwrap().join().unwrap();
    job.cancel.store(true, Ordering::Release);
    app.poll_exports(&ctx);
    assert!(app.notice.as_deref().unwrap().contains("PNG 복제 저장 완료"));
    assert!(app.exports.pending.is_none());
    assert_eq!(image::open(&path).unwrap().width(), 2);
}

#[test]
fn flat_exports_open_with_alpha_and_insert_as_one_undoable_layer() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    let mut doc = Document::new(2, 2);
    doc.layers[0].visible = false;
    doc.layers[1].pixels = Arc::new(vec![
        122, 14, 41, 127, 90, 128, 245, 255, 0, 0, 0, 0, 255, 249, 3, 254,
    ]);
    let expected = doc.composite_for_export();
    app.documents.active_session.document = doc;
    for (cmd, ext) in [
        (ExportTiff, "TIFF"),
        (ExportBmp, "BMP"),
        (ExportTarga, "TGA"),
        (ExportWebP, "WebP"),
    ] {
        let path = dir.path().join(format!("견본.{ext}"));
        let before = app.documents.active_session.document.clone();
        app.execute_command(cmd, &ctx);
        let mut dialog = app.exports.dialog.take().unwrap();
        let Format::Flat(ref mut flat) = dialog.format else { panic!() };
        flat.alpha = true;
        app.queue_export(path.clone(), dialog.format, dialog.options, &ctx)
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while app.exports.pending.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.poll_exports(&ctx);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        let saved = std::fs::read(&path).unwrap();
        let recent = app.recent_files.clone();
        app.queue_image_import(path.clone(), true).unwrap();
        while app.image_import.reserved_bytes() != 0 {
            assert!(std::time::Instant::now() < deadline);
            app.poll_image_import();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.recent_files, recent);
        let doc = &app.documents.active_session.document;
        assert_eq!(doc.layers.len(), before.layers.len() + 1);
        assert_eq!(*doc.layers[doc.active].pixels, expected);
        app.undo();
        assert!(app.documents.active_session.document.same_edit_state(&before));
        app.queue_artwork_files(vec![path.clone()]).unwrap();
        app.poll_artwork_opens(&ctx);
        while app.image_import.reserved_bytes() != 0 {
            assert!(std::time::Instant::now() < deadline);
            app.poll_image_import();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_ne!(app.recent_files, recent);
        let session = &app.documents.active_session;
        assert!(session.project.is_none() && session.modified());
        assert_eq!(*session.document.layers[1].pixels, expected);
        assert_eq!(std::fs::read(path).unwrap(), saved);
    }
}

#[test]
fn switching_psd_output_preserves_drafts_only_in_layered_file_and_reset_restores_the_command()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.edit_named("Draft", |doc| {
        *doc = Document::new(5, 3);
        doc.layers[1].draft = true;
        doc.layers[1].pixels = Arc::new([80, 20, 25, 255].repeat(15));
        doc.set_selection(Some(parfait_core::MaskCoverage::Uniform(113)));
        doc.save_selection_layer("hidden area".into()).unwrap();
        doc.layers[doc.active].visible = false;
        doc.active = 1;
    });
    let before = app.documents.active_session.document.clone();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(410., 520.));
    let draw = |app: &mut Parfait, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.export_ui(ui.ctx()),
        );
        output.textures_delta.clear();
    };
    let click = |app: &mut Parfait, id| {
        for _ in 0..4 {
            draw(app, vec![]);
        }
        let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        assert!(screen.contains_rect(rect), "{id:?}: {rect:?}");
        let pos = rect.center();
        for pressed in [true, false] {
            draw(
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
    for layered in [false, true] {
        app.psd_export_dialog(!layered);
        click(&mut app, Id::new(("psd_mode", layered)));
        assert_eq!(app.exports.dialog.as_ref().unwrap().copy, layered);
        click(&mut app, Id::new("psd_channels"));
        assert!(matches!(
            app.exports.dialog.as_ref().unwrap().format,
            Format::Psd(psd::SelectionChannels::Omit)
        ));
        click(&mut app, Id::new(("action_button", "초기화")));
        assert_eq!(
            app.exports.dialog.as_ref().unwrap().options.layered,
            !layered
        );
        click(&mut app, Id::new(("psd_mode", layered)));
        assert!(matches!(
            app.exports.dialog.as_ref().unwrap().format,
            Format::Psd(psd::SelectionChannels::Preserve)
        ));
        click(&mut app, Id::new("psd_channels"));
        let path = dir.path().join(format!("output-{layered}.psd"));
        crate::file_dialog::tests::mock(&ctx, vec![Some(vec![path.clone()])]);
        click(&mut app, Id::new(("action_button", "저장 위치…")));
        assert!(app.exports.dialog.is_none());
        let deadline = std::time::Instant::now() + Duration::from_secs(6);
        while app.exports.pending.is_some() {
            app.poll_exports(&ctx);
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(3));
        }
        let imported =
            psd::read(&mut File::open(path).unwrap(), || false).unwrap();
        assert_eq!(
            imported.merged.as_ref().unwrap().composite(),
            before.composite_for_export()
        );
        assert!(!imported.merged.unwrap().has_selection_layers());
        let result = imported.layered.unwrap();
        assert!(!result.has_selection_layers());
        if layered {
            assert!(!result.layers[1].visible);
            assert_eq!(result.layers[1].pixels, before.layers[1].pixels);
        } else {
            assert_eq!(result.layers.len(), 1);
        }
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.project_is_modified());
    }
}
