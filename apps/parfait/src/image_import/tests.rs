use super::*;

fn app() -> (tempfile::TempDir, Parfait) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("recovery")).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    (dir, app)
}
fn png(path: &Path, width: u32, height: u32) -> Vec<u8> {
    let pixels = [24, 72, 128, 120].repeat(width as usize * height as usize);
    image::save_buffer_with_format(
        path,
        &pixels,
        width,
        height,
        image::ColorType::Rgba8,
        ImageFormat::Png,
    )
    .unwrap();
    pixels
}
fn drain(app: &mut Parfait) {
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.image_import.job.is_some() {
        app.poll_image_import();
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
#[test]
fn png_new_tab_preserves_alpha_original_tab_and_source_then_recovers_and_reopens()
 {
    let (dir, mut app) = app();
    let path = dir.path().join("한글 이미지.png");
    let pixels = png(&path, 3, 2);
    let original_file = std::fs::read(&path).unwrap();
    let old = app.documents.active_id().unwrap();
    let before = app.documents.active_session.document.clone();
    app.queue_image_import(path.clone(), false).unwrap();
    assert!(app.dialog_open());
    assert_eq!(app.image_import.reserved_bytes(), IMPORT_RESERVATION);
    assert!(app.flush_document_recovery(true).is_err());
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    let id = app.documents.active_id().unwrap();
    assert_ne!(id, old);
    assert_eq!(app.documents.get(old).unwrap().document, before);
    let session = app.documents.get(id).unwrap();
    assert_eq!(session.document.name, "한글 이미지");
    assert_eq!(&*session.document.layers[1].pixels, &pixels);
    assert!(!session.document.layers[0].visible);
    assert!(session.project.is_none());
    assert!(session.modified());
    assert_eq!(app.image_import.reserved_bytes(), 0);
    let saved = dir.path().join("imported.parfait");
    app.save_project_to(saved.clone()).unwrap();
    let reopened = parfait_storage::Store::open_read_only(&saved)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(reopened.layers, app.documents.active_session.document.layers);
    app.edit_named("Unsaved", |d| d.layers[1].opacity = 0.5);
    app.flush_document_recovery(true).unwrap();
    drop(app);
    let app = Parfait::open(dir.path().join("recovery")).unwrap();
    assert_eq!(app.documents.get(id).unwrap().document.layers[1].opacity, 0.5);
    assert_eq!(std::fs::read(path).unwrap(), original_file);
}
#[test]
fn layer_import_is_one_undoable_edit_and_does_not_touch_other_tab() {
    let (dir, mut app) = app();
    let path = dir.path().join("layer.png");
    png(&path, 2, 2);
    let key = app.documents.active_key().unwrap();
    let before = app.documents.active_session.document.clone();
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    let edited = app.documents.active_session.document.clone();
    assert_eq!(edited.layers.len(), before.layers.len() + 1);
    assert_eq!(app.documents.active_session.history.rows().count(), 2);
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert!(app.documents.active_session.document.same_edit_state(&edited));
    let second = app.new_document_tab(Document::new(4, 4)).unwrap();
    let other_before = app.documents.get(second).unwrap().document.clone();
    let path = dir.path().join("late.png");
    let image_pixels = png(&path, 1, 1);
    let owner = app.documents.get(key.document_id).unwrap();
    let target = Target::Layer {
        origin: None,
        key,
        state: owner.history.state_id(),
        layer: owner.document.layers[owner.document.active].id,
    };
    app.apply_import(
        target,
        DecodedImage {
            reference_preview: None,
            name: "late".into(),
            width: 1,
            height: 1,
            pixels: image_pixels,
        },
    )
    .unwrap();
    assert_eq!(app.documents.active_id(), Some(second));
    assert_eq!(app.documents.get(second).unwrap().document, other_before);
    app.documents.remove(key.document_id);
    assert!(
        app.apply_import(
            target,
            DecodedImage {
                reference_preview: None,
                name: "Closed target".into(),
                width: 1,
                height: 1,
                pixels: vec![0; 4],
            }
        )
        .is_err()
    );
    assert_eq!(app.documents.get(second).unwrap().document, other_before);
}
#[test]
fn invalid_files_oversized_layer_cancel_and_stale_target_leave_artwork_and_redo_unchanged()
 {
    let (dir, mut app) = app();
    app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    for (name, bytes) in
        [("bad.png", b"invalid".as_slice()), ("gif.png", b"GIF89a".as_slice())]
    {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        app.queue_image_import(path, true).unwrap();
        drain(&mut app);
        assert!(app.error.take().is_some());
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.history.can_redo());
    }
    let path = dir.path().join("large.png");
    png(&path, 9, 8);
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    assert!(app.error.is_none() && app.dialog_open());
    assert_eq!(app.image_import.reserved_bytes(), IMPORT_RESERVATION);
    assert!(app.queue_image_import("blocked.png".into(), false).is_err());
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    placement_frame(&mut app, &ctx, vec![]);
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(egui::Key::Escape, egui::Modifiers::NONE)],
    );
    assert!(!app.dialog_open());
    assert_eq!(app.image_import.reserved_bytes(), 0);
    assert_eq!(app.documents.active_session.document, before);
    let path = dir.path().join("cancel.png");
    png(&path, 2, 2);
    app.queue_image_import(path, false).unwrap();
    app.image_import.job.as_mut().unwrap().cancelled = true;
    assert!(!app.dialog_open());
    assert!(app.image_import.reserved_bytes() > 0);
    drain(&mut app);
    assert_eq!(app.documents.tab_order.len(), 1);
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.active_session.history.can_redo());
    let key = app.documents.active_key().unwrap();
    let target = Target::Layer {
        origin: None,
        key,
        state: app.documents.active_session.history.state_id(),
        layer: app.documents.active_session.document.layers[1].id,
    };
    app.redo();
    let changed = app.documents.active_session.document.clone();
    assert!(
        app.apply_import(
            target,
            DecodedImage {
                reference_preview: None,
                name: "stale".into(),
                width: 1,
                height: 1,
                pixels: vec![0; 4]
            }
        )
        .is_err()
    );
    assert_eq!(app.documents.active_session.document, changed);
}
#[test]
fn encoded_and_dimension_limits_reject_before_publication_and_jpeg_is_opaque() {
    let dir = tempfile::tempdir().unwrap();
    let huge = dir.path().join("huge.png");
    std::fs::File::create(&huge).unwrap().set_len(MAX_FILE_BYTES + 1).unwrap();
    assert!(decode(&huge).is_err());
    let wide = dir.path().join("wide.png");
    png(&wide, 4097, 1);
    assert!(decode(&wide).is_err());
    let jpg = dir.path().join("image.dat");
    image::save_buffer_with_format(
        &jpg,
        &[80, 100, 120].repeat(6),
        3,
        2,
        image::ColorType::Rgb8,
        ImageFormat::Jpeg,
    )
    .unwrap();
    let image = decode(&jpg).unwrap();
    assert_eq!((image.width, image.height), (3, 2));
    assert!(image.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
}
#[test]
fn tab_layer_and_memory_limits_reject_without_starting_a_worker() {
    let (_dir, mut app) = app();
    let before = app.documents.active_session.document.clone();
    app.documents.max_tabs = 1;
    assert!(app.queue_image_import("not-read.png".into(), false).is_err());
    app.documents.retained_limit = IMPORT_RESERVATION;
    assert!(app.queue_image_import("not-read.png".into(), true).is_err());
    assert!(app.image_import.job.is_none());
    assert_eq!(app.documents.active_session.document, before);
    app.documents.retained_limit = 1024 * 1024 * 1024;
    while app.documents.active_session.document.layers.len() < 64 {
        app.documents.active_session.document.add_layer();
    }
    assert!(app.queue_image_import("not-read.png".into(), true).is_err());
}

#[test]
fn decoder_applies_jpeg_orientation_and_converts_sixteen_bit_png_locally() {
    let dir = tempfile::tempdir().unwrap();
    let jpeg = dir.path().join("rotated.jpg");
    image::save_buffer_with_format(
        &jpeg,
        &[30, 80, 120].repeat(6),
        3,
        2,
        image::ColorType::Rgb8,
        ImageFormat::Jpeg,
    )
    .unwrap();
    let original = std::fs::read(&jpeg).unwrap();
    let mut exif = b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec();
    let mut oriented = original[..2].to_vec();
    oriented.extend_from_slice(&[0xff, 0xe1]);
    oriented.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
    oriented.append(&mut exif);
    oriented.extend_from_slice(&original[2..]);
    std::fs::write(&jpeg, oriented).unwrap();
    let decoded = decode(&jpeg).unwrap();
    assert_eq!((decoded.width, decoded.height), (2, 3));
    let png = dir.path().join("gray16.png");
    let bytes = [0u16, u16::MAX]
        .into_iter()
        .flat_map(u16::to_ne_bytes)
        .collect::<Vec<_>>();
    image::save_buffer_with_format(
        &png,
        &bytes,
        2,
        1,
        image::ColorType::L16,
        ImageFormat::Png,
    )
    .unwrap();
    assert_eq!(
        decode(&png).unwrap().pixels,
        [0, 0, 0, 255, 255, 255, 255, 255]
    );
}
#[test]
fn empty_workspace_exposes_new_image_but_not_layer_import_and_escape_cancels() {
    let (_dir, mut app) = app();
    let id = app.documents.active_id().unwrap();
    assert!(app.close_document_tab(id));
    assert!(
        app.command_disabled_reason(crate::shortcuts::Command::ImportImage)
            .is_none()
    );
    assert!(
        app.command_disabled_reason(
            crate::shortcuts::Command::ImportImageLayer
        )
        .is_some()
    );
    assert!(app.command_disabled_reason(Command::PlaceImageLayer).is_some());
    let (sender, receiver) = mpsc::sync_channel(1);
    app.image_import.job = Some(ImportJob {
        target: Target::New,
        path: Some(PathBuf::new()),
        request_placement: false,
        receiver,
        cancelled: false,
    });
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
        let mut output = ctx.run_ui(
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
        output.textures_delta.clear();
    }
    assert!(!app.dialog_open());
    assert!(app.image_import.job.as_ref().unwrap().cancelled);
    assert!(app.image_import.reserved_bytes() > 0);
    sender
        .send(Ok(DecodedImage {
            reference_preview: None,
            name: "Cancelled".into(),
            width: 1,
            height: 1,
            pixels: vec![0; 4],
        }))
        .unwrap();
    app.poll_image_import();
    assert!(app.documents.is_empty());
    assert_eq!(app.image_import.reserved_bytes(), 0);
}

fn clipboard_image() -> arboard::ImageData<'static> {
    arboard::ImageData {
        width: 3,
        height: 2,
        bytes: std::borrow::Cow::Owned(vec![
            20, 40, 60, 255, 80, 100, 120, 128, 0, 0, 0, 0, 21, 41, 61, 1, 81,
            101, 121, 200, 230, 240, 250, 255,
        ]),
    }
}

