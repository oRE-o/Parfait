use super::*;
use crate::{
    file_dialog::{
        Kind,
        tests::{calls, mock},
    },
    shortcuts::Command,
};
use egui::{Event, Id, Key, Modifiers};

pub(in crate::brushes) fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(410., 520.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.brush_export_ui(ui.ctx()),
    );
    out.textures_delta.clear();
}
pub(in crate::brushes) fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    id: (&str, &str),
) {
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
    let r = ctx.data(|d| d.get_temp::<egui::Rect>(Id::new(id))).unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(r.center()),
                Event::PointerButton {
                    pos: r.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}
#[test]
fn saved_row_export_keeps_active_brush_and_retries_after_picker_cancel() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let before = app.brush.clone();
    let presets = app.presets.clone();
    let art = app.documents.active_session.document.clone();
    let slot = app.presets.iter().position(|p| p.name == "별 장식").unwrap();
    let path = dir.path().join("별.PNG");
    mock(&ctx, vec![None, Some(vec![path.clone()])]);
    app.begin_brush_export(Some(slot), &ctx);
    assert!(
        app.dialog_open()
            && app.command_disabled_reason(Command::ImportBrushes).is_some()
    );
    click(&mut app, &ctx, ("export_brush", "PNG"));
    assert_eq!(app.brush_library.export.as_ref().unwrap().format, Format::Png);
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert_eq!(calls(&ctx), [Kind::Save]);
    assert!(app.dialog_open() && !path.exists());
    click(&mut app, &ctx, ("action_button", "저장 위치…"));
    assert_eq!(calls(&ctx), [Kind::Save, Kind::Save]);
    assert!(!app.dialog_open());
    let alpha: Vec<_> =
        image::open(path).unwrap().to_rgba8().pixels().map(|p| p[3]).collect();
    let BrushTip::Image { mask, .. } = &presets[slot].brush.tip else {
        panic!()
    };
    assert_eq!(alpha, **mask);
    assert!(app.presets == presets && app.brush == before);
    assert_eq!(app.documents.active_session.document, art);
}

#[test]
fn active_preset_exports_current_draft_and_disables_image_choices_for_procedural_tips()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.presets.clone();
    app.brush.size = 37.5;
    app.execute_command(Command::ExportBrush, &ctx);
    click(&mut app, &ctx, ("export_brush", "PNG"));
    click(&mut app, &ctx, ("export_brush", "GIMP · GBR"));
    assert_eq!(
        app.brush_library.export.as_ref().unwrap().format,
        Format::Preset
    );
    let path = dir.path().join("pen");
    mock(&ctx, vec![Some(vec![path.clone()])]);
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    let file: BrushFile = serde_json::from_slice(
        &std::fs::read(path.with_extension("pbrush")).unwrap(),
    )
    .unwrap();
    assert!(file.preset.brush == app.brush && app.presets == before);
    assert_eq!(file.version, 9);
    assert!(!app.brush_export_open());
}

#[test]
fn export_rejects_implicit_replacement_wrong_extension_and_protected_targets() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().join("profile")).unwrap();
    let mut draft = Draft::new(app.presets[0].clone(), false);
    draft.file.preset.name = "../e:vil\\a".into();
    assert!(!draft.filename().contains(['/', ':', '\\']));
    let base = dir.path().join("sample");
    let path = base.with_extension("pbrush");
    std::fs::write(&path, b"before").unwrap();
    assert!(draft.save(&app, &base).is_err());
    assert!(draft.save(&app, &base.with_extension("png")).is_err());
    app.documents.active_session.project = Some(path.clone());
    assert!(draft.save(&app, &path).is_err());
    app.documents.active_session.project = None;
    let recovery = app.recovery_path.parent().unwrap().join("recovery");
    std::fs::create_dir_all(&recovery).unwrap();
    assert!(draft.save(&app, &recovery.join("tip")).is_err());
    #[cfg(unix)]
    {
        let link = dir.path().join("linked.pbrush");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(draft.save(&app, &link).is_err());
    }
    draft.file.preset.brush.tip = BrushTip::Image {
        width: 2,
        height: 1,
        mask: std::sync::Arc::new(vec![0]),
    };
    assert!(draft.save(&app, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"before");
    draft.file.preset.brush.tip = BrushTip::Round;
    draft.save(&app, &path).unwrap();
    assert!(
        serde_json::from_slice::<BrushFile>(&std::fs::read(path).unwrap())
            .is_ok()
    );
}
