use super::*;
use crate::shortcuts::{Chord, Command};
use egui::{Event, Key, Modifiers, PointerButton};

#[derive(Debug)]
struct DropPath(PathBuf);
impl egui::DroppedFile for DropPath {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        panic!("never load the whole file on the UI thread")
    }
}

fn sample(dir: &Path) -> PathBuf {
    let path = dir.join("별빛.ABR");
    let mut table = vec![];
    for value in [70u8, 210] {
        let mut record = vec![0u8; 301];
        for n in [0i32, 0, 2, 2] {
            record.extend(n.to_be_bytes());
        }
        record.extend([0, 8, 0, value, 0, 0, value]);
        table.extend((record.len() as u32).to_be_bytes());
        table.extend(record);
    }
    let mut bytes = b"\0\x0a\0\x028BIMsamp".to_vec();
    bytes.extend((table.len() as u32).to_be_bytes());
    bytes.extend(table);
    std::fs::write(&path, bytes).unwrap();
    path
}
fn ready(app: &mut Parfait) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while app.tip_import.loading() {
        app.poll_tips();
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(app.error.is_none(), "{:?}", app.error);
}
fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    files: Vec<PathBuf>,
) {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(410., 520.),
            )),
            events,
            dropped_files: files
                .into_iter()
                .map(|p| Arc::new(DropPath(p)) as egui::DroppedFileHandle)
                .collect(),
            ..Default::default()
        },
        |ui| {
            app.file_drop_input(ui.ctx());
            app.tip_import_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
}
fn click(app: &mut Parfait, ctx: &egui::Context, id: (&str, &str)) {
    for _ in 0..3 {
        frame(app, ctx, vec![], vec![]);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id)))
        .unwrap_or_else(|| panic!("missing control {id:?}"));
    assert!(
        rect.left() >= 0.
            && rect.right() <= 410.
            && rect.top() >= 0.
            && rect.bottom() <= 520.,
        "{rect:?}"
    );
    let pos = rect.center();
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![],
        );
    }
}
#[test]
fn drop_review_and_register_one_tip_at_large_font_persists_keys_color_and_category()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let command = Command::BrushPreset(0);
    let key = Chord::new(Key::F8, false, false, false);
    app.keymap.assign(command, None, key, false).unwrap();
    let art = app.documents.active_session.document.clone();
    app.tools.category = ToolCategory::Move;
    let old = app.presets.clone();
    app.brush.color = [24, 33, 166];
    frame(
        &mut app,
        &ctx,
        vec![],
        vec![path.clone(), path.with_extension("png")],
    );
    assert!(!app.dialog_open());
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    ready(&mut app);
    assert!(app.dialog_open());
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    ready(&mut app);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!((r.files, r.items.len(), r.repeats), (2, 4, 2));
    assert_eq!(r.items[3].preset.name, "별빛 02 (2)");
    // After appending, the grid reveals the first added tip.
    click(&mut app, &ctx, ("brush-tip", "별빛 02 (2)"));
    assert!(app.tip_import.review.as_ref().unwrap().items[3].selected);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(!app.dialog_open() && app.presets == old);
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("brush-tip", "별빛 02"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert!(!app.dialog_open(), "{:?}", app.error);
    assert_eq!(app.tip_name, "별빛 02");
    assert_eq!(app.brush_library.imported, [old.len()]);
    assert_eq!(app.brush_library.reveal, Some(old.len()));
    assert_eq!(app.brush.color, [24, 33, 166]);
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let mut app = Parfait::open_legacy(profile).unwrap();
    assert!(app.presets[..old.len()] == old);
    assert!(app.brush_library.imported.is_empty());
    assert_eq!(app.presets.len(), old.len() + 1);
    assert_eq!(app.keymap.resolve(key, None), Some(command));
    let preset = app.presets.last().unwrap();
    assert_eq!(app.tools.preset_category(preset), ToolCategory::Move);
    assert!(
        matches!(&preset.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[210,0,0,210])
    );
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    assert_eq!(
        app.tip_import.review.as_ref().unwrap().items[1].preset.name,
        "별빛 02 (2)"
    );
}
#[test]
fn canceled_read_full_library_and_failed_save_preserve_existing_tools() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    app.tip_import.job.as_ref().unwrap().cancel.store(true, Ordering::Relaxed);
    ready(&mut app);
    assert!(!app.dialog_open());
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    let mut review = app.tip_import.review.take().unwrap();
    review.category = ToolCategory::Pencil;
    for item in &mut review.items {
        item.selected = true;
    }
    let old = app.presets.clone();
    let tools = app.tools.clone();
    let brush = app.brush.clone();
    app.brush_library.imported = vec![0, 1];
    app.presets.resize(63, old[0].clone());
    assert!(app.apply_tips(&review).is_err());
    app.presets.truncate(old.len());
    app.persist_preferences(true);
    let file = dir.path().join("preferences.sqlite");
    std::fs::rename(&file, dir.path().join("original")).unwrap();
    std::fs::create_dir(&file).unwrap();
    crate::theme::apply(&ctx);
    review.items[0].set_spacing(0.38);
    app.tip_import.review = Some(review);
    click(&mut app, &ctx, ("action_button", "2개 추가"));
    assert!(app.presets == old && app.tools == tools && app.brush == brush);
    assert_eq!(app.brush_library.imported, [0, 1]);
    assert!(app.error.take().is_some());
    assert!(
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .all(|i| i.selected)
    );
    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(dir.path().join("original"), &file).unwrap();
    std::fs::remove_file(dir.path().join("별빛.ABR")).unwrap();
    click(&mut app, &ctx, ("action_button", "2개 추가"));
    assert!(!app.tip_import.is_open());
    assert_eq!(app.presets.len(), old.len() + 2);
    assert_eq!(app.presets[old.len()].brush.spacing, 0.38);
    assert_eq!(app.tools.category, ToolCategory::Pencil);
}

#[test]
fn raster_tip_formats_preserve_proportions_and_coverage() {
    use image::ImageFormat::*;
    let decode = |path: &Path| {
        formats::image_sample(
            path,
            std::fs::read(path).unwrap(),
            &|| Ok(()),
            &mut (64 * 1024 * 1024u64),
        )
    };
    let dir = tempfile::tempdir().unwrap();
    for (ext, format) in [
        ("png", Png),
        ("webp", WebP),
        ("tiff", Tiff),
        ("tga", Tga),
        ("bmp", Bmp),
        ("jpg", Jpeg),
    ] {
        let path = dir.path().join(format!("brush.{ext}"));
        image::save_buffer_with_format(
            &path,
            &[0u8; 3 * 8 * 4],
            8,
            4,
            image::ColorType::Rgb8,
            format,
        )
        .unwrap();
        let (sample, _) = decode(&path).unwrap();
        assert_eq!(sample.side, 8);
        assert_eq!(&sample.mask[..16], &[0; 16]);
        assert_eq!(&sample.mask[16..48], &[255; 32], "{ext}");
    }
    let path = dir.path().join("alpha.png");
    for alpha in [129u8, 0] {
        image::save_buffer_with_format(
            &path,
            &[255, 255, 255, alpha],
            1,
            1,
            image::ColorType::Rgba8,
            Png,
        )
        .unwrap();
        if alpha == 0 {
            assert!(decode(&path).is_err());
        } else {
            assert_eq!(decode(&path).unwrap().0.mask, [alpha]);
        }
    }
}

#[test]
fn gbr_grayscale_and_rgba_tips_restore_names_spacing_and_validate_header() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pencil.GBR");
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    for channels in [1u32, 4] {
        let name = "연필\0".as_bytes();
        let mut file = vec![];
        for n in [
            28 + name.len() as u32,
            2,
            2,
            2,
            channels,
            u32::from_be_bytes(*b"GIMP"),
            23,
        ] {
            file.extend(n.to_be_bytes());
        }
        file.extend(name);
        for alpha in [35, 0, 129, 255] {
            if channels == 4 {
                file.extend([20, 31, 99]);
            }
            file.push(alpha);
        }
        std::fs::write(&path, &file).unwrap();
        app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
        ready(&mut app);
        let review = app.tip_import.review.take().unwrap();
        let item = &review.items[0];
        assert!(item.selected);
        assert_eq!(item.preset.name, "연필");
        assert_eq!(item.preset.brush.spacing, 0.23);
        assert!(
            matches!(&item.preset.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[35,0,129,255])
        );
        file[20] = 0;
        std::fs::write(&path, &file).unwrap();
        assert!(formats::gbr(&std::fs::read(&path).unwrap()).is_err());
        std::fs::write(&path, &file[..16]).unwrap();
        assert!(formats::gbr(&std::fs::read(&path).unwrap()).is_err());
    }
}

fn gimp_cell(v: u32, alpha: u8) -> Vec<u8> {
    let mut data = Vec::new();
    let header = if v == 1 { 20 } else { 28 };
    for n in [header + 5, v, 2, 2, 1] {
        data.extend(n.to_be_bytes());
    }
    if v == 2 {
        data.extend(b"GIMP");
        data.extend(15u32.to_be_bytes());
    }
    data.extend(b"Moon\0");
    data.extend([alpha, 255, 128, 0]);
    data
}

#[test]
fn mixed_files_keep_good_tips_presets_and_order_with_explicit_review() {
    use super::super::BrushFile;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let mut app = Parfait::open_legacy(path.into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let preset = path.join("pen.pbrush");
    let mut brush = app.presets[0].clone();
    brush.name = "Moon".into();
    brush.brush.size = 34.;
    brush.brush.spacing = 0.42;
    std::fs::write(
        &preset,
        serde_json::to_vec(&BrushFile { version: 9, preset: brush.clone() })
            .unwrap(),
    )
    .unwrap();
    let good = path.join("Stamp.GBR");
    std::fs::write(&good, gimp_cell(1, 75)).unwrap();
    let bad = path.join("bad.abr");
    std::fs::write(&bad, [0, 6, 0, 2, 0]).unwrap();
    let image = path.join("Moon.png");
    image::save_buffer_with_format(
        &image,
        &[128; 8 * 8],
        8,
        8,
        image::ColorType::L8,
        image::ImageFormat::Png,
    )
    .unwrap();
    let before = app.presets.clone();
    let artwork = app.documents.active_session.document.clone();
    app.queue_tips(&[preset, good, bad, image, path.join("unknown.sut")], &ctx)
        .unwrap();
    ready(&mut app);
    let review = app.tip_import.review.as_mut().unwrap();
    assert_eq!(review.items.len(), 3);
    assert_eq!(review.warnings.len(), 2);
    assert!(
        review.warnings[0].contains("bad.abr")
            && review.warnings[1].contains("SUT")
    );
    assert!(review.items.iter().all(|i| !i.selected));
    assert!(review.items[0].preset == brush);
    assert_eq!(review.items[1].preset.name, "Moon (2)");
    assert_eq!(review.items[2].preset.name, "Moon (3)");
    review.strokes = true;
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    assert!(app.tip_import.review.as_ref().unwrap().items[0].stroke.is_some());
    assert!(app.presets == before);
    click(&mut app, &ctx, ("brush-tip", "Moon"));
    click(&mut app, &ctx, ("brush-tip", "Moon (2)"));
    click(&mut app, &ctx, ("action_button", "2개 추가"));
    assert!(app.error.is_none(), "{:?}", app.error);
    assert_eq!(app.presets.len(), before.len() + 2);
    assert_eq!(app.brush_library.imported, [before.len(), before.len() + 1]);
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let app = Parfait::open_legacy(path.into()).unwrap();
    assert!(app.presets[before.len()] == brush);
    assert_eq!(app.presets.last().unwrap().name, "Moon (2)");
    // Probe the stored mask with one actual full-pressure stamp. The four
    // pixels cover a partial edge, full coverage, half coverage and a hole.
    let mut doc = parfait_core::Document::new(8, 8);
    let brush = app.presets.last().unwrap().brush.clone();
    parfait_core::Stroke::begin(
        &mut doc,
        brush,
        parfait_core::Point { x: 4., y: 4., pressure: 1. },
    )
    .finish(&mut doc);
    let alpha =
        |x: usize, y: usize| doc.layers[doc.active].pixels[(y * 8 + x) * 4 + 3];
    assert_eq!(
        [alpha(3, 3), alpha(4, 3), alpha(3, 4), alpha(4, 4)],
        [75, 255, 128, 0]
    );
    assert_eq!(alpha(2, 3), 0);
}

#[test]
fn image_pipe_decodes_multiple_versions_as_individual_tips_and_checks_count() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pipe.GIH");
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut data = b"Stamp\n2 ncells:2 step:20 dim:1\n".to_vec();
    data.extend(gimp_cell(1, 42));
    data.extend(gimp_cell(2, 99));
    std::fs::write(&path, &data).unwrap();
    let abr = sample(dir.path());
    frame(&mut app, &ctx, vec![], vec![path.clone(), abr]);
    ready(&mut app);
    let review = app.tip_import.review.take().unwrap();
    assert_eq!(review.items.len(), 4);
    assert_eq!(review.items[1].preset.name, "Moon 02");
    assert_eq!(review.items[1].preset.brush.spacing, 0.15);
    assert!(
        matches!(&review.items[0].preset.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[42,255,128,0])
    );
    assert!(
        matches!(&review.items[1].preset.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[99,255,128,0])
    );
    for count in [b'0', b'1', b'3'] {
        data[6] = count;
        std::fs::write(&path, &data).unwrap();
        app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
        while app.tip_import.loading() {
            app.poll_tips();
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(app.error.take().unwrap().contains("pipe.GIH"));
        assert!(app.tip_import.review.is_none());
    }
    assert!(app.queue_tips(&vec![path; 65], &ctx).is_err());
}

#[test]
fn filtering_keeps_hidden_selections_and_enter_does_not_import() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.presets.clone();
    let path = dir.path().join("달빛.gbr");
    std::fs::write(&path, gimp_cell(2, 210)).unwrap();
    app.queue_tips(&[sample(dir.path()), path], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("brush-tip", "별빛 01"));
    let key = |key, pressed, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    let enter = || {
        vec![
            key(Key::Enter, true, Modifiers::NONE),
            key(Key::Enter, false, Modifiers::NONE),
        ]
    };
    let find = || {
        vec![
            key(Key::F, true, Modifiers::COMMAND),
            key(Key::F, false, Modifiers::COMMAND),
        ]
    };
    frame(&mut app, &ctx, find(), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("g Br".into())], vec![]);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    let selected = |app: &Parfait| {
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|item| item.selected)
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&app), vec![true, false, true]);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    assert_eq!(selected(&app), vec![true, false, false]);
    frame(&mut app, &ctx, find(), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("달 빛".into())], vec![]);
    frame(&mut app, &ctx, enter(), vec![]);
    assert_eq!(selected(&app), vec![true, false, true]);
    frame(
        &mut app,
        &ctx,
        vec![
            key(Key::Escape, true, Modifiers::NONE),
            key(Key::Escape, false, Modifiers::NONE),
        ],
        vec![],
    );
    assert_eq!(selected(&app), vec![true, false, true]);
    click(&mut app, &ctx, ("tip-filter", "selected"));
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    assert_eq!(selected(&app), vec![false, false, false]);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == before);
}

