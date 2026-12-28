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
    while app.abr_import.loading() {
        app.poll_abr();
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
            app.abr_import_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
}
fn click(app: &mut Parfait, ctx: &egui::Context, id: (&str, &str)) {
    for _ in 0..3 {
        frame(app, ctx, vec![], vec![]);
    }
    let rect =
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id))).unwrap();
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
    assert!(app.notice.as_deref().unwrap().contains("편집 창"));
    click(&mut app, &ctx, ("abr-tip", "별빛 02"));
    assert!(app.abr_import.review.as_ref().unwrap().items[1].selected);
    click(&mut app, &ctx, ("action_button", "취소"));
    assert!(!app.dialog_open() && app.presets == old);
    app.queue_abr(path.clone(), &ctx).unwrap();
    ready(&mut app);
    click(&mut app, &ctx, ("abr-tip", "별빛 02"));
    click(&mut app, &ctx, ("action_button", "1개 추가"));
    assert!(!app.dialog_open(), "{:?}", app.error);
    assert_eq!(app.tip_name, "별빛 02");
    assert_eq!(app.brush.color, [24, 33, 166]);
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let mut app = Parfait::open_legacy(profile).unwrap();
    assert!(app.presets[..old.len()] == old);
    assert_eq!(app.presets.len(), old.len() + 1);
    assert_eq!(app.keymap.resolve(key, None), Some(command));
    let preset = app.presets.last().unwrap();
    assert_eq!(app.tools.preset_category(preset), ToolCategory::Move);
    assert!(
        matches!(&preset.brush.tip,BrushTip::Image{mask,..} if mask.as_slice()==[210,0,0,210])
    );
    app.queue_abr(path, &ctx).unwrap();
    ready(&mut app);
    assert_eq!(
        app.abr_import.review.as_ref().unwrap().items[1].preset.name,
        "별빛 02 (2)"
    );
}
#[test]
fn canceled_read_full_library_and_failed_save_preserve_existing_tools() {
    let dir = tempfile::tempdir().unwrap();
    let path = sample(dir.path());
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    app.queue_abr(path.clone(), &ctx).unwrap();
    app.abr_import.job.as_ref().unwrap().cancel.store(true, Ordering::Relaxed);
    ready(&mut app);
    assert!(!app.dialog_open());
    app.queue_abr(path, &ctx).unwrap();
    ready(&mut app);
    let mut review = app.abr_import.review.take().unwrap();
    review.category = ToolCategory::Pencil;
    for item in &mut review.items {
        item.selected = true;
    }
    let old = app.presets.clone();
    let tools = app.tools.clone();
    let brush = app.brush.clone();
    app.presets.resize(63, old[0].clone());
    assert!(app.apply_abr(&review).is_err());
    app.presets.truncate(old.len());
    app.persist_preferences(true);
    let file = dir.path().join("preferences.sqlite");
    std::fs::rename(&file, dir.path().join("original")).unwrap();
    std::fs::create_dir(&file).unwrap();
    assert!(app.apply_abr(&review).is_err());
    assert!(app.presets == old && app.tools == tools && app.brush == brush);
    assert!(app.error.take().is_some());
}