#[test]
fn clipboard_new_image_preserves_alpha_other_history_and_recovers_without_a_source()
 {
    use crate::shortcuts::{Chord, Command};
    for empty in [false, true] {
        let (dir, mut app) = app();
        let old = app.documents.active_id().unwrap();
        if empty {
            assert!(app.close_document_tab(old));
        } else {
            app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
            app.undo();
        }
        let before = app.documents.get(old).map(|s| s.document.clone());
        let defaults = app.options.new_canvas;
        let recent = app.recent_files.clone();
        assert!(
            app.command_disabled_reason(Command::NewFromClipboard).is_none()
        );
        app.queue_clipboard_import_with(|| Ok(clipboard_image())).unwrap();
        assert!(app.dialog_open());
        assert!(app.image_import.clipboard_busy());
        drain(&mut app);
        assert!(app.error.is_none(), "{:?}", app.error);
        let new = app.documents.active_id().unwrap();
        assert_ne!(new, old);
        let session = app.documents.get(new).unwrap();
        assert_eq!((session.document.width, session.document.height), (3, 2));
        assert_eq!(
            &*session.document.layers[1].pixels,
            clipboard_image().bytes.as_ref()
        );
        assert!(!session.document.layers[0].visible);
        assert!(session.project.is_none());
        assert!(session.modified());
        assert!(session.document.selection.is_none());
        assert_eq!(session.history.rows().count(), 0);
        assert_eq!(app.options.new_canvas, defaults);
        assert!(app.recent_files == recent);
        if let Some(before) = &before {
            let original = app.documents.get(old).unwrap();
            assert_eq!(&original.document, before);
            assert!(original.history.can_redo());
        }
        app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
        app.undo();
        assert_eq!(app.documents.active_session.document.layers[1].opacity, 1.);
        app.redo();
        let expected = app.documents.active_session.document.clone();
        let chord = Chord::new(egui::Key::F9, true, true, true);
        app.keymap
            .assign(Command::NewFromClipboard, None, chord, false)
            .unwrap();
        app.options.toolbar.push(Command::NewFromClipboard);
        app.persist_preferences(true);
        app.flush_document_recovery(true).unwrap();
        drop(app);
        let app = Parfait::open(dir.path().join("recovery")).unwrap();
        let session = app.documents.get(new).unwrap();
        assert_eq!(session.document, expected);
        assert!(session.project.is_none());
        assert!(session.modified());
        assert!(
            app.keymap.chords(Command::NewFromClipboard).any(|c| c == chord)
        );
        assert!(app.options.toolbar.contains(&Command::NewFromClipboard));
        assert!(app.error.is_none(), "{:?}", app.error);
    }
}

