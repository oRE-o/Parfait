use super::*;
use egui::{Id, Key};

fn open(app: &mut Parfait, ctx: &egui::Context) {
    app.execute_command(Command::ColorMixing, ctx);
    assert!(app.settings.mixing.is_some());
    assert!(app.command_disabled_reason(Command::ColorSlider).is_some());
    for _ in 0..3 {
        editor_frame(app, ctx, vec![]);
    }
}

fn key(app: &mut Parfait, ctx: &egui::Context, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        editor_frame(
            app,
            ctx,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }],
        );
    }
}

fn stroke(
    app: &mut Parfait,
    ctx: &egui::Context,
    x: f32,
    to: f32,
    modifiers: Modifiers,
) {
    let rect = ctx.data(|d| d.get_temp::<Rect>(Id::new("mix_paper"))).unwrap();
    let p = |f: f32| rect.left_center() + vec2(f * rect.width(), 0.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Primary,
        modifiers,
    };
    editor_frame(
        app,
        ctx,
        vec![
            Event::PointerMoved(p(x)),
            button(p(x), true),
            Event::PointerMoved(p(to)),
            button(p(to), false),
        ],
    );
    editor_frame(app, ctx, vec![]);
}

#[test]
fn mixing_palette_samples_blends_and_restores_without_document_edits() {
    let (_dir, mut app, ctx) = setup();
    let cmd = Command::ColorMixing;
    for query in ["Mixer Brush", "혼색", "color mixing"] {
        assert!(
            crate::shortcuts::CommandQuery::new(query)
                .matches(cmd, &app.keymap)
        );
    }
    app.tools.primary = RED;
    app.tools.secondary = GOLD;
    app.tools.front_color = 1;
    app.tools.color_slot = 2;
    app.tools.pinned_colors.pins_mut().record(GOLD);
    app.tools.pinned_colors.add(false);
    app.tools.pinned_colors.pins_mut().record(BLUE);
    app.tools.recent_colors.record(RED);
    let doc = app.documents.active_session.document.clone();
    let history = app.documents.active_session.history.state_id();
    let action = |app: &mut Parfait, k: &str, v: &str| {
        click_editor(app, &ctx, Id::new((k, v)))
    };
    let tile = |app: &mut Parfait, k: &str| {
        click_editor(app, &ctx, Id::new((k, true, 0usize)))
    };
    let line =
        |app: &mut Parfait, x, to| stroke(app, &ctx, x, to, Modifiers::NONE);
    let state = || {
        ctx.data(|d| d.get_temp::<(Ink, u8)>(Id::new("mix_preview"))).unwrap()
    };
    let pick = |app: &mut Parfait, x| {
        stroke(app, &ctx, x, x, Modifiers::ALT);
        state().0
    };
    open(&mut app, &ctx);
    assert_eq!(state().0, GOLD);
    action(&mut app, "mix_size", "소");
    assert_eq!(state().1, 12);
    action(&mut app, "mix_size", "중");
    tile(&mut app, "editor_mix_recent");
    line(&mut app, 0.1, 0.5);
    tile(&mut app, "editor_mix_pins");
    line(&mut app, 0.5, 0.9);
    assert_eq!(pick(&mut app, 0.2), RED);
    assert_eq!(pick(&mut app, 0.8), BLUE);
    action(&mut app, "mix_mode", "섞기");
    line(&mut app, 0.3, 0.75);
    let blended = pick(&mut app, 0.5);
    assert!(blended[0] > BLUE[0] && blended[0] < RED[0], "{blended:?}");
    key(&mut app, &ctx, Key::Z, Modifiers::COMMAND);
    assert_eq!(pick(&mut app, 0.5), BLUE);
    key(&mut app, &ctx, Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(pick(&mut app, 0.5), blended);
    press(&mut app, &ctx, Key::E);
    line(&mut app, 0.4, 0.6);
    assert_eq!(pick(&mut app, 0.5), [255; 3]);
    action(&mut app, "mix_action", "실행 취소");
    action(&mut app, "mix_action", "비우기");
    assert_eq!(pick(&mut app, 0.2), [255; 3]);
    action(&mut app, "mix_action", "실행 취소");
    action(&mut app, "mix_mode", "스포이트");
    line(&mut app, 0.4, 0.5);
    assert_eq!(state().0, blended);
    assert_eq!(app.tools.color_slot, 2);
    press(&mut app, &ctx, Key::Escape);
    assert!(app.settings.mixed_sheet.is_none());
    assert_eq!(
        (app.tools.color_slot, app.tools.primary, app.tools.secondary),
        (2, RED, GOLD)
    );
    open(&mut app, &ctx);
    tile(&mut app, "editor_mix_pins");
    line(&mut app, 0.1, 0.9);
    click_editor(&mut app, &ctx, Id::new(("mix_target", 0usize)));
    action(&mut app, "action_button", "색상 적용");
    assert!(!app.dialog_open());
    assert_eq!(
        (app.tools.color_slot, app.brush.color, app.tools.secondary),
        (0, BLUE, GOLD)
    );
    open(&mut app, &ctx);
    assert_eq!(pick(&mut app, 0.5), BLUE);
    action(&mut app, "mix_action", "비우기");
    action(&mut app, "action_button", "취소");
    open(&mut app, &ctx);
    assert_eq!(pick(&mut app, 0.5), BLUE);
    click_editor(&mut app, &ctx, Id::new(("mix_target", 1usize)));
    key(&mut app, &ctx, Key::Enter, Modifiers::COMMAND);
    assert!(!app.dialog_open());
    assert_eq!((app.tools.color_slot, app.tools.secondary), (1, BLUE));
    assert_eq!(app.tools.recent_colors.inks(), [RED]);
    assert_eq!(app.tools.pinned_colors.pins().inks(), [BLUE]);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), history);
}

#[test]
fn mixing_large_type_and_short_screens_keep_paper_and_actions_apart() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(Command::ColorMixing, &ctx);
    for size in [vec2(960., 512.), vec2(410., 520.), vec2(960., 640.)] {
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        for _ in 0..5 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.mixing_ui(ui.ctx()),
            )
            .textures_delta
            .clear();
        }
        let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        let paper = rect(Id::new("mix_paper"));
        let apply = rect(Id::new(("action_button", "색상 적용")));
        let cancel = rect(Id::new(("action_button", "취소")));
        let target = rect(Id::new(("mix_target", 1usize)));
        assert!(
            screen.contains_rect(paper)
                && paper.width() > 220.
                && screen.contains_rect(apply)
                && screen.contains_rect(cancel)
                && apply.right() < cancel.left()
                && target.top() > paper.bottom()
                && target.bottom() < apply.top(),
            "{size:?} {paper:?} {target:?} {apply:?} {cancel:?}"
        );
    }
}
