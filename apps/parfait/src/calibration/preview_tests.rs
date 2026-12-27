use super::*;
use egui::{Context, Id, Rect, vec2};

fn frame(
    app: &mut Parfait,
    ctx: &Context,
    size: egui::Vec2,
    events: Vec<Event>,
) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| app.calibration_ui(ui.ctx()),
    );
    out.textures_delta.clear();
}
fn rect(ctx: &Context, id: Id) -> Rect {
    let r = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    r
}
fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: Default::default(),
    }
}
fn enter() -> Event {
    Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}
#[test]
fn pressure_preview_presets_comparison_measured_input_and_save() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let art = app.documents.active_session.document.clone();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    let render =
        |app: &mut Parfait, events| frame(app, &ctx, vec2(960., 640.), events);
    let click = |app: &mut Parfait, id| {
        let p = rect(&ctx, id).center();
        render(app, vec![Event::PointerMoved(p), press(p, true)]);
        render(app, vec![press(p, false)]);
        render(app, vec![]);
    };
    app.calibration_dialog = Some(CalibrationDialog::new(Default::default()));
    for _ in 0..5 {
        render(&mut app, vec![]);
    }
    click(&mut app, Id::new(("pressure_choice", "가볍게")));
    assert_eq!(app.calibration_dialog.as_ref().unwrap().draft.map(0.5), 0.7);
    let pad = rect(&ctx, Id::new("pressure_pad"));
    let point = pad.center();
    render(
        &mut app,
        vec![
            Event::PointerMoved(point),
            press(point, true),
            press(point, false),
        ],
    );
    assert!(app.calibration_dialog.as_ref().unwrap().samples.is_empty());
    click(&mut app, Id::new("pressure_compare"));
    assert!(app.calibration_dialog.as_ref().unwrap().compare);
    let touch = |id, phase, force| Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos: point,
        force: Some(force),
    };
    let mut events = vec![
        touch(0, TouchPhase::Start, 0.),
        touch(1, TouchPhase::Start, 1.),
        touch(1, TouchPhase::End, 1.),
    ];
    events.extend((1..=30).map(|n| touch(0, TouchPhase::Move, n as f32 / 50.)));
    events.push(touch(0, TouchPhase::End, 0.));
    render(&mut app, events);
    let dialog = app.calibration_dialog.as_ref().unwrap();
    assert_eq!(dialog.samples.len(), 30);
    assert_eq!(dialog.marks.len(), 32);
    click(&mut app, Id::new("pressure_suggest"));
    let dialog = app.calibration_dialog.as_ref().unwrap();
    assert!(!dialog.compare);
    let expected = PressureCalibration::suggest(&dialog.samples).unwrap();
    assert_eq!(dialog.draft, expected);
    assert_eq!(app.calibration, PressureCalibration::default());
    render(&mut app, vec![enter()]);
    assert!(app.calibration_dialog.is_none());
    assert_eq!(app.calibration, expected);
    assert_eq!(app.documents.active_session.document, art);
}

#[test]
fn pressure_preview_narrow_large_text_keeps_footer_and_preview_width() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    for skin in crate::theme::Skin::ALL {
        let ctx = Context::default();
        crate::theme::apply(&ctx);
        app.options.skin = skin;
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        app.calibration_dialog =
            Some(CalibrationDialog::new(Default::default()));
        for _ in 0..8 {
            frame(&mut app, &ctx, vec2(410., 520.), vec![]);
        }
        let close = rect(&ctx, Id::new(("action_button", "취소")));
        let ok = rect(&ctx, Id::new(("action_button", "확인")));
        assert!(close.left() > ok.right());
        let (used, available) = ctx
            .data(|d| d.get_temp::<(f32, f32)>(Id::new("pressure_width")))
            .unwrap();
        assert!(used <= available + 2., "{skin:?} {used} > {available}");
    }
}

#[test]
fn pressure_preview_save_failure_retains_original_and_retryable_draft() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.persist_preferences(true);
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("preferences.saved");
    let draft =
        PressureCalibration { points: vec![[0., 0.], [0.5, 0.3], [1., 1.]] };
    app.calibration_dialog = Some(CalibrationDialog::new(draft.clone()));
    app.preferences_read_failed = true;
    app.finish_calibration(true);
    assert_eq!(app.calibration, PressureCalibration::default());
    app.preferences_read_failed = false;
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    app.finish_calibration(true);
    assert!(app.error.take().is_some());
    assert_eq!(app.calibration, PressureCalibration::default());
    let dialog = app.calibration_dialog.as_ref().unwrap();
    assert_eq!(dialog.draft, draft);
    assert!(dialog.error.is_some());
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    app.finish_calibration(true);
    assert!(app.calibration_dialog.is_none());
    drop(app);
    assert_eq!(
        Parfait::open_legacy(dir.path().into()).unwrap().calibration,
        draft
    );
}