#[test]
fn image_masks_survive_switching_previews_and_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let paths = ["ink.png", "leaf.png"].map(|file| dir.path().join(file));
    for path in &paths {
        image::save_buffer_with_format(
            path,
            &[0, 0, 0, 128, 255, 255, 255, 180, 100, 100, 100, 255, 0, 0, 0, 0],
            2,
            2,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .unwrap();
    }
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.queue_tips(&paths, &ctx).unwrap();
    ready(&mut app);
    let coverage = |tip: &BrushTip| match tip {
        BrushTip::Image { mask, .. } => Arc::clone(mask),
        _ => unreachable!(),
    };
    assert_eq!(app.tip_import.review.as_ref().unwrap().repeats, 1);
    click(&mut app, &ctx, ("brush-tip", "ink"));
    for (label, expected) in [
        ("어두운 부분", [128, 0, 155, 0]),
        ("알파", [128, 180, 255, 0]),
        ("밝은 부분", [0, 180, 100, 0]),
    ] {
        app.tip_import.review.as_mut().unwrap().strokes = label == "알파";
        click(&mut app, &ctx, ("tip-mask", "ink"));
        click(&mut app, &ctx, ("tip-channel", label));
        let items = &app.tip_import.review.as_ref().unwrap().items;
        assert_eq!(coverage(&items[0].preset.brush.tip).as_slice(), expected);
        assert_eq!(
            coverage(&items[1].preset.brush.tip).as_slice(),
            [128, 180, 255, 0]
        );
        assert!(items[0].selected && !items[1].selected);
        assert!(items[0].texture.is_none() && items[0].stroke.is_none());
        assert_eq!(items[1].duplicate.is_some(), label == "알파");
    }
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert!(!app.dialog_open());
    drop(app);
    let app = Parfait::open_legacy(profile).unwrap();
    assert_eq!(
        coverage(&app.presets.last().unwrap().brush.tip).as_slice(),
        [0, 180, 100, 0]
    );
}

#[test]
fn drop_krita_bundle_select_png_and_gih_then_reopen() {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("별가루.BUNDLE");
    let mut zip = ZipWriter::new(std::fs::File::create(&path).unwrap());
    let mut list = String::from(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:media-type="application/x-krita-resourcebundle" manifest:full-path="/"/>"#,
    );
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(
        image::GrayImage::from_raw(2, 2, vec![0, 32, 60, 255]).unwrap(),
    )
    .write_to(&mut png, image::ImageFormat::Png)
    .unwrap();
    let mut cells = b"Moon\n2 ncells:2\n".to_vec();
    cells.extend(gimp_cell(2, 15));
    cells.extend(gimp_cell(2, 120));
    for (name, data) in [
        ("brushes/눈.png", png.get_ref().clone()),
        ("paintoppresets/example.kpp", vec![1]),
        ("brushes/깨진.png", vec![0]),
        ("brushes/circle.gbr", gimp_cell(2, 200)),
        ("brushes/blank.gbr", vec![]),
        ("brushes/night.gih", cells),
        ("brushes/no.svg", vec![1]),
        ("patterns/tile.pat", pattern_bytes(1, &[255, 0, 80, 0])),
        ("patterns/gray.png", png.into_inner()),
    ] {
        list.push_str(&format!(
            r#"<manifest:file-entry manifest:full-path="{name}"/>"#
        ));
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.start_file("META-INF/manifest.xml", SimpleFileOptions::default())
        .unwrap();
    zip.write_all((list + "</manifest:manifest>").as_bytes()).unwrap();
    zip.finish().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let count = app.presets.len();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], vec![path]);
    ready(&mut app);
    let view = app.tip_import.review.as_ref().unwrap();
    assert_eq!(view.items.len(), 6);
    assert!(
        view.items[4].source == Source::Pat && view.items[4].masks.is_some()
    );
    assert_eq!(view.items[5].filename, "patterns/gray.png");
    assert_eq!(view.warnings.len(), 3);
    assert!(view.warnings[0].contains("brushes/깨진.png"));
    assert!(view.warnings[1].contains("brushes/blank.gbr"));
    assert!(view.warnings[2].contains("미지원 팁 1개"));
    assert!(view.items[0].masks.is_some());
    assert_eq!(view.items[1].preset.brush.spacing, 0.15);
    assert_eq!(view.items[3].bundle.as_deref(), Some("별가루.BUNDLE"));
    click(&mut app, &ctx, ("brush-tip", "눈"));
    click(&mut app, &ctx, ("tip-filter", "issues"));
    app.options.clipboard_write = false;
    click(&mut app, &ctx, ("action_button", "내역 복사"));
    assert!(!app.tip_import.review.as_ref().unwrap().copied);
    app.options.clipboard_write = true;
    click(&mut app, &ctx, ("action_button", "내역 복사"));
    assert!(app.tip_import.review.as_ref().unwrap().copied);
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert!(!app.tip_import.review.as_ref().unwrap().details);
    assert!(app.tip_import.review.as_ref().unwrap().items[0].selected);
    // Narrow windows show only the first row. Use the same search path as a user.
    let find = |pressed| Event::Key {
        key: Key::F,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    frame(&mut app, &ctx, vec![find(true), find(false)], vec![]);
    frame(&mut app, &ctx, vec![Event::Text("gih".into())], vec![]);
    click(&mut app, &ctx, ("brush-tip", "Moon 02"));
    click(&mut app, &ctx, ("action_button", "2개 추가"));
    assert!(!app.dialog_open());
    drop(app);
    let app = Parfait::open_legacy(profile).unwrap();
    assert_eq!(app.presets.len(), count + 2);
    for (i, expected) in
        [[255, 223, 195, 0], [120, 255, 128, 0]].into_iter().enumerate()
    {
        assert!(
            matches!(&app.presets[count+i].brush.tip,BrushTip::Image {mask,..} if mask.as_slice()==expected)
        );
    }
}

#[test]
fn new_shapes_respect_saved_pixels_hidden_choices_and_slots() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("A.gbr");
    let other = dir.path().join("B.gbr");
    std::fs::write(&first, gimp_cell(2, 210)).unwrap();
    std::fs::write(&other, gimp_cell(1, 210)).unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let abr = sample(dir.path());
    app.queue_tips(&[first.clone(), other.clone(), abr.clone()], &ctx).unwrap();
    ready(&mut app);
    let view = app.tip_import.review.as_mut().unwrap();
    assert_eq!(view.repeats, 1);
    assert_eq!(view.items[1].duplicate.as_deref(), Some("목록 · Moon"));
    assert_ne!(
        view.items[0].preset.brush.spacing,
        view.items[1].preset.brush.spacing
    );
    view.items[1].selected = true;
    let flags =
        |items: &[Item]| items.iter().map(|i| i.selected).collect::<Vec<_>>();
    assert_eq!(duplicates::select_new(&mut view.items, &[0, 2, 3], 2), 2);
    assert_eq!(flags(&view.items), [false, true, true, false]);
    click(&mut app, &ctx, ("tip-filter", "new"));
    assert_eq!(
        flags(&app.tip_import.review.as_ref().unwrap().items),
        [false, true, true, true]
    );
    click(&mut app, &ctx, ("action_button", "3개 추가"));
    drop(app);
    let mut app = Parfait::open_legacy(profile).unwrap();
    let before = app.presets.clone();
    app.queue_tips(&[first.clone()], &ctx).unwrap();
    ready(&mut app);
    let item = &app.tip_import.review.as_ref().unwrap().items[0];
    assert!(item.already_saved() && !item.selected);
    assert_eq!(item.duplicate.as_deref(), Some("저장됨 · Moon (2)"));
    click(&mut app, &ctx, ("action_button", "취소"));
    std::fs::write(&other, gimp_cell(2, 209)).unwrap();
    app.queue_tips(&[first, other, abr], &ctx).unwrap();
    ready(&mut app);
    assert_eq!(app.tip_import.review.as_ref().unwrap().repeats, 3);
    click(&mut app, &ctx, ("tip-filter", "new"));
    assert_eq!(
        flags(&app.tip_import.review.as_ref().unwrap().items),
        [false, true, false, false]
    );
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == before);
}

fn keys(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}

#[test]
fn import_keys_follow_grid_avoid_ime_and_commit_only_selected_tips() {
    let dir = tempfile::tempdir().unwrap();
    let file = sample(dir.path());
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.len();
    app.queue_tips(&vec![file; 6], &ctx).unwrap();
    ready(&mut app);
    let press = |app: &mut Parfait, key, modifiers| {
        frame(app, &ctx, keys(key, modifiers), vec![])
    };
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    let button = |label: &str| {
        ctx.data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new(("action_button", label)))
        })
        .unwrap()
    };
    let (cancel, import) = (button("취소"), button("가져오기"));
    assert!(
        (cancel.center().y - import.center().y).abs() < 1.,
        "{cancel:?} {import:?}"
    );
    assert!(cancel.bottom() <= 520. && import.left() >= 0.);
    press(&mut app, Key::Enter, Modifiers::COMMAND);
    assert!(app.tip_import.review.is_some());
    press(&mut app, Key::F, Modifiers::COMMAND);
    press(&mut app, Key::ArrowDown, Modifiers::NONE);
    for _ in 0..5 {
        press(&mut app, Key::PageDown, Modifiers::NONE);
    }
    press(&mut app, Key::Enter, Modifiers::NONE);
    assert!(app.tip_import.review.as_ref().unwrap().items[10].selected);
    press(&mut app, Key::PageUp, Modifiers::NONE);
    press(&mut app, Key::Enter, Modifiers::NONE);
    assert!(app.tip_import.review.as_ref().unwrap().items[8].selected);
    let mut events = keys(Key::P, Modifiers::COMMAND);
    events.insert(
        1,
        Event::Key {
            key: Key::P,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: Modifiers::COMMAND,
        },
    );
    frame(&mut app, &ctx, events, vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().strokes);
    for ime in [
        egui::ImeEvent::Preedit {
            text: "벼".into(), active_range_chars: None
        },
        egui::ImeEvent::Commit("별".into()),
    ] {
        let mut events = vec![Event::Ime(ime)];
        events.extend(keys(Key::F3, Modifiers::SHIFT));
        events.extend(keys(Key::P, Modifiers::COMMAND));
        events.extend(keys(Key::Enter, Modifiers::COMMAND));
        frame(&mut app, &ctx, events, vec![]);
        assert!(app.tip_import.review.as_ref().unwrap().strokes);
        assert_eq!(app.presets.len(), before);
    }
    press(&mut app, Key::Escape, Modifiers::NONE);
    assert!(app.tip_import.review.is_some());
    click(&mut app, &ctx, ("tip-filter", "selected"));
    press(&mut app, Key::Escape, Modifiers::NONE);
    assert!(app.tip_import.review.is_some());
    press(&mut app, Key::Enter, Modifiers::COMMAND);
    assert!(!app.dialog_open());
    assert_eq!(app.presets.len(), before + 2);
    assert_eq!(app.presets[before].name, "별빛 01 (5)");
    assert_eq!(app.presets[before + 1].name, "별빛 01 (6)");
}

#[test]
fn import_command_checks_capacity_and_reuses_multifile_review() {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    let before = app.presets.clone();
    let abr = sample(dir.path());
    let png = dir.path().join("blue.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 200, 255]))
        .save(&png)
        .unwrap();
    mock(&ctx, vec![Some(vec![abr.clone(), png])]);
    let command = Command::ImportBrushes;
    app.presets.resize(64, before[0].clone());
    assert!(app.command_disabled_reason(command).is_none());
    assert!(app.canvas_brush_reason().unwrap().contains("64"));
    app.queue_tips(std::slice::from_ref(&abr), &ctx).unwrap();
    ready(&mut app);
    let review = app.tip_import.review.take().unwrap();
    assert!(review.converting());
    assert!(app.apply_tips(&review).is_err());
    app.presets.truncate(before.len());
    app.preferences_read_failed = true;
    app.execute_command(command, &ctx);
    assert!(calls(&ctx).is_empty());
    app.preferences_read_failed = false;
    assert!(app.command_disabled_reason(command).is_none());
    app.execute_command(command, &ctx);
    ready(&mut app);
    assert!(app.command_disabled_reason(command).is_some());
    assert_eq!(calls(&ctx), [Kind::Files]);
    assert_eq!(app.tip_import.review.as_ref().unwrap().items.len(), 3);
    assert!(app.presets == before);
}

#[test]
fn import_command_registers_before_opening_a_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let id = app.documents.active_id().unwrap();
    assert!(app.close_document_tab(id));
    let count = app.presets.len();
    let ctx = egui::Context::default();
    crate::file_dialog::tests::mock(&ctx, vec![Some(vec![sample(dir.path())])]);
    app.execute_command(Command::ImportBrushes, &ctx);
    ready(&mut app);
    let mut review = app.tip_import.review.take().unwrap();
    for (i, item) in review.items.iter_mut().enumerate() {
        item.selected = i == 0;
    }
    assert_eq!(app.apply_tips(&review).unwrap(), 1);
    assert!(app.documents.is_empty());
    assert_eq!(app.presets.len(), count + 1);
    drop(app);
    let app = Parfait::open(dir.path().join("profile")).unwrap();
    assert_eq!(app.presets.len(), count + 1);
}