#[test]
fn clipboard_import_rejections_preserve_pixels_redo_and_never_read_when_disallowed()
 {
    use crate::shortcuts::Command;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let (_dir, mut app) = app();
    app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
    app.undo();
    let before = app.documents.active_session.document.clone();
    let old = app.documents.active_id();
    let reads = Arc::new(AtomicUsize::new(0));
    for gate in 0..4 {
        let saved_limit = app.documents.retained_limit;
        let saved_tabs = app.documents.max_tabs;
        match gate {
            0 => app.options.clipboard_read = false,
            1 => app.documents.max_tabs = 1,
            2 => app.documents.retained_limit = app.documents.buffers().bytes(),
            _ => app.workspace.resizing = true,
        }
        if gate != 2 {
            assert!(
                app.command_disabled_reason(Command::NewFromClipboard)
                    .is_some()
            );
        }
        let calls = reads.clone();
        assert!(
            app.queue_clipboard_import_with(move || {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(clipboard_image())
            })
            .is_err()
        );
        assert!(app.image_import.job.is_none());
        app.options.clipboard_read = true;
        app.documents.max_tabs = saved_tabs;
        app.documents.retained_limit = saved_limit;
        app.workspace.resizing = false;
    }
    assert_eq!(reads.load(Ordering::SeqCst), 0);
    for dimensions in
        [(0, 1, 0), (1, 0, 0), (4097, 1, 0), (usize::MAX, 2, 0), (2, 2, 15)]
    {
        app.queue_clipboard_import_with(move || {
            Ok(arboard::ImageData {
                width: dimensions.0,
                height: dimensions.1,
                bytes: std::borrow::Cow::Owned(vec![0; dimensions.2]),
            })
        })
        .unwrap();
        drain(&mut app);
        assert!(app.error.take().is_some());
        assert_eq!(app.documents.active_id(), old);
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.history.can_redo());
    }
    app.queue_clipboard_import_with(|| {
        Err("empty or text-only clipboard".into())
    })
    .unwrap();
    drain(&mut app);
    assert!(app.error.take().unwrap().contains("empty or text-only clipboard"));
    app.documents.logical_limit = app.documents.logical_bytes();
    app.queue_clipboard_import_with(|| Ok(clipboard_image())).unwrap();
    drain(&mut app);
    assert!(app.error.take().is_some());
    assert_eq!(app.documents.active_id(), old);
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.active_session.history.can_redo());
}

