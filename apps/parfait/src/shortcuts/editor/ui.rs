use super::*;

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
        enabled: bool,
    ) -> Outcome {
        if self.is_capturing() {
            // Key assignment must never read/write through the text widgets.
            super::super::input::discard_clipboard(ctx);
        } else {
            super::super::input::strip_paired_keys(ctx);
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
        if enabled && !ime_owned {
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
            } else if ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::COMMAND, Key::F)
            }) {
                self.focus_search = true;
            }
        }
        let mut open = true;
        let mut outcome = Outcome::Keep;
        let font = ctx.style_of(egui::Theme::Dark).text_styles
            [&egui::TextStyle::Button]
            .size;
        let scale = (font / 12.).clamp(1., 2.);
        let pane = (font * 13.5).max(150.);
        let initial = (650. + (scale - 1.) * 210.)
            .min((ctx.content_rect().width() - 48.).max(560.));
        let minimum = (560. + (scale - 1.) * 200.).min(initial);
        let action = 100. + (scale - 1.) * 60.;
        egui::Window::new("단축키 설정")
            .id(egui::Id::new("parfait_shortcut_settings"))
            .open(&mut open).collapsible(false).default_width(initial).min_width(minimum)
            .default_pos(ctx.content_rect().center() - egui::vec2(initial * 0.5, 260.))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                ui.add_enabled_ui(enabled, |ui| {
                    ui.add_enabled_ui(self.capture.is_none(), |ui| {
                        let filters = (self.category, self.assignment);
                        let mut changed = std::mem::take(&mut self.reset_scroll);
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("shortcut_category").width(90. * scale)
                                .selected_text(self.category.map_or("모든 분류", Category::label))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.category, None, "모든 분류");
                                    for &category in Category::ALL {
                                        ui.selectable_value(&mut self.category, Some(category), category.label());
                                    }
                                });
                            let search_width = (ui.available_width() - 135. * scale - 46.).max(120.);
                            let search = ui.add(egui::TextEdit::singleline(&mut self.query)
                                .id_salt("shortcut_search").hint_text("명령·단축키 검색 · 곡선, Image Size")
                                .char_limit(128).desired_width(search_width))
                                .on_hover_text(if cfg!(target_os = "macos") { "메뉴 이름·기존 영문 이름 또는 Cmd+S / Ctrl+Tab로 검색합니다. Control과 Cmd는 구분합니다. Cmd+F로 검색창에 이동합니다." } else { "메뉴 이름·기존 영문 이름 또는 Ctrl+S로 검색합니다. Ctrl+F로 검색창에 이동합니다." });
                            changed |= search.changed();
                            if self.focus_search {
                                search.request_focus();
                                self.focus_search = false;
                            }
                            if widgets::icon(ui, widgets::Icon::Close, false, "검색 지우기").clicked() {
                                self.query.clear(); changed = true; self.focus_search = true;
                            }
                            egui::ComboBox::from_id_salt("shortcut_assignment").width(92. * scale)
                                .selected_text(self.assignment.label()).show_ui(ui, |ui| {
                                    for filter in [AssignmentFilter::All, AssignmentFilter::Assigned, AssignmentFilter::Unassigned] {
                                        ui.selectable_value(&mut self.assignment, filter, filter.label());
                                    }
                                });
                            ui.label(egui::RichText::new(if self.draft == *active { "저장됨" } else { "변경됨" })
                                .color(if self.draft == *active { ui.visuals().weak_text_color() } else { ACCENT }));
                        });
                        changed |= filters != (self.category, self.assignment);
                        let commands = self.filtered_commands();
                        if !commands.is_empty() && !commands.contains(&self.selected) {
                            self.selected = commands[0]; self.slot = 0; self.message = None;
                        }
                        ui.separator();
                        let width = (ui.available_width() - pane - 12.).max(240.);
                        let list_height = (ctx.content_rect().height() - 320.).clamp(80., 260.);
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(width);
                                let mut scroll = egui::ScrollArea::vertical().id_salt("shortcut_commands")
                                    .min_scrolled_height(80.).max_height(list_height).auto_shrink([false, false]);
                                if changed { scroll = scroll.vertical_scroll_offset(0.); }
                                scroll.show(ui, |ui| {
                                    if commands.is_empty() { ui.weak("조건에 맞는 명령이 없습니다."); }
                                    for &command in &commands {
                                        let response = ui.push_id(command, |ui| ui.add_sized([ui.available_width(), 22.],
                                            egui::Button::selectable(self.selected == command, crate::menus::menu_label(command))
                                                .shortcut_text(self.draft.summary(command)).truncate())).inner;
                                        #[cfg(test)]
                                        ui.data_mut(|data| data.insert_temp(egui::Id::new(("shortcut_command", command)), response.rect));
                                        if response.clicked() { self.selected = command; self.slot = 0; self.message = None; }
                                    }
                                });
                            });
                            ui.vertical(|ui| {
                                ui.set_width(pane);
                                if commands.is_empty() { ui.weak("선택할 명령 없음"); return; }
                                self.assignment_ui(ui, pane);
                            });
                        });
                    });
                    ui.separator();
                    self.information_ui(ui, action);
                    ui.separator();
                    widgets::action_row(ui, |ui| {
                        ui.add_enabled_ui(self.capture.is_none() && self.draft.validate(), |ui| {
                            if widgets::action_button(ui, "적용 후 닫기", action).clicked() { outcome = Outcome::Apply; }
                        });
                        if widgets::action_button(ui, "취소", 64.).clicked() { outcome = Outcome::Cancel; }
                        ui.add_enabled_ui(self.capture.is_none(), |ui| {
                            if widgets::action_button(ui, "전체 기본값", action)
                                .on_hover_text("모든 단축키를 기본값으로 되돌립니다. 적용 후 닫기를 눌러야 저장됩니다.")
                                .clicked() { self.draft = Default::default(); self.slot = 0; self.message = None; }
                        });
                    });
                });
            });
        if self.capture.is_some() {
            ctx.memory_mut(|memory| {
                if let Some(focused) = memory.focused() {
                    memory.surrender_focus(focused);
                }
            });
        }
        if !open { Outcome::Cancel } else { outcome }
    }

    fn assignment_ui(&mut self, ui: &mut egui::Ui, pane: f32) {
        ui.label(
            egui::RichText::new(crate::menus::menu_label(self.selected))
                .color(ACCENT),
        );
        let chords: Vec<_> = self.draft.chords(self.selected).collect();
        self.slot = self.slot.min(chords.len().saturating_sub(1));
        if chords.is_empty() {
            ui.weak("미지정");
        }
        for (index, chord) in chords.iter().enumerate() {
            let label = chord.label();
            if ui
                .add_sized(
                    [pane, 22.],
                    egui::Button::selectable(self.slot == index, &label).wrap(),
                )
                .on_hover_text(label)
                .clicked()
            {
                self.slot = index;
            }
        }
        ui.separator();
        let selected = chords.get(self.slot).copied();
        ui.add_enabled_ui(selected.is_some(), |ui| {
            if widgets::action_button(ui, "키 변경", pane).clicked() {
                self.begin_capture(selected);
            }
        });
        ui.add_enabled_ui(chords.len() < 4, |ui| {
            if widgets::action_button(ui, "키 추가", pane).clicked() {
                self.begin_capture(None);
            }
        });
        ui.add_enabled_ui(selected.is_some(), |ui| {
            if widgets::action_button(ui, "키 삭제", pane).clicked()
                && let Some(chord) = selected
            {
                self.draft.remove(self.selected, chord);
                self.message = None;
            }
        });
    }

    fn information_ui(&mut self, ui: &mut egui::Ui, action: f32) {
        let candidate =
            self.capture.as_ref().and_then(|capture| capture.candidate);
        let conflict = candidate
            .is_some_and(|chord| self.draft.conflicts(self.selected, chord));
        egui::ScrollArea::vertical().id_salt("shortcut_information")
            .min_scrolled_height(52.).max_height(52.).auto_shrink([false, false])
            .show(ui, |ui| {
                if self.capture.is_some() {
                    ui.label(egui::RichText::new(candidate.map_or_else(|| "지정할 키를 누르세요…".into(), Chord::label)).size(14.).color(ACCENT));
                    if let Some(chord) = candidate {
                        let owners = self.draft.owners(chord).filter(|owner| *owner != self.selected)
                            .map(crate::menus::menu_label).collect::<Vec<_>>().join(", ");
                        if !chord.validate() { ui.colored_label(egui::Color32::LIGHT_RED, "예약 키입니다. 다른 조합을 입력해 주세요."); }
                        else if conflict { ui.colored_label(egui::Color32::LIGHT_RED, format!("사용 중: {owners}. 기존 지정을 바꾸려면 아래 버튼을 누르세요.")); }
                        else if !owners.is_empty() { ui.label(format!("도구 키 공유: {owners}. 같은 키를 반복하면 도구가 순환합니다.")); }
                        else { ui.weak("Enter로 지정 · Esc로 키 입력 취소"); }
                    } else { ui.weak("Enter로 지정 · Esc로 키 입력 취소"); }
                } else {
                    ui.label("명령을 선택해 키를 변경·추가·삭제하세요. 명령당 최대 4개까지 지정합니다.");
                    ui.weak("도구 키는 공유할 수 있습니다. Space·Enter·Esc는 예약 키이며 운영체제가 일부 키를 먼저 처리합니다.");
                }
                if let Some(message) = &self.message { ui.colored_label(egui::Color32::LIGHT_RED, message); }
            });
        if self.capture.is_some() {
            widgets::action_row(ui, |ui| {
                if widgets::action_button(ui, "키 입력 취소", action).clicked()
                {
                    self.capture = None;
                    self.message = None;
                }
                ui.add_enabled_ui(
                    candidate.is_some_and(Chord::validate),
                    |ui| {
                        if widgets::action_button(
                            ui,
                            if conflict {
                                "기존 지정 바꾸기"
                            } else {
                                "지정"
                            },
                            action * 1.5,
                        )
                        .clicked()
                        {
                            self.assign_candidate(conflict);
                        }
                    },
                );
            });
        } else {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 24.),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.weak(if cfg!(target_os = "macos") {
                        "변경 내용은 ‘적용 후 닫기’에서 저장합니다. Cmd+F 검색"
                    } else {
                        "변경 내용은 ‘적용 후 닫기’에서 저장합니다. Ctrl+F 검색"
                    });
                },
            );
        }
    }
}
