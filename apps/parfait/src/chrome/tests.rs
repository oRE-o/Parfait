use super::*;
use crate::{menus::TopMenu, shortcuts::Chord, workspace::Palette};
use egui::{Event, Key, ViewportId};

mod tab;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    maximized: bool,
) -> egui::FullOutput {
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(960., 640.),
        )),
        events,
        ..Default::default()
    };
    input.viewports.entry(ViewportId::ROOT).or_default().maximized =
        Some(maximized);
    for palette in [Palette::Color, Palette::Tools, Palette::History] {
        input.viewports.entry(palette.viewport_id()).or_default();
    }
    let mut output = ctx.run_ui(input, |ui| {
        for palette in [Palette::Color, Palette::Tools, Palette::History] {
            ui.ctx().show_viewport_deferred(
                palette.viewport_id(),
                egui::ViewportBuilder::default(),
                |_, _| {},
            );
        }
        app.shortcuts(ui.ctx());
        app.menu_bar(ui);
        app.process_pending_window_focus(ui.ctx());
    });
    output.textures_delta.clear();
    output
}

fn pointer(pos: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        },
    ]
}

#[test]
fn window_actions_menu_keys_visibility_and_history_share_native_routes() {
    for (command, maximized) in [
        (Command::MinimizeWindow, false),
        (Command::ToggleMaximizeWindow, false),
        (Command::ToggleMaximizeWindow, true),
        (Command::BringAllWindowsForward, false),
    ] {
        for keyboard in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let mut app =
                Parfait::open_legacy(directory.path().to_owned()).unwrap();
            app.documents.active_session.document =
                parfait_core::Document::new_with_paper(8, 6);
            app.new_layer();
            app.undo();
            let before = app.documents.active_session.document.clone();
            let history: Vec<_> = app
                .documents
                .active_session
                .history
                .rows()
                .map(|r| (r.id, r.future))
                .collect();
            for placement in &mut app.workspace.panels {
                if matches!(
                    placement.palette,
                    Palette::Color | Palette::Tools | Palette::History
                ) {
                    placement.location = Location::Window;
                    placement.visible = placement.palette != Palette::History;
                }
            }
            app.keymap
                .assign(
                    command,
                    None,
                    Chord::new(Key::F6, true, false, false),
                    false,
                )
                .unwrap();
            let ctx = egui::Context::default();
            ctx.set_embed_viewports(false);
            crate::theme::apply(&ctx);
            frame(&mut app, &ctx, vec![], maximized);
            frame(&mut app, &ctx, vec![], maximized);
            let output = if keyboard {
                frame(
                    &mut app,
                    &ctx,
                    vec![Event::Key {
                        key: Key::F6,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::COMMAND,
                    }],
                    maximized,
                )
            } else {
                let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
                let point =
                    rect(egui::Id::new(("top_menu", TopMenu::Window))).center();
                frame(&mut app, &ctx, pointer(point, true), maximized);
                frame(&mut app, &ctx, pointer(point, false), maximized);
                frame(&mut app, &ctx, vec![], maximized);
                let point = rect(egui::Id::new(("menu_item", command.label())))
                    .center();
                frame(&mut app, &ctx, pointer(point, true), maximized);
                frame(&mut app, &ctx, pointer(point, false), maximized)
            };
            let commands = &output.viewport_output[&ViewportId::ROOT].commands;
            match command {
                Command::MinimizeWindow => assert!(commands.iter().any(|c| matches!(c, ViewportCommand::Minimized(true))), "keyboard={keyboard} commands={commands:?} notice={:?}", app.notice),
                Command::ToggleMaximizeWindow => assert!(commands.iter().any(|c| matches!(c, ViewportCommand::Maximized(value) if *value != maximized))),
                Command::BringAllWindowsForward => {
                    assert!(commands.iter().any(|c| matches!(c, ViewportCommand::Focus)));
                    // The first frame raises only the parent. Immediate native
                    // palettes must be raised after that output is applied.
                    for palette in [Palette::Color, Palette::Tools, Palette::History] {
                        assert!(!output.viewport_output[&palette.viewport_id()].commands.iter().any(|c| matches!(c, ViewportCommand::Focus)));
                    }
                    let output = frame(&mut app, &ctx, vec![], maximized);
                    for palette in [Palette::Color, Palette::Tools, Palette::History] {
                        let focused = output.viewport_output[&palette.viewport_id()].commands.iter().any(|c| matches!(c, ViewportCommand::Focus));
                        assert_eq!(focused, palette != Palette::History);
                    }
                    let mut input = egui::RawInput::default();
                    for palette in [Palette::Color, Palette::Tools, Palette::History] {
                        input.viewports.entry(palette.viewport_id()).or_default();
                    }
                    let mut output = ctx.run_ui(input, |ui| app.execute_command(command, ui.ctx()));
                    output.textures_delta.clear();
                    app.hide_panels = true;
                    let output = frame(&mut app, &ctx, vec![], maximized);
                    for (id, viewport) in &output.viewport_output {
                        assert!(*id == ViewportId::ROOT || !viewport.commands.iter().any(|c| matches!(c, ViewportCommand::Focus)));
                    }
                }
                _ => unreachable!(),
            }
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
            assert_eq!(
                app.documents
                    .active_session
                    .history
                    .rows()
                    .map(|r| (r.id, r.future))
                    .collect::<Vec<_>>(),
                history
            );
            assert!(app.documents.active_session.history.can_redo());
        }
    }
}

