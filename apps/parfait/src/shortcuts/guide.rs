use super::Command;
use super::search::Query;
use crate::{app::Parfait, menus::menu_label, settings::Gesture, widgets};
use eframe::egui::{self, Key, Modifiers};
mod finder;
mod gestures;
mod quick;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Hit {
    Command(Command),
    Gesture(Gesture),
}
pub(crate) use finder::GuideSearch;

impl Parfait {
    pub(crate) fn shortcut_guide_ui(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let pending = self.guide_search.pending;
        let screen = ctx.content_rect();
        let width = (screen.width() - 50.).clamp(320., 624.);
        let height = (screen.height() - 60.).clamp(180., 610.);
        let search = &mut self.guide_search;
        let mut open = true;
        let mut selected = None;
        let mut quick = None;
        let mut edit_keys = false;
        let mut edit_modifiers = false;
        egui::Window::new(menu_label(Command::ShortcutGuide))
            .open(&mut open)
            .enabled(pending.is_none())
            .default_pos(screen.center() - egui::vec2(width, height) * 0.5)
            .resizable(false)
            .collapsible(false)
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                let row =
                    ui.text_style_height(&egui::TextStyle::Button).max(16.)
                        + 6.;
                let stacked = width < row * 10. + 94.;
                let (reveal, enter) = search.field(ui, &self.keymap);
                let results = &search.results;
                if std::mem::take(&mut search.quick_key) {
                    if let Some(Hit::Command(command)) =
                        search.selected.map(|index| results[index])
                    {
                        if matches!(command, Command::BrushPreset(_)) {
                            selected = Some(Hit::Command(command));
                        } else {
                            quick = Some(command);
                        }
                    }
                } else if enter {
                    selected = search.selected.map(|index| results[index]);
                }
                let body = (height
                    - 3. * row
                    - 55.
                    - if stacked { row + 6. } else { 0. })
                .max(80.);
                let area = egui::ScrollArea::vertical()
                    .id_salt("shortcut_guide_body")
                    .max_height(body)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if reveal && search.selected.is_none() {
                            ui.scroll_to_cursor(Some(egui::Align::Min));
                        }
                        ui.add_space(2.);
                        if results.is_empty() && !search.wheel {
                            ui.weak("일치하는 명령이 없습니다.");
                        }
                        let mut previous = None;
                        let mut wheel = search.wheel;
                        for (index, &hit) in results.iter().enumerate() {
                            let heading = match hit {
                                Hit::Gesture(_) => "캔버스 조작",
                                Hit::Command(cmd) => cmd.category().label(),
                            };
                            if previous != Some(heading) {
                                if previous == Some("캔버스 조작") && wheel
                                {
                                    ui.weak("휠 확대·축소 · 마우스 휠");
                                    wheel = false;
                                }
                                if matches!(hit, Hit::Gesture(_))
                                    && self
                                        .options
                                        .modifier_overrides
                                        .custom(self.tools.category)
                                {
                                    ui.strong(format!(
                                        "캔버스 조작 · {}",
                                        self.tools.category.label()
                                    ));
                                } else {
                                    ui.strong(heading);
                                }
                                previous = Some(heading);
                            }
                            let focused = search.selected == Some(index);
                            let response = ui
                                .push_id(hit, |ui| match hit {
                                    Hit::Gesture(gesture) => gestures::row(
                                        ui,
                                        gesture,
                                        self.options.gesture(
                                            self.tools.category,
                                            gesture,
                                        ),
                                        focused,
                                    ),
                                    Hit::Command(command) => {
                                        let (response, requested) = quick::row(
                                            ui,
                                            command,
                                            &self.keymap,
                                            focused,
                                            row,
                                            &self.options.quick,
                                        );
                                        if requested {
                                            quick = Some(command);
                                        }
                                        response.on_hover_text(
                                            self.options
                                                .tool_hint(
                                                    &self.keymap,
                                                    self.tools.category,
                                                    command,
                                                )
                                                .as_ref(),
                                        )
                                    }
                                })
                                .inner;
                            if focused && reveal {
                                response.scroll_to_me_animation(
                                    if index == 0 {
                                        Some(egui::Align::Center)
                                    } else {
                                        None
                                    },
                                    egui::style::ScrollAnimation::none(),
                                );
                            }
                            if response.clicked() {
                                selected = Some(hit);
                            }
                        }
                        if wheel {
                            ui.weak("휠 확대·축소 · 마우스 휠");
                        }
                    });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("guide_body"),
                        (area.inner_rect, area.content_size),
                    )
                });
                let _ = area;
                ui.separator();
                let actions = if stacked {
                    (width - 6.) / 2.
                } else {
                    (5. * row).min((width - 92.) * 0.5)
                };
                let mut editors = |ui: &mut egui::Ui| {
                    ui.spacing_mut().interact_size.y = row.max(24.);
                    edit_keys = widgets::action_button(
                        ui,
                        menu_label(Command::ShortcutSettings),
                        actions,
                    )
                    .clicked();
                    edit_modifiers = widgets::action_button(
                        ui,
                        menu_label(Command::EditModifierSettings),
                        actions,
                    )
                    .clicked();
                };
                if stacked {
                    widgets::action_row(ui, &mut editors);
                }
                widgets::action_row(ui, |ui| {
                    ui.spacing_mut().interact_size.y = row.max(24.);
                    if widgets::action_button(ui, "닫기", 72.)
                        .on_hover_text("Esc")
                        .clicked()
                    {
                        self.show_help = false;
                    }
                    if !stacked {
                        editors(ui);
                    }
                });
            });
        if let Some(command) = pending {
            self.quick_registration(ctx, command);
            return;
        }
        self.show_help &= open;
        if let Some(command) =
            quick.filter(|c| !matches!(c, Command::BrushPreset(_)))
        {
            self.guide_search.pending = Some(command);
            ctx.memory_mut(|m| m.stop_text_input());
            ctx.request_repaint();
        } else if edit_modifiers || matches!(selected, Some(Hit::Gesture(_))) {
            self.show_help = false;
            self.execute_command(Command::EditModifierSettings, ctx);
            if let (Some(Hit::Gesture(gesture)), Some(dialog)) =
                (selected, self.settings.dialog.as_mut())
            {
                if self.options.modifier_overrides.custom(self.tools.category) {
                    dialog.modifier_scope = Some(self.tools.category);
                }
                dialog.reveal_gesture = Some(gesture);
            }
        } else if edit_keys || selected.is_some() {
            self.open_shortcut_settings();
            if let (Some(Hit::Command(command)), Some(editor)) =
                (selected, self.shortcut_editor.as_mut())
            {
                editor.selected = command;
                editor.slot = Query::new(&self.guide_search.query)
                    .slot(command, &self.keymap)
                    .unwrap_or(0);
                editor.query = self.keymap.label(command).to_owned();
            }
        }
    }
}

fn command_row(
    ui: &mut egui::Ui,
    label: &str,
    keys: &str,
    selected: bool,
    height: f32,
    width: f32,
) -> egui::Response {
    let keys = if keys.is_empty() { "미지정" } else { keys };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(
                s.to_owned(),
                font.clone(),
                ui.visuals().text_color(),
            )
            .size()
            .x
    };
    let button = if keys.contains(" / ")
        || measure(label) + measure(keys) + 40. > width
    {
        egui::Button::selectable(
            selected,
            format!("{label}\n{}", keys.replace(" / ", "\n")),
        )
        .wrap()
    } else {
        egui::Button::selectable(selected, label).shortcut_text(keys)
    };
    ui.add(button.min_size(egui::vec2(width, height)))
}

#[cfg(test)]
mod tests;
