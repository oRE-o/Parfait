use super::*;
use crate::workspace::Palette;

fn draw(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    panel: Palette,
    events: Vec<Event>,
) -> egui::FullOutput {
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 350.));
    let viewport_id = panel.viewport_id();
    let mut input = egui::RawInput {
        viewport_id,
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    input.viewports.insert(
        viewport_id,
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            inner_rect: Some(screen),
            ..Default::default()
        },
    );
    let mut out = ctx.run_ui(input, |ui| {
        ui.set_width(width);
        app.palette(ui, panel, 280.);
        assert!(
            ui.min_rect().width() <= width + 0.1,
            "{panel:?} {width} {:?}",
            ui.min_rect()
        );
    });
    out.textures_delta.clear();
    out
}

fn tap(
    app: &mut Parfait,
    ctx: &egui::Context,
    panel: Palette,
    pos: Pos2,
) -> egui::FullOutput {
    draw(app, ctx, 180., panel, vec![Event::PointerMoved(pos)]);
    let event = |pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    draw(app, ctx, 180., panel, vec![event(true)]);
    let out = draw(app, ctx, 180., panel, vec![event(false)]);
    draw(app, ctx, 180., panel, vec![]);
    out
}

#[test]
fn live_panel_tracks_wheel_hue_at_black_and_switches_inks_without_painting() {
    let (dir, mut app, ctx) = setup();
    let doc = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let sliders = Palette::Sliders;
    let wheel = Palette::Color;
    let command = Command::PaletteSliders;
    assert!(
        command.matches_search("hsvpanel")
            && command.matches_search("컬러슬라이더팔레트")
    );
    assert_eq!(command.palette(), Some(sliders));
    app.execute_command(command, &ctx);
    let settle = |app: &mut Parfait, panel| {
        for _ in 0..3 {
            draw(app, &ctx, 180., panel, vec![]);
        }
    };
    let model = |name: &str| rect(&ctx, Id::new(("live_model", name))).center();
    let slot = |i: usize| rect(&ctx, Id::new(("live_slot", i))).center();
    let rail = |label: &str, f: f32| {
        let r = channel(&ctx, label).0;
        egui::pos2(egui::lerp(r.x_range(), f), r.center().y)
    };
    settle(&mut app, sliders);
    tap(&mut app, &ctx, sliders, model("HSV"));
    assert_eq!(app.tools.slider_model, Model::Hsv);
    tap(&mut app, &ctx, sliders, rail("H", 2. / 3.));
    assert_eq!(app.brush.color, MAIN);
    assert!((app.live_hsv()[0] - 2. / 3.).abs() < 0.005);
    settle(&mut app, wheel);
    let (ring, square) = ctx
        .data(|d| d.get_temp::<(Rect, Rect)>(Id::new("live_wheel")))
        .unwrap();
    let read = || {
        ctx.data(|d| d.get_temp::<String>(Id::new("color_readout_label")))
            .unwrap()
    };
    assert!(read().starts_with("H 240 "), "{}", read());
    let green = ring.center()
        + egui::Vec2::angled(std::f32::consts::TAU / 3.)
            * (ring.width() / 2. - 9.);
    tap(&mut app, &ctx, wheel, green);
    assert_eq!(app.brush.color, MAIN);
    assert!((app.live_hsv()[0] - 1. / 3.).abs() < 0.005);
    settle(&mut app, sliders);
    tap(&mut app, &ctx, sliders, rail("S", 1.));
    tap(&mut app, &ctx, sliders, rail("V", 1.));
    assert_eq!(app.brush.color, [0, 255, 0]);
    tap(&mut app, &ctx, sliders, slot(1));
    assert_eq!(app.brush.color, SUB);
    assert_eq!(app.tools.primary, [0, 255, 0]);
    app.set_sampled_ink([240, 0, 0]);
    settle(&mut app, sliders);
    tap(&mut app, &ctx, sliders, model("HSL"));
    tap(&mut app, &ctx, sliders, rail("L", 1.));
    assert_eq!(app.brush.color, [255; 3]);
    tap(&mut app, &ctx, sliders, rail("L", 0.5));
    assert_eq!(app.brush.color, [255, 0, 0]);
    app.tools.color_slot = 2;
    settle(&mut app, sliders);
    tap(&mut app, &ctx, sliders, model("RGB"));
    assert_eq!(app.tools.color_slot, 2);
    tap(&mut app, &ctx, sliders, rail("B", 1.));
    assert_eq!(app.tools.color_slot, 1);
    assert_eq!(app.brush.color, [255, 0, 255]);
    tap(&mut app, &ctx, sliders, slot(0));
    assert_eq!(app.brush.color, [0, 255, 0]);
    settle(&mut app, wheel);
    tap(&mut app, &ctx, wheel, square.center());
    assert_eq!(app.tools.primary, [64, 128, 64]);
    settle(&mut app, sliders);
    let output =
        tap(&mut app, &ctx, sliders, rect(&ctx, Id::new("live_copy")).center());
    assert!(
        output.platform_output.commands.iter().any(
            |c| matches!(c,egui::OutputCommand::CopyText(t) if t=="#408040")
        )
    );
    tap(&mut app, &ctx, sliders, model("HSV"));
    tap(&mut app, &ctx, sliders, rect(&ctx, Id::new("live_edit")).center());
    assert!(app.settings.color_sliders.is_some());
    tap(&mut app, &ctx, sliders, rail("S", 0.));
    assert_eq!(app.brush.color, [64, 128, 64]);
    key(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(!app.dialog_open());
    assert_eq!(app.tools.secondary, [255, 0, 255]);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert_eq!(app.documents.active_session.document, doc);
    assert!(app.tools.recent_colors.inks().is_empty());
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.tools.slider_model, Model::Hsv);
    assert_eq!(app.brush.color, [64, 128, 64]);
    assert!(app.command_selected(command));
}

