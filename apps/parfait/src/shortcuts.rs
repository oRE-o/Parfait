use crate::app::Parfait;
use eframe::egui::{self, Key};
mod commands;
mod editor;
mod guide;
mod input;
mod keymap;
mod palette;
mod search;
mod spring;
pub use commands::{Category, Command};
pub use editor::ShortcutEditor;
pub(crate) use guide::GuideSearch;
pub use keymap::{Chord, Keymap};
pub(crate) use palette::PaletteShortcuts;
pub(crate) use search::Query as CommandQuery;
pub(crate) use spring::SpringTool;
impl Parfait {
    pub fn shortcuts(&mut self, ctx: &egui::Context) {
        self.update_spring_tool(ctx);
        self.handle_shortcuts(ctx, false);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, deferred: bool) {
        if crate::file_dialog::input_blocked(ctx) {
            crate::file_dialog::clear_input(ctx);
            return;
        }
        // An error suspends even the guide/Esc and in-progress selection keys.
        if self.error.is_some() || self.settings.reordering_bar() {
            return;
        }
        if self
            .shortcut_editor
            .as_ref()
            .is_some_and(ShortcutEditor::is_capturing)
        {
            return;
        }
        if ctx.text_edit_focused() {
            input::strip_paired_keys(ctx);
        }
        self.polyline_selection_keys(ctx);
        self.dispatch_inputs(ctx, deferred);
        // No later widget should replay the bridge's raw clipboard alias,
        // including a text field which first receives focus in this frame.
        input::strip_paired_keys(ctx);
    }

    fn dispatch_inputs(&mut self, ctx: &egui::Context, deferred: bool) {
        if self.shortcut_editor.is_some() {
            return;
        }
        if self.show_help || self.show_licenses || self.show_display_settings {
            if self.show_help && self.guide_search.handle_input(ctx) {
                return;
            }
            let typing = ctx.text_edit_focused();
            if ctx.input(|input| input.key_pressed(Key::Escape)) {
                self.show_help = false;
                self.show_licenses = false;
                self.show_display_settings = false;
            } else if self.show_help
                && ctx.input(|input| {
                    input.events.iter().any(|event| {
                        if let egui::Event::Key {
                            key,
                            pressed: true,
                            repeat: false,
                            modifiers,
                            ..
                        } = event
                        {
                            (!typing || *key == Key::F1)
                                && self.keymap.resolve(
                                    Chord::from_event(*key, *modifiers),
                                    None,
                                ) == Some(Command::ShortcutGuide)
                        } else {
                            false
                        }
                    })
                })
            {
                self.show_help = false;
            }
            return;
        }
        if self.dialog_open()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || ctx.text_edit_focused()
            || egui::Popup::is_any_open(ctx)
            || (!self.documents.is_empty()
                && (self.documents.active_session.editing.stroke.is_some()
                    || self
                        .documents
                        .active_session
                        .layer_ui
                        .list
                        .owns_pointer()))
        {
            return;
        }
        // Sliders and buttons also hold keyboard focus. Keep their navigation
        // keys local, while primary-modifier commands (Save, Undo, etc.) remain
        // available after adjusting a palette control.
        let widget_focused = ctx.egui_wants_keyboard_input();
        // Preserve event order and collapse the bridge's semantic/raw pair.
        let inputs = ctx.input(|state| input::ordered(&state.events));
        let picker_generation = crate::file_dialog::generation(ctx);
        for event in inputs {
            use input::{Clipboard, ShortcutInput};
            let (press, clipboard) = match event {
                ShortcutInput::Key(key) => {
                    (Some(key), key.empty_paste().then_some(Clipboard::Paste))
                }
                ShortcutInput::Clipboard(clipboard, key) => {
                    input::consume_clipboard(ctx, clipboard);
                    (key, Some(clipboard))
                }
            };
            if press.is_some_and(|key| key.widget_owned(widget_focused)) {
                continue;
            }
            let command = press
                .and_then(|key| {
                    self.keymap.resolve(
                        Chord::from_event(key.key, key.modifiers),
                        self.active_tool_command(),
                    )
                })
                .or_else(|| {
                    clipboard.and_then(|clipboard| {
                        self.keymap
                            .resolve(
                                Chord::new(
                                    clipboard.canonical_key(),
                                    true,
                                    false,
                                    false,
                                ),
                                self.active_tool_command(),
                            )
                            .or_else(|| {
                                (clipboard == Clipboard::Paste)
                                    .then_some(Command::EditPaste)
                            })
                    })
                });
            if let Some(command) = command
                && (!press.is_some_and(|key| key.repeat)
                    || command.repeatable())
            {
                if let Some(input::Press { key, modifiers, .. }) = press {
                    // A handled shortcut must not also navigate/focus later UI.
                    // In particular, the first Tab must not focus a button and
                    // prevent the next Tab from restoring hidden palettes.
                    ctx.input_mut(|input| input.consume_key(modifiers, key));
                    if matches!(
                        key,
                        Key::Tab
                            | Key::ArrowLeft
                            | Key::ArrowRight
                            | Key::ArrowUp
                            | Key::ArrowDown
                    ) {
                        // egui chooses navigation direction at frame start,
                        // before this key can be consumed by application code.
                        ctx.memory_mut(|memory| {
                            memory.move_focus(egui::FocusDirection::None)
                        });
                    }
                }
                if !deferred
                    && command.is_tool()
                    && let Some(press) = press
                {
                    self.tool_shortcut(command, press.key, ctx);
                } else {
                    self.dispatch_shortcut(command, ctx, deferred);
                }
            }
            if self.dialog_open()
                || crate::file_dialog::generation(ctx) != picker_generation
            {
                break;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_commands_work_after_slider_focus_without_stealing_local_keys() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(8, 8);
        let artwork = app.documents.active_session.document.layers.clone();
        let ctx = egui::Context::default();
        let mut value = 12.;
        let mut frame = |app: &mut Parfait, key, modifiers: egui::Modifiers| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events: vec![
                        egui::Event::ModifiersChanged(modifiers),
                        egui::Event::Key {
                            key,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers,
                        },
                    ],
                    ..Default::default()
                },
                |ui| {
                    ui.add(egui::Slider::new(&mut value, 1.0..=100.0))
                        .request_focus();
                    assert!(ctx.egui_wants_keyboard_input());
                    assert!(!ctx.text_edit_focused());
                    app.shortcuts(ui.ctx());
                },
            );
            output.textures_delta.clear();
        };
        let primary = egui::Modifiers {
            command: true,
            ctrl: !cfg!(target_os = "macos"),
            mac_cmd: cfg!(target_os = "macos"),
            ..Default::default()
        };
        frame(&mut app, Key::A, primary);
        assert_eq!(
            app.documents.active_session.document.selection,
            Some(parfait_core::MaskCoverage::Uniform(255))
        );
        frame(&mut app, Key::D, primary);
        assert!(app.documents.active_session.document.selection.is_none());
        assert_eq!(app.documents.active_session.document.layers, artwork);

