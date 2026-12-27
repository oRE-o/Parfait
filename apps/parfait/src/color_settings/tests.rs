use super::*;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};

#[test]
fn color_drafts_keep_numeric_hue_and_validate_hex_without_mutating_original() {
    for (text, value) in [
        ("#000FFF", [0, 15, 255]),
        ("aBcDeF", [171, 205, 239]),
        (" #123456 ", [18, 52, 86]),
    ] {
        assert_eq!(parse_hex(text), Some(value));
    }
    for text in ["", "#123", "#1234567", "#GG0000", "💙FFFF", "##12345"] {
        assert_eq!(parse_hex(text), None);
    }
    let mut d = Dialog::new(0, [0, 0, 0]);
    d.set_hsv([2. / 3., 1., 0.]);
    assert_eq!(d.color, [0, 0, 0]);
    assert_eq!(d.hsv, [2. / 3., 1., 0.]);
    d.set_hsv([d.hsv[0], d.hsv[1], 1.]);
    assert_eq!(d.color, [0, 0, 255]);
    d.set_rgb([128; 3]);
    assert_eq!(d.hsv[0], 2. / 3.);
    assert_eq!(d.original, [0; 3]);
    assert!(d.valid());
    let before = (d.color, d.hsv, d.hex.clone());
    for hsv in [[f32::NAN, 1., 1.], [0., f32::INFINITY, 1.], [0., 1.1, 1.]] {
        d.set_hsv(hsv);
        assert_eq!((d.color, d.hsv, d.hex.clone()), before);
    }
    d.hex = "#12".into();
    assert!(!d.valid());
    assert_eq!(d.color, [128; 3]);
}

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    swatches: bool,
) {
    ctx.run_ui(
        egui::RawInput {
            time: Some(ctx.input(|i| i.time) + 0.04),
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            if swatches {
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(Rect::from_min_size(
                        egui::pos2(20., 20.),
                        egui::vec2(280., 70.),
                    )),
                    |ui| {
                        ui.set_width(280.);
                        app.color_slots(ui, false);
                    },
                );
            } else {
                app.draw_ui(ui);
            }
        },
    )
    .textures_delta
    .clear();
}
fn rect(ctx: &egui::Context, id: egui::Id) -> Rect {
    ctx.data(|d| d.get_temp::<Rect>(id)).unwrap()
}
fn press(app: &mut Parfait, ctx: &egui::Context, pos: Pos2, swatches: bool) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Default::default(),
            }],
            swatches,
        );
    }
}
fn click(app: &mut Parfait, ctx: &egui::Context, id: egui::Id) {
    let rect = rect(ctx, id);
    assert!(
        Rect::from_min_size(Pos2::ZERO, egui::vec2(960., 640.))
            .contains_rect(rect),
        "{rect:?}"
    );
    frame(app, ctx, vec![Event::PointerMoved(rect.center())], false);
    press(app, ctx, rect.center(), false);
}