#[test]
fn live_panel_numeric_fields_and_tracks_fit_large_type_and_respect_a_stroke() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    for width in [156., 180., 222., 320., 560.] {
        for model in [Model::Rgb, Model::Hsl, Model::Hsv] {
            app.tools.slider_model = model;
            for _ in 0..3 {
                draw(&mut app, &ctx, width, Palette::Sliders, vec![]);
            }
            let mut bottom =
                rect(&ctx, Id::new(("live_model", "RGB"))).bottom();
            for label in model.names() {
                let (rail, field) = channel(&ctx, label);
                assert!(
                    rail.width() >= 30.
                        && rail.top() > bottom
                        && rail.right() < field.left()
                        && field.right() <= width + 0.1,
                    "{width} {model:?} {rail:?} {field:?}"
                );
                bottom = field.bottom();
            }
            assert!(rect(&ctx, Id::new("live_copy")).top() >= bottom);
        }
    }
    app.tools.slider_model = Model::Rgb;
    for _ in 0..3 {
        draw(&mut app, &ctx, 180., Palette::Sliders, vec![]);
    }
    let rail = channel(&ctx, "R").0;
    assert!(app.begin_canvas_stroke(parfait_core::Point {
        x: 1.,
        y: 2.,
        pressure: 1.
    }));
    tap(&mut app, &ctx, Palette::Sliders, rail.right_center());
    for _ in 0..3 {
        draw(&mut app, &ctx, 180., Palette::Color, vec![]);
    }
    let (_, square) = ctx
        .data(|d| d.get_temp::<(Rect, Rect)>(Id::new("live_wheel")))
        .unwrap();
    tap(&mut app, &ctx, Palette::Color, square.center());
    let secondary = rect(&ctx, Id::new(("color_swatch", 1u8, 0usize)));
    tap(&mut app, &ctx, Palette::Color, secondary.center());
    assert_eq!(app.tools.color_slot, 0);
    assert_eq!(app.brush.color, MAIN);
    app.cancel_edit();
    tap(&mut app, &ctx, Palette::Sliders, rail.right_center());
    assert_eq!(app.brush.color, [255, 0, 0]);
    draw(
        &mut app,
        &ctx,
        180.,
        Palette::Sliders,
        vec![Event::Key {
            key: Key::ArrowLeft,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::SHIFT,
        }],
    );
    assert_eq!(app.brush.color, [245, 0, 0]);
}

#[test]
fn wheel_keeps_down_target_through_fast_drags_and_keyboard_adjustment() {
    let (_dir, mut app, ctx) = setup();
    let original = app.documents.active_session.document.clone();
    let panel = Palette::Color;
    for _ in 0..3 {
        draw(&mut app, &ctx, 180., panel, vec![]);
    }
    let (wheel, square) = ctx
        .data(|d| d.get_temp::<(Rect, Rect)>(Id::new("live_wheel")))
        .unwrap();
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let start = square.center();
    let end = wheel.right_top() + vec2(-4., 4.);
    draw(
        &mut app,
        &ctx,
        180.,
        panel,
        vec![
            button(start, true),
            Event::PointerMoved(end),
            button(end, false),
            Event::PointerMoved(start),
        ],
    );
    assert_eq!(app.live_hsv(), [0., 1., 1.]);
    assert_eq!(app.brush.color, [255, 0, 0]);
    let ring = wheel.right_center() - vec2(9., 0.);
    let up = square.center_top() + vec2(0., 2.);
    draw(
        &mut app,
        &ctx,
        180.,
        panel,
        vec![button(ring, true), Event::PointerMoved(up), button(up, false)],
    );
    assert_eq!(app.live_hsv(), [0.75, 1., 1.]);
    let key = |key, modifiers| Event::Key {
        key,
        modifiers,
        physical_key: None,
        pressed: true,
        repeat: false,
    };
    draw(&mut app, &ctx, 180., panel, vec![button(start, true)]);
    assert_eq!(app.live_hsv(), [0.75, 0.5, 0.5]);
    draw(
        &mut app,
        &ctx,
        180.,
        panel,
        vec![key(Key::Escape, Modifiers::NONE), button(end, false)],
    );
    assert_eq!(app.live_hsv(), [0.75, 1., 1.]);
    draw(&mut app, &ctx, 180., panel, vec![key(Key::Tab, Modifiers::NONE)]);
    draw(
        &mut app,
        &ctx,
        180.,
        panel,
        vec![
            key(Key::ArrowLeft, Modifiers::SHIFT),
            key(Key::ArrowDown, Modifiers::NONE),
            key(Key::PageUp, Modifiers::NONE),
        ],
    );
    let [h, s, v] = app.live_hsv();
    assert!(
        (h - 271. / 360.).abs() < 1e-5
            && (s - 0.9).abs() < 1e-5
            && (v - 0.99).abs() < 1e-5,
        "{h} {s} {v}"
    );
    let color = app.brush.color;
    app.select_ink_slot(2, &ctx);
    draw(&mut app, &ctx, 180., panel, vec![button(start, true)]);
    assert_eq!(app.tools.color_slot, 0);
    draw(
        &mut app,
        &ctx,
        180.,
        panel,
        vec![key(Key::Escape, Modifiers::NONE), button(start, false)],
    );
    assert_eq!(app.tools.color_slot, 2);
    assert_eq!(app.brush.color, color);
    assert_eq!(app.documents.active_session.document, original);
    assert!(app.tools.recent_colors.inks().is_empty());
}
