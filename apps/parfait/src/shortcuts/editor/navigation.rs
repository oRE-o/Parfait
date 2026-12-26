use super::*;
use crate::shortcuts::search::Query;

#[derive(Default)]
pub(super) struct Navigation {
    rows: isize,
    slots: isize,
    focus_row: bool,
    action: Option<Action>,
}

enum Action {
    Edit,
    Add,
    Remove,
    First,
    Last,
}

pub(super) fn search_id() -> egui::Id {
    egui::Id::new("shortcut_search")
}

impl ShortcutEditor {
    // Read before the text field or an egui button can handle Enter. Leave
    // text selection, caret movement and deletion to the search field.
    pub(super) fn navigation(
        &self,
        ctx: &egui::Context,
        ime: bool,
    ) -> Navigation {
        let mut nav = Navigation::default();
        if egui::Popup::is_any_open(ctx) {
            return nav;
        }
        let focused = ctx.memory(|m| m.focused());
        let search = focused == Some(search_id());
        let row = self.row_id.is_some() && self.row_id == focused;
        if !search && !row && !ime {
            return nav;
        }
        let mut used = false;
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                if ime {
                    if !matches!(
                        key,
                        Key::Enter
                            | Key::Escape
                            | Key::ArrowUp
                            | Key::ArrowDown
                    ) {
                        return true;
                    }
                } else {
                    match key {
                        Key::ArrowUp if modifiers.is_none() => nav.rows -= 1,
                        Key::ArrowDown if modifiers.is_none() => nav.rows += 1,
                        Key::ArrowLeft if row && modifiers.is_none() => {
                            nav.slots -= 1
                        }
                        Key::ArrowRight if row && modifiers.is_none() => {
                            nav.slots += 1
                        }
                        Key::Home if row && modifiers.is_none() => {
                            nav.action = Some(Action::First)
                        }
                        Key::End if row && modifiers.is_none() => {
                            nav.action = Some(Action::Last)
                        }
                        Key::Tab
                            if search
                                && self.row_id.is_some()
                                && modifiers.is_none() =>
                        {
                            nav.focus_row = true
                        }
                        Key::Enter if modifiers.shift_only() => {
                            if !repeat {
                                nav.action = Some(Action::Add);
                            }
                        }
                        Key::Enter if modifiers.is_none() => {
                            if !repeat {
                                nav.action = Some(Action::Edit);
                            }
                        }
                        Key::Delete | Key::Backspace
                            if row && modifiers.is_none() =>
                        {
                            if !repeat {
                                nav.action = Some(Action::Remove);
                            }
                        }
                        _ => return true,
                    }
                    nav.focus_row |= row;
                }
                used = true;
                false
            })
        });
        if used {
            ctx.memory_mut(|m| {
                m.move_focus(egui::FocusDirection::None);
                if ime && !search {
                    m.request_focus(search_id());
                }
            });
        }
        nav
    }

    pub(super) fn remove_slot(&mut self, chord: Chord) {
        let previous = self.snapshot();
        self.draft.remove(self.selected, chord);
        self.remember(previous);
        self.slot = self
            .slot
            .min(self.draft.chords(self.selected).count().saturating_sub(1));
        self.message = None;
    }

    // Return whether the active row must be scrolled into view.
    pub(super) fn navigate(
        &mut self,
        commands: &[Command],
        nav: Navigation,
        changed: bool,
    ) -> bool {
        if commands.is_empty() {
            self.focus_search |= self.focus_row;
            self.row_id = None;
            self.focus_row = false;
            return false;
        }
        let previous = commands.iter().position(|&c| c == self.selected);
        let last = commands.len() - 1;
        let index = match nav.action {
            Some(Action::First) => 0,
            Some(Action::Last) => last,
            _ => {
                previous.unwrap_or(0).saturating_add_signed(nav.rows).min(last)
            }
        };
        if previous != Some(index) {
            self.selected = commands[index];
            self.slot = 0;
            self.message = None;
        }
        if (changed || previous != Some(index))
            && let Some(slot) =
                Query::new(&self.query).slot(self.selected, &self.draft)
        {
            self.slot = slot;
        }
        let count = self.draft.chords(self.selected).count();
        self.slot = self
            .slot
            .saturating_add_signed(nav.slots)
            .min(count.saturating_sub(1));
        self.focus_row |= nav.focus_row;
        let chord = self.draft.chords(self.selected).nth(self.slot);
        match nav.action {
            Some(Action::Edit) => {
                self.focus_row = true;
                self.begin_capture(chord);
            }
            Some(Action::Add) if count < 4 => {
                self.focus_row = true;
                self.begin_capture(None);
            }
            Some(Action::Add) => {
                self.message = Some(
                    "단축키는 명령당 최대 4개까지 지정할 수 있습니다.".into(),
                )
            }
            Some(Action::Remove) => {
                if let Some(key) = chord {
                    self.remove_slot(key);
                }
            }
            _ => {}
        }
        changed || previous != Some(index) || self.focus_row
    }
}