#[test]
fn clipboard_cancel_retains_one_worker_reservation_and_discards_late_results() {
    use crate::shortcuts::Command;
    for revoke in [false, true] {
        let (_dir, mut app) = app();
        app.edit_named("Opacity", |d| d.layers[1].opacity = 0.5);
        app.undo();
        let before = app.documents.active_session.document.clone();
        let old = app.documents.active_id();
        let (release, wait) = mpsc::sync_channel(1);
        app.queue_clipboard_import_with(move || {
            wait.recv().unwrap();
            Ok(clipboard_image())
        })
        .unwrap();
        app.image_import.job.as_mut().unwrap().cancelled = true;
        assert!(!app.dialog_open());
        assert!(app.image_import.clipboard_busy());
        assert_eq!(app.image_import.reserved_bytes(), IMPORT_RESERVATION);
        assert!(
            app.queue_clipboard_import_with(|| Ok(clipboard_image())).is_err()
        );
        for command in [
            Command::EditCopy,
            Command::EditCut,
            Command::EditCopySvg,
            Command::EditPaste,
        ] {
            assert!(app.command_disabled_reason(command).is_some());
        }
        if revoke {
            app.options.clipboard_read = false;
            // Also reject an already completed candidate when permission changed.
            app.image_import.job.as_mut().unwrap().cancelled = false;
        }
        release.send(()).unwrap();
        drain(&mut app);
        assert!(app.error.is_none());
        assert!(!app.image_import.clipboard_busy());
        assert_eq!(app.image_import.reserved_bytes(), 0);
        assert_eq!(app.documents.active_id(), old);
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.history.can_redo());
    }
}

#[test]
fn tiff_straightens_associated_alpha_before_orientation_and_rejects_multiple_images()
 {
    use tiff::{
        encoder::{TiffEncoder, colortype::RGB8},
        tags::{ExtraSamples, Tag},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mask.tif");
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = TiffEncoder::new(&mut bytes).unwrap();
    let mut frame = writer.new_image::<RGB8>(2, 1).unwrap();
    frame.encoder().write_tag(Tag::Orientation, 6u16).unwrap();
    frame.extra_samples(&[ExtraSamples::AssociatedAlpha]).unwrap();
    frame.write_data(&[64, 32, 16, 128, 1, 2, 3, 255]).unwrap();
    drop(writer);
    std::fs::write(&path, bytes.get_ref()).unwrap();
    let image = decode(&path).unwrap();
    assert_eq!((image.width, image.height), (1, 2));
    assert_eq!(image.pixels, [128, 64, 32, 128, 1, 2, 3, 255]);
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = TiffEncoder::new(&mut bytes).unwrap();
    for value in [1, 2] {
        writer.write_image::<RGB8>(1, 1, &[value; 3]).unwrap();
    }
    drop(writer);
    std::fs::write(&path, bytes.into_inner()).unwrap();
    assert!(decode(&path).err().unwrap().to_string().contains("여러 페이지"));
}

#[test]
fn malformed_or_animated_input_never_replaces_art_or_history() {
    let (dir, mut app) = app();
    let before = app.documents.active_session.document.clone();
    let recent = app.recent_files.clone();
    let mut webp = b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0".to_vec();
    webp.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let broken = b"RIFF\x0c\0\0\0WEBPEXIF\xff\xff\xff\xff".to_vec();
    let mut tga = vec![0u8; 18];
    tga[2] = 10;
    tga[12] = 1;
    tga[14] = 1;
    tga[16] = 24;
    tga.extend_from_slice(&[0x81, 10, 20, 30]);
    for (name, bytes, reason) in [
        ("animation.webp", webp, "애니메이션"),
        ("short.webp", broken, "WebP"),
        ("overrun.tga", tga, "Targa"),
        ("bad.tga", vec![0; 18], "Targa"),
    ] {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        app.queue_image_import(path, false).unwrap();
        drain(&mut app);
        assert!(app.error.take().unwrap().contains(reason));
        assert_eq!(app.documents.tab_order.len(), 1);
        assert_eq!(app.documents.active_session.document, before);
        assert_eq!(app.recent_files, recent);
    }
    for (ext, format) in [
        ("webp", ImageFormat::WebP),
        ("tga", ImageFormat::Tga),
        ("bmp", ImageFormat::Bmp),
        ("tif", ImageFormat::Tiff),
    ] {
        let path = dir.path().join(format!("wide.{ext}"));
        image::save_buffer_with_format(
            &path,
            &[123; 4097 * 3],
            4097,
            1,
            image::ColorType::Rgb8,
            format,
        )
        .unwrap();
        assert!(decode(&path).is_err());
    }
}

fn placement_key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
fn placement_frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) {
    placement_output(app, ctx, events).textures_delta.clear();
}
fn placement_output(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(410., 520.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.image_import_ui(ui.ctx()),
    )
}

