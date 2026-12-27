use super::*;
use crate::shortcuts::Command;
use egui::{Event, Id, Modifiers, PointerButton, Pos2};

const MAIN: [u8; 3] = [0, 0, 0];
const SUB: [u8; 3] = [50, 100, 150];

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(4, 4);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.tools.primary = MAIN;
    app.tools.secondary = SUB;
    app.brush.color = MAIN;
    (dir, app, ctx)
}
fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<Event>) {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    )
    .textures_delta
    .clear();
}
fn open(app: &mut Parfait, ctx: &egui::Context) {
    app.execute_command(Command::ColorSlider, ctx);
    assert!(app.dialog_open());
    assert!(app.command_disabled_reason(Command::ColorSlider).is_some());
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
}
fn rect(ctx: &egui::Context, id: Id) -> Rect {
    ctx.data(|d| d.get_temp::<Rect>(id)).unwrap()
}
fn channel(ctx: &egui::Context, label: &str) -> (Rect, Rect) {
    ctx.data(|d| d.get_temp::<(Rect, Rect)>(Id::new(("slider_channel", label))))
        .unwrap()
}
fn click(app: &mut Parfait, ctx: &egui::Context, pos: Pos2) {
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    frame(app, ctx, vec![]);
}
fn key(app: &mut Parfait, ctx: &egui::Context, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::Key {
                key,
                pressed,
                repeat: false,
                physical_key: None,
                modifiers,
            }],
        );
    }
}
fn draft(app: &Parfait) -> &Dialog {
    let s = app.settings.color_sliders.as_ref().unwrap();
    &s.inks[s.active].draft
}

#[test]
fn rgb_hsv_hsl_ramps_and_saturation_survive_achromatic_limits() {
    let mut ink = Ink::new(0, MAIN);
    for color in [MAIN, SUB, [0, 255, 255], [235, 41, 139], [255; 3], [133; 3]]
    {
        ink.draft.set_rgb(color);
        for model in [Model::Rgb, Model::Hsv, Model::Hsl] {
            let values = ink.values(model);
            ink.set(model, values);
            assert_eq!(ink.draft.color, color);
            for i in 0..3 {
                if model == Model::Rgb || i != 0 {
                    assert_eq!(sample(model, values, i, values[i]), color);
                }
            }
        }
    }
    for end in [0., 1.] {
        ink.set(Model::Hsl, [2. / 3., 1., end]);
        assert_eq!(ink.values(Model::Hsl), [2. / 3., 1., end]);
        let [h, s, _] = ink.values(Model::Hsl);
        ink.set(Model::Hsl, [h, s, 0.5]);
        assert_eq!(ink.draft.color, [0, 0, 255]);
    }
    assert_eq!(sample(Model::Hsv, [0.; 3], 0, 1. / 3.), [0, 255, 0]);
    assert_eq!(sample(Model::Rgb, [0., 1., 0.], 2, 1.), [0, 255, 255]);
}

