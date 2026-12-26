use super::{Category, Command};
use crate::{app::Parfait, menus::menu_label, widgets};
use eframe::egui;

impl Parfait {
    pub(crate) fn shortcut_guide_ui(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 50.).clamp(320., 520.);
        let height = (screen.height() - 60.).clamp(180., 610.);
        let mut open = true;
        let mut selected = None;
        let mut edit_keys = false;
        let mut edit_modifiers = false;
        egui::Window::new(menu_label(Command::ShortcutGuide))
            .open(&mut open)
            .default_pos(screen.center() - egui::vec2(width, height) * 0.5)
            .resizable(false)
            .collapsible(false)
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                let row =
                    ui.text_style_height(&egui::TextStyle::Button).max(16.)
                        + 6.;
                let body = (height - 2. * row - 42.).max(80.);
                egui::ScrollArea::vertical()
                    .id_salt("shortcut_guide_body")
                    .max_height(body)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.strong("캔버스 조작");
                        egui::Grid::new("applied_gestures")
                            .spacing([18., 4.])
                            .show(ui, |ui| {
                                for (name, keys, enabled) in
                                    self.options.gesture_rows()
                                {
                                    ui.label(name);
                                    ui.add_enabled(
                                        *enabled,
                                        egui::Label::new(keys),
                                    );
                                    if !*enabled {
                                        ui.weak("끔");
                                    }
                                    ui.end_row();
                                }
                                ui.label("포인터 위치에서 확대·축소");
                                ui.label("마우스 휠");
                                ui.end_row();
                            });
                        ui.separator();
                        ui.weak(
                            "명령을 선택하면 해당 단축키를 변경할 수 있습니다.",
                        );
                        for &category in Category::ALL {
                            let mut first = true;
                            for &command in Command::ALL {
                                let keys = self.keymap.hint(command);
                                if keys.is_empty()
                                    || command.category() != category
                                {
                                    continue;
                                }
                                if first {
                                    ui.add_space(5.);
                                    ui.strong(category.label());
                                    first = false;
                                }
                                let response = ui
                                    .push_id(command, |ui| {
                                        ui.add_sized(
                                            [ui.available_width(), row],
                                            egui::Button::selectable(
                                                false,
                                                menu_label(command),
                                            )
                                            .shortcut_text(keys)
                                            .truncate(),
                                        )
                                    })
                                    .inner;
                                if response
                                    .on_hover_text(self.keymap.tooltip(command))
                                    .clicked()
                                {
                                    selected = Some(command);
                                }
                            }
                        }
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    if widgets::action_button(ui, "닫기", 72.)
                        .on_hover_text("Esc")
                        .clicked()
                    {
                        self.show_help = false;
                    }
                    edit_keys = widgets::action_button(
                        ui,
                        menu_label(Command::ShortcutSettings),
                        116.,
                    )
                    .clicked();
                    edit_modifiers = widgets::action_button(
                        ui,
                        menu_label(Command::EditModifierSettings),
                        116.,
                    )
                    .clicked();
                });
            });
        self.show_help &= open;
        if edit_modifiers {
            self.show_help = false;
            self.execute_command(Command::EditModifierSettings, ctx);
        } else if edit_keys || selected.is_some() {
            self.open_shortcut_settings();
            if let (Some(command), Some(editor)) =
                (selected, self.shortcut_editor.as_mut())
            {
                editor.selected = command;
                editor.query = menu_label(command).to_owned();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::Chord;
    use egui::{Event, Key, Pos2, Rect};

    fn frame(
        app: &mut Parfait,
        ctx: &egui::Context,
        events: Vec<Event>,
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                app.shortcuts(ui.ctx());
                app.settings_ui(ui.ctx());
                app.shortcut_settings_ui(ui.ctx());
                app.shortcut_guide_ui(ui.ctx());
            },
        );
        output.textures_delta.clear();
        output
    }

    fn find_text(output: &egui::FullOutput, text: &str) -> Option<Pos2> {
        fn point(shape: &egui::Shape, text: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(s) if s.galley.text() == text => {
                    Some(s.pos + s.galley.size() * 0.5)
                }
                egui::Shape::Vec(shapes) => {
                    shapes.iter().find_map(|s| point(s, text))
                }
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| {
            point(&s.shape, text).filter(|p| s.clip_rect.contains(*p))
        })
    }

    fn click(app: &mut Parfait, ctx: &egui::Context, text: &str) {
        for _ in 0..2 {
            frame(app, ctx, vec![]);
        }
        let output = frame(app, ctx, vec![]);
        let pos = find_text(&output, text)
            .unwrap_or_else(|| panic!("not visible: {text}"));
        assert!(ctx.content_rect().contains(pos));
        frame(app, ctx, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                ctx,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                }],
            );
        }
    }

    #[test]
    fn applied_keys_and_gestures_lead_to_separate_cancellable_drafts() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.alt_picker = false;
        app.options.space_pan = false;
        app.options.autosave_delay_ms = 900;
        let before = app.options.clone();
        assert!(!app.options.gesture_hint().contains("색 추출"));
        assert!(!app.command_tooltip(Command::ToolPicker).contains("클릭"));
        assert!(!app.command_tooltip(Command::ToolHand).contains("드래그"));
        app.keymap
            .assign(
                Command::NewDrawing,
                Some(Chord::new(Key::N, true, false, false)),
                Chord::new(Key::F6, false, false, false),
                false,
            )
            .unwrap();
        app.execute_command(Command::ShortcutGuide, &ctx);
        for _ in 0..2 {
            frame(&mut app, &ctx, vec![]);
        }
        let output = frame(&mut app, &ctx, vec![]);
        for label in [
            "끔",
            if cfg!(target_os = "macos") {
                "Option + 클릭"
            } else {
                "Alt + 클릭"
            },
            "F6",
            "닫기",
        ] {
            assert!(find_text(&output, label).is_some(), "{label}");
        }
        click(&mut app, &ctx, "F6");
        assert!(!app.show_help);
        frame(&mut app, &ctx, vec![]);
        let editor = app.shortcut_editor.as_ref().unwrap();
        assert_eq!(editor.selected, Command::NewDrawing);
        assert_eq!(editor.query, menu_label(Command::NewDrawing));
        click(&mut app, &ctx, "취소");
        assert!(app.shortcut_editor.is_none());
        for accept in [false, true] {
            app.execute_command(Command::ShortcutGuide, &ctx);
            click(&mut app, &ctx, menu_label(Command::EditModifierSettings));
            assert!(!app.show_help && app.settings.dialog.is_some());
            click(&mut app, &ctx, "보조키만 기본값으로");
            assert_eq!(app.options, before);
            click(&mut app, &ctx, if accept { "확인" } else { "취소" });
            assert!(app.settings.dialog.is_none());
            assert_eq!(app.options.alt_picker, accept);
            assert_eq!(app.options.space_pan, accept);
            assert_eq!(app.options.autosave_delay_ms, 900);
            assert_eq!(app.keymap.hint(Command::NewDrawing), "F6");
        }
        assert!(app.command_tooltip(Command::ToolPicker).contains("클릭"));
    }
}