#[test]
fn fit_layer_preview_uses_snapshot_undo_and_alpha_weighted_sampling() {
    use parfait_core::PixelClipboard;
    let pair = PixelClipboard {
        width: 2,
        height: 1,
        origin: [0; 2],
        pixels: vec![255, 0, 0, 0, 0, 40, 200, 255],
    };
    assert_eq!(pair.shrink_to(1, 1, false).unwrap(), [0, 40, 200, 128]);
    assert_eq!(pair.shrink_to(1, 1, true).unwrap(), [0, 40, 200, 255]);
    assert!(pair.shrink_to(3, 1, false).is_none());
    let odd = PixelClipboard {
        width: 1,
        height: 3,
        origin: [0; 2],
        pixels: vec![90, 0, 0, 255, 0, 0, 0, 255, 0, 120, 0, 255],
    };
    assert_eq!(
        odd.shrink_to(1, 2, false).unwrap(),
        [60, 0, 0, 255, 0, 80, 0, 255]
    );
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.documents.active_session.document.clone();
    let path = dir.path().join("앞표지 그림.png");
    png(&path, 16, 8);
    app.queue_image_import(path.clone(), true).unwrap();
    drain(&mut app);
    assert!(app.image_import.placement.is_some());
    let recent = app.recent_files.clone();
    std::fs::write(&path, b"changed after decoding").unwrap();
    for _ in 0..8 {
        placement_frame(&mut app, &ctx, vec![]);
    }
    let modal = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("fit_modal")))
        .unwrap();
    assert!(ctx.content_rect().contains_rect(modal), "{modal:?}");
    let (content, width) = ctx
        .data(|d| d.get_temp::<(f32, f32)>(egui::Id::new("placement_width")))
        .unwrap();
    assert!(content <= width + 1., "{content} > {width}");
    for label in ["취소", "축소 배치"] {
        let button = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "action_button",
                    label,
                )))
            })
            .unwrap();
        assert!(modal.contains_rect(button));
    }
    assert_eq!(app.documents.active_session.document, before);
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(egui::Key::Enter, egui::Modifiers::COMMAND)],
    );
    assert!(app.image_import.job.is_some());
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.image_import.reserved_bytes(), 0);
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layers.len(), before.layers.len() + 1);
    let pixels = &doc.layers[doc.active].pixels;
    assert_eq!(pixels[..64], [0; 64]);
    assert_eq!(pixels[64..192], [24, 72, 128, 120].repeat(32));
    assert_eq!(pixels[192..], [0; 64]);
    assert_eq!(app.recent_files, recent);
    assert_eq!(std::fs::read(path).unwrap(), b"changed after decoding");
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    app.redo();
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        before.layers.len() + 1
    );
}

#[test]
fn oversized_layer_can_open_at_full_size_without_changing_original() {
    let (dir, mut app) = app();
    let id = app.documents.active_id().unwrap();
    let before = app.documents.active_session.document.clone();
    let path = dir.path().join("세로.png");
    let pixels = png(&path, 5, 17);
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..6 {
        placement_frame(&mut app, &ctx, vec![]);
    }
    let pos = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("fit_open")))
        .unwrap()
        .center();
    for pressed in [true, false] {
        placement_frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert!(!app.dialog_open());
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.documents.tab_order.len(), 2);
    assert_eq!(app.documents.get(id).unwrap().document, before);
    let doc = &app.documents.active_session.document;
    assert_eq!((doc.width, doc.height), (5, 17));
    assert_eq!(*doc.layers[1].pixels, pixels);
    assert_eq!(app.image_import.reserved_bytes(), 0);
}