#[test]
fn export_brush_formats_reimport_exact_masks_and_keep_spacing_only_where_supported()
 {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let values: Vec<_> = (0..=255).collect();
    app.brush.tip = BrushTip::Image {
        width: 16,
        height: 16,
        mask: Arc::new(values.clone()),
    };
    app.brush.size = 2.;
    app.brush.spacing = 0.17;
    app.brush.pressure_spacing = true;
    app.tip_name = "별빛".into();
    let mut paths = vec![];
    for (label, basename, paper) in [
        ("Parfait · PBRUSH", "ink.pbrush", false),
        ("PNG", "transparent.png", false),
        ("PNG", "paper.png", true),
        ("GIMP · GBR", "ink.gbr", false),
    ] {
        let path = dir.path().join(basename);
        mock(&ctx, vec![Some(vec![path.clone()])]);
        app.execute_command(Command::ExportBrush, &ctx);
        use crate::brushes::export::tests::{click as tap, frame as draw};
        tap(&mut app, &ctx, ("export_brush", label));
        if paper {
            tap(&mut app, &ctx, ("export_paper", "흰 배경"));
        }
        tap(&mut app, &ctx, ("action_button", "저장 위치…"));
        assert!(!app.dialog_open() && path.exists(), "{label}");
        if paper {
            let image = image::open(&path).unwrap();
            assert_eq!(image.color(), image::ColorType::L8);
            assert_eq!(
                image.into_bytes(),
                values.iter().map(|&a| 255 - a).collect::<Vec<_>>()
            );
        }
        paths.push(path);
        for _ in 0..3 {
            draw(&mut app, &ctx, vec![]);
        }
    }
    let gbr = std::fs::read(&paths[3]).unwrap();
    assert_eq!(&gbr[20..28], b"GIMP\0\0\0\x11");
    assert_eq!(&gbr[28..35], "별빛\0".as_bytes());
    app.queue_tips(&paths, &ctx).unwrap();
    ready(&mut app);
    let review = app.tip_import.review.take().unwrap();
    assert_eq!(review.items.len(), 4);
    for item in &review.items {
        assert!(item.preset.brush.tip == app.brush.tip);
    }
    assert!(review.items[0].preset.brush == app.brush);
    assert_eq!(review.items[3].preset.brush.spacing, 0.17);
    assert!(!review.items[3].preset.brush.pressure_spacing);
    assert_eq!(review.items[1].preset.brush.spacing, Brush::default().spacing);
}

#[test]
fn define_brush_keeps_selection_margins_mask_coverage_and_art_after_cancel_and_save()
 {
    use parfait_core::{Document, MaskCoverage};
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let mut art = Document::new(5, 2);
    art.layers[1].name = "새싹".into();
    Arc::make_mut(&mut art.layers[1].pixels)[0..16].copy_from_slice(&[
        0, 0, 0, 255, 0, 0, 0, 128, 0, 0, 0, 255, 255, 255, 255, 255,
    ]);
    assert!(art.create_layer_mask(1, 128));
    art.selection = Some(MaskCoverage::Dense(Arc::new(vec![
        0, 128, 0, 255, 255, 0, 0, 0, 0, 0,
    ])));
    app.documents.active_session.document = art.clone();
    let old = app.presets.clone();
    let cmd = Command::DefineBrush;
    app.execute_command(cmd, &ctx);
    ready(&mut app);
    assert!(app.command_disabled_reason(cmd).is_some());
    let item = &app.tip_import.review.as_ref().unwrap().items[0];
    assert_eq!(item.original, [4, 1]);
    assert!(
        matches!(&item.preset.brush.tip,BrushTip::Image{mask,..} if &mask[4..8]==[32,0,128,0])
    );
    frame(&mut app, &ctx, keys(Key::F6, Modifiers::NONE), vec![]);
    frame(&mut app, &ctx, keys(Key::F4, Modifiers::NONE), vec![]);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.category, ToolCategory::Eraser);
    assert!(
        matches!(&review.items[0].preset.brush.tip,BrushTip::Image{mask,..} if &mask[4..8]!=[32,0,128,0])
    );
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == old && app.documents.active_session.document == art);
    app.execute_command(cmd, &ctx);
    ready(&mut app);
    click(&mut app, &ctx, ("tip-mask", "새싹"));
    click(&mut app, &ctx, ("tip-channel", "어두운 부분"));
    click(&mut app, &ctx, ("brush-spacing", "넓게"));
    app.tip_import.review.as_mut().unwrap().canvas.as_mut().unwrap().text =
        old[0].name.clone();
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::COMMAND), vec![]);
    assert!(app.dialog_open() && app.presets == old);
    app.tip_import.review.as_mut().unwrap().canvas.as_mut().unwrap().text =
        "  잎사귀  ".into();
    click(&mut app, &ctx, ("action_button", "브러시 추가"));
    assert!(!app.dialog_open(), "{:?}", app.error);
    assert_eq!(app.documents.active_session.document, art);
    assert_eq!(app.tip_name, "잎사귀");
    assert_eq!(app.brush_library.imported, [old.len()]);
    drop(app);
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "잎사귀");
    assert_eq!(app.tools.preset_category(saved), ToolCategory::Decoration);
    assert_eq!(saved.brush.spacing, 1.5);
    assert!(!saved.brush.pressure);
    assert!(
        matches!(&saved.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[0,0,0,0,32,0,0,0,0,0,0,0,0,0,0,0])
    );
}

#[test]
fn canvas_brush_trims_only_without_selection_caps_size_and_rejects_empty_sources()
 {
    use parfait_core::{Document, MaskCoverage};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    let cmd = Command::DefineBrush;
    let mut art = Document::new_with_paper(520, 4);
    let px = Arc::make_mut(&mut art.layers[1].pixels);
    for x in 4..516 {
        px[(520 + x) * 4 + 3] = 255;
    }
    art.layers[1].name = app.presets[0].name.clone();
    app.documents.active_session.document = art;
    app.execute_command(cmd, &ctx);
    ready(&mut app);
    let review = app.tip_import.review.take().unwrap();
    assert_eq!(review.items[0].original, [512, 1]);
    assert!(review.items[0].preset.name.ends_with(" (2)"));
    assert!(matches!(
        &review.items[0].preset.brush.tip,
        BrushTip::Image { width: 256, height: 256, .. }
    ));
    app.documents.active_session.document.active = 0;
    assert!(app.command_disabled_reason(cmd).is_some());
    app.documents.active_session.document.active = 1;
    app.documents.active_session.document.selection =
        Some(MaskCoverage::Uniform(0));
    assert!(app.command_disabled_reason(cmd).is_some());
    let mut outside = vec![0; 520 * 4];
    outside[0] = 255;
    app.documents.active_session.document.selection =
        Some(MaskCoverage::Dense(Arc::new(outside)));
    app.execute_command(cmd, &ctx);
    let job = app.tip_import.job.take().unwrap();
    let error = job.thread.join().unwrap().err().unwrap();
    assert!(error.to_string().contains("레이어"));
    assert!(app.tip_import.review.is_none());
}

#[test]
fn drop_zip_reads_mixed_psd_and_brushes_without_extracting_or_recursing() {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let path = dir.path().join("Kit.ZIP");
    let mut zip = ZipWriter::new(std::fs::File::create(&path).unwrap());
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(
        image::GrayImage::from_raw(2, 2, vec![0, 64, 128, 255]).unwrap(),
    )
    .write_to(&mut png, image::ImageFormat::Png)
    .unwrap();
    let mut preset = app.presets[0].clone();
    preset.name = "별".into();
    for (name, data) in [
        ("ink/별.abr", std::fs::read(sample(dir.path())).unwrap()),
        ("ink/별.png", png.into_inner()),
        ("ink/별.gbr", gimp_cell(2, 145)),
        (
            "ink/별.pbrush",
            serde_json::to_vec(&super::super::BrushFile { version: 9, preset })
                .unwrap(),
        ),
        ("ink/leaf.psd", psd_bytes()),
        ("ink/check.pat", pattern_bytes(1, &[10, 20, 30, 40])),
        ("ink/빈.pbrush", vec![]),
        ("ink/invalid.abr", vec![]),
        ("__MACOSX/._별.png", vec![]),
        ("ink/inner.zip", vec![1]),
        ("ink/unsupported.sut", vec![1]),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let count = app.presets.len();
    frame(&mut app, &ctx, vec![], vec![path]);
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 7);
    assert!(review.items[6].source == Source::Pat);
    assert!(review.items.iter().all(|i| i.in_zip && !i.selected));
    assert!(
        review.items[5].source == Source::Psd
            && review.items[5].masks.is_some()
    );
    assert_eq!(review.items[0].preset.name, "별 01");
    assert_eq!(review.items[4].preset.name, "별 (2)");
    assert!(review.items[2].masks.is_some());
    assert_eq!(review.items[3].preset.brush.spacing, 0.15);
    assert_eq!(review.warnings.len(), 3);
    assert!(review.warnings[0].contains("빈.pbrush"));
    assert!(review.warnings[1].contains("invalid.abr"));
    assert!(review.warnings[2].contains("2개"));
    assert!(!dir.path().join("ink").exists());
    click(&mut app, &ctx, ("brush-tip", "별 01"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert_eq!(app.presets.len(), count + 1);
    assert_eq!(app.tip_name, "별 01");
}

fn finish_pack(app: &mut Parfait, ctx: &egui::Context) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while app.tip_import.saving.is_some() {
        frame(app, ctx, vec![], vec![]);
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(app.error.is_none(), "{:?}", app.error);
}

#[test]
fn pack_preserves_saved_settings_and_retries_picker_without_touching_current_edits()
 {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("source")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.presets[0].favorite = true;
    app.presets[0].brush.pressure_spacing = true;
    app.presets[0].properties =
        crate::brush_details::PropertyLayout::blending(true);
    app.select_preset(0);
    app.brush.size = 123.;
    let old = app.presets.clone();
    let art = app.documents.active_session.document.clone();
    let path = dir.path().join("Local");
    mock(&ctx, vec![None, Some(vec![path.clone()])]);
    app.execute_command(Command::ExportBrushSet, &ctx);
    click(&mut app, &ctx, ("brush-tip", &old[1].name));
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert_eq!(calls(&ctx), [Kind::Save]);
    assert!(app.tip_import.review.is_some());
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert_eq!(calls(&ctx), [Kind::Save, Kind::Save]);
    finish_pack(&mut app, &ctx);
    assert!(!app.tip_import.is_open());
    assert!(app.presets == old && app.brush.size == 123.);
    assert_eq!(app.documents.active_session.document, art);
    let path = path.with_extension("zip");
    assert!(path.is_file());
    let profile = dir.path().join("destination");
    let mut reader = Parfait::open_legacy(profile.clone()).unwrap();
    reader.queue_tips(&[path], &ctx).unwrap();
    ready(&mut reader);
    let mut review = reader.tip_import.review.take().unwrap();
    assert_eq!(review.items.len(), 2);
    for (i, item) in review.items.iter_mut().enumerate() {
        assert!(
            item.preset.brush == old[i].brush
                && item.preset.properties == old[i].properties
        );
        assert!(!item.preset.favorite);
        assert!(item.preset.name.ends_with(" (2)"));
        item.selected = true;
    }
    reader.apply_tips(&review).unwrap();
    drop(reader);
    let restored = Parfait::open_legacy(profile).unwrap();
    assert!(restored.presets.ends_with(&[
        review.items[0].preset.clone(),
        review.items[1].preset.clone()
    ]));
}

#[test]
fn image_pack_blocks_incompatible_presets_then_roundtrips_gbr_and_png() {
    use crate::brushes::export::Format;
    use crate::file_dialog::tests::{calls, mock};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("source")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for format in [Format::Gbr, Format::Png] {
        let path = dir.path().join(format!("{}.zip", format.ext()));
        mock(&ctx, vec![Some(vec![path.clone()])]);
        app.execute_command(Command::ExportBrushSet, &ctx);
        let review = app.tip_import.review.as_mut().unwrap();
        review.pack = Some(pack::Output::Zip(format));
        for i in &mut review.items {
            i.selected = true;
        }
        let expected = review
            .items
            .iter()
            .filter(|i| i.original[0] > 0)
            .map(|i| i.preset.clone())
            .collect::<Vec<_>>();
        assert!(!expected.is_empty());
        click(&mut app, &ctx, ("action_button", "저장 위치…"));
        assert!(calls(&ctx).is_empty());
        click(&mut app, &ctx, ("brush-zip", "incompatible"));
        click(&mut app, &ctx, ("action_button", "저장 위치…"));
        finish_pack(&mut app, &ctx);
        app.queue_tips(&[path], &ctx).unwrap();
        ready(&mut app);
        let review = app.tip_import.review.take().unwrap();
        assert_eq!(review.items.len(), expected.len());
        for (item, original) in review.items.iter().zip(expected) {
            assert!(item.preset.brush.tip == original.brush.tip);
            if format == Format::Gbr {
                assert_eq!(item.preset.brush.spacing, original.brush.spacing);
            }
        }
    }
}

#[test]
fn drop_on_visible_brush_palette_reviews_mixed_tips_while_canvas_keeps_opening_pictures()
 {
    use crate::workspace::{Location, Palette};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.presets.clone();
    let art = app.documents.active_session.document.clone();
    let abr = sample(dir.path());
    let stamp = dir.path().join("stamp.PnG");
    image::save_buffer_with_format(
        &stamp,
        &[20, 100, 180, 220],
        2,
        2,
        image::ColorType::L8,
        image::ImageFormat::Png,
    )
    .unwrap();
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1120., 780.));
    let layout = |app: &mut Parfait| {
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.workspace_ui(ui),
            );
            output.textures_delta.clear();
        }
        app.brush_drop_rect(&ctx).unwrap()
    };
    let drop_at =
        |app: &mut Parfait, point, paths: Vec<&PathBuf>, hover: bool| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![Event::PointerMoved(point)],
                    hovered_files: if hover {
                        paths
                            .iter()
                            .map(|p| egui::HoveredFile {
                                path: Some(p.to_path_buf()),
                                ..Default::default()
                            })
                            .collect()
                    } else {
                        vec![]
                    },
                    dropped_files: if !hover {
                        paths
                            .iter()
                            .map(|p| {
                                Arc::new(DropPath(p.to_path_buf()))
                                    as egui::DroppedFileHandle
                            })
                            .collect()
                    } else {
                        vec![]
                    },
                    ..Default::default()
                },
                |ui| {
                    app.file_drop_input(ui.ctx());
                    app.file_open_ui(ui.ctx());
                },
            );
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|shape| {
                    if let egui::Shape::Text(t) = shape.shape {
                        Some(t.galley.text().to_owned())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        };
    let rect = layout(&mut app);
    let psd = dir.path().join("leaf.PsD");
    std::fs::write(&psd, psd_bytes()).unwrap();
    let labels = drop_at(&mut app, rect.center(), vec![&psd], true);
    assert!(
        labels.contains("통합 이미지") && !labels.contains("새 탭"),
        "{labels}"
    );
    let labels = drop_at(&mut app, screen.center(), vec![&psd], true);
    assert!(
        labels.contains("새 탭")
            && labels.contains("여기에 놓기")
            && !labels.contains("통합 이미지"),
        "{labels}"
    );
    let labels = drop_at(&mut app, rect.center(), vec![&abr, &stamp], true);
    assert!(
        labels.contains("2개를 브러시로") && !labels.contains("새 탭"),
        "{labels}"
    );
    assert!(!app.tip_import.is_open());
    let ora = dir.path().join("flower.ORA");
    crate::image_import::painting_fixture(&ora, true);
    let labels = drop_at(&mut app, rect.center(), vec![&ora], true);
    assert!(labels.contains("통합 이미지") && !labels.contains("새 탭"));
    drop_at(&mut app, rect.center(), vec![&abr, &stamp, &psd, &ora], false);
    ready(&mut app);
    let review = app.tip_import.review.take().unwrap();
    assert_eq!(review.items.len(), 5);
    assert_eq!(review.items[4].source.label(), "ORA");
    assert!(review.items[3].source == Source::Psd);
    assert!(review.items[2].source == Source::Image);
    assert!(
        app.presets == before
            && app.documents.active_session.document == art
            && !app.file_opens.waiting()
    );
    assert!(!rect.contains(screen.center()));
    drop_at(&mut app, screen.center(), vec![&abr, &stamp], false);
    assert!(app.notice.as_deref().unwrap().contains("보조 도구"));
    assert!(!app.tip_import.is_open() && !app.file_opens.waiting());
    let brush = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Brushes)
        .unwrap();
    brush.location = Location::Floating;
    brush.rect = [440., 100., 240., 300.];
    let floating = layout(&mut app);
    assert!(!rect.contains(floating.center()));
    drop_at(&mut app, floating.center(), vec![&stamp], false);
    ready(&mut app);
    assert_eq!(app.tip_import.review.take().unwrap().items.len(), 1);
    app.hide_panels = true;
    assert!(app.brush_drop_rect(&ctx).is_none());
    drop_at(&mut app, floating.center(), vec![&psd], false);
    assert!(app.file_opens.waiting() && !app.tip_import.is_open());
}