#[test]
fn sliders_change_two_drafts_by_pen_keys_and_hex_then_apply_or_cancel() {
    let (dir, mut app, ctx) = setup();
    let doc = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let cmd = Command::ColorSlider;
    assert!(cmd.matches_search("색상슬라이더") && cmd.matches_search("hsb"));
    app.options.toolbar.push(cmd);
    app.options.quick.push(cmd);
    app.tools.color_slot = 2;
    app.tools.front_color = 1;
    assert!(app.command_disabled_reason(Command::ColorSettings).is_some());
    open(&mut app, &ctx);
    assert_eq!(draft(&app).color, SUB);
    let action =
        |app: &mut Parfait, id| click(app, &ctx, rect(&ctx, id).center());
    let slot = |i: usize| Id::new(("slider_slot", i));
    let model = |s: &str| Id::new(("slider_model", s));
    let button = |s: &str| Id::new(("action_button", s));
    let r = channel(&ctx, "R").0;
    let event = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers: Modifiers::NONE,
    };
    frame(
        &mut app,
        &ctx,
        vec![
            Event::PointerMoved(r.center()),
            event(r.center(), true),
            Event::PointerMoved(r.right_center() + vec2(15., 0.)),
            event(r.right_center() + vec2(15., 0.), false),
        ],
    );
    assert_eq!(draft(&app).color, [255, 100, 150]);
    key(&mut app, &ctx, Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(draft(&app).color, [245, 100, 150]);
    click(&mut app, &ctx, channel(&ctx, "R").1.center());
    key(&mut app, &ctx, Key::A, Modifiers::COMMAND);
    frame(&mut app, &ctx, vec![Event::Text("167".into())]);
    key(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert_eq!(draft(&app).color, [167, 100, 150]);
    action(&mut app, Id::new(("slider_preview", "원래 색")));
    assert_eq!(draft(&app).color, SUB);
    click(&mut app, &ctx, r.right_center());
    key(&mut app, &ctx, Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(draft(&app).color, [245, 100, 150]);
    action(&mut app, slot(0));
    action(&mut app, model("HSV"));
    let r = channel(&ctx, "H").0;
    click(&mut app, &ctx, r.left_center() + vec2(r.width() * 2. / 3., 0.));
    click(&mut app, &ctx, channel(&ctx, "S").0.right_center());
    assert_eq!(draft(&app).color, MAIN);
    click(&mut app, &ctx, channel(&ctx, "V").0.right_center());
    assert_eq!(draft(&app).color, [0, 0, 255]);
    action(&mut app, model("HSL"));
    click(&mut app, &ctx, channel(&ctx, "L").0.right_center());
    assert_eq!(draft(&app).color, [255; 3]);
    action(&mut app, button("복원"));
    assert_eq!(draft(&app).color, MAIN);
    action(&mut app, Id::new(("color_settings", "hex")));
    key(&mut app, &ctx, Key::A, Modifiers::COMMAND);
    frame(&mut app, &ctx, vec![Event::Text("#123".into())]);
    assert!(!draft(&app).valid());
    action(&mut app, slot(1));
    action(&mut app, button("둘 다 적용"));
    assert_eq!(draft(&app).color, [245, 100, 150]);
    action(&mut app, slot(0));
    action(&mut app, Id::new(("color_settings", "hex")));
    key(&mut app, &ctx, Key::A, Modifiers::COMMAND);
    frame(&mut app, &ctx, vec![Event::Text("#123456".into())]);
    key(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert_eq!(draft(&app).color, [18, 52, 86]);
    assert_eq!(
        (app.tools.primary, app.tools.secondary, app.tools.color_slot),
        (MAIN, SUB, 2)
    );
    action(&mut app, button("둘 다 적용"));
    assert!(!app.dialog_open());
    assert_eq!(
        (app.tools.primary, app.tools.secondary, app.tools.color_slot),
        ([18, 52, 86], [245, 100, 150], 0)
    );
    assert_eq!(app.brush.color, [18, 52, 86]);
    open(&mut app, &ctx);
    click(&mut app, &ctx, channel(&ctx, "G").0.right_center());
    key(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(!app.dialog_open());
    assert_eq!(app.brush.color, [18, 52, 86]);
    open(&mut app, &ctx);
    click(&mut app, &ctx, channel(&ctx, "G").0.right_center());
    key(&mut app, &ctx, Key::Home, Modifiers::NONE);
    assert_eq!(draft(&app).color, [18, 0, 86]);
    key(&mut app, &ctx, Key::End, Modifiers::NONE);
    key(&mut app, &ctx, Key::Enter, Modifiers::NONE);
    assert!(!app.dialog_open());
    assert_eq!(app.brush.color, [18, 255, 86]);
    assert!(app.tools.recent_colors.inks().is_empty());
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(
        app.options.toolbar.contains(&cmd) && app.options.quick.contains(&cmd)
    );
    assert_eq!(
        (app.tools.primary, app.tools.secondary),
        ([18, 255, 86], [245, 100, 150])
    );
}

#[test]
fn narrow_slider_window_keeps_numbers_and_buttons_separate_at_large_font() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(Command::ColorSlider, &ctx);
    for model in [Model::Rgb, Model::Hsv, Model::Hsl] {
        app.settings.color_sliders.as_mut().unwrap().model = model;
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(346., 510.));
        for _ in 0..4 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.color_sliders_ui(ui.ctx()),
            )
            .textures_delta
            .clear();
        }
        let mut bottom = 0.;
        for label in model.names() {
            let (rail, number) = channel(&ctx, label);
            assert!(
                rail.width() > 84.
                    && rail.left() > 0.
                    && rail.right() < number.left()
                    && number.top() >= bottom
                    && screen.contains_rect(number),
                "{label} {rail:?} {number:?}"
            );
            bottom = number.bottom();
        }
        let mut left = screen.right();
        for label in ["취소", "둘 다 적용", "복원"] {
            let button = rect(&ctx, Id::new(("action_button", label)));
            assert!(
                screen.contains_rect(button)
                    && button.right() <= left
                    && button.top() > bottom,
                "{label} {button:?}"
            );
            left = button.left();
        }
    }
}

mod live;