#[test]
fn layer_preview_places_pixel_art_at_a_clamped_click_and_undo_restores_canvas()
{
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.documents.active_session.document.clone();
    let path = dir.path().join("pixels.png");
    let blue = [0, 40, 200, 255];
    let pixels: Vec<u8> = (0..128)
        .flat_map(|i| {
            if i % 4 == 2 && (i / 16) % 4 == 2 { blue } else { [255, 0, 0, 0] }
        })
        .collect();
    image::save_buffer_with_format(
        &path,
        &pixels,
        16,
        8,
        image::ColorType::Rgba8,
        ImageFormat::Png,
    )
    .unwrap();
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    app.image_import.placement.as_mut().unwrap().resize(25.);
    for _ in 0..5 {
        placement_frame(&mut app, &ctx, vec![]);
    }
    for id in ["placement_pixel", "placement_canvas"] {
        let rect =
            ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id))).unwrap();
        let pos = if id == "placement_canvas" {
            rect.right_bottom() - egui::vec2(2., 2.)
        } else {
            rect.center()
        };
        for pressed in [true, false] {
            placement_frame(
                &mut app,
                &ctx,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
    }
    assert_eq!(app.documents.active_session.document, before);
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(egui::Key::Enter, egui::Modifiers::COMMAND)],
    );
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.image_import.reserved_bytes(), 0);
    let doc = &app.documents.active_session.document;
    for (i, pixel) in doc.layers[doc.active].pixels.chunks_exact(4).enumerate()
    {
        assert_eq!(
            pixel,
            if i % 8 >= 4 && i / 8 >= 6 { blue } else { [0; 4] },
            "pixel {i}"
        );
    }
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn async_preview_ignores_obsolete_scale_and_releases_source_on_cancel() {
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("large.png");
    png(&path, 512, 256);
    let before = app.documents.active_session.document.clone();
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    placement_frame(&mut app, &ctx, vec![]);
    app.image_import.placement.as_mut().unwrap().resize(0.75);
    assert!(app.image_import.preview_pending());
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.image_import.preview_pending() {
        assert!(std::time::Instant::now() < deadline);
        assert_ne!(app.image_import.reserved_bytes(), 0);
        placement_frame(&mut app, &ctx, vec![]);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    app.image_import.placement.as_mut().unwrap().resize(1.);
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(egui::Key::Escape, egui::Modifiers::NONE)],
    );
    while app.image_import.placement.is_some() {
        assert!(std::time::Instant::now() < deadline);
        placement_frame(&mut app, &ctx, vec![]);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(app.image_import.reserved_bytes(), 0);
    assert_eq!(app.documents.active_session.document, before);
}

#[test]
fn capture_mode_never_inserts_a_layer_or_cancels_an_interactive_preview() {
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.documents.active_session.document.clone();
    let path = dir.path().join("capture.png");
    for size in [4, 8] {
        png(&path, size, size);
        app.preview_layer_file(path.clone()).unwrap();
        for _ in 0..4 {
            placement_frame(&mut app, &ctx, vec![]);
        }
        placement_frame(
            &mut app,
            &ctx,
            vec![placement_key(egui::Key::Enter, egui::Modifiers::COMMAND)],
        );
        assert!(app.image_import.placement.is_some());
        assert!(app.preview_layer_file(path.clone()).is_err());
        app.image_import.dismiss_capture_preview();
        assert!(!app.dialog_open());
        assert_eq!(app.image_import.reserved_bytes(), 0);
        assert_eq!(app.documents.active_session.document, before);
    }
    png(&path, 16, 8);
    app.preview_layer_file(path.clone()).unwrap();
    for _ in 0..4 {
        placement_frame(&mut app, &ctx, vec![]);
    }
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(egui::Key::Enter, egui::Modifiers::COMMAND)],
    );
    assert!(app.image_import.placement.is_some());
    app.image_import.dismiss_capture_preview();
    assert_eq!(app.image_import.reserved_bytes(), 0);
    assert_eq!(app.documents.active_session.document, before);
    app.queue_image_import(path, true).unwrap();
    drain(&mut app);
    app.image_import.dismiss_capture_preview();
    assert!(app.image_import.placement.is_some());
}