#[test]
fn detached_brush_window_rejects_documents_and_blocked_drops_but_accepts_image_without_position()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    let image = dir.path().join("texture.bmp");
    image::save_buffer_with_format(
        &image,
        &[40, 160, 80, 36],
        2,
        2,
        image::ColorType::L8,
        image::ImageFormat::Bmp,
    )
    .unwrap();
    let deliver = |app: &mut Parfait, path: PathBuf, enabled| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                dropped_files: vec![
                    Arc::new(DropPath(path)) as egui::DroppedFileHandle
                ],
                ..Default::default()
            },
            |ui| app.detached_brush_drop(ui.ctx(), enabled),
        );
        output.textures_delta.clear();
    };
    let psd = dir.path().join("file.psd");
    std::fs::write(&psd, psd_bytes()).unwrap();
    deliver(&mut app, psd, true);
    ready(&mut app);
    assert!(
        app.tip_import.review.take().unwrap().items[0].source == Source::Psd
    );
    deliver(&mut app, dir.path().join("file.parfait"), true);
    assert!(app.notice.as_deref().unwrap().contains("메인 창"));
    deliver(&mut app, dir.path().join("tool.kpp"), true);
    assert!(app.notice.as_deref().unwrap().contains("BUNDLE"));
    deliver(&mut app, dir.path().join("tool.sut"), true);
    assert!(app.notice.as_deref().unwrap().contains("SUT"));
    deliver(&mut app, image.clone(), false);
    assert!(!app.tip_import.is_open() && !app.file_opens.waiting());
    deliver(&mut app, image, true);
    ready(&mut app);
    assert_eq!(app.tip_import.review.take().unwrap().items.len(), 1);
    assert!(!app.file_opens.waiting());
}

fn psd_bytes() -> Vec<u8> {
    use parfait_storage::psd;
    let mut doc = parfait_core::Document::new(2, 2);
    doc.layers[0].pixels = Arc::new(vec![0; 16]);
    doc.layers[1].pixels = Arc::new(vec![
        0, 0, 0, 128, 255, 255, 255, 200, 110, 110, 110, 255, 0, 0, 0, 0,
    ]);
    doc.set_selection(Some(parfait_core::MaskCoverage::Uniform(19)));
    doc.save_selection_layer("region".into()).unwrap();
    let mut data = vec![];
    psd::write(&doc, &mut data, psd::Options::default(), || false).unwrap();
    data
}

#[test]
fn psd_tip_picker_skips_bad_data_and_saves_only_the_chosen_mask() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let art = app.documents.active_session.document.clone();
    let before = app.presets.clone();
    let data = psd_bytes();
    let path = dir.path().join("leaf.PSD");
    let missing = dir.path().join("no-merged.psd");
    let bad = dir.path().join("not-psd.psd");
    std::fs::write(&path, &data).unwrap();
    std::fs::write(&missing, &data[..data.len() - 22]).unwrap();
    std::fs::write(&bad, b"wrong").unwrap();
    mock(&ctx, vec![Some(vec![bad, path.clone(), missing])]);
    app.execute_command(Command::ImportBrushes, &ctx);
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 1);
    assert_eq!(review.warnings.len(), 2);
    assert!(review.warnings[0].contains("not-psd.psd"));
    assert!(review.warnings[1].contains("저장된 통합 이미지"));
    assert!(review.items[0].source == Source::Psd);
    let coverage = |brush: &Brush| match &brush.tip {
        BrushTip::Image { mask, .. } => mask.clone(),
        _ => unreachable!(),
    };
    assert_eq!(
        coverage(&review.items[0].preset.brush).as_slice(),
        [128, 200, 255, 0]
    );
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == before && !app.tip_import.is_open());
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-mask", "leaf"));
    click(&mut app, &ctx, ("tip-channel", "어두운 부분"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert_eq!(app.presets.len(), before.len() + 1);
    assert_eq!(app.documents.active_session.document, art);
    assert_eq!(std::fs::read(&path).unwrap(), data);
    drop(app);
    std::fs::remove_file(path).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "leaf");
    assert_eq!(coverage(&saved.brush).as_slice(), [128, 0, 145, 0]);
}

#[test]
fn filtered_mask_changes_preserve_hidden_and_empty_channels_and_restore_defaults()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    let psd = dir.path().join("source.psd");
    std::fs::write(&psd, psd_bytes()).unwrap();
    let png = dir.path().join("copy.png");
    image::save_buffer(
        &png,
        &[0, 0, 0, 128, 255, 255, 255, 200, 110, 110, 110, 255, 0, 0, 0, 0],
        2,
        2,
        image::ColorType::Rgba8,
    )
    .unwrap();
    let white = dir.path().join("white.png");
    image::save_buffer(&white, &[255; 4], 2, 2, image::ColorType::L8).unwrap();
    app.queue_tips(&[psd, png, white, sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    let channels = |app: &Parfait| {
        let review = app.tip_import.review.as_ref().unwrap();
        review
            .items
            .iter()
            .filter_map(|i| i.masks.as_ref().map(|m| m.active))
            .collect::<Vec<_>>()
    };
    let apply = |app: &mut Parfait, label| {
        click(app, &ctx, ("tip-filter", "masks"));
        click(app, &ctx, ("tip-batch", label));
        for _ in 0..3 {
            frame(app, &ctx, vec![], vec![]);
        }
    };
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    assert_eq!(channels(&app), [0, 0, 2]);
    assert_eq!(app.tip_import.review.as_ref().unwrap().repeats, 1);
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("통합 이미지".into())], vec![]);
    apply(&mut app, "어두운 부분");
    assert_eq!(channels(&app), [1, 0, 2]);
    assert_eq!(app.tip_import.review.as_ref().unwrap().repeats, 0);
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    apply(&mut app, "어두운 부분");
    assert_eq!(channels(&app), [1, 1, 2]);
    assert_eq!(app.tip_import.review.as_ref().unwrap().repeats, 1);
    apply(&mut app, "자동");
    assert_eq!(channels(&app), [0, 0, 2]);
    assert!(
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .all(|i| !i.selected)
    );
    click(&mut app, &ctx, ("brush-tip", "copy"));
    click(&mut app, &ctx, ("tip-filter", "selected"));
    apply(&mut app, "밝은 부분");
    assert_eq!(channels(&app), [0, 2, 2]);
    assert!(app.tip_import.review.as_ref().unwrap().items[1].selected);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == before && !app.dialog_open());
}

#[test]
fn painting_brush_import_skips_preview_only_files_and_keeps_the_chosen_mask() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("petal.KRA");
    let bad = dir.path().join("preview.ora");
    crate::image_import::painting_fixture(&path, true);
    crate::image_import::painting_fixture(&bad, false);
    app.queue_tips(&[bad, path.clone()], &ctx).unwrap();
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 1);
    assert_eq!(review.items[0].source.label(), "KRA");
    assert!(
        review.warnings[0].contains("preview.ora")
            && review.warnings[0].contains("통합 이미지")
    );
    click(&mut app, &ctx, ("tip-mask", "petal"));
    click(&mut app, &ctx, ("tip-channel", "어두운 부분"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    drop(app);
    std::fs::remove_file(path).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "petal");
    let BrushTip::Image { mask, .. } = &saved.brush.tip else { panic!() };
    assert_eq!(mask.as_slice(), [128, 0, 155, 0]);
}

fn pattern_bytes(channels: u32, pixels: &[u8]) -> Vec<u8> {
    let name = "체크\0".as_bytes();
    let mut data = Vec::new();
    for field in [24 + name.len() as u32, 1, 2, 2, channels] {
        data.extend(field.to_be_bytes());
    }
    data.extend(b"GPAT");
    data.extend(name);
    data.extend(pixels);
    data
}

#[test]
fn pattern_all_depths_reject_corrupt_names_sizes_and_unrelated_files() {
    let read = |data: &[u8]| pattern::read(data, &|| Ok(()), &mut 1024);
    for (channels, pixels, expected) in [
        (1, vec![100, 0, 255, 127], [155, 255, 0, 128]),
        (2, vec![20, 50, 255, 0, 0, 220, 80, 255], [50, 0, 220, 255]),
        (
            3,
            vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255],
            [170, 170, 170, 0],
        ),
        (
            4,
            vec![0, 0, 0, 180, 255, 255, 255, 200, 0, 0, 0, 0, 0, 0, 0, 255],
            [180, 200, 0, 255],
        ),
    ] {
        let data = pattern_bytes(channels, &pixels);
        let (sample, _, title) = read(&data).unwrap();
        assert_eq!(sample.mask, expected);
        assert_eq!(title.as_deref(), Some("체크"));
        for n in 0..data.len() {
            assert!(read(&data[..n]).is_err());
        }
        assert!(read(&[&data[..], &[0]].concat()).is_err());
        assert!(pattern::read(&data, &|| Ok(()), &mut 3).is_err());
        assert!(
            pattern::read(&data, &|| anyhow::bail!("cancelled"), &mut 1024)
                .is_err()
        );
        for offset in [0, 4, 8, 12, 16, 20, 24] {
            let mut bad = data.clone();
            bad[offset] = 255;
            assert!(read(&bad).is_err());
        }
    }
    assert!(read(&pattern_bytes(2, &[0; 8])).is_err());
    assert!(
        read(b"unrelated").err().unwrap().to_string().contains("Photoshop PAT")
    );
}

#[test]
fn pattern_drop_selects_a_channel_and_retains_it_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("tile.PaT");
    std::fs::write(&path, pattern_bytes(2, &[0, 220, 255, 50, 0, 110, 10, 0]))
        .unwrap();
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.items[0].source == Source::Pat);
    click(&mut app, &ctx, ("tip-mask", "체크"));
    click(&mut app, &ctx, ("tip-channel", "어두운 부분"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    drop(app);
    std::fs::remove_file(path).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "체크");
    let BrushTip::Image { mask, .. } = &saved.brush.tip else { panic!() };
    assert_eq!(mask.as_slice(), [220, 0, 110, 0]);
}

#[test]
fn guide_picker_cancel_drop_and_keyboard_leave_the_pending_review_intact() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let old = app.presets.clone();
    let art = app.documents.active_session.document.clone();
    let path = sample(dir.path());
    app.open_brush_formats(&ctx);
    assert!(app.tip_import.browsing_formats() && app.dialog_open());
    click(&mut app, &ctx, ("tip-guide", "language"));
    click(&mut app, &ctx, ("action_button", "Close"));
    assert!(!app.dialog_open());
    app.open_brush_formats(&ctx);
    mock(&ctx, vec![None, Some(vec![path.clone()])]);
    click(&mut app, &ctx, ("action_button", "브러시 파일 선택…"));
    assert!(app.tip_import.browsing_formats());
    click(&mut app, &ctx, ("action_button", "브러시 파일 선택…"));
    ready(&mut app);
    click(&mut app, &ctx, ("brush-tip", "별빛 02"));
    click(&mut app, &ctx, ("tip-guide", "keyboard"));
    assert!(app.tip_import.guide.is_some());
    click(&mut app, &ctx, ("action_button", "검토로 돌아가기"));
    click(&mut app, &ctx, ("tip-guide", "open"));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    assert!(app.tip_import.guide.is_some());
    frame(&mut app, &ctx, vec![Event::Text("SUT".into())], vec![]);
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert!(app.tip_import.guide.is_some());
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert!(app.tip_import.guide.is_none());
    assert!(app.tip_import.review.as_ref().unwrap().items[1].selected);
    frame(&mut app, &ctx, keys(Key::F1, Modifiers::NONE), vec![]);
    assert!(app.tip_import.guide.is_some());
    click(&mut app, &ctx, ("action_button", "검토로 돌아가기"));
    assert!(app.tip_import.review.as_ref().unwrap().items[1].selected);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(!app.dialog_open());
    app.open_brush_formats(&ctx);
    let png = dir.path().join("dot.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([45, 0, 0, 220]))
        .save(&png)
        .unwrap();
    frame(&mut app, &ctx, vec![], vec![path, png, dir.path().join("tool.kpp")]);
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 3);
    assert!(
        review.warnings[0].contains("KPP")
            && review.warnings[0].contains("BUNDLE")
    );
    assert!(app.tip_import.guide.is_none() && !app.file_opens.waiting());
    assert!(old == app.presets && art == app.documents.active_session.document);
}

