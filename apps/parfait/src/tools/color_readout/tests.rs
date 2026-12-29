use super::*;
use crate::{app::Parfait, tools::ToolSettings};
use egui::{Event, PointerButton, Pos2, Vec2};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut out = ctx.run_ui(
        egui::RawInput {
            time: Some(ctx.input(|i| i.time) + 0.05),
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(Rect::from_min_size(
                    egui::pos2(20., 20.),
                    Vec2::new(width, 70.),
                )),
                |ui| {
                    ui.set_width(width);
                    app.color_slots(ui, false);
                    assert!(ui.min_rect().height() <= 52.);
                },
            );
        },
    );
    out.textures_delta.clear();
    out
}
fn rect(ctx: &egui::Context, id: &str) -> Rect {
    ctx.data(|d| d.get_temp::<Rect>(egui::Id::new(id))).unwrap()
}
fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    id: &str,
    button: PointerButton,
) -> egui::FullOutput {
    let pos = rect(ctx, id).center();
    frame(app, ctx, width, vec![Event::PointerMoved(pos)]);
    frame(
        app,
        ctx,
        width,
        vec![Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    frame(
        app,
        ctx,
        width,
        vec![Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Default::default(),
        }],
    )
}

#[test]
fn color_values_toggle_copy_and_persist_without_changing_inks_or_artwork() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(4, 4);
    let artwork = app.documents.active_session.document.clone();
    let history = app.documents.active_session.history.state_id();
    for width in [156., 280., 480.] {
        for slot in 0..=2 {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            app.tools.primary = [40, 170, 85];
            app.tools.secondary = [210, 30, 90];
            app.tools.color_slot = slot;
            app.tools.front_color = slot.min(1);
            app.tools.color_readout_rgb = false;
            app.brush.color =
                if slot == 0 { app.tools.primary } else { app.tools.secondary };
            let inks =
                (app.tools.primary, app.tools.secondary, app.brush.color);
            frame(&mut app, &ctx, width, vec![]);
            frame(&mut app, &ctx, width, vec![]);
            let readout = rect(&ctx, "color_readout");
            assert!(
                Rect::from_min_size(
                    egui::pos2(20., 20.),
                    Vec2::new(width, 70.)
                )
                .contains_rect(readout),
                "{width}: {readout:?}"
            );
            assert!(
                readout.left() >= 20. + if width < 320. { 45. } else { 120. }
            );
            click(
                &mut app,
                &ctx,
                width,
                "color_readout",
                PointerButton::Primary,
            );
            frame(&mut app, &ctx, width, vec![]);
            assert!(app.tools.color_readout_rgb);
            assert_eq!(
                ctx.data(|d| d
                    .get_temp::<String>(egui::Id::new("color_readout_label")))
                    .unwrap(),
                rgb_text(app.brush.color)
            );
            click(
                &mut app,
                &ctx,
                width,
                "color_readout",
                PointerButton::Secondary,
            );
            for _ in 0..2 {
                frame(&mut app, &ctx, width, vec![]);
            }
            let output = click(
                &mut app,
                &ctx,
                width,
                "HEX 색상 코드 복사",
                PointerButton::Primary,
            );
            assert!(output.platform_output.commands.contains(
                &egui::OutputCommand::CopyText(hex_text(app.brush.color))
            ));
            assert!(
                app.tools.color_readout_rgb,
                "copy must not toggle the display mode"
            );
            click(
                &mut app,
                &ctx,
                width,
                "color_readout",
                PointerButton::Primary,
            );
            assert!(!app.tools.color_readout_rgb);
            assert_eq!(
                (app.tools.primary, app.tools.secondary, app.brush.color),
                inks
            );
            assert_eq!(app.tools.color_slot, slot);
            assert_eq!(app.documents.active_session.document, artwork);
            assert_eq!(
                app.documents.active_session.history.state_id(),
                history
            );
        }
    }
    app.tools.color_readout_rgb = true;
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(app.tools.color_readout_rgb);
    assert!(
        !serde_json::from_str::<ToolSettings>("{}").unwrap().color_readout_rgb
    );
    assert_eq!(hex_text([0, 15, 255]), "#000FFF");
    assert_eq!(hsv_text([255, 0, 0]), "H 0  S 100  V 100");
}

#[test]
fn wheel_hex_button_copies_without_switching_the_display_or_inks() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.brush.color = [222, 128, 13];
    let width = 230.;
    for _ in 0..3 {
        frame(&mut app, &ctx, width, vec![]);
    }
    let code = rect(&ctx, "wheel_hex");
    assert!(!code.intersects(rect(&ctx, "color_readout")));
    let output =
        click(&mut app, &ctx, width, "wheel_hex", PointerButton::Primary);
    assert!(
        output
            .platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText("#DE800D".into()))
    );
    assert!(!app.tools.color_readout_rgb);
    assert_eq!(app.brush.color, [222, 128, 13]);
}