#[test]
fn small_layer_placement_align_nudge_preserves_exact_transparent_pixels_and_undo()
 {
    use egui::{Event, Key, Modifiers};
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let file = dir.path().join("stamp.png");
    let pixels = [231, 10, 37, 0, 24, 130, 190, 255];
    image::save_buffer_with_format(
        &file,
        &pixels,
        2,
        1,
        image::ColorType::Rgba8,
        ImageFormat::Png,
    )
    .unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let original = app.documents.active_session.document.clone();
    let click = |app: &mut Parfait, id: egui::Id| {
        for _ in 0..3 {
            placement_frame(app, &ctx, vec![]);
        }
        let r = ctx.data(|d| d.get_temp::<egui::Rect>(id)).unwrap();
        assert!(ctx.content_rect().contains_rect(r), "{r:?}");
        let pos = r.center();
        for pressed in [true, false] {
            placement_frame(
                app,
                &ctx,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    };
    for apply in [false, true] {
        app.queue_import_command(file.clone(), Command::PlaceImageLayer)
            .unwrap();
        drain(&mut app);
        assert!(app.image_import.placement.is_some());
        click(&mut app, egui::Id::new("align_menu"));
        click(&mut app, egui::Id::new(("placement_align", [2u32, 0])));
        placement_frame(&mut app, &ctx, vec![]);
        assert!(!egui::Popup::is_any_open(&ctx));
        placement_frame(
            &mut app,
            &ctx,
            vec![placement_key(Key::ArrowLeft, Modifiers::NONE)],
        );
        placement_frame(
            &mut app,
            &ctx,
            vec![placement_key(Key::ArrowDown, Modifiers::SHIFT)],
        );
        assert!(
            app.documents.active_session.document.same_edit_state(&original)
        );
        if apply {
            click(&mut app, egui::Id::new(("action_button", "레이어 배치")));
        } else {
            placement_frame(
                &mut app,
                &ctx,
                vec![placement_key(Key::Escape, Modifiers::NONE)],
            );
            assert!(
                app.documents
                    .active_session
                    .document
                    .same_edit_state(&original)
            );
        }
        assert_eq!(app.image_import.reserved_bytes(), 0);
    }
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layers.len(), original.layers.len() + 1);
    let mut expected = vec![0; 8 * 8 * 4];
    let start = (7 * 8 + 5) * 4;
    expected[start..start + 8].copy_from_slice(&pixels);
    assert_eq!(doc.layers[doc.active].pixels.as_ref(), expected.as_slice());
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert_eq!(std::fs::read(file).unwrap(), bytes);
}

#[test]
fn placement_composite_follows_import_target_and_toggles_without_edits() {
    use egui::{ColorImage, Event, Key, Modifiers};
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("glaze.png");
    let source = png(&path, 4, 2);
    let doc = &mut app.documents.active_session.document;
    doc.add_layer();
    doc.layers[2].pixels = std::sync::Arc::new([40, 180, 100, 160].repeat(64));
    doc.layers[2].blend_mode = parfait_core::BlendMode::Multiply;
    assert!(doc.create_layer_mask(2, 128));
    doc.active = 1;
    app.queue_import_command(path, Command::PlaceImageLayer).unwrap();
    app.documents.active_session.document.active = 2;
    let before = app.documents.active_session.document.clone();
    drain(&mut app);
    let expect = |origin| {
        let mut result = before.clone();
        result.active = 1;
        assert!(result.import_raster_layer_at(
            "glaze".into(),
            4,
            2,
            &source,
            origin
        ));
        ColorImage::from_rgba_unmultiplied([8, 8], &result.composite())
    };
    let check = |mut frame: egui::FullOutput, expected: ColorImage| {
        let matched =
            frame.textures_delta.set.values().flatten().any(|update| {
                let egui::ImageData::Color(image) = &update.image;
                image.size == expected.size && image.pixels == expected.pixels
            });
        frame.textures_delta.clear();
        assert!(
            matched,
            "unexpected placement texture for {:?}",
            expected.size
        );
    };
    check(placement_output(&mut app, &ctx, vec![]), expect([2, 3]));
    let mode = |app: &mut Parfait, composite| {
        for _ in 0..3 {
            placement_frame(app, &ctx, vec![]);
        }
        let rect = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "placement_mode",
                    composite,
                )))
            })
            .unwrap();
        assert!(ctx.content_rect().contains_rect(rect));
        let pos = rect.center();
        let click = |pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        placement_frame(app, &ctx, click(true));
        placement_output(app, &ctx, click(false))
    };
    check(
        mode(&mut app, false),
        ColorImage::from_rgba_unmultiplied([4, 2], &source),
    );
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(Key::ArrowLeft, Modifiers::NONE)],
    );
    check(mode(&mut app, true), expect([1, 3]));
    check(
        placement_output(
            &mut app,
            &ctx,
            vec![placement_key(Key::ArrowDown, Modifiers::NONE)],
        ),
        expect([1, 4]),
    );
    assert_eq!(app.documents.active_session.document, before);
    placement_frame(
        &mut app,
        &ctx,
        vec![placement_key(Key::Enter, Modifiers::COMMAND)],
    );
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.active, 2);
    assert_eq!(
        ColorImage::from_rgba_unmultiplied([8, 8], &doc.composite()).pixels,
        expect([1, 4]).pixels
    );
    assert_eq!(app.image_import.reserved_bytes(), 0);
}

