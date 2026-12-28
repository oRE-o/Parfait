use super::navigation::{Navigation, search_id};
use super::*;
mod compact;

fn consume_key(ctx: &egui::Context, key: Key, modifiers: egui::Modifiers) {
    ctx.input_mut(|input| input.consume_key(modifiers, key));
    if matches!(
        key,
        Key::Tab
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
    ) {
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
}

impl ShortcutEditor {
    pub(super) fn ui(
        &mut self,
        ctx: &egui::Context,
        active: &Keymap,
        brushes: &[crate::brushes::Preset],
        enabled: bool,
        profile_file: &std::path::Path,
    ) -> Outcome {
        if self.is_capturing() {
            // Key assignment must never read/write through the text widgets.
            super::super::input::discard_clipboard(ctx);
        } else {
            super::super::input::strip_paired_keys(ctx);
        }
        if let Some(mut exchange) = self.exchange.take() {
            if !exchange.show(ctx, self, brushes, enabled, profile_file) {
                self.exchange = Some(exchange);
            } else {
                self.focus_search = true;
                self.reset_scroll = true;
                ctx.request_repaint();
            }
            return Outcome::Keep;
        }
        if let Some(mut preview) = self.presets.take() {
            if !preview.show(ctx, self, enabled) {
                self.presets = Some(preview);
            } else {
                self.focus_search = true;
                self.reset_scroll = true;
                ctx.request_repaint();
            }
            return Outcome::Keep;
        }
        let was_composing = self.composing;
        let mut ime_event = false;
        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit {
                        text, ..
                    }) => {
                        ime_event = true;
                        self.composing = !text.is_empty();
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        ime_event = true;
                        self.composing = false;
                    }
                    _ => {}
                }
            }
        });
        // egui can surrender text focus for Escape at frame start. The
        // editor's only IME target is search; retain its composition ownership
        // even when that early focus update already cleared the focused ID.
        let ime_owned = self.capture.is_none()
            && (was_composing || self.composing || ime_event);
        let mut nav = Navigation::default();
        if enabled && ime_owned {
            nav = self.navigation(ctx, true);
        } else if enabled {
            if ctx.input(|input| input.key_pressed(Key::Escape)) {
                consume_key(
                    ctx,
                    Key::Escape,
                    ctx.input(|input| input.modifiers),
                );
                if self.capture.is_none() && egui::Popup::is_any_open(ctx) {
                    egui::Popup::close_all(ctx);
                } else if self.capture.take().is_none() {
                    return Outcome::Cancel;
                }
                self.message = None;
            } else if self.capture.is_some() {
                if let Some((key, modifiers)) = ctx.input(|input| {
                    input.events.iter().find_map(|event| {
                        if let egui::Event::Key {
                            key,
                            pressed: true,
                            repeat: false,
                            modifiers,
                            ..
                        } = event
                            && !matches!(key, Key::Enter | Key::Escape)
                        {
                            Some((*key, *modifiers))
                        } else {
                            None
                        }
                    })
                }) {
                    consume_key(ctx, key, modifiers);
                    self.capture.as_mut().unwrap().candidate =
                        Some(Chord::from_event(key, modifiers));
                    self.message = None;
                }
                if ctx.input(|input| input.key_pressed(Key::Enter)) {
                    consume_key(
                        ctx,
                        Key::Enter,
                        ctx.input(|input| input.modifiers),
                    );
                    if self
                        .capture
                        .as_ref()
                        .and_then(|capture| capture.candidate)
                        .is_some_and(|chord| {
                            !self.draft.conflicts(self.selected, chord)
                        })
                    {
                        self.assign_candidate(false);
                    }
                }
            } else if !egui::Popup::is_any_open(ctx) {
                if ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::COMMAND, Key::Enter)
                }) && self.draft.validate()
                {
                    return Outcome::Apply;
                }
                if ctx.input_mut(|input| {
                    input.consume_key(egui::Modifiers::COMMAND, Key::F)
                }) {
                    self.focus_search = true;
                    self.focus_row = false;
                } else {
                    nav = self.navigation(ctx, false);
                }
            }
        }
        let mut open = true;
        let mut outcome = Outcome::Keep;
        let font = ctx.style_of(egui::Theme::Dark).text_styles
            [&egui::TextStyle::Button]
            .size;
        let scale = (font / 12.).clamp(1., 2.);
        let narrow = ctx.content_rect().width() < 608. + (scale - 1.) * 200.;
        let pane = (font * 13.5).max(150.);
        let initial = (650. + (scale - 1.) * 210.)
            .min((ctx.content_rect().width() - 48.).max(560.));
        let minimum = (560. + (scale - 1.) * 200.).min(initial);
        let action = 100. + (scale - 1.) * 60.;
        let row = (font * 1.3 + 5.).max(22.);
        let info = (row * 2. + 6.).max(52.);
        let list_height =
            (ctx.content_rect().height() - 172. - info - 3. * row)
                .clamp(78., 260.);
        if narrow {
            let screen = ctx.content_rect();
            let width = (screen.width() - 40.).max(240.);
            let height = (screen.height() - 84.).clamp(310., 590.);
            egui::Window::new("단축키 설정")
                .id(egui::Id::new("parfait_shortcut_settings_narrow"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_pos(
                    screen.center() - egui::vec2(width, height + 42.) * 0.5,
                )
                .constrain_to(screen.shrink(6.))
                .show(ctx, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.add_enabled_ui(enabled, |ui| {
                        outcome =
                            self.compact(ui, active, nav, ime_owned, height);
                    });
                });
        } else {
            egui::Window::new("단축키 설정")
                .id(egui::Id::new("parfait_shortcut_settings"))
                .open(&mut open)
                .collapsible(false)
                .default_width(initial)
                .min_width(minimum)
                .default_pos(
                    ctx.content_rect().center()
                        - egui::vec2(initial * 0.5, 260.),
                )
                .show(ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.add_enabled_ui(enabled, |ui| {
                        let mut has_results = false;
                        ui.add_enabled_ui(self.capture.is_none(), |ui| {
                            let changed = self
                                .filters(ui, active, scale, ime_owned, false);
                            let commands = self.results(active);
                            has_results = !commands.is_empty();
                            let reveal = self.navigate(&commands, nav, changed);
                            ui.separator();
                            let width =
                                (ui.available_width() - pane - 12.).max(240.);
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(width);
                                    self.command_list(
                                        ui,
                                        active,
                                        &commands,
                                        row,
                                        list_height,
                                        reveal,
                                    );
                                });
                                ui.vertical(|ui| {
                                    ui.set_width(pane);
                                    if commands.is_empty() {
                                        ui.weak("선택할 명령 없음");
                                        return;
                                    }
                                    self.assignment_ui(
                                        ui,
                                        pane,
                                        list_height,
                                        row,
                                        reveal,
                                    );
                                });
                            });
                        });
                        ui.separator();
                        self.information_ui(ui, action, info);
                        ui.separator();
                        outcome = self.footer(ui, action, has_results);
                    });
                });
        }
        if self.capture.is_some() {
            ctx.memory_mut(|memory| {
                if let Some(focused) = memory.focused() {
                    memory.surrender_focus(focused);
                }
            });
        }
        if !open { Outcome::Cancel } else { outcome }
    }

    fn select_query(&mut self, search: &egui::Response) {
        search.request_focus();
        if let Some(mut state) =
            egui::TextEdit::load_state(&search.ctx, search.id)
        {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(self.query.chars().count()),
            )));
            state.store(&search.ctx, search.id);
        }
        self.focus_search = false;
    }

    fn command_list(
        &mut self,
        ui: &mut egui::Ui,
        saved: &Keymap,
        commands: &[Command],
        row: f32,
        height: f32,
        reveal: bool,
    ) {
        let list = egui::ScrollArea::vertical()
            .id_salt("shortcut_commands")
            .min_scrolled_height(78.)
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if commands.is_empty() {
                    ui.weak("조건에 맞는 명령이 없습니다.");
                    if ui.button("검색 및 필터 초기화").clicked() {
                        self.query.clear();
                        self.category = None;
                        self.assignment = AssignmentFilter::All;
                        self.focus_search = true;
                        self.reset_scroll = true;
                        ui.ctx().request_repaint();
                    }
                }
                for &command in commands {
                    let active = self.selected == command;
                    // A single tab stop for the whole list.
                    let sense = if active {
                        egui::Sense::click()
                    } else {
                        egui::Sense::CLICK
                    };
                    let label = self.draft.label(command);
                    let now = self.draft.hint(command);
                    let edited = saved.hint(command) != now;
                    let mut button = egui::Button::selectable(active, label);
                    // In the stacked layout the full key is shown below the
                    // list. Keep long chords from squeezing out the command.
                    let summary = self.draft.summary(command);
                    if ui.available_width()
                        >= (summary.len() as f32 * 0.6 + 5.)
                            * ui.text_style_height(&egui::TextStyle::Button)
                    {
                        button = button.shortcut_text(summary);
                    }
                    let button = button.sense(sense).truncate();
                    let response = ui
                        .push_id(command, |ui| {
                            ui.add_sized([ui.available_width(), row], button)
                        })
                        .inner;
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new(("shortcut_command", command)),
                            response.rect,
                        )
                    });
                    if active {
                        self.row_id = Some(response.id);
                        if self.focus_row
                            && self.capture.is_none()
                            && ui.is_enabled()
                        {
                            response.request_focus();
                            self.focus_row = false;
                        }
                        if reveal {
                            response.scroll_to_me_animation(
                                Some(egui::Align::Center),
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                    }
                    if response.clicked() && self.capture.is_none() {
                        if !active {
                            self.slot = 0;
                        }
                        self.selected = command;
                        self.message = None;
                        self.row_id = Some(response.id);
                        self.focus_row = true;
                        if response.double_clicked() {
                            let old = self.draft.chords(command).nth(self.slot);
                            self.begin_capture(old);
                        }
                    }
                    if edited {
                        let left = response.rect.left_center();
                        ui.painter().rect_filled(
                            egui::Rect::from_center_size(
                                left + egui::vec2(1.5, 0.),
                                egui::vec2(3., response.rect.height() * 0.58),
                            ),
                            1.,
                            ui.visuals().selection.stroke.color,
                        );
                    }
                    response.on_hover_ui(|ui| {
                        ui.strong(self.draft.label(command));
                        for (name, keys) in [
                            ("현재", self.draft.hint(command)),
                            ("저장됨", saved.hint(command)),
                            ("기본값", self.defaults.hint(command)),
                        ] {
                            let display = if keys.is_empty() {
                                "미지정"
                            } else {
                                keys
                            };
                            ui.label(format!("{name}  {display}"));
                        }
                    });
                }
            });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("shortcut_list_rect"), list.inner_rect)
        });
        #[cfg(not(test))]
        let _ = list;
    }

    fn assignment_ui(
        &mut self,
        ui: &mut egui::Ui,
        pane: f32,
        height: f32,
        row: f32,
        reveal: bool,
    ) {
        let chords: Vec<_> = self.draft.chords(self.selected).collect();
        self.slot = self.slot.min(chords.len().saturating_sub(1));
        let compact = pane >= 210. || height < 232.;
        let reserved = if compact { row + 6. } else { 84. };
        let keys_height = (height - reserved).max(32.);
        egui::ScrollArea::vertical()
            .id_salt("shortcut_keys")
            .max_height(keys_height)
            .min_scrolled_height(32.)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(self.draft.label(self.selected))
                        .color(ui.visuals().selection.stroke.color),
                );
                if chords.is_empty() {
                    ui.weak("미지정");
                }
                for (index, chord) in chords.iter().enumerate() {
                    let label = chord.label();
                    let response = ui
                        .add_sized(
                            [ui.available_width(), 22.],
                            egui::Button::selectable(
                                self.slot == index,
                                &label,
                            )
                            .wrap(),
                        )
                        .on_hover_text(label);
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("shortcut_slot", index)),
                            response.rect,
                        )
                    });
                    if reveal && index == self.slot {
                        response.scroll_to_me_animation(
                            None,
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    if response.clicked() {
                        self.slot = index;
                        self.focus_row = true;
                        if response.double_clicked() {
                            self.begin_capture(Some(*chord));
                        }
                    }
                }
            });
        ui.separator();
        let selected = chords.get(self.slot).copied();
        let buttons = |ui: &mut egui::Ui| {
            let width = if compact {
                (pane - 2. * ui.spacing().item_spacing.x) / 3.
            } else {
                pane
            };
            let short = compact && width < row * 2.5;
            let mut button = |enabled: bool, full: &str, short_name: &str| {
                ui.add_enabled_ui(enabled, |ui| {
                    widgets::action_button(
                        ui,
                        if short { short_name } else { full },
                        width,
                    )
                    .on_hover_text(full)
                    .clicked()
                })
                .inner
            };
            if button(selected.is_some(), "키 변경", "변경") {
                self.begin_capture(selected);
            }
            if button(chords.len() < 4, "키 추가", "추가") {
                self.begin_capture(None);
            }
            if button(selected.is_some(), "키 삭제", "삭제")
                && let Some(chord) = selected
            {
                self.remove_slot(chord);
            }
        };
        if compact {
            ui.horizontal(buttons);
        } else {
            ui.vertical(buttons);
        }
    }

    fn capture_hint(
        &self,
        ui: &mut egui::Ui,
        old: Option<Chord>,
        candidate: Option<Chord>,
        conflict: bool,
        can_swap: bool,
    ) {
        let keys = match (old, candidate) {
            (Some(from), Some(to)) => {
                format!("{}  →  {}", from.label(), to.label())
            }
            (_, Some(to)) => to.label(),
            _ => "지정할 키를 누르세요…".into(),
        };
        ui.strong(keys);
        let owners = candidate
            .into_iter()
            .flat_map(|chord| self.draft.owners(chord))
            .filter(|owner| *owner != self.selected)
            .map(|cmd| self.draft.label(cmd))
            .collect::<Vec<_>>()
            .join(", ");
        if candidate.is_some_and(|key| !key.validate()) {
            ui.colored_label(
                egui::Color32::LIGHT_RED,
                "예약 키입니다. 다른 조합을 입력해 주세요.",
            );
        } else if conflict {
            let detail = if let Some(old) = old.filter(|_| can_swap) {
                format!("교환하면 {} 키로 이동합니다.", old.label())
            } else {
                "바꾸면 이 키의 기존 지정이 모두 해제됩니다.".into()
            };
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!("{owners}에서 사용 중 · {detail}"),
            );
        } else if !owners.is_empty() {
            ui.label(format!(
                "도구 키 공유 · {owners}와 같은 키를 반복해 순환합니다."
            ));
        } else {
            ui.weak("Enter로 지정 · Esc로 키 입력 취소");
        }
    }

    fn information_ui(&mut self, ui: &mut egui::Ui, action: f32, height: f32) {
        let candidate =
            self.capture.as_ref().and_then(|capture| capture.candidate);
        let conflict = candidate
            .is_some_and(|chord| self.draft.conflicts(self.selected, chord));
        let old = self.capture.as_ref().and_then(|c| c.old);
        let swap = old.zip(candidate).and_then(|(old, new)| {
            self.draft
                .swap_partner(self.selected, old, new)
                .map(|other| (old, new, other))
        });
        let compact = ui.available_width()
            < 18. * ui.text_style_height(&egui::TextStyle::Button);
        let mut info = egui::ScrollArea::vertical()
            .id_salt("shortcut_information")
            .min_scrolled_height(height)
            .max_height(height)
            .auto_shrink([false, false]);
        let last_id = ui.id().with("last_shortcut_candidate");
        let changed = ui.data_mut(|data| {
            let last = data.get_temp_mut_or_default::<Option<Chord>>(last_id);
            std::mem::replace(last, candidate) != candidate
        });
        if changed {
            info = info.vertical_scroll_offset(0.);
        }
        info.show(ui, |ui| {
            if let Some(message) = &self.message {
                ui.colored_label(egui::Color32::LIGHT_RED, message);
            } else if self.capture.is_some() {
                self.capture_hint(ui, old, candidate, conflict, swap.is_some());
            } else {
                ui.label("↑ ↓ 명령 이동 · Enter 키 편집 · Shift+Enter 키 추가");
                ui.weak(
                    "Tab 목록 이동 · 목록에서 ← → 키 선택 · Delete 키 삭제",
                );
            }
        });
        if self.capture.is_some() {
            let split = swap.is_some() && compact;
            let action = if swap.is_some() && !split {
                action.min((ui.available_width() - 12.) / 3.5)
            } else {
                action.min((ui.available_width() - 6.) / 2.5)
            };
            let mut swap_clicked = false;
            let mut cancel = false;
            let mut assign = false;
            let swap_button = |ui: &mut egui::Ui, width: f32| {
                let Some((old, new, other)) = swap else { return false };
                widgets::action_button(ui, "키 교환", width)
                    .on_hover_text(format!(
                        "{}  {} → {}\n{}  {} → {}\nSwap shortcuts",
                        self.draft.label(self.selected),
                        old.label(),
                        new.label(),
                        self.draft.label(other),
                        new.label(),
                        old.label()
                    ))
                    .clicked()
            };
            if split {
                swap_clicked = swap_button(ui, ui.available_width());
            }
            widgets::action_row(ui, |ui| {
                cancel = widgets::action_button(ui, "키 입력 취소", action)
                    .clicked();
                if !split {
                    swap_clicked = swap_button(ui, action);
                }
                let label =
                    if conflict { "기존 지정 바꾸기" } else { "지정" };
                let button = ui
                    .add_enabled_ui(
                        candidate.is_some_and(Chord::validate),
                        |ui| widgets::action_button(ui, label, action * 1.5),
                    )
                    .inner;
                assign = button.clicked();
                if conflict {
                    button.on_hover_text("이 키를 사용하는 다른 명령에서 키 지정을 해제합니다. 다른 단축키는 유지합니다. · Replace");
                }
            });
            if cancel {
                self.capture = None;
                self.message = None;
            } else if swap_clicked {
                self.swap_candidate();
            } else if assign {
                self.assign_candidate(conflict);
            }
        } else {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 24.),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.weak(if cfg!(target_os = "macos") {
                        "Cmd+F 검색 · Esc 취소 · Cmd+Enter 적용 후 닫기"
                    } else {
                        "Ctrl+F 검색 · Esc 취소 · Ctrl+Enter 적용 후 닫기"
                    });
                },
            );
        }
    }
}
