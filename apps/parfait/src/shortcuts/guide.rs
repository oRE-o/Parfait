use super::Command;
use super::search::Query;
use crate::{app::Parfait, menus::menu_label, widgets};
use eframe::egui::{self, Key, Modifiers};
mod finder;
pub(crate) use finder::GuideSearch;

impl Parfait {
    pub(crate) fn shortcut_guide_ui(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let screen = ctx.content_rect();
        let width = (screen.width() - 50.).clamp(320., 624.);
        let height = (screen.height() - 60.).clamp(180., 610.);
        let search = &mut self.guide_search;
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
                let actions = (5. * row).clamp(116., (width - 92.) * 0.5);
                let (browsing, reveal, enter) = search.field(ui, &self.keymap);
                let results = &search.results;
                if enter {
                    selected = search.selected.map(|index| results[index]);
                }
                let body = (height - 3. * row - 55.).max(80.);
                egui::ScrollArea::vertical()
                    .id_salt("shortcut_guide_body")
                    .max_height(body)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if browsing {
                            if reveal && search.selected.is_none() {
                                ui.scroll_to_cursor(Some(egui::Align::Min));
                            }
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
                                    ui.label("휠 확대·축소");
                                    ui.label("마우스 휠");
                                    ui.end_row();
                                });
                            ui.separator();
                        } else if results.is_empty() {
                            ui.weak("일치하는 명령이 없습니다.");
                        }
                        let mut previous = None;
                        for (index, &command) in results.iter().enumerate() {
                            if previous != Some(command.category()) {
                                ui.add_space(4.);
                                ui.strong(command.category().label());
                                previous = Some(command.category());
                            }
                            let focused = search.selected == Some(index);
                            let response = ui
                                .push_id(command, |ui| {
                                    command_row(
                                        ui,
                                        command,
                                        self.keymap.hint(command),
                                        focused,
                                        row,
                                    )
                                })
                                .inner;
                            if focused && reveal {
                                response.scroll_to_me(if index == 0 {
                                    Some(egui::Align::Center)
                                } else {
                                    None
                                });
                            }
                            if response
                                .on_hover_text(self.keymap.tooltip(command))
                                .clicked()
                            {
                                selected = Some(command);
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
                        actions,
                    )
                    .clicked();
                    edit_modifiers = widgets::action_button(
                        ui,
                        menu_label(Command::EditModifierSettings),
                        actions,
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
                editor.slot = Query::new(&self.guide_search.query)
                    .slot(command, &self.keymap)
                    .unwrap_or(0);
                editor.query = menu_label(command).to_owned();
            }
        }
    }
}

fn command_row(
    ui: &mut egui::Ui,
    command: Command,
    keys: &str,
    selected: bool,
    height: f32,
) -> egui::Response {
    let label = menu_label(command);
    let keys = if keys.is_empty() { "미지정" } else { keys };
    let width = ui.available_width();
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