#[test]
fn window_actions_empty_workspace_and_shortcut_upgrade_preserve_user_settings()
{
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        Parfait::open_document_tabs(directory.path().to_owned()).unwrap();
    let id = app.documents.active_id().unwrap();
    assert!(app.close_document_tab(id));
    let ctx = egui::Context::default();
    for command in [
        Command::MinimizeWindow,
        Command::ToggleMaximizeWindow,
        Command::BringAllWindowsForward,
    ] {
        assert!(app.command_disabled_reason(command).is_none());
        let mut output = ctx.run_ui(Default::default(), |ui| {
            app.execute_command(command, ui.ctx())
        });
        output.textures_delta.clear();
        assert!(!output.viewport_output[&ViewportId::ROOT].commands.is_empty());
    }
    app.confirm_new = true;
    for command in [
        Command::MinimizeWindow,
        Command::ToggleMaximizeWindow,
        Command::BringAllWindowsForward,
    ] {
        assert!(app.command_disabled_reason(command).is_some());
        let mut output = ctx.run_ui(Default::default(), |ui| {
            app.execute_command(command, ui.ctx())
        });
        output.textures_delta.clear();
        assert!(output.viewport_output[&ViewportId::ROOT].commands.is_empty());
    }
    app.confirm_new = false;
    app.persist_preferences(true);
    let keys = app.keymap.clone();
    let mut legacy: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    legacy["version"] = 30.into();
    parfait_storage::save_preferences(
        &directory.path().join("preferences.sqlite"),
        &legacy.to_string(),
    )
    .unwrap();
    drop(app);
    let mut app =
        Parfait::open_document_tabs(directory.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.keymap == keys);
    for (command, key) in [
        (Command::MinimizeWindow, Key::F6),
        (Command::ToggleMaximizeWindow, Key::F7),
        (Command::BringAllWindowsForward, Key::F8),
    ] {
        assert_eq!(command.category(), crate::shortcuts::Category::Window);
        assert_eq!(app.keymap.chords(command).count(), 0);
        app.keymap
            .assign(command, None, Chord::new(key, true, false, false), false)
            .unwrap();
    }
    let expected = app.keymap.clone();
    app.persist_preferences(true);
    let saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(saved["version"], crate::preferences::VERSION);
    drop(app);
    let app = Parfait::open_document_tabs(directory.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.keymap == expected);
}