        // The slider keeps Shift+arrows, Delete and bare tool letters.
        for (key, modifiers) in [
            (
                Key::ArrowRight,
                egui::Modifiers { shift: true, ..Default::default() },
            ),
            (Key::Delete, Default::default()),
            (Key::E, Default::default()),
        ] {
            frame(&mut app, key, modifiers);
        }
        assert_eq!(app.documents.active_session.view.angle, 0.);
        assert!(!app.brush.erase);
        assert_eq!(app.documents.active_session.document.layers, artwork);
        frame(&mut app, Key::N, primary);
        assert!(app.confirm_new);
    }

    #[test]
    fn popup_owns_primary_commands_until_it_closes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(8, 8);
        let ctx = egui::Context::default();
        let primary = egui::Modifiers {
            command: true,
            ctrl: !cfg!(target_os = "macos"),
            mac_cmd: cfg!(target_os = "macos"),
            ..Default::default()
        };
        egui::Popup::open_id(&ctx, egui::Id::new("shortcut-test-popup"));
        key_frame(&mut app, &ctx, Key::A, primary, false, false);
        assert!(app.documents.active_session.document.selection.is_none());
        egui::Popup::close_all(&ctx);
        assert!(!egui::Popup::is_any_open(&ctx));
        // Release the blocked key before pressing it again: egui otherwise
        // correctly treats the second key-down as a held-key repeat.
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: primary,
                }],
                ..Default::default()
            },
            |_| {},
        );
        output.textures_delta.clear();
        key_frame(&mut app, &ctx, Key::A, primary, false, false);
        assert_eq!(
            app.documents.active_session.document.selection,
            Some(parfait_core::MaskCoverage::Uniform(255))
        );
    }

    #[test]
    fn selection_keys_respect_text_focus_and_preserve_artwork() {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(8, 8);
        let original = app.documents.active_session.document.layers.clone();
        let context = egui::Context::default();
        let primary = egui::Modifiers {
            ctrl: !cfg!(target_os = "macos"),
            mac_cmd: cfg!(target_os = "macos"),
            command: true,
            ..Default::default()
        };
        key_frame(&mut app, &context, Key::A, primary, false, false);
        assert_eq!(
            app.documents.active_session.document.selection,
            Some(parfait_core::MaskCoverage::Uniform(255))
        );
        key_frame(&mut app, &context, Key::D, primary, false, false);
        assert!(app.documents.active_session.document.selection.is_none());
        app.documents
            .active_session
            .document
            .set_selection(Some(parfait_core::MaskCoverage::Uniform(64)));
        key_frame(
            &mut app,
            &context,
            Key::I,
            egui::Modifiers { shift: true, ..primary },
            false,
            false,
        );
        assert_eq!(
            app.documents.active_session.document.selection,
            Some(parfait_core::MaskCoverage::Uniform(191))
        );
        key_frame(&mut app, &context, Key::D, primary, false, true);
        assert!(context.egui_wants_keyboard_input());
        assert_eq!(
            app.documents.active_session.document.selection,
            Some(parfait_core::MaskCoverage::Uniform(191))
        );
        assert_eq!(app.documents.active_session.document.layers, original);
    }

    fn key_frame(
        app: &mut Parfait,
        ctx: &egui::Context,
        key: Key,
        modifiers: egui::Modifiers,
        repeat: bool,
        focus: bool,
    ) {
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat,
                        modifiers,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                if focus {
                    ui.text_edit_singleline(&mut String::new()).request_focus();
                }
                app.shortcuts(ui.ctx());
            },
        );
        output.textures_delta.clear();
    }

    #[test]
    fn view_shortcuts_respect_repeat_text_stroke_and_modal_ownership() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        let shift = egui::Modifiers { shift: true, ..Default::default() };
        let control = egui::Modifiers {
            ctrl: !cfg!(target_os = "macos"),
            mac_cmd: cfg!(target_os = "macos"),
            command: true,
            ..Default::default()
        };
        key_frame(&mut app, &ctx, Key::H, shift, false, false);
        assert!(app.documents.active_session.view.flip_horizontal);
        assert_eq!(app.navigation_tool, 0);
        key_frame(&mut app, &ctx, Key::H, shift, true, false);
        assert!(app.documents.active_session.view.flip_horizontal);
        key_frame(&mut app, &ctx, Key::V, shift, false, false);
        assert!(app.documents.active_session.view.flip_vertical);
        app.display.rotation_step = 15.;
        key_frame(&mut app, &ctx, Key::ArrowRight, shift, false, false);
        assert!(
            (app.documents.active_session.view.angle.to_degrees() - 15.).abs()
                < 0.001
        );
        key_frame(&mut app, &ctx, Key::R, control, false, false);
        assert!(!app.display.rulers);
        key_frame(&mut app, &ctx, Key::R, control, true, false);
        assert!(!app.display.rulers);
        key_frame(
            &mut app,
            &ctx,
            Key::G,
            egui::Modifiers { shift: true, ..control },
            false,
            false,
        );
        assert!(app.display.pixel_grid);
        key_frame(&mut app, &ctx, Key::K, control, false, false);
        assert!(app.show_display_settings);
        key_frame(&mut app, &ctx, Key::H, shift, false, false);
        assert!(app.documents.active_session.view.flip_horizontal);
        key_frame(
            &mut app,
            &ctx,
            Key::Escape,
            Default::default(),
            false,
            false,
        );
        assert!(!app.show_display_settings);
        for modal in 0..4 {
            app.show_help = modal == 0;
            app.show_licenses = modal == 1;
            app.confirm_new = modal == 2;
            app.error = (modal == 3).then(|| "test error".into());
            key_frame(&mut app, &ctx, Key::V, shift, false, false);
            assert!(app.documents.active_session.view.flip_vertical);
        }
        app.error = None;
        app.show_help = false;
        app.show_licenses = false;
        app.confirm_new = false;
        app.documents.active_session.editing.stroke =
            Some(parfait_core::Stroke::begin(
                &mut app.documents.active_session.document,
                app.brush.clone(),
                parfait_core::Point { x: 12., y: 12., pressure: 1. },
            ));
        key_frame(&mut app, &ctx, Key::H, shift, false, false);
        assert!(app.documents.active_session.view.flip_horizontal);
        app.documents.active_session.editing.stroke = None;
        key_frame(&mut app, &ctx, Key::H, shift, false, true);
        assert!(app.documents.active_session.view.flip_horizontal);
        assert!(ctx.egui_wants_keyboard_input());
    }
    #[test]
    fn unused_control_combinations_fall_through_and_registered_ones_win() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut Parfait, key, shift| {
            let modifiers = egui::Modifiers {
                ctrl: !cfg!(target_os = "macos"),
                mac_cmd: cfg!(target_os = "macos"),
                command: true,
                shift,
                ..Default::default()
            };
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events: vec![
                        egui::Event::ModifiersChanged(modifiers),
                        egui::Event::Key {
                            key,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers,
                        },
                    ],
                    ..Default::default()
                },
                |ui| app.shortcuts(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, Key::E, false);
        assert!(app.brush.erase);
        frame(&mut app, Key::B, false);
        assert!(!app.brush.erase);
        let size = app.brush.size;
        frame(&mut app, Key::CloseBracket, false);
        assert!((app.brush.size - size * 1.2).abs() < 1e-5);
        frame(&mut app, Key::Tab, false);
        assert!(
            !app.hide_panels,
            "Modified Tab must not fall through to the plain palette toggle"
        );
        let layers = app.documents.active_session.document.layers.len();
        frame(&mut app, Key::N, true);
        assert_eq!(
            app.documents.active_session.document.layers.len(),
            layers + 1
        );
        frame(&mut app, Key::Z, false);
        assert_eq!(app.documents.active_session.document.layers.len(), layers);
    }
}