#[test]
fn edit_import_name_spacing_and_reset_without_selecting_or_losing_filter() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let old = app.presets.clone();
    let art = app.documents.active_session.document.clone();
    app.queue_tips(&[path.clone(), path.clone()], &ctx).unwrap();
    ready(&mut app);
    let spacing =
        app.tip_import.review.as_ref().unwrap().items[0].preset.brush.spacing;
    click(&mut app, &ctx, ("tip-edit", "별빛 01"));
    let editing = |app: &Parfait| {
        app.tip_import.review.as_ref().is_some_and(|r| r.edit.is_some())
    };
    assert!(editing(&app));
    let type_name = |app: &mut Parfait, name: &str| {
        for _ in 0..3 {
            frame(app, &ctx, vec![], vec![]);
        }
        frame(app, &ctx, keys(Key::A, Modifiers::COMMAND), vec![]);
        frame(app, &ctx, vec![Event::Text(name.to_owned())], vec![]);
    };
    for invalid in [
        " ",
        "둥근 펜",
        "Round PEN",
        "별빛02",
        "별빛 01 (2)",
        "123456789012345678901234567890123",
    ] {
        type_name(&mut app, invalid);
        frame(&mut app, &ctx, keys(Key::Enter, Modifiers::NONE), vec![]);
        assert!(editing(&app), "{invalid}");
    }
    let initial_size =
        app.tip_import.review.as_ref().unwrap().items[0].preset.brush.size;
    type_name(&mut app, "한글 도장");
    click(&mut app, &ctx, ("tip-size", "×2"));
    click(&mut app, &ctx, ("tip-spacing", "도장"));
    click(&mut app, &ctx, ("action_button", "적용"));
    assert!(!editing(&app));
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(!review.items.iter().any(|i| i.selected));
    assert_eq!(review.items[0].preset.name, "한글 도장");
    assert_eq!(review.items[0].preset.brush.size, initial_size * 2.);
    assert_eq!(review.items[0].preset.brush.spacing, 1.);
    assert!(
        review.items[2].duplicate.as_deref().unwrap().contains("한글 도장")
    );
    click(&mut app, &ctx, ("tip-edit", "한글 도장"));
    click(&mut app, &ctx, ("tip-edit", "reset"));
    click(&mut app, &ctx, ("action_button", "적용"));
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items[0].preset.brush.spacing, spacing);
    assert_eq!(review.items[0].preset.brush.size, initial_size);
    click(&mut app, &ctx, ("brush-tip", "별빛 01"));
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("별빛 01".into())], vec![]);
    frame(&mut app, &ctx, keys(Key::F2, Modifiers::NONE), vec![]);
    assert!(editing(&app));
    type_name(&mut app, "다시 그리기");
    click(&mut app, &ctx, ("tip-size", "×2"));
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert_eq!(
        app.tip_import.review.as_ref().unwrap().items[0].preset.name,
        "별빛 01"
    );
    click(&mut app, &ctx, ("tip-edit", "별빛 01"));
    assert_eq!(
        app.tip_import.review.as_ref().unwrap().items[0].preset.brush.size,
        initial_size
    );
    type_name(&mut app, "겨울별");
    click(&mut app, &ctx, ("tip-size", "×2"));
    click(&mut app, &ctx, ("tip-size", "처음"));
    click(&mut app, &ctx, ("tip-size", "÷2"));
    click(&mut app, &ctx, ("tip-spacing", "넓게"));
    click(&mut app, &ctx, ("action_button", "적용"));
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.items[0].selected);
    assert_eq!(review.filter.matches(&review.items), vec![0, 2]);
    frame(&mut app, &ctx, vec![], vec![]);
    frame(&mut app, &ctx, keys(Key::ArrowDown, Modifiers::NONE), vec![]);
    frame(&mut app, &ctx, keys(Key::F2, Modifiers::NONE), vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().edit.is_some());
    type_name(&mut app, "반짝임");
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::NONE), vec![]);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items[2].preset.name, "반짝임");
    assert!(!review.items[2].selected);
    assert!(app.presets == old && app.documents.active_session.document == art);
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    drop(app);
    std::fs::remove_file(path).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "겨울별");
    assert_eq!(saved.brush.size, initial_size * 0.5);
    assert_eq!(saved.brush.spacing, 1.5);
}

#[test]
fn import_tip_ime_commit_and_cancel_do_not_register() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let old = app.presets.clone();
    let path = dir.path().join("small.gbr");
    std::fs::write(&path, gimp_cell(2, 65)).unwrap();
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-edit", "Moon"));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "ㅂ".into(),
            active_range_chars: None,
        })],
        vec![],
    );
    let mut events = vec![Event::Ime(egui::ImeEvent::Commit("별빛 펜".into()))];
    events.extend(keys(Key::Enter, Modifiers::NONE));
    frame(&mut app, &ctx, events, vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().edit.is_some());
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::NONE), vec![]);
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.edit.is_none() && review.items[0].selected);
    assert_eq!(review.items[0].preset.name, "별빛 펜");
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(!app.tip_import.is_open() && app.presets == old);
}

#[test]
fn spacing_batch_scopes_changes_restores_individually_and_keeps_presets_opt_in()
{
    use super::super::BrushFile;
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let saved = app.presets.clone();
    let native = dir.path().join("ink.pbrush");
    let mut preset = saved[0].clone();
    preset.name = "Ink".into();
    preset.brush.spacing = 0.42;
    std::fs::write(
        &native,
        serde_json::to_vec(&BrushFile { version: 9, preset }).unwrap(),
    )
    .unwrap();
    let gbr = dir.path().join("moon.gbr");
    std::fs::write(&gbr, gimp_cell(2, 128)).unwrap();
    app.queue_tips(&[sample(dir.path()), gbr, native], &ctx).unwrap();
    ready(&mut app);
    let values = |app: &Parfait| {
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|i| i.preset.brush.spacing)
            .collect::<Vec<_>>()
    };
    let original = values(&app);
    assert_eq!(original[2..], [0.15, 0.42]);
    let open = |app: &mut Parfait| click(app, &ctx, ("tip-filter", "spacing"));
    open(&mut app);
    assert!(app.tip_import.review.as_ref().unwrap().spacing.is_none());
    click(&mut app, &ctx, ("tip-edit", "별빛 01"));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("첫 별".into())], vec![]);
    click(&mut app, &ctx, ("action_button", "적용"));
    for i in [0, 2, 3] {
        app.tip_import.review.as_mut().unwrap().items[i].selected = true;
    }
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("ABR".into())], vec![]);
    frame(&mut app, &ctx, keys(Key::F2, Modifiers::SHIFT), vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().spacing.is_some());
    click(&mut app, &ctx, ("tip-spacing", "넓게"));
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert_eq!(values(&app), original);
    open(&mut app);
    click(&mut app, &ctx, ("tip-spacing", "넓게"));
    click(&mut app, &ctx, ("action_button", "1개 변경"));
    assert_eq!(values(&app), [1.5, original[1], 0.15, 0.42]);
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    open(&mut app);
    click(&mut app, &ctx, ("tip-spacing", "도장"));
    click(&mut app, &ctx, ("action_button", "2개 변경"));
    assert_eq!(values(&app), [1., original[1], 1., 0.42]);
    open(&mut app);
    click(&mut app, &ctx, ("batch-spacing", "presets"));
    frame(&mut app, &ctx, keys(Key::PageUp, Modifiers::NONE), vec![]);
    click(&mut app, &ctx, ("batch-spacing", "presets"));
    frame(&mut app, &ctx, keys(Key::PageDown, Modifiers::NONE), vec![]);
    click(&mut app, &ctx, ("batch-spacing", "presets"));
    click(&mut app, &ctx, ("tip-spacing", "넓게"));
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::COMMAND), vec![]);
    assert_eq!(values(&app), [1.5, original[1], 1.5, 1.5]);
    open(&mut app);
    click(&mut app, &ctx, ("batch-spacing", "restore"));
    click(&mut app, &ctx, ("action_button", "2개 변경"));
    assert_eq!(values(&app), [original[0], original[1], 0.15, 1.5]);
    assert!(app.presets == saved);
    click(&mut app, &ctx, ("action_button", "3개 추가"));
    drop(app);
    let app = Parfait::open_legacy(profile).unwrap();
    let added = &app.presets[saved.len()..];
    assert_eq!(added.len(), 3);
    assert_eq!(added[0].name, "첫 별");
    assert_eq!(added[1].brush.spacing, 0.15);
    assert_eq!(added[2].brush.spacing, 1.5);
}

#[test]
fn sheet_split_preserves_original_pixels_channels_order_and_parent_review() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    let path = dir.path().join("별.png");
    let image = image::RgbaImage::from_fn(512, 512, |x, y| {
        let gray = match (x / 256, y / 256) {
            (0, 0) => {
                if x == 1 && y == 1 {
                    0
                } else {
                    90
                }
            }
            (1, 0) => 255,
            (0, 1) => 50,
            _ => 155,
        };
        image::Rgba([gray, gray, gray, 255])
    });
    image.save(&path).unwrap();
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    std::fs::remove_file(&path).unwrap();
    click(&mut app, &ctx, ("action_button", "격자 분할…"));
    for grid in [[1, 1], [3, 2], [128, 2]] {
        app.tip_import.review.as_mut().unwrap().sheet.as_mut().unwrap().grid =
            grid;
        click(&mut app, &ctx, ("action_button", "분할 검토"));
        assert!(!app.tip_import.loading());
    }
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().items[0].selected);
    click(&mut app, &ctx, ("action_button", "격자 분할…"));
    app.tip_import.review.as_mut().unwrap().sheet.as_mut().unwrap().grid =
        [2, 2];
    click(&mut app, &ctx, ("action_button", "분할 검토"));
    app.tip_import.job.as_ref().unwrap().cancel.store(true, Ordering::Relaxed);
    ready(&mut app);
    assert!(
        app.tip_import.review.as_ref().unwrap().sheet.as_ref().unwrap().open
    );
    click(&mut app, &ctx, ("action_button", "분할 검토"));
    ready(&mut app);
    assert!(!app.tip_import.reviewing_files());
    assert!(app.queue_tips(&[sample(dir.path())], &ctx).is_err());
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(
        review.items.iter().map(|i| i.preset.name.as_str()).collect::<Vec<_>>(),
        ["별 01", "별 03", "별 04"]
    );
    assert!(review.warnings[0].contains("제외 · 2"));
    let BrushTip::Image { width, mask, .. } = &review.items[0].preset.brush.tip
    else {
        panic!()
    };
    assert_eq!(*width, 256);
    assert_eq!((mask[0], mask[257]), (165, 255));
    assert!(
        review
            .items
            .iter()
            .all(|i| !i.selected && i.masks.as_ref().unwrap().active == 1)
    );
    click(&mut app, &ctx, ("action_button", "원본으로…"));
    click(&mut app, &ctx, ("action_button", "원본으로 복원"));
    assert!(app.tip_import.review.as_ref().unwrap().sheet.is_some());
    assert!(app.presets == before);
    click(&mut app, &ctx, ("action_button", "격자 분할…"));
    click(&mut app, &ctx, ("sheet-mask", "밝은 부분"));
    click(&mut app, &ctx, ("action_button", "분할 검토"));
    ready(&mut app);
    assert_eq!(app.tip_import.review.as_ref().unwrap().items.len(), 4);
    click(&mut app, &ctx, ("brush-tip", "별 01"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    drop(app);
    let app = Parfait::open_legacy(profile).unwrap();
    let preset = app.presets.last().unwrap();
    assert_eq!(preset.name, "별 01");
    let BrushTip::Image { mask, .. } = &preset.brush.tip else { panic!() };
    assert_eq!((mask[0], mask[257]), (90, 0));
}

#[test]
fn sheet_margins_reset_and_exclude_separator_pixels_on_a_small_screen() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let path = dir.path().join("꽃.png");
    let mut img = image::GrayImage::new(13, 12);
    for (index, (left, top)) in
        [(2, 1), (7, 1), (2, 7), (7, 7)].into_iter().enumerate()
    {
        for y in 0..3 {
            for x in 0..3 {
                img.put_pixel(
                    left + x,
                    top + y,
                    image::Luma([10 + index as u8 * 30 + (y * 3 + x) as u8]),
                );
            }
        }
    }
    img.save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("action_button", "격자 분할…"));
    let set = |app: &mut Parfait| {
        let sheet =
            app.tip_import.review.as_mut().unwrap().sheet.as_mut().unwrap();
        sheet.grid = [2, 2];
        sheet.set_insets([2, 1, 3, 2, 2, 3]);
    };
    set(&mut app);
    click(&mut app, &ctx, ("sheet", "reset"));
    click(&mut app, &ctx, ("action_button", "분할 검토"));
    assert!(!app.tip_import.loading());
    set(&mut app);
    click(&mut app, &ctx, ("sheet", "options"));
    click(&mut app, &ctx, ("action_button", "분할 검토"));
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 4);
    for (index, item) in review.items.iter().enumerate() {
        assert_eq!(item.original, [3, 3]);
        let BrushTip::Image { mask, .. } = &item.preset.brush.tip else {
            panic!()
        };
        let start = 245 - index as u8 * 30;
        assert_eq!((mask[0], mask[8]), (start, start - 8));
        assert!(!mask.contains(&255));
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn png_sheet_pack_preserves_masks_centering_and_spare_cells_after_reopen() {
    use crate::file_dialog::tests::{calls, mock};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("source")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let samples = [
        (3, 3, vec![3, 7, 13, 27, 55, 82, 111, 201, 255]),
        (1, 1, vec![135]),
        (2, 1, vec![13, 243]),
        (1, 2, vec![15, 101]),
        (1, 1, vec![255]),
    ];
    app.presets.truncate(8);
    for (preset, (w, h, mask)) in app.presets.iter_mut().zip(samples) {
        preset.brush.tip =
            BrushTip::Image { width: w, height: h, mask: Arc::new(mask) };
    }
    let expected = [
        vec![3, 7, 13, 27, 55, 82, 111, 201, 255],
        vec![0, 0, 0, 0, 135, 0, 0, 0, 0],
        vec![0, 0, 0, 13, 243, 0, 0, 0, 0],
        vec![0, 15, 0, 0, 101, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 255, 0, 0, 0, 0],
    ];
    let original = app.presets.clone();
    for white in [false, true] {
        let path = dir.path().join("Parfait-sheet-3x2.png");
        if white {
            std::fs::remove_file(&path).unwrap();
        }
        mock(&ctx, vec![None, Some(vec![path.clone()])]);
        app.execute_command(Command::ExportBrushSet, &ctx);
        click(&mut app, &ctx, ("pack", "output"));
        click(&mut app, &ctx, ("pack", "sheet"));
        click(&mut app, &ctx, ("tip-filter", "images"));
        click(&mut app, &ctx, ("tip-filter", "toggle"));
        let review = app.tip_import.review.as_ref().unwrap();
        assert_eq!(review.items.iter().filter(|i| i.selected).count(), 5);
        click(&mut app, &ctx, ("action_button", "시트 배치…"));
        click(&mut app, &ctx, ("action_button", "뒤로"));
        click(&mut app, &ctx, ("action_button", "시트 배치…"));
        if white {
            click(&mut app, &ctx, ("sheet-paper", "흰 배경"));
        }
        click(&mut app, &ctx, ("action_button", "PNG 저장…"));
        assert_eq!(calls(&ctx).len(), 1);
        assert!(!path.exists());
        click(&mut app, &ctx, ("action_button", "PNG 저장…"));
        finish_pack(&mut app, &ctx);
        let img = image::open(&path).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (9, 6));
        assert_eq!(
            img.get_pixel(8, 5).0,
            if white { [255; 4] } else { [0; 4] }
        );
        app.queue_tips(&[path], &ctx).unwrap();
        ready(&mut app);
        assert_eq!(
            app.tip_import
                .review
                .as_ref()
                .unwrap()
                .sheet
                .as_ref()
                .unwrap()
                .grid,
            [3, 2]
        );
        click(&mut app, &ctx, ("action_button", "격자 분할…"));
        click(&mut app, &ctx, ("action_button", "분할 검토"));
        ready(&mut app);
        let review = app.tip_import.review.take().unwrap();
        assert_eq!(review.items.len(), 5);
        for (item, expected) in review.items.iter().zip(&expected) {
            let BrushTip::Image { mask, .. } = &item.preset.brush.tip else {
                panic!()
            };
            assert_eq!(mask.as_slice(), expected);
        }
        assert!(app.presets == original);
    }
}

