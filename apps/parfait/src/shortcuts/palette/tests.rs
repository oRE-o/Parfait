use super::*;
use crate::{
    shortcuts::Chord,
    workspace::{Location, Palette},
};
use egui::{Event, Key, Modifiers, ViewportId};

fn frame(
    ctx: &egui::Context,
    viewport: ViewportId,
    events: Vec<Event>,
    mut draw: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    ctx.set_embed_viewports(false);
    let mut input =
        egui::RawInput { viewport_id: viewport, events, ..Default::default() };
    input.viewports.entry(Palette::Color.viewport_id()).or_default().parent =
        Some(ViewportId::ROOT);
    let mut output = ctx.run_ui(input, |ui| {
        if viewport == ViewportId::ROOT {
            ui.ctx().show_viewport_deferred(
                Palette::Color.viewport_id(),
                egui::ViewportBuilder::default(),
                |_, _| {},
            );
        }
        draw(ui);
    });
    output.textures_delta.clear();
    output
}

fn key(key: Key, primary: bool, shift: bool) -> Vec<Event> {
    let modifiers = Modifiers {
        command: primary,
        ctrl: primary && !cfg!(target_os = "macos"),
        mac_cmd: primary && cfg!(target_os = "macos"),
        shift,
        ..Default::default()
    };
    vec![
        Event::ModifiersChanged(modifiers),
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        },
        Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        },
    ]
}

