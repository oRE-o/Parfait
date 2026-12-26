use super::*;
use crate::{settings::gesture_search, shortcuts::Keymap};

#[derive(Default)]
pub(crate) struct GuideSearch {
    pub(super) query: String,
    pub(super) selected: Option<usize>,
    pub(super) results: Vec<Hit>,
    pub(super) wheel: bool,
    active: String,
    initialized: bool,
    composing: bool,
    direction: i8,
    enter: bool,
    pub(super) quick_key: bool,
    pub(super) pending: Option<Command>,
    pub(super) resume: bool,
    focus: bool,
}

impl GuideSearch {
    fn id() -> egui::Id {
        egui::Id::new("guide_command_search")
    }

    // Process before the global guide toggle. Escape can clear egui focus
    // before our TextEdit sees the event.
    pub(in crate::shortcuts) fn handle_input(
        &mut self,
        ctx: &egui::Context,
    ) -> bool {
        if self.pending.is_some() {
            // Esc, Enter and the text cursor belong to the confirmation.
            return true;
        }
        let mut ime = self.composing;
        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit {
                        text, ..
                    }) => {
                        ime = true;
                        self.composing = !text.is_empty();
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        ime = true;
                        self.composing = false;
                    }
                    _ => {}
                }
            }
        });
        let focused = ctx.memory(|m| m.has_focus(Self::id()));
        let mut navigated = false;
        ctx.input_mut(|i| {
            if (ime || !self.query.is_empty())
                && i.consume_key(Modifiers::NONE, Key::Escape)
            {
                if !ime {
                    self.query.clear();
                    self.focus = true;
                }
            }
            if !ime && i.consume_key(Modifiers::COMMAND, Key::F) {
                self.focus = true;
            }
            if focused || ime {
                let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
                let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
                navigated = up || down;
                let mut enter = false;
                i.events.retain(|event| {
                    if let egui::Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        modifiers,
                        repeat,
                        ..
                    } = event
                    {
                        if modifiers.shift_only() {
                            self.quick_key |= !ime && !repeat;
                            return false;
                        }
                        if modifiers.is_none() {
                            enter |= !repeat;
                            return false;
                        }
                    }
                    true
                });
                if !ime {
                    self.direction = i8::from(down) - i8::from(up);
                    self.enter = enter;
                }
            }
        });
        if ime && !focused {
            ctx.memory_mut(|m| m.request_focus(Self::id()));
        }
        if navigated {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        ime || self.focus
    }

    pub(super) fn field(
        &mut self,
        ui: &mut egui::Ui,
        map: &Keymap,
    ) -> (bool, bool) {
        const HINT: &str = "한글·영어 이름이나 키 조합으로 검색합니다. ↑ ↓ 이동 · Enter 편집 · Shift+Enter 퀵 메뉴 · Esc 지우기";
        let id = Self::id();
        ui.horizontal(|ui| {
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .char_limit(80)
                        .desired_width(ui.available_width() - 44.)
                        .hint_text("명령·단축키·보조키 검색"),
                )
                .on_hover_text(HINT);
            if std::mem::take(&mut self.resume) {
                field.request_focus();
            }
            if !self.initialized || self.focus {
                field.request_focus();
                if let Some(mut state) =
                    egui::TextEdit::load_state(ui.ctx(), id)
                {
                    state.cursor.set_char_range(Some(
                        egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            egui::text::CCursor::new(
                                self.query.chars().count(),
                            ),
                        ),
                    ));
                    state.store(ui.ctx(), id);
                }
                self.focus = false;
            }
            if ui
                .add_enabled(
                    !self.query.is_empty(),
                    egui::Button::new("×").min_size(egui::vec2(26., 22.)),
                )
                .on_hover_text("검색 지우기")
                .clicked()
            {
                self.query.clear();
                self.composing = false;
                field.request_focus();
            }
        });
        let changed =
            !self.initialized || (!self.composing && self.query != self.active);
        if changed {
            self.active.clone_from(&self.query);
            self.initialized = true;
            // Bindings cannot be edited until the guide has closed.
            let query = Query::new(&self.active);
            let browsing = query.is_empty();
            self.results.clear();
            let term = gesture_search::normalized(&self.active);
            let mut partial = Vec::new();
            for gesture in Gesture::ALL {
                if browsing {
                    self.results.push(Hit::Gesture(gesture));
                } else if let Some(rank) = gesture_search::rank(gesture, &term)
                {
                    if rank == gesture_search::Match::Exact {
                        self.results.push(Hit::Gesture(gesture));
                    } else {
                        partial.push(Hit::Gesture(gesture));
                    }
                }
            }
            self.wheel = browsing
                || (!term.is_empty()
                    && [
                        "마우스휠",
                        "휠확대축소",
                        "mousewheel",
                        "wheelzoom",
                        "scrollwheel",
                    ]
                    .iter()
                    .any(|alias| alias.contains(&term)));
            let mut commands: Vec<_> = Command::ALL
                .iter()
                .copied()
                .filter(|&cmd| {
                    if browsing {
                        !map.hint(cmd).is_empty()
                    } else {
                        query.matches(cmd, map)
                    }
                })
                .collect();
            commands.sort_by_key(|cmd| cmd.category() as usize);
            self.results.extend(commands.into_iter().map(Hit::Command));
            self.results.extend(partial);
            self.selected =
                (!browsing && !self.results.is_empty()).then_some(0);
        }
        let direction = std::mem::take(&mut self.direction);
        if direction != 0 && !self.results.is_empty() {
            let next = self.selected.map_or(0, |index| {
                index.saturating_add_signed(direction as isize)
            });
            self.selected = Some(next.min(self.results.len() - 1));
        }
        (changed || direction != 0, std::mem::take(&mut self.enter))
    }
}