#[test]
fn gih_exports_ordered_cells_and_reopens_distinct_names_before_registration() {
    use crate::file_dialog::tests::{calls, mock};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("source")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    for (i, (name, step, alpha)) in
        [("별빛 07", 0.18, 42), ("잎사귀", 0.43, 201)].into_iter().enumerate()
    {
        let p = &mut app.presets[i];
        p.name = name.into();
        p.brush.gap_mode = parfait_core::GapMode::Fixed;
        p.brush.spacing = step;
        p.brush.tip = BrushTip::Image {
            width: 2,
            height: 2,
            mask: Arc::new(vec![alpha, 255, 0, 1]),
        };
    }
    let original = app.presets.clone();
    let path = dir.path().join("breeze");
    mock(&ctx, vec![None, Some(vec![path.clone()])]);
    app.execute_command(Command::ExportBrushSet, &ctx);
    for (index, item) in
        app.tip_import.review.as_mut().unwrap().items.iter_mut().enumerate()
    {
        item.selected = index < 2;
    }
    click(&mut app, &ctx, ("pack", "output"));
    click(&mut app, &ctx, ("pack", "pipe"));
    click(&mut app, &ctx, ("action_button", "GIH 설정…"));
    click(&mut app, &ctx, ("pipe", "title"));
    let shortcut = |pressed| Event::Key {
        key: Key::A,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    frame(
        &mut app,
        &ctx,
        vec![shortcut(true), shortcut(false), Event::Text("  ".into())],
        vec![],
    );
    click(&mut app, &ctx, ("action_button", "GIH 저장…"));
    assert!(calls(&ctx).is_empty());
    click(&mut app, &ctx, ("pipe", "title"));
    frame(
        &mut app,
        &ctx,
        vec![shortcut(true), shortcut(false), Event::Text("잎과 별".into())],
        vec![],
    );
    click(&mut app, &ctx, ("pipe", "필압"));
    click(&mut app, &ctx, ("pipe-move", "0/1"));
    click(&mut app, &ctx, ("action_button", "GIH 저장…"));
    assert_eq!(calls(&ctx).len(), 1);
    assert!(!path.with_extension("gih").exists());
    click(&mut app, &ctx, ("action_button", "GIH 저장…"));
    finish_pack(&mut app, &ctx);
    assert!(app.presets == original);
    let path = path.with_extension("gih");
    let bytes = std::fs::read(&path).unwrap();
    let mut lines = bytes.splitn(3, |b| *b == b'\n');
    assert_eq!(lines.next().unwrap(), "잎과 별".as_bytes());
    assert_eq!(lines.next().unwrap(),b"2 ncells:2 cellwidth:2 cellheight:2 step:43 dim:1 cols:1 rows:1 placement:constant rank0:2 sel0:pressure");
    let mut body = lines.next().unwrap();
    for i in [1, 0] {
        let size = u32::from_be_bytes(body[0..4].try_into().unwrap()) as usize;
        assert_eq!(&body[20..24], b"GIMP");
        assert_eq!(&body[28..size - 1], original[i].name.as_bytes());
        body = &body[size + 4..];
    }
    assert!(body.is_empty());
    let profile = dir.path().join("receiver");
    let mut reader = Parfait::open_legacy(profile.clone()).unwrap();
    reader.queue_tips(&[path], &ctx).unwrap();
    ready(&mut reader);
    let view = reader.tip_import.review.as_ref().unwrap();
    assert!(
        view.items.iter().all(|item| item.source_info.as_deref()
            == Some("잎과 별 · 필압 · Pressure"))
    );
    assert_eq!(view.items.len(), 2);
    for (item, i) in view.items.iter().zip([1, 0]) {
        assert_eq!(item.preset.name, original[i].name);
        assert!(item.preset.brush.tip == original[i].brush.tip);
        assert_eq!(item.preset.brush.spacing, original[i].brush.spacing);
    }
    let start = reader.presets.len();
    click(&mut reader, &ctx, ("tip-filter", "toggle"));
    click(&mut reader, &ctx, ("action_button", "2개 추가"));
    drop(reader);
    let reader = Parfait::open_legacy(profile).unwrap();
    assert_eq!(reader.presets[start].name, "잎사귀");
    assert_eq!(reader.presets[start + 1].name, "별빛 07");
}

#[test]
fn netpbm_mask_drop_switches_polarity_and_persists_without_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("꽃잎.PgM");
    std::fs::write(&path, b"P2\n# stamp\n2 2\n1023\n0 341 682 1023\n").unwrap();
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.sheet.is_some());
    assert!(review.items[0].source == Source::Netpbm("PGM"));
    let BrushTip::Image { mask, .. } = &review.items[0].preset.brush.tip else {
        panic!()
    };
    assert_eq!(mask.as_slice(), [255, 170, 85, 0]);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("preview-tip-masks"), true));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    assert!(egui::Popup::is_any_open(&ctx));
    click(&mut app, &ctx, ("tip-channel", "밝은 부분"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    drop(app);
    std::fs::remove_file(path).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    let saved = app.presets.last().unwrap();
    assert_eq!(saved.name, "꽃잎");
    let BrushTip::Image { mask, .. } = &saved.brush.tip else { panic!() };
    assert_eq!(mask.as_slice(), [0, 85, 170, 255]);
}

#[test]
fn netpbm_zip_keeps_alpha_and_plain_tips_when_an_entry_is_broken() {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stamps.zip");
    let mut zip = ZipWriter::new(std::fs::File::create(&path).unwrap());
    for (name, data) in [
        ("x/bad.pgm", b"P5\n1 1\n255\n".as_slice()),
        ("x/ink.pam", b"P7\nWIDTH 2\nHEIGHT 2\nDEPTH 2\nMAXVAL 255\nTUPLTYPE GRAYSCALE_ALPHA\nENDHDR\n\0\x12\0\x23\0\x34\0\xff"),
        ("x/dots.pbm", b"P1\n2 2\n1001"),
        ("x/sun.ppm", b"P3\n1 1\n255\n255 0 0"),
        ("x/shade.pnm", b"P5\n1 1\n255\n#"),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.items.len(), 4);
    assert!(review.items.iter().all(|i| i.in_zip && !i.selected));
    assert_eq!(review.warnings.len(), 1);
    assert!(review.warnings[0].contains("bad.pgm"));
    for (i, expect) in
        [[18, 35, 52, 255].as_slice(), &[255, 0, 0, 255], &[170], &[220]]
            .iter()
            .enumerate()
    {
        let BrushTip::Image { mask, .. } = &review.items[i].preset.brush.tip
        else {
            panic!()
        };
        assert_eq!(mask.as_slice(), *expect);
    }
}

#[test]
fn generated_vbr_drop_and_mixed_zip_save_only_the_requested_shape() {
    use parfait_core::{Document, Point, Stroke};
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let path = dir.path().join("oval.Vbr");
    std::fs::write(&path, "GIMP-VBR\n1.0\n납작펜\n10\n12\n0.4\n2\n30\n")
        .unwrap();
    let archive = dir.path().join("set.zip");
    let mut zip = ZipWriter::new(std::fs::File::create(&archive).unwrap());
    zip.start_file("stamps/bad.vbr", SimpleFileOptions::default()).unwrap();
    zip.write_all(b"GIMP-VBR\n1.5\n").unwrap();
    zip.start_file("stamps/star.VBR", SimpleFileOptions::default()).unwrap();
    zip.write_all(
        "GIMP-VBR\n1.5\n별도장\ndiamond\n135\n24\n5\n1\n3\n0\n".as_bytes(),
    )
    .unwrap();
    zip.finish().unwrap();
    let count = app.presets.len();
    frame(&mut app, &ctx, vec![], vec![path, archive.clone()]);
    ready(&mut app);
    let view = app.tip_import.review.as_ref().unwrap();
    assert_eq!(view.items.len(), 2);
    assert_eq!(view.items[0].preset.name, "납작펜");
    assert!(view.items[1].source == Source::Vbr && view.items[1].in_zip);
    assert_eq!(view.warnings.len(), 1);
    assert!(view.warnings[0].contains("bad.vbr"));
    let expected = view.items[1].preset.brush.clone();
    assert_eq!((expected.size, expected.spacing), (48., 1.35));
    click(&mut app, &ctx, ("brush-tip", "별도장"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert_eq!(app.tip_name, "별도장");
    drop(app);
    std::fs::remove_file(archive).unwrap();
    let app = Parfait::open_legacy(profile).unwrap();
    assert_eq!(app.presets.len(), count + 1);
    let saved = &app.presets.last().unwrap().brush;
    assert!(*saved == expected);
    let mut doc = Document::new(64, 64);
    Stroke::begin(
        &mut doc,
        saved.clone(),
        Point { x: 32.5, y: 32.5, pressure: 1. },
    );
    let coverage = |x: usize, y: usize| {
        doc.layers[doc.active].pixels[4 * (y * 64 + x) + 3]
    };
    assert!(coverage(32, 32) > 0 && coverage(50, 32) > 0);
    assert_eq!(coverage(14, 32), 0);
}

#[test]
fn keyboard_filters_mask_and_checked_rows_keep_the_next_selection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let paths =
        ["눈.pgm", "달.pgm", "별.pgm"].map(|name| dir.path().join(name));
    for (i, p) in paths.iter().enumerate() {
        std::fs::write(p, format!("P2\n2 2\n255\n0 {} 128 255\n", 30 + i))
            .unwrap();
    }
    app.queue_tips(&paths, &ctx).unwrap();
    ready(&mut app);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    let key = |app: &mut Parfait, k, m| frame(app, &ctx, keys(k, m), vec![]);
    let before = app.presets.len();
    frame(&mut app, &ctx, vec![Event::Text("Netpbm 달".into())], vec![]);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.filter.matches(&r.items), vec![1]);
    key(&mut app, Key::F6, Modifiers::SHIFT);
    assert_eq!(
        app.tip_import.review.as_ref().unwrap().category,
        ToolCategory::Picker
    );
    key(&mut app, Key::F6, Modifiers::NONE);
    key(&mut app, Key::F6, Modifiers::NONE);
    key(&mut app, Key::F4, Modifiers::NONE);
    key(&mut app, Key::Enter, Modifiers::NONE);
    key(&mut app, Key::Escape, Modifiers::NONE);
    key(&mut app, Key::F3, Modifiers::SHIFT);
    key(&mut app, Key::F3, Modifiers::NONE);
    key(&mut app, Key::ArrowUp, Modifiers::NONE);
    key(&mut app, Key::Enter, Modifiers::NONE);
    key(&mut app, Key::ArrowUp, Modifiers::NONE);
    key(&mut app, Key::Enter, Modifiers::NONE);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.filter.matches(&r.items), vec![1]);
    key(&mut app, Key::Enter, Modifiers::COMMAND);
    assert_eq!(app.presets.len(), before + 1);
    let p = app.presets.last().unwrap();
    assert_eq!(p.name, "달");
    assert_eq!(app.tools.preset_category(p), ToolCategory::Pencil);
    let BrushTip::Image { mask, .. } = &p.brush.tip else { panic!() };
    assert_eq!(mask.as_slice(), [0, 31, 128, 255]);
}

#[test]
fn append_files_preserves_masks_choices_and_sheet_on_cancel_and_undo() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let pgm = dir.path().join("나비.pgm");
    let png = dir.path().join("나비.png");
    let abr = sample(dir.path());
    let bad = dir.path().join("손상.abr");
    std::fs::write(&bad, b"invalid").unwrap();
    std::fs::write(&pgm, b"P2\n2 2\n255\n0 47 128 255\n").unwrap();
    image::GrayImage::from_raw(2, 2, vec![0, 47, 128, 255])
        .unwrap()
        .save(&png)
        .unwrap();
    let before = app.presets.clone();
    app.queue_tips(&[pgm.clone()], &ctx).unwrap();
    ready(&mut app);
    let r = app.tip_import.review.as_mut().unwrap();
    r.category = ToolCategory::Decoration;
    r.strokes = true;
    r.items[0].set_spacing(0.68);
    r.items[0].preset.name = "수정한 나비".into();
    assert!(r.items[0].cycle_mask());
    let chosen = r.items[0].preset.brush.tip.clone();
    std::fs::remove_file(&pgm).unwrap();
    mock(&ctx, vec![None, Some(vec![abr.clone(), bad.clone()])]);
    click(&mut app, &ctx, ("tip-append", "pick"));
    assert!(app.tip_import.review.as_ref().unwrap().sheet.is_some());
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(&mut app, &ctx, keys(Key::O, Modifiers::COMMAND), vec![]);
    ready(&mut app);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(
        (r.files, r.items.len(), r.warnings.len(), r.repeats),
        (3, 3, 1, 0)
    );
    assert!(
        r.items[0].selected
            && !r.items[1].selected
            && r.strokes
            && r.sheet.is_none()
    );
    assert_eq!(r.category, ToolCategory::Decoration);
    click(&mut app, &ctx, ("tip-append", "undo"));
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!((r.files, r.items.len(), r.warnings.len()), (1, 1, 0));
    assert!(r.sheet.is_some() && r.items[0].preset.brush.tip == chosen);
    assert!(app.queue_tips(&vec![abr.clone(); 64], &ctx).is_err());
    app.queue_tips(&[abr.clone()], &ctx).unwrap();
    assert!(app.queue_tips(&[abr.clone()], &ctx).is_err());
    // Even when the read has finished, Escape cancels only the new files.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !app.tip_import.job.as_ref().unwrap().thread.is_finished() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    frame(&mut app, &ctx, keys(Key::Escape, Modifiers::NONE), vec![]);
    ready(&mut app);
    assert!(app.tip_import.review.as_ref().unwrap().sheet.is_some());
    app.queue_tips(&[bad], &ctx).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while app.tip_import.loading() {
        app.poll_tips();
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(app.error.take().unwrap().contains("손상"));
    assert!(app.tip_import.review.as_ref().unwrap().sheet.is_some());
    frame(&mut app, &ctx, vec![], vec![png.clone()]);
    ready(&mut app);
    assert!(!app.file_opens.waiting());
    let r = app.tip_import.review.as_mut().unwrap();
    assert_eq!(r.items.len(), 2);
    assert_eq!(r.items[1].preset.name, "나비 (2)");
    assert_eq!(r.repeats, 0);
    assert!(r.items[1].cycle_mask());
    assert_eq!(duplicates::annotate(&mut r.items), 1);
    assert!(r.items[1].duplicate.as_ref().unwrap().contains("수정한 나비"));
    frame(&mut app, &ctx, vec![], vec![png, abr]);
    ready(&mut app);
    let r = app.tip_import.review.as_mut().unwrap();
    assert_eq!((r.items.len(), r.files, r.repeats), (5, 4, 1));
    assert!(r.items[0].preset.brush.tip == chosen);
    assert!(app.presets == before);
    r.items[4].selected = true;
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::COMMAND), vec![]);
    assert_eq!(app.presets.len(), before.len() + 2);
    assert_eq!(app.presets[before.len()].brush.spacing, 0.68);
    assert_eq!(app.presets.last().unwrap().name, "별빛 02");
    assert_eq!(
        app.tools.preset_category(app.presets.last().unwrap()),
        ToolCategory::Decoration
    );
}