#[test]
fn palette_shortcuts_route_edits_and_window_actions_through_root() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 6);
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    let child = Palette::Color.viewport_id();
    let palette = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Color)
        .unwrap();
    palette.location = Location::Window;
    palette.visible = true;
    frame(&ctx, ViewportId::ROOT, vec![], |_| {});

    for (events, layers) in [
        (key(Key::N, true, true), original.layers.len() + 1),
        (key(Key::Z, true, false), original.layers.len()),
        (key(Key::Z, true, true), original.layers.len() + 1),
    ] {
        let before = app.documents.active_session.document.clone();
        frame(&ctx, child, events, |ui| {
            app.capture_palette_shortcuts(ui.ctx());
            // Re-entering a discarded pass must not duplicate the edit.
            app.capture_palette_shortcuts(ui.ctx());
        });
        assert_eq!(app.palette_shortcuts.pending.len(), 1);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        frame(&ctx, ViewportId::ROOT, vec![], |ui| {
            app.process_palette_shortcuts(ui.ctx())
        });
        assert_eq!(app.documents.active_session.document.layers.len(), layers);
        assert!(app.palette_shortcuts.pending.is_empty());
    }
    // A native palette's configured key uses the root context and the real
    // workspace, including a layout reset that a taken placeholder would lose.
    app.keymap
        .assign(
            Command::ResetPaletteLayout,
            None,
            Chord::new(Key::F6, true, false, false),
            true,
        )
        .unwrap();
    frame(&ctx, child, key(Key::F6, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert!(
        app.workspace.panels.iter().all(|p| p.location != Location::Window)
    );
    app.keymap
        .assign(
            Command::ToggleMaximizeWindow,
            None,
            Chord::new(Key::F7, true, false, false),
            true,
        )
        .unwrap();
    frame(&ctx, child, key(Key::F7, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    let output = frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert!(
        output.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&egui::ViewportCommand::Maximized(true))
    );
    assert!(
        !output.viewport_output[&child]
            .commands
            .contains(&egui::ViewportCommand::Maximized(true))
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&original));
}

#[test]
fn palette_shortcuts_preserve_local_input_and_cancel_stale_or_blocked_requests()
{
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 6);
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    let child = Palette::Color.viewport_id();
    frame(&ctx, ViewportId::ROOT, vec![], |_| {});
    // Text fields keep primary selection and backend clipboard events.
    frame(&ctx, child, key(Key::A, true, false), |ui| {
        ui.text_edit_singleline(&mut String::from("12")).request_focus();
        app.capture_palette_shortcuts(ui.ctx());
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    frame(&ctx, child, vec![Event::Cut], |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    // Sliders keep their navigation, while primary commands can reach root.
    ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    frame(&ctx, child, key(Key::ArrowRight, false, true), |ui| {
        ui.add(egui::Slider::new(&mut 12., 1.0..=100.)).request_focus();
        app.capture_palette_shortcuts(ui.ctx());
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    frame(&ctx, child, key(Key::A, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    assert_eq!(app.palette_shortcuts.pending.len(), 1);
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(parfait_core::MaskCoverage::Uniform(255))
    );
    app.undo();

    frame(&ctx, child, key(Key::A, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    app.documents.active_session.key = SessionKey::new().unwrap();
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert!(app.documents.active_session.document.same_edit_state(&original));
    frame(&ctx, child, key(Key::A, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    app.show_help = true;
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    assert!(app.documents.active_session.document.same_edit_state(&original));
    app.show_help = false;
    frame(&ctx, child, key(Key::A, true, false), |ui| {
        egui::Popup::open_id(ui.ctx(), egui::Id::new("palette-key-popup"));
        app.capture_palette_shortcuts(ui.ctx());
        egui::Popup::close_all(ui.ctx());
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    frame(&ctx, child, key(Key::A, true, false), |ui| {
        app.capture_palette_shortcuts(ui.ctx())
    });
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        egui::Popup::open_id(ui.ctx(), egui::Id::new("root-key-popup"));
        app.process_palette_shortcuts(ui.ctx());
        egui::Popup::close_all(ui.ctx());
    });
    assert!(app.palette_shortcuts.pending.is_empty());
    assert!(app.documents.active_session.document.same_edit_state(&original));
    // Host bursts are bounded, and a modal opened by the first command stops
    // the rest rather than editing behind that new dialog.
    for _ in 0..MAX_PENDING + 10 {
        app.dispatch_shortcut(Command::NewDrawing, &ctx, true, None);
    }
    assert_eq!(app.palette_shortcuts.pending.len(), MAX_PENDING);
    app.dispatch_shortcut(Command::NewLayer, &ctx, true, None);
    frame(&ctx, ViewportId::ROOT, vec![], |ui| {
        app.process_palette_shortcuts(ui.ctx())
    });
    assert!(app.confirm_new);
    assert!(app.palette_shortcuts.pending.is_empty());
    assert!(app.documents.active_session.document.same_edit_state(&original));
}

fn tool_frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    child: bool,
    time: f64,
    events: Vec<Event>,
) {
    let palette = Palette::Color.viewport_id();
    let root = ViewportId::ROOT;
    ctx.set_embed_viewports(false);
    let mut input = egui::RawInput {
        viewport_id: if child { palette } else { root },
        time: Some(time),
        events,
        focused: child,
        ..Default::default()
    };
    input.viewports.entry(palette).or_default().parent = Some(root);
    let mut output = ctx.run_ui(input, |ui| {
        if child {
            app.capture_palette_shortcuts(ui.ctx());
            app.capture_palette_shortcuts(ui.ctx());
        } else {
            ui.ctx().show_viewport_deferred(
                palette,
                egui::ViewportBuilder::default(),
                |_, _| {},
            );
            app.process_palette_shortcuts(ui.ctx());
            app.shortcuts(ui.ctx());
            app.update_spring_tool(ui.ctx());
        }
    });
    output.textures_delta.clear();
}

fn tool_event(key: Key, pressed: bool) -> Vec<Event> {
    vec![Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]
}

fn palette_app() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 6);
    app.select_brush_group(crate::brushes::BrushGroup::Ink);
    let panel = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Color)
        .unwrap();
    panel.visible = true;
    panel.location = Location::Window;
    let ctx = egui::Context::default();
    tool_frame(&mut app, &ctx, false, 0., vec![]);
    (dir, app, ctx)
}

#[test]
fn palette_tool_tap_and_hold_follow_source_window_and_its_clock() {
    let (_dir, mut app, ctx) = palette_app();
    let before = app.documents.active_session.document.clone();
    app.options.spring_delay_ms = 400;
    tool_frame(&mut app, &ctx, true, 1., tool_event(Key::E, true));
    assert_eq!(app.palette_shortcuts.pending.len(), 1);
    assert!(!app.brush.erase);
    tool_frame(&mut app, &ctx, false, 1.25, vec![]);
    assert!(app.brush.erase && app.spring_tool.is_some());
    tool_frame(&mut app, &ctx, false, 1.45, vec![]);
    assert!(app.spring_hint(&ctx).unwrap().contains("E"));
    tool_frame(&mut app, &ctx, true, 1.5, tool_event(Key::E, false));
    tool_frame(&mut app, &ctx, false, 1.52, vec![]);
    assert!(!app.brush.erase && app.spring_tool.is_none());
    // The root is busy at key-up. Use release time, not its next update.
    tool_frame(&mut app, &ctx, true, 2., tool_event(Key::E, true));
    tool_frame(&mut app, &ctx, false, 2.03, vec![]);
    tool_frame(&mut app, &ctx, true, 2.1, tool_event(Key::E, false));
    tool_frame(&mut app, &ctx, false, 2.9, vec![]);
    assert!(app.brush.erase && app.spring_tool.is_none());
    tool_frame(&mut app, &ctx, true, 3., key(Key::M, false, false));
    tool_frame(&mut app, &ctx, false, 3.6, vec![]);
    assert_eq!(
        app.active_tool(),
        Some(crate::tools::ToolKind::RectangleSelect)
    );
    assert!(app.spring_tool.is_none());
    app.options.spring_tools = false;
    tool_frame(&mut app, &ctx, true, 4., tool_event(Key::E, true));
    tool_frame(&mut app, &ctx, false, 4.01, vec![]);
    tool_frame(&mut app, &ctx, true, 5., tool_event(Key::E, false));
    tool_frame(&mut app, &ctx, false, 5.1, vec![]);
    assert!(app.brush.erase && app.spring_tool.is_none());
    assert_eq!(app.documents.active_session.document, before);
}

#[test]
fn palette_tool_returns_on_focus_loss_redock_escape_and_tab_change() {
    let (_dir, mut app, ctx) = palette_app();
    tool_frame(&mut app, &ctx, true, 1., tool_event(Key::E, true));
    tool_frame(&mut app, &ctx, false, 1.02, vec![]);
    assert!(app.brush.erase);
    tool_frame(&mut app, &ctx, true, 1.12, vec![Event::WindowFocused(false)]);
    tool_frame(&mut app, &ctx, false, 1.2, vec![]);
    assert!(!app.brush.erase && app.spring_tool.is_none());
    tool_frame(&mut app, &ctx, true, 1.5, vec![Event::WindowFocused(true)]);
    tool_frame(&mut app, &ctx, true, 2., tool_event(Key::E, true));
    tool_frame(&mut app, &ctx, false, 2.04, vec![]);
    assert!(app.brush.erase);
    tool_frame(&mut app, &ctx, true, 2.1, tool_event(Key::Escape, true));
    tool_frame(&mut app, &ctx, false, 2.2, vec![]);
    assert!(!app.brush.erase && app.spring_tool.is_none());
    tool_frame(&mut app, &ctx, true, 2.5, tool_event(Key::E, false));
    tool_frame(&mut app, &ctx, true, 3., tool_event(Key::H, true));
    tool_frame(&mut app, &ctx, false, 3.1, vec![]);
    assert_eq!(app.navigation_tool, 1);
    let index = app
        .workspace
        .panels
        .iter()
        .position(|p| p.palette == Palette::Color)
        .unwrap();
    app.workspace.panels[index].location = Location::Right;
    tool_frame(&mut app, &ctx, false, 3.5, vec![]);
    assert_eq!(app.navigation_tool, 0);
    assert!(app.spring_tool.is_none());
    app.workspace.panels[index].location = Location::Window;
    app.enable_document_tabs().unwrap();
    tool_frame(&mut app, &ctx, true, 4., tool_event(Key::E, true));
    tool_frame(&mut app, &ctx, false, 4.1, vec![]);
    assert!(app.brush.erase);
    app.new_document_tab(parfait_core::Document::new(4, 4)).unwrap();
    assert!(!app.brush.erase && app.spring_tool.is_none());
    tool_frame(&mut app, &ctx, true, 4.6, tool_event(Key::E, false));
    tool_frame(&mut app, &ctx, true, 5., tool_event(Key::I, true));
    app.new_document_tab(parfait_core::Document::new(4, 3)).unwrap();
    tool_frame(&mut app, &ctx, false, 5.2, vec![]);
    assert!(app.spring_tool.is_none());
    assert_eq!(app.navigation_tool, 0);
}