pub(crate) fn painting_fixture(path: &Path, merged: bool) -> Vec<u8> {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let (mime, xml) = match Painting::from_path(path).unwrap() {
        Painting::OpenRaster => ("image/openraster", "stack.xml"),
        Painting::Krita => ("application/x-krita", "maindoc.xml"),
    };
    let pixels =
        vec![0, 0, 0, 128, 255, 255, 255, 180, 100, 100, 100, 255, 0, 0, 0, 0];
    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::from_raw(2, 2, pixels.clone())
        .unwrap()
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    let mut zip = ZipWriter::new(std::fs::File::create(path).unwrap());
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    for (name, data) in [
        ("mimetype", mime.as_bytes()),
        (xml, b"<image/>"),
        ("preview.png", png.get_ref().as_slice()),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    if merged {
        zip.start_file("mergedimage.png", options).unwrap();
        zip.write_all(png.get_ref()).unwrap();
    }
    zip.finish().unwrap();
    pixels
}

#[test]
fn painting_new_tabs_and_layers_keep_rgba_and_never_bind_to_the_original_archive()
 {
    for filename in ["도장.OrA", "꽃.KRA"] {
        let (dir, mut app) = app();
        let path = dir.path().join(filename);
        let pixels = painting_fixture(&path, true);
        let original = std::fs::read(&path).unwrap();
        let old = app.documents.active_id().unwrap();
        app.queue_artwork_files(vec![path.clone()]).unwrap();
        app.poll_artwork_opens(&egui::Context::default());
        drain(&mut app);
        assert!(app.error.is_none(), "{:?}", app.error);
        let session = &app.documents.active_session;
        assert_ne!(app.documents.active_id().unwrap(), old);
        assert!(session.project.is_none() && session.modified());
        assert!(session.document.name.contains("통합 이미지"));
        assert_eq!(&*session.document.layers[1].pixels, &pixels);
        let before = session.document.clone();
        app.queue_image_import(path.clone(), true).unwrap();
        drain(&mut app);
        assert!(app.error.is_none(), "{:?}", app.error);
        let doc = &app.documents.active_session.document;
        assert_eq!(doc.layers.len(), before.layers.len() + 1);
        assert_eq!(&*doc.layers[doc.active].pixels, &pixels);
        app.undo();
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        app.queue_reference(path.clone()).unwrap();
        drain(&mut app);
        assert!(app.image_import.reference.is_some());
        assert!(app.documents.active_session.document.same_edit_state(&before));
        painting_fixture(&path, false);
        assert!(
            decode(&path).err().unwrap().to_string().contains("통합 이미지")
        );
    }
}

#[test]
fn wide_placement_keeps_the_selected_anchor_and_uses_the_pen_release() {
    use egui::{Event, Id, Modifiers, PointerButton, Rect, pos2, vec2};
    let (dir, mut app) = app();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.documents.active_session.document.clone();
    let path = dir.path().join("Long sample 그림 배치 테스트.png");
    png(&path, 8, 4);
    app.queue_import_command(path, Command::PlaceImageLayer).unwrap();
    drain(&mut app);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(960., 720.));
    let frame = |app: &mut Parfait, events| {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.image_import_ui(ui.ctx()),
        )
        .textures_delta
        .clear();
    };
    let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    let pen = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    let click = |app: &mut Parfait, id| {
        for _ in 0..4 {
            frame(app, vec![]);
        }
        let pos = rect(id).center();
        assert!(screen.contains(pos));
        for pressed in [true, false] {
            frame(app, vec![Event::PointerMoved(pos), pen(pos, pressed)]);
        }
    };
    click(&mut app, Id::new(("placement_align", [2u32, 2])));
    click(&mut app, Id::new(("placement_size", 1usize)));
    frame(
        &mut app,
        vec![
            Event::Text("2".into()),
            placement_key(egui::Key::Enter, Modifiers::NONE),
        ],
    );
    frame(&mut app, vec![]);
    let area = rect(Id::new("fit_modal"));
    assert!(area.height() < screen.height() - 80., "{area:?}");
    frame(&mut app, vec![]);
    let (content, width) = ctx
        .data(|d| d.get_temp::<(f32, f32)>(Id::new("placement_width")))
        .unwrap();
    assert!(content <= width + 1., "{content} > {width}");
    assert!(screen.contains_rect(rect(Id::new("fit_modal"))));
    let canvas = rect(Id::new("placement_canvas"));
    let unit = canvas.width() / 8.;
    let down = canvas.right_bottom() - vec2(0.5, 1.) * unit;
    let up = down - vec2(2. * unit, 0.);
    frame(
        &mut app,
        vec![
            Event::PointerMoved(down),
            pen(down, true),
            Event::PointerMoved(up),
            pen(up, false),
            Event::PointerMoved(pos2(0., 0.)),
        ],
    );
    // Moving left releases only the X anchor. Y stays aligned to the bottom.
    click(&mut app, Id::new(("placement_scale", 25u32)));
    assert!(app.documents.active_session.document.same_edit_state(&before));
    click(&mut app, Id::new(("action_button", "축소 배치")));
    drain(&mut app);
    let doc = &app.documents.active_session.document;
    let bytes = &doc.layers[doc.active].pixels;
    let opaque: Vec<_> = bytes
        .chunks_exact(4)
        .enumerate()
        .filter_map(|(i, p)| (p[3] != 0).then_some(i))
        .collect();
    assert_eq!(opaque, [7 * 8 + 2, 7 * 8 + 3]);
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}