#[test]
fn append_rejects_whole_overflow_file_and_undo_restores_filter_and_budget() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let abr = sample(dir.path());
    let pipe = dir.path().join("set.gih");
    let mut data = b"Pipe\n125 ncells:125\n".to_vec();
    for i in 0..125 {
        data.extend(gimp_cell(2, i));
    }
    std::fs::write(&pipe, data).unwrap();
    let gbr = dir.path().join("one.gbr");
    std::fs::write(&gbr, gimp_cell(2, 177)).unwrap();
    app.queue_tips(&[pipe, abr.clone()], &ctx).unwrap();
    ready(&mut app);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("별빛".into())], vec![]);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.filter.matches(&r.items), [125, 126]);
    app.queue_tips(&[abr, gbr.clone()], &ctx).unwrap();
    ready(&mut app);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.items.len(), 128);
    assert!(r.items.last().unwrap().source == Source::Gbr);
    assert!(r.warnings.iter().any(|w| w.contains("128")));
    assert_eq!(r.filter.matches(&r.items).len(), 128);
    assert!(app.queue_tips(std::slice::from_ref(&gbr), &ctx).is_err());
    click(&mut app, &ctx, ("tip-append", "undo"));
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.filter.matches(&r.items), [125, 126]);
    app.queue_tips(&[gbr], &ctx).unwrap();
    ready(&mut app);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.items.len(), 128);
    assert!(r.warnings.is_empty());
}

#[test]
fn convert_selected_abr_without_registration_protects_sources_and_edits() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("src")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    let tools = app.tools.clone();
    let original = app.documents.active_session.document.clone();
    let path = sample(dir.path());
    let existing = dir.path().join("existing.zip");
    std::fs::write(&existing, b"keep me").unwrap();
    let target = dir.path().join("tips.zip");
    mock(
        &ctx,
        vec![None, Some(vec![existing.clone()]), Some(vec![target.clone()])],
    );
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    std::fs::remove_file(&path).unwrap();
    click(&mut app, &ctx, ("brush-tip", "별빛 02"));
    let item = &mut app.tip_import.review.as_mut().unwrap().items[1];
    item.set_spacing(0.38);
    item.preset.name = "내 붓".to_owned();
    let expected = item.preset.clone();
    click(&mut app, &ctx, ("tip-convert", "toggle"));
    assert!(app.tip_import.review.as_ref().unwrap().converting());
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert!(app.tip_import.saving.is_none());
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert!(app.error.take().unwrap().contains("새 이름"));
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep me");
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    finish_pack(&mut app, &ctx);
    let r = app.tip_import.review.as_ref().unwrap();
    assert!(
        r.converted.is_some() && r.items[1].selected && !r.items[0].selected
    );
    assert!(r.items[1].preset == expected);
    let mut reader = Parfait::open_legacy(dir.path().join("read")).unwrap();
    reader.queue_tips(&[target], &ctx).unwrap();
    ready(&mut reader);
    let items = &reader.tip_import.review.as_ref().unwrap().items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].preset.name, expected.name);
    assert!(items[0].preset.brush == expected.brush);
    click(&mut app, &ctx, ("tip-convert", "toggle"));
    let r = app.tip_import.review.as_ref().unwrap();
    assert!(
        r.pack.is_none()
            && r.items[1].selected
            && r.items[1].preset == expected
    );
    assert!(app.presets == before && app.tools == tools);
    assert_eq!(app.documents.active_session.document, original);
}

#[test]
fn convert_at_capacity_writes_sheet_then_returns_to_review() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("full")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.presets.resize(64, app.presets[0].clone());
    let before = app.presets.clone();
    let path = sample(dir.path());
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    let out = dir.path().join("sheet.png");
    mock(&ctx, vec![Some(vec![out.clone()])]);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    click(&mut app, &ctx, ("pack", "output"));
    click(&mut app, &ctx, ("pack", "sheet"));
    click(&mut app, &ctx, ("action_button", "시트 배치…"));
    click(&mut app, &ctx, ("action_button", "PNG 저장…"));
    finish_pack(&mut app, &ctx);
    let img = image::open(&out).unwrap().to_rgba8();
    let mut alpha: Vec<_> =
        img.pixels().map(|p| p[3]).filter(|v| *v > 0).collect();
    alpha.sort_unstable();
    assert_eq!(alpha, [70, 70, 210, 210]);
    let r = app.tip_import.review.as_ref().unwrap();
    assert!(
        r.converting()
            && r.output_layout.is_none()
            && r.items.iter().all(|i| i.selected)
    );
    assert!(app.presets == before);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(!app.dialog_open());
}

#[test]
fn convert_over_available_slots_never_installs_a_partial_selection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("partial")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.presets.resize(63, app.presets[0].clone());
    let before = app.presets.clone();
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-convert", "toggle"));
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    click(&mut app, &ctx, ("tip-convert", "toggle"));
    click(&mut app, &ctx, ("action_button", "1개까지"));
    let r = app.tip_import.review.as_ref().unwrap();
    assert!(r.pack.is_none() && r.items.iter().all(|i| i.selected));
    assert!(app.presets == before);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    assert!(
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .all(|i| !i.selected)
    );
}

#[test]
fn convert_oversize_rectangular_image_uses_bounded_mask_for_layout() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("library")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("wide.png");
    image::RgbaImage::from_pixel(1024, 256, image::Rgba([0, 0, 0, 255]))
        .save(&path)
        .unwrap();
    let output = dir.path().join("wide-sheet.png");
    mock(&ctx, vec![Some(vec![output.clone()])]);
    app.queue_tips(&[path], &ctx).unwrap();
    ready(&mut app);
    let item = &app.tip_import.review.as_ref().unwrap().items[0];
    assert_eq!(item.original, [1024, 256]);
    let BrushTip::Image { width, height, mask } = &item.preset.brush.tip else {
        panic!()
    };
    let expected = (*width, *height, mask.clone());
    assert_eq!((expected.0, expected.1), (256, 256));
    click(&mut app, &ctx, ("tip-convert", "toggle"));
    click(&mut app, &ctx, ("pack", "output"));
    click(&mut app, &ctx, ("pack", "sheet"));
    click(&mut app, &ctx, ("action_button", "시트 배치…"));
    click(&mut app, &ctx, ("action_button", "PNG 저장…"));
    finish_pack(&mut app, &ctx);
    let img = image::open(output).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (expected.0, expected.1));
    assert!(img.pixels().map(|p| p[3]).eq(expected.2.iter().copied()));
}

#[test]
fn convert_single_abr_tip_to_three_files_reopen_and_protect_destination() {
    use crate::brushes::export::Format;
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("library")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("brush-tip", "별빛 02"));
    let item = &mut app.tip_import.review.as_mut().unwrap().items[1];
    item.set_spacing(0.38);
    item.preset.name = "은하수".to_owned();
    let expected = item.preset.clone();
    frame(&mut app, &ctx, keys(Key::F7, Modifiers::NONE), vec![]);
    let mut reader = Parfait::open_legacy(dir.path().join("reader")).unwrap();
    for format in [Format::Png, Format::Gbr, Format::Preset] {
        let target = dir.path().join("converted");
        let path = target.with_extension(format.ext());
        let output = pack::Output::Single(format);
        mock(&ctx, vec![Some(vec![target]), Some(vec![path.clone()])]);
        frame(&mut app, &ctx, keys(Key::F6, Modifiers::SHIFT), vec![]);
        assert!(app.tip_import.review.as_ref().unwrap().pack == Some(output));
        click(&mut app, &ctx, ("action_button", "저장 위치…"));
        finish_pack(&mut app, &ctx);
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.starts_with(b"PK"));
        click(&mut app, &ctx, ("action_button", "저장 위치…"));
        assert!(app.error.take().unwrap().contains("새 이름"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        reader.queue_tips(&[path], &ctx).unwrap();
        ready(&mut reader);
        let review = reader.tip_import.review.take().unwrap();
        assert_eq!(review.items.len(), 1);
        let got = &review.items[0].preset;
        assert!(got.brush.tip == expected.brush.tip);
        if format != Format::Png {
            assert_eq!(got.name, expected.name);
            assert_eq!(got.brush.spacing, expected.brush.spacing);
        }
        if format == Format::Preset {
            assert!(got.brush == expected.brush);
        }
    }
    assert!(app.presets == before);
}

#[test]
fn convert_single_keeps_hidden_checks_and_format_and_skips_ime_or_repeats() {
    use crate::brushes::export::Format;
    use crate::file_dialog::tests::{calls, mock};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("library")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    let mut ime = vec![Event::Ime(egui::ImeEvent::Commit(String::new()))];
    ime.extend(keys(Key::F7, Modifiers::NONE));
    frame(&mut app, &ctx, ime, vec![]);
    assert!(!app.tip_import.review.as_ref().unwrap().converting());
    // egui derives key repeat from pressed state over consecutive frames.
    let press = keys(Key::F7, Modifiers::NONE);
    frame(&mut app, &ctx, vec![press[0].clone()], vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().converting());
    frame(&mut app, &ctx, press, vec![]);
    assert!(app.tip_import.review.as_ref().unwrap().converting());
    let toggle = |app: &mut Parfait| {
        frame(app, &ctx, keys(Key::F7, Modifiers::NONE), vec![])
    };
    frame(&mut app, &ctx, keys(Key::F6, Modifiers::SHIFT), vec![]);
    toggle(&mut app);
    assert!(app.tip_import.review.as_ref().unwrap().pack.is_none());
    toggle(&mut app);
    frame(&mut app, &ctx, vec![], vec![]);
    frame(&mut app, &ctx, vec![Event::Text("별빛 01".into())], vec![]);
    let r = app.tip_import.review.as_ref().unwrap();
    assert!(r.pack == Some(pack::Output::Single(Format::Png)));
    assert_eq!(r.filter.matches(&r.items), vec![0]);
    assert!(r.items.iter().all(|i| i.selected));
    mock(&ctx, vec![None]);
    click(&mut app, &ctx, ("action_button", "1개만 선택"));
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::COMMAND), vec![]);
    assert!(calls(&ctx).is_empty());
    assert!(
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .all(|i| i.selected)
    );
    frame(&mut app, &ctx, keys(Key::F6, Modifiers::NONE), vec![]);
    assert!(
        app.tip_import.review.as_ref().unwrap().pack
            == Some(pack::Output::Zip(Format::Preset))
    );
}