#[test]
fn swatch_double_click_and_numeric_drafts_apply_cancel_without_editing_artwork()
{
    for slot in [0_u8, 1] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(4, 4);
        let document = app.documents.active_session.document.clone();
        let history = app.documents.active_session.history.state_id();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        frame(&mut app, &ctx, vec![], true);
        frame(&mut app, &ctx, vec![], true);
        let pos =
            rect(&ctx, egui::Id::new(("color_swatch", slot, 0_usize))).center();
        frame(&mut app, &ctx, vec![Event::PointerMoved(pos)], true);
        for _ in 0..2 {
            press(&mut app, &ctx, pos, true);
        }
        assert!(app.dialog_open());
        assert_eq!(app.settings.color_dialog.as_ref().unwrap().slot, slot);
        let inks = (app.tools.primary, app.tools.secondary, app.brush.color);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![], false);
        }
        app.settings.color_dialog.as_mut().unwrap().hex = "#123".into();
        frame(&mut app, &ctx, vec![], false);
        click(&mut app, &ctx, egui::Id::new(("action_button", "색상 적용")));
        assert!(app.settings.color_dialog.is_some());
        assert_eq!(
            (app.tools.primary, app.tools.secondary, app.brush.color),
            inks
        );
        click(&mut app, &ctx, egui::Id::new(("color_settings", "hex")));
        frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }],
            false,
        );
        frame(&mut app, &ctx, vec![Event::Text("#28AA55".into())], false);
        assert_eq!(
            app.settings.color_dialog.as_ref().unwrap().color,
            [40, 170, 85]
        );
        assert_eq!(
            (app.tools.primary, app.tools.secondary, app.brush.color),
            inks
        );
        if slot == 0 {
            click(
                &mut app,
                &ctx,
                egui::Id::new(("action_button", "색상 적용")),
            );
        } else {
            let enter = |app: &mut Parfait, pressed, repeat, modifiers| {
                frame(
                    app,
                    &ctx,
                    vec![Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed,
                        repeat,
                        modifiers,
                    }],
                    false,
                );
            };
            enter(&mut app, true, false, Modifiers::NONE);
            assert!(
                app.settings.color_dialog.is_some(),
                "first Enter only commits the HEX input"
            );
            // Keep the first key down: egui derives repeat from its key state,
            // and intentionally treats a press after key-up as a fresh key.
            enter(&mut app, true, true, Modifiers::NONE);
            assert!(
                app.settings.color_dialog.is_some(),
                "held Enter must not apply"
            );
            enter(&mut app, false, false, Modifiers::NONE);
            enter(&mut app, true, false, Modifiers::SHIFT);
            assert!(
                app.settings.color_dialog.is_some(),
                "modified Enter must not apply"
            );
            enter(&mut app, false, false, Modifiers::NONE);
            enter(&mut app, true, false, Modifiers::NONE);
        }
        assert!(app.settings.color_dialog.is_none());
        assert_eq!(app.brush.color, [40, 170, 85]);
        assert_eq!(
            if slot == 0 { app.tools.primary } else { app.tools.secondary },
            [40, 170, 85]
        );
        assert_eq!(
            if slot == 0 { app.tools.secondary } else { app.tools.primary },
            if slot == 0 { inks.1 } else { inks.0 }
        );
        app.open_color_settings(slot, &ctx);
        app.settings.color_dialog.as_mut().unwrap().set_rgb([1, 2, 3]);
        for _ in 0..2 {
            frame(&mut app, &ctx, vec![], false);
        }
        click(&mut app, &ctx, egui::Id::new(("color_settings", "원래 색")));
        assert_eq!(
            app.settings.color_dialog.as_ref().unwrap().color,
            [40, 170, 85]
        );
        app.settings.color_dialog.as_mut().unwrap().set_rgb([1, 2, 3]);
        frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            false,
        );
        assert!(app.settings.color_dialog.is_none());
        assert_eq!(app.brush.color, [40, 170, 85]);
        app.open_color_settings(2, &ctx);
        assert!(app.settings.color_dialog.is_none());
        assert_eq!(app.documents.active_session.document, document);
        assert_eq!(app.documents.active_session.history.state_id(), history);
        app.persist_preferences(true);
        drop(app);
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(
            if slot == 0 { app.tools.primary } else { app.tools.secondary },
            [40, 170, 85]
        );
    }
}

#[test]
fn registered_color_command_supports_shortcuts_and_saved_command_lists_with_guards()
 {
    use crate::shortcuts::{Chord, Command};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(4, 4);
    let document = app.documents.active_session.document.clone();
    let history = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let command = Command::ColorSettings;
    let chord = Chord::new(Key::F6, false, false, false);
    app.keymap.assign(command, None, chord, true).unwrap();
    app.options.toolbar.push(command);
    app.options.quick.push(command);
    assert_eq!(Command::ALL[208], Command::CancelQuickMask);
    assert_eq!(Command::ALL[209], command);
    assert!(Command::ALL.contains(&command));
    assert_eq!(crate::menus::menu_label(command), "색상 값 입력…");
    frame(&mut app, &ctx, vec![], false);
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::F6,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        false,
    );
    assert!(app.settings.color_dialog.is_some());
    assert!(app.command_disabled_reason(command).is_some());
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Key {
                key: Key::F6,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        false,
    );
    assert!(app.settings.color_dialog.is_none());
    app.tools.color_slot = 2;
    assert!(app.command_disabled_reason(command).unwrap().contains("투명색"));
    app.execute_command(command, &ctx);
    assert!(app.settings.color_dialog.is_none());
    app.tools.color_slot = 0;
    app.workspace.resizing = true;
    assert!(app.command_disabled_reason(command).is_some());
    app.execute_command(command, &ctx);
    assert!(app.settings.color_dialog.is_none());
    app.workspace.resizing = false;
    assert!(app.command_disabled_reason(command).is_none());
    assert_eq!(app.documents.active_session.document, document);
    assert_eq!(app.documents.active_session.history.state_id(), history);
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.keymap.resolve(chord, None), Some(command));
    assert!(app.options.toolbar.contains(&command));
    assert!(app.options.quick.contains(&command));
}
