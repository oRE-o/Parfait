use super::*;
use crate::{shortcuts::Command, workspace::Palette};
use egui::{Event, Key, Modifiers, Pos2};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    height: f32,
    events: Vec<Event>,
) {
    for size in [true, false] {
        ctx.data_mut(|d| {
            d.remove::<(Rect, Rect, bool)>(egui::Id::new(("tool_slider", size)))
        });
    }
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(450., 650.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            ui.set_width(180.);
            app.palette(ui, Palette::ToolSliders, height);
        },
    );
    output.textures_delta.clear();
}

fn target(ctx: &egui::Context, size: bool) -> Option<(Rect, Rect, bool)> {
    ctx.data(|d| d.get_temp(egui::Id::new(("tool_slider", size))))
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn compact_horizontal_track_keyboard_and_number_edit_do_not_touch_pixels() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.documents.active_session.document.clone();
    app.brush.opacity = 0.617345;
    let start = app.brush.clone();
    frame(&mut app, &ctx, 60., vec![]);
    assert!(app.brush == start);
    let (track, number, vertical) = target(&ctx, true).unwrap();
    assert!(!vertical && number.left() > track.right());
    let a = track.left_center();
    let b = track.right_center() + vec2(80., 0.);
    frame(
        &mut app,
        &ctx,
        60.,
        vec![button(a, true), Event::PointerMoved(b), button(b, false)],
    );
    assert_eq!(app.brush.size, 512.);
    frame(&mut app, &ctx, 60., vec![key(Key::Home)]);
    assert_eq!(app.brush.size, 1.);
    frame(&mut app, &ctx, 60., vec![key(Key::ArrowRight)]);
    assert!((app.brush.size - 1.1).abs() < 0.001);
    let p = number.center();
    frame(&mut app, &ctx, 60., vec![Event::PointerMoved(p), button(p, true)]);
    frame(&mut app, &ctx, 60., vec![button(p, false)]);
    frame(&mut app, &ctx, 60., vec![Event::Text("25.5".into())]);
    frame(&mut app, &ctx, 60., vec![key(Key::Enter)]);
    assert_eq!(app.brush.size, 25.5);
    assert_eq!(app.brush.opacity, start.opacity);
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn tall_tracks_follow_selected_subtool_and_cancel_on_switch() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.brush.clone();
    let choose = |app: &mut Parfait, kind| {
        let id = app.tools.subtools.iter().find(|t| t.kind == kind).unwrap().id;
        app.choose_subtool(id);
        frame(app, &ctx, 320., vec![]);
    };
    choose(&mut app, ToolKind::SelectionPen);
    let (track, number, vertical) = target(&ctx, false).unwrap();
    assert!(vertical && number.top() > track.bottom());
    let p = track.center();
    frame(&mut app, &ctx, 320., vec![button(p, true), button(p, false)]);
    assert_eq!(app.tools.opacity, 0.5);
    let (track, _, _) = target(&ctx, true).unwrap();
    let top = track.center_top();
    frame(&mut app, &ctx, 320., vec![button(top, true)]);
    assert_eq!(app.tools.size, 512.);
    choose(&mut app, ToolKind::Line);
    let size = app.tools.size;
    let end = track.center_bottom();
    frame(&mut app, &ctx, 320., vec![button(end, false)]);
    assert_eq!(app.tools.size, size);
    app.execute_command(Command::BrushLarger, &ctx);
    assert_eq!(app.tools.size, size * 1.2);
    choose(&mut app, ToolKind::Text);
    assert!(target(&ctx, true).is_some() && target(&ctx, false).is_none());
    choose(&mut app, ToolKind::FillLayer);
    assert!(target(&ctx, true).is_none() && target(&ctx, false).is_some());
    choose(&mut app, ToolKind::Hand);
    assert!(target(&ctx, true).is_none() && target(&ctx, false).is_none());
    choose(&mut app, ToolKind::SelectionPen);
    assert_eq!((app.tools.size, app.tools.opacity), (512., 0.5));
    assert!(app.brush == original);
    app.execute_command(Command::PaletteToolSliders, &ctx);
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.command_selected(Command::PaletteToolSliders));
    assert_eq!((app.tools.size, app.tools.opacity), (512., 0.5));
}

#[test]
fn pressure_icons_toggle_only_supported_channels_and_keep_curves() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.brush.clone();
    let size = "크기에 필압 적용 · Size pressure";
    let opacity = "불투명도에 필압 적용 · Opacity pressure";
    let press = |app: &mut Parfait, label: &str, height| {
        frame(app, &ctx, height, vec![]);
        let pos = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new(("flat_icon", label))))
            .unwrap()
            .center();
        frame(
            app,
            &ctx,
            height,
            vec![Event::PointerMoved(pos), button(pos, true)],
        );
        frame(app, &ctx, height, vec![button(pos, false)]);
    };
    press(&mut app, size, 60.);
    assert_ne!(app.brush.pressure, before.pressure);
    assert_eq!(app.brush.pressure_opacity, before.pressure_opacity);
    press(&mut app, opacity, 60.);
    let mut expected = before;
    expected.pressure = !expected.pressure;
    expected.pressure_opacity = !expected.pressure_opacity;
    assert!(expected == app.brush);
    app.execute_command(Command::ToolSelectionPen, &ctx);
    let previous = app.tools.size_pressure;
    press(&mut app, size, 320.);
    assert_ne!(app.tools.size_pressure, previous);
    assert!(expected == app.brush);
}