// A poster, a translucent mark, one overlaid pixel that is undone, a
// replacement that is cleared, an empty frame, then a mark in another corner.
fn apng_data(poster: bool) -> Vec<u8> {
    use png::{BlendOp, DisposeOp};
    let mut data = vec![];
    let mut encoder = png::Encoder::new(&mut data, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(5, 0).unwrap();
    encoder.set_sep_def_img(poster).unwrap();
    let mut writer = encoder.write_header().unwrap();
    if poster {
        writer.write_image_data(&[255; 16]).unwrap();
    }
    let mut pixels = [0u8; 16];
    pixels[3] = 128;
    writer.write_image_data(&pixels).unwrap();
    writer.set_frame_dimension(1, 1).unwrap();
    for (pos, alpha, blend, dispose) in [
        ((0, 0), 128, BlendOp::Over, DisposeOp::Previous),
        ((0, 0), 0, BlendOp::Over, DisposeOp::Background),
        ((1, 0), 0, BlendOp::Source, DisposeOp::None),
        ((1, 1), 222, BlendOp::Source, DisposeOp::None),
    ] {
        writer.set_frame_position(pos.0, pos.1).unwrap();
        writer.set_blend_op(blend).unwrap();
        writer.set_dispose_op(dispose).unwrap();
        writer.write_image_data(&[0, 0, 0, alpha]).unwrap();
    }
    writer.finish().unwrap();
    data
}

#[test]
fn apng_composes_offsets_disposal_alpha_and_skips_blank_and_poster() {
    for poster in [false, true] {
        let data = apng_data(poster);
        assert!(apng::animated(&data));
        let mut budget = 1024;
        let (items, skipped) =
            apng::read(&data, "바람", "바람.png", &|| Ok(()), &mut budget)
                .unwrap();
        assert_eq!(budget, 1024 - (5 + u64::from(poster)) * 16);
        assert_eq!((items.len(), skipped), (4, 1));
        for (item, (i, alpha)) in items.iter().zip([
            (1, [128, 0, 0, 0]),
            (2, [192, 0, 0, 0]),
            (3, [128, 0, 0, 0]),
            (5, [0, 0, 0, 222]),
        ]) {
            assert_eq!(item.preset.name, format!("바람 {i:02}"));
            assert!(item.masks.is_some() && item.source == Source::Apng);
            let BrushTip::Image { mask, .. } = &item.preset.brush.tip else {
                panic!()
            };
            assert_eq!(mask.as_slice(), alpha);
        }
    }
}

#[test]
fn apng_corruption_count_cancellation_and_aggregate_limit_discard_all_frames() {
    let data = apng_data(true);
    let mut budget = 95;
    assert!(apng::read(&data, "x", "x.png", &|| Ok(()), &mut budget).is_err());
    assert_eq!(budget, 95);
    let checks = std::cell::Cell::new(0);
    let check = || {
        checks.set(checks.get() + 1);
        ensure!(checks.get() < 7, "stop");
        Ok(())
    };
    assert!(apng::read(&data, "x", "x.png", &check, &mut 512).is_err());
    assert_eq!(checks.get(), 7);
    let control = data.windows(4).position(|w| w == b"acTL").unwrap();
    let last = data.windows(4).rposition(|w| w == b"fdAT").unwrap();
    for index in [control + 7, last + 9, data.len() - 1] {
        let mut broken = data.clone();
        broken[index] ^= 255;
        assert!(
            apng::read(&broken, "x", "x.png", &|| Ok(()), &mut 512).is_err(),
            "{index}"
        );
    }
    for length in [0, 8, control, last, data.len() - 1] {
        assert!(
            apng::read(&data[..length], "x", "x.png", &|| Ok(()), &mut 512)
                .is_err()
        );
    }
}

#[test]
fn apng_drop_registers_one_frame_and_reopens_without_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("별.APNG");
    std::fs::write(&path, apng_data(false)).unwrap();
    let profile = dir.path().join("profile");
    let mut app = Parfait::open_legacy(profile.clone()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let count = app.presets.len();
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    ready(&mut app);
    std::fs::remove_file(path).unwrap();
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.sheet.is_none() && review.warnings.len() == 1);
    let expected = review.items[1].preset.brush.tip.clone();
    click(&mut app, &ctx, ("brush-tip", "별 02"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert_eq!(app.tip_name, "별 02");
    drop(app);
    let reopened = Parfait::open_legacy(profile).unwrap();
    assert_eq!(reopened.presets.len(), count + 1);
    assert!(
        reopened
            .presets
            .iter()
            .any(|p| p.name == "별 02" && p.brush.tip == expected)
    );
}

#[test]
fn apng_png_and_zip_keep_good_frames_and_reject_mislabeled_static_png() {
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("frames.PNG");
    std::fs::write(&file, apng_data(false)).unwrap();
    let path = dir.path().join("frames.zip");
    let still = dir.path().join("still.png");
    image::GrayImage::new(3, 3).save(&still).unwrap();
    let mut zip = ZipWriter::new(std::fs::File::create(&path).unwrap());
    for (name, data) in [
        ("broken.apng", std::fs::read(still).unwrap()),
        ("frames.apng", apng_data(true)),
        ("more.png", apng_data(false)),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(&data).unwrap();
    }
    zip.finish().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.queue_tips(&[file, path], &ctx).unwrap();
    ready(&mut app);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.items.len(), 12);
    assert!(r.items.iter().all(|i| i.source == Source::Apng));
    assert_eq!(r.items.iter().filter(|i| i.in_zip).count(), 8);
    assert!(r.warnings.iter().any(|w| w.contains("broken.apng")));
}

#[test]
fn solo_filtered_tip_convert_and_restore_hidden_checks_without_registering() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    let press =
        |app: &mut Parfait, key, m| frame(app, &ctx, keys(key, m), vec![]);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    press(&mut app, Key::F7, Modifiers::NONE);
    press(&mut app, Key::F6, Modifiers::SHIFT);
    frame(&mut app, &ctx, vec![], vec![]);
    frame(&mut app, &ctx, vec![Event::Text("별빛 02".into())], vec![]);
    let selected = |app: &Parfait| {
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|i| i.selected)
            .collect::<Vec<_>>()
    };
    press(&mut app, Key::F8, Modifiers::NONE);
    assert_eq!(selected(&app), [false, true]);
    let path = dir.path().join("solo.png");
    mock(&ctx, vec![Some(vec![path.clone()])]);
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    finish_pack(&mut app, &ctx);
    assert_eq!(image::open(path).unwrap().to_rgba8().get_pixel(0, 0)[3], 210);
    click(&mut app, &ctx, ("tip-filter", "restore"));
    assert_eq!(selected(&app), [true, true]);
    let r = app.tip_import.review.as_ref().unwrap();
    assert_eq!(r.filter.matches(&r.items), vec![1]);
    assert!(r.converted.is_none() && r.previous_selection.is_none());
    assert!(app.presets == before);
}

#[test]
fn solo_context_menu_then_f8_keeps_original_set_when_adding_more_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = sample(dir.path());
    app.queue_tips(std::slice::from_ref(&path), &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    let selected = |app: &Parfait| {
        app.tip_import
            .review
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|i| i.selected)
            .collect::<Vec<_>>()
    };
    let pos = ctx.data(|d| {
        d.get_temp::<egui::Rect>(egui::Id::new(("brush-tip", "별빛 02")))
            .unwrap()
            .center()
    });
    for pressed in [true, false] {
        frame(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![],
        );
    }
    click(&mut app, &ctx, ("menu_item", "이 항목만 선택"));
    assert_eq!(selected(&app), [false, true]);
    frame(&mut app, &ctx, vec![], vec![path]);
    ready(&mut app);
    click(&mut app, &ctx, ("brush-tip", "별빛 01 (2)"));
    assert_eq!(selected(&app), [false, true, true, false]);
    frame(&mut app, &ctx, keys(Key::F8, Modifiers::NONE), vec![]);
    assert_eq!(selected(&app).iter().filter(|&&x| x).count(), 1);
    frame(&mut app, &ctx, keys(Key::F8, Modifiers::SHIFT), vec![]);
    assert_eq!(selected(&app), [true, true, true, false]);
    frame(&mut app, &ctx, keys(Key::F8, Modifiers::NONE), vec![]);
    click(&mut app, &ctx, ("tip-append", "undo"));
    frame(&mut app, &ctx, keys(Key::F8, Modifiers::SHIFT), vec![]);
    assert_eq!(selected(&app), [true, true]);
}

fn large_pipe(dir: &Path, n: u8) -> PathBuf {
    let path = dir.join("Orbit.gih");
    let mut data = format!("Pipe\n{n} ncells:{n}\n").into_bytes();
    for i in 0..n {
        data.extend(gimp_cell(2, i));
    }
    std::fs::write(&path, data).unwrap();
    path
}

fn marked_indices(app: &Parfait) -> Vec<usize> {
    app.tip_import
        .review
        .as_ref()
        .unwrap()
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| item.selected.then_some(i))
        .collect()
}

#[test]
fn batch_pages_convert_all_128_without_overlap_and_restore_first_checks() {
    use crate::file_dialog::tests::mock;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("src")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.presets.resize(64, app.presets[0].clone());
    let original = app.presets.clone();
    app.queue_tips(&[large_pipe(dir.path(), 128)], &ctx).unwrap();
    ready(&mut app);
    let mut reader = Parfait::open_legacy(dir.path().join("dest")).unwrap();
    for first in [0, 64] {
        click(&mut app, &ctx, ("tip-range", "다음"));
        assert_eq!(
            marked_indices(&app),
            (first..first + 64).collect::<Vec<_>>()
        );
        let path = dir.path().join(format!("pack-{first}.zip"));
        mock(&ctx, vec![Some(vec![path.clone()])]);
        click(&mut app, &ctx, ("action_button", "저장 위치…"));
        finish_pack(&mut app, &ctx);
        reader.queue_tips(&[path], &ctx).unwrap();
        ready(&mut reader);
        let r = reader.tip_import.review.take().unwrap();
        assert_eq!(r.items.len(), 64);
        for (i, item) in r.items.iter().enumerate() {
            let BrushTip::Image { mask, .. } = &item.preset.brush.tip else {
                panic!()
            };
            assert_eq!(usize::from(mask[0]), first + i);
        }
    }
    frame(&mut app, &ctx, keys(Key::F5, Modifiers::SHIFT), vec![]);
    assert_eq!(marked_indices(&app), (0..64).collect::<Vec<_>>());
    frame(&mut app, &ctx, keys(Key::F8, Modifiers::SHIFT), vec![]);
    assert!(marked_indices(&app).is_empty());
    assert!(app.presets == original);
}

#[test]
fn batch_pages_keep_hidden_slot_and_wrap_partial_results_without_registration()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("src")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.presets.resize(61, app.presets[0].clone());
    let old = app.presets.clone();
    app.queue_tips(&[sample(dir.path()), large_pipe(dir.path(), 5)], &ctx)
        .unwrap();
    ready(&mut app);
    app.tip_import.review.as_mut().unwrap().items[1].selected = true;
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("GIH".into())], vec![]);
    let press = |app: &mut Parfait, k, m| frame(app, &ctx, keys(k, m), vec![]);
    for expected in [vec![1, 2, 3], vec![1, 4, 5], vec![1, 6], vec![1, 2, 3]] {
        press(&mut app, Key::F5, Modifiers::NONE);
        assert_eq!(marked_indices(&app), expected);
    }
    press(&mut app, Key::F3, Modifiers::NONE);
    press(&mut app, Key::F5, Modifiers::NONE);
    assert_eq!(marked_indices(&app), [1, 2, 3]);
    press(&mut app, Key::F3, Modifiers::NONE);
    press(&mut app, Key::F5, Modifiers::SHIFT);
    assert_eq!(marked_indices(&app), [1, 6]);
    press(&mut app, Key::F8, Modifiers::SHIFT);
    assert_eq!(marked_indices(&app), [1]);
    assert!(app.presets == old);
}

#[test]
fn batch_pages_single_click_replaces_overflow_and_restore_keeps_checks() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("src")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    frame(&mut app, &ctx, keys(Key::F7, Modifiers::NONE), vec![]);
    frame(&mut app, &ctx, keys(Key::F6, Modifiers::SHIFT), vec![]);
    assert_eq!(marked_indices(&app), [0, 1]);
    click(&mut app, &ctx, ("tip-range", "다음"));
    assert_eq!(marked_indices(&app), [0]);
    click(&mut app, &ctx, ("brush-tip", "별빛 02"));
    assert_eq!(marked_indices(&app), [1]);
    frame(&mut app, &ctx, vec![], vec![]);
    frame(&mut app, &ctx, keys(Key::ArrowUp, Modifiers::NONE), vec![]);
    frame(&mut app, &ctx, keys(Key::Enter, Modifiers::NONE), vec![]);
    assert_eq!(marked_indices(&app), [0]);
    click(&mut app, &ctx, ("tip-filter", "restore"));
    assert_eq!(marked_indices(&app), [0, 1]);
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    click(&mut app, &ctx, ("tip-filter", "toggle"));
    assert_eq!(marked_indices(&app), [0]);
}

#[test]
fn format_hub_search_and_drop_route_to_staged_swatches_and_preserve_review() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let ink = app.brush.color;
    let path = dir.path().join("sample.hex");
    std::fs::write(&path, "0088FF").unwrap();
    app.execute_command(Command::FormatHub, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text(".HEX".into())], vec![]);
    click(&mut app, &ctx, ("action_button", "색상표"));
    assert!(app.settings.swatches.is_some() && !app.tip_import.is_open());
    app.settings.swatches = None;
    app.execute_command(Command::FormatHub, &ctx);
    frame(&mut app, &ctx, vec![], vec![path.clone(), path.clone()]);
    assert!(
        app.tip_import.browsing_formats() && app.settings.swatches.is_none()
    );
    frame(&mut app, &ctx, vec![], vec![path.clone()]);
    assert!(!app.tip_import.is_open() && app.settings.swatches.is_some());
    assert_eq!(app.brush.color, ink);
    app.settings.swatches = None;
    app.queue_tips(&[sample(dir.path())], &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("tip-guide", "open"));
    frame(&mut app, &ctx, vec![], vec![path]);
    assert!(app.tip_import.guide.is_some() && app.tip_import.review.is_some());
    assert!(app.settings.swatches.is_none());
}

#[test]
fn format_hub_routes_settings_and_layout_without_mutating_saved_options() {
    for label in ["스킨", "단축키", "설정", "배치"] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let original = app.options.clone();
        app.execute_command(Command::FormatHub, &ctx);
        click(&mut app, &ctx, ("action_button", label));
        assert!(app.dialog_open() && !app.tip_import.is_open(), "{label}");
        assert!(match label {
            "단축키" => app.shortcut_editor.is_some(),
            "배치" => app.layouts.dialog.is_some(),
            _ => app.settings.dialog.is_some(),
        });
        assert_eq!(app.options, original);
    }
}

#[test]
fn review_list_preserves_cursor_and_checks_across_filter_and_grid_changes() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.presets.clone();
    app.queue_tips(&[large_pipe(dir.path(), 16)], &ctx).unwrap();
    ready(&mut app);
    let press = |app: &mut Parfait, k| {
        frame(app, &ctx, keys(k, Modifiers::NONE), vec![])
    };
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], vec![]);
    }
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::PageDown);
    press(&mut app, Key::Enter);
    assert_eq!(marked_indices(&app), [2]);
    press(&mut app, Key::F9);
    assert!(app.tip_import.review.as_ref().unwrap().list_view);
    press(&mut app, Key::PageDown);
    press(&mut app, Key::Enter);
    assert_eq!(marked_indices(&app), [2, 3]);
    click(&mut app, &ctx, ("tip-view", "stroke"));
    assert!(app.tip_import.review.as_ref().unwrap().strokes);
    click(&mut app, &ctx, ("tip-view", "grid"));
    assert!(!app.tip_import.review.as_ref().unwrap().list_view);
    frame(&mut app, &ctx, keys(Key::F, Modifiers::COMMAND), vec![]);
    frame(&mut app, &ctx, vec![Event::Text("no matching tips".into())], vec![]);
    click(&mut app, &ctx, ("tip-view", "list"));
    click(&mut app, &ctx, ("tip-filter", "reset"));
    frame(&mut app, &ctx, vec![], vec![]);
    let review = app.tip_import.review.as_ref().unwrap();
    assert_eq!(review.filter.matches(&review.items).len(), 16);
    assert_eq!(marked_indices(&app), [2, 3]);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(app.presets == before && !app.dialog_open());
}

#[test]
fn review_list_ignores_ime_and_repeat_and_compares_procedural_tip_and_stroke() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.begin_pack(&ctx);
    let show = |app: &mut Parfait, events| {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1024., 800.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.tip_import_ui(ui.ctx()),
        )
        .textures_delta
        .clear();
    };
    for _ in 0..3 {
        show(&mut app, vec![]);
    }
    let original = marked_indices(&app);
    for ime in [
        egui::ImeEvent::Preedit {
            text: "펜".into(), active_range_chars: None
        },
        egui::ImeEvent::Commit("".into()),
    ] {
        let mut events = vec![Event::Ime(ime)];
        events.extend(keys(Key::F9, Modifiers::NONE));
        show(&mut app, events);
        assert!(!app.tip_import.review.as_ref().unwrap().list_view);
    }
    // egui derives repeat from keys held since the previous frame.
    let mut f9 = keys(Key::F9, Modifiers::NONE);
    let release = f9.pop().unwrap();
    show(&mut app, f9.clone());
    assert!(app.tip_import.review.as_ref().unwrap().list_view);
    show(&mut app, f9);
    show(&mut app, vec![release]);
    let review = app.tip_import.review.as_ref().unwrap();
    assert!(review.list_view && review.strokes);
    let first = &review.items[0];
    assert_eq!(first.texture.as_ref().unwrap().size(), [64, 64]);
    assert_eq!(first.stroke.as_ref().unwrap().size(), [240, 56]);
    assert_eq!(marked_indices(&app), original);
}
