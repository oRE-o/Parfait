//! Shared keyboard and IME ownership for settings search fields.
use eframe::egui::{self, Event, ImeEvent, Key, Modifiers};

#[derive(Default)]
pub(crate) struct SearchInput {
    pub(crate) composing: bool,
}

#[derive(Default)]
pub(crate) struct Navigation {
    pub(crate) find: bool,
    pub(crate) direction: isize,
    pub(crate) enter: bool,
}

impl SearchInput {
    pub(crate) fn read(
        &mut self,
        ui: &egui::Ui,
        id: egui::Id,
        text: &mut String,
        find_here: bool,
    ) -> Navigation {
        if egui::Popup::is_any_open(ui.ctx()) {
            return Navigation::default();
        }
        self.read_focused(ui, id, text, find_here, true)
    }

    /// A finder inside its own popup owns arrow keys but lets Escape close it.
    pub(crate) fn read_popup(
        &mut self,
        ui: &egui::Ui,
        id: egui::Id,
        text: &mut String,
    ) -> Navigation {
        self.read_focused(ui, id, text, false, false)
    }

    fn read_focused(
        &mut self,
        ui: &egui::Ui,
        id: egui::Id,
        text: &mut String,
        find_here: bool,
        clear_on_escape: bool,
    ) -> Navigation {
        let mut nav = Navigation::default();
        // Escape can clear focus at the start of the frame. Never borrow
        // input from another field that has since acquired focus.
        let focused = ui.memory(|m| {
            m.has_focus(id)
                || (m.focused().is_none() && m.had_focus_last_frame(id))
        });
        if !focused {
            self.composing = false;
        }
        if !ui.is_enabled() {
            return nav;
        }
        let mut ime = self.composing;
        let mut restore = false;
        ui.input_mut(|input| {
            if focused {
                for event in &input.events {
                    match event {
                        Event::Ime(ImeEvent::Preedit { text, .. }) => {
                            ime = true;
                            self.composing = !text.is_empty();
                        }
                        Event::Ime(ImeEvent::Commit(_)) => {
                            ime = true;
                            self.composing = false;
                        }
                        _ => {}
                    }
                }
            }
            if find_here
                && !ime
                && input.consume_key(Modifiers::COMMAND, Key::F)
            {
                nav.find = true;
            }
            if !focused {
                return;
            }
            input.events.retain(|event| {
                let Event::Key {
                    key, pressed: true, modifiers, repeat, ..
                } = event
                else {
                    return true;
                };
                if ime
                    && matches!(
                        key,
                        Key::ArrowLeft
                            | Key::ArrowRight
                            | Key::ArrowUp
                            | Key::ArrowDown
                            | Key::Enter
                            | Key::Escape
                    )
                {
                    restore = true;
                    return false;
                }
                if !modifiers.is_none() {
                    return true;
                }
                match key {
                    Key::Escape if clear_on_escape && !text.is_empty() => {
                        text.clear();
                        restore = true;
                    }
                    Key::ArrowUp => nav.direction -= 1,
                    Key::ArrowDown => nav.direction += 1,
                    Key::Enter => nav.enter |= !repeat,
                    _ => return true,
                }
                false
            });
        });
        if restore || nav.direction != 0 {
            ui.memory_mut(|m| {
                m.move_focus(egui::FocusDirection::None);
                m.request_focus(id);
            });
        }
        nav
    }
}

pub(crate) fn select_all(field: &egui::Response, text: &str) {
    field.request_focus();
    if let Some(mut state) = egui::TextEdit::load_state(&field.ctx, field.id) {
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(text.chars().count()),
        )));
        state.store(&field.ctx, field.id);
    }
}
