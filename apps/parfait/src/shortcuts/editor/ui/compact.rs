use super::*;

impl ShortcutEditor {
    pub(super) fn filters(
        &mut self,
        ui: &mut egui::Ui,
        active: &Keymap,
        scale: f32,
        ime_owned: bool,
        stacked: bool,
    ) -> bool {
        let filters = (self.category, self.assignment);
        // Keep the first visible pass aligned even if sizing used a different height.
        let mut changed =
            std::mem::replace(&mut self.reset_scroll, ui.is_sizing_pass());
        let file_width =
            ui.text_style_height(&egui::TextStyle::Button) * 7. + 16.;
        let half = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
        ui.horizontal(|ui| {
            let category = egui::ComboBox::from_id_salt("shortcut_category")
                .width(if stacked { half } else { 90. * scale })
                .truncate()
                .selected_text(
                    self.category.map_or("모든 분류", Category::label),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.category, None, "모든 분류");
                    for &category in Category::ALL {
                        ui.selectable_value(
                            &mut self.category,
                            Some(category),
                            category.label(),
                        );
                    }
                })
                .response;
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("shortcut_category_filter"),
                    category.rect,
                )
            });
            category.on_hover_text("명령 분류");
            if stacked {
                self.assignment_filter(ui, half);
            } else {
                let width =
                    (ui.available_width() - 135. * scale - 46. - file_width)
                        .max(120.);
                changed |= self.search_field(ui, width, ime_owned);
                self.assignment_filter(ui, 92. * scale);
                self.status(ui, active);
                self.exchange_button(ui, ime_owned);
            }
        });
        if stacked {
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 38. - file_width).max(60.);
                changed |= self.search_field(ui, width, ime_owned);
                self.exchange_button(ui, ime_owned);
            });
        }
        changed || filters != (self.category, self.assignment)
    }

    fn exchange_button(&mut self, ui: &mut egui::Ui, ime_owned: bool) {
        let button = ui
            .add_enabled(!ime_owned, egui::Button::new("프리셋·파일…"))
            .on_hover_text("단축키 프리셋 저장·전환 · .pkeys 가져오기·내보내기 · Presets and files");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("shortcut_files"), button.rect)
        });
        if button.clicked() {
            ui.ctx().memory_mut(|m| m.stop_text_input());
            self.show_exchange();
        }
    }
    fn assignment_filter(&mut self, ui: &mut egui::Ui, width: f32) {
        let response = egui::ComboBox::from_id_salt("shortcut_assignment")
            .width(width)
            .truncate()
            .selected_text(self.assignment.label())
            .show_ui(ui, |ui| {
                for filter in [
                    AssignmentFilter::All,
                    AssignmentFilter::Assigned,
                    AssignmentFilter::Unassigned,
                    AssignmentFilter::Changed,
                    AssignmentFilter::Custom,
                ] {
                    let option = ui.selectable_value(
                        &mut self.assignment,
                        filter,
                        filter.label(),
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new((
                                "assignment_filter",
                                filter.label(),
                            )),
                            option.rect,
                        )
                    });
                    let _ = option;
                }
            })
            .response;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("shortcut_assignment_filter"),
                response.rect,
            )
        });
        response.on_hover_text("‘저장 전 변경’은 이번 편집에서 달라진 명령을, ‘기본값과 다름’은 저장된 사용자 지정까지 함께 보여 줍니다.");
    }

    fn status(&self, ui: &mut egui::Ui, active: &Keymap) {
        let count = if self.draft == *active {
            0
        } else {
            self.draft
                .commands()
                .filter(|c| self.draft.hint(*c) != active.hint(*c))
                .count()
        };
        if count == 0 {
            ui.weak("저장됨");
        } else {
            ui.colored_label(ui.visuals().selection.stroke.color, "변경됨")
                .on_hover_text(format!("저장 전 변경 {count}개 · 키 지정 필터에서 ‘저장 전 변경’을 선택해 확인하세요."));
        }
    }

    fn search_field(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
        ime_owned: bool,
    ) -> bool {
        let search = ui.add(egui::TextEdit::singleline(&mut self.query)
            .id(search_id()).hint_text("명령·키 검색 · ABR, 프리셋, Image Size")
            .char_limit(128).desired_width(width))
            .on_hover_text(if cfg!(target_os = "macos") { "메뉴 이름·기존 영문 이름 또는 Cmd+S / Ctrl+Tab로 검색합니다. Control과 Cmd는 구분합니다. Cmd+F로 검색창에 이동합니다." } else { "메뉴 이름·기존 영문 이름 또는 Ctrl+S로 검색합니다. Ctrl+F로 검색창에 이동합니다." });
        if self.focus_search && !ime_owned && ui.is_enabled() {
            self.select_query(&search);
        }
        if widgets::icon(ui, widgets::Icon::Close, false, "검색 지우기")
            .clicked()
        {
            self.query.clear();
            self.focus_search = true;
            return true;
        }
        search.changed()
    }

    pub(super) fn compact(
        &mut self,
        ui: &mut egui::Ui,
        active: &Keymap,
        nav: Navigation,
        ime_owned: bool,
        height: f32,
    ) -> Outcome {
        let width = ui.available_width();
        let row =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(27.);
        if let Some(capture) = &self.capture {
            ui.strong(self.draft.label(self.selected));
            ui.label(capture.old.map_or_else(
                || "키 추가".to_owned(),
                |chord| format!("키 변경 · {}", chord.label()),
            ));
            ui.separator();
            self.information_ui(
                ui,
                width * 0.4,
                (height - row * 4.).clamp(88., 220.),
            );
            return Outcome::Keep;
        }
        let start = ui.cursor().top();
        let changed = self.filters(ui, active, 1., ime_owned, true);
        let commands = self.results(active);
        let reveal = self.navigate(&commands, nav, changed);
        let space = height - (ui.cursor().top() - start) - row * 3. - 36.;
        let keys = (row * 2.4).clamp(64., 108.);
        let list = (space - keys - row).clamp(78., 280.);
        self.command_list(ui, active, &commands, row, list, reveal);
        ui.separator();
        if !commands.is_empty() {
            self.assignment_ui(ui, width, keys + row + 6., row, reveal);
        } else {
            ui.allocate_space(egui::vec2(width, keys + row + 6.));
        }
        ui.separator();
        if let Some(message) = &self.message {
            egui::ScrollArea::vertical()
                .id_salt("shortcut_error")
                .max_height(row * 1.65)
                .min_scrolled_height(row)
                .show(ui, |ui| {
                    ui.colored_label(egui::Color32::LIGHT_RED, message);
                });
        } else {
            ui.horizontal(|ui| {
                self.status(ui, active);
                ui.separator();
                ui.add(egui::Label::new(egui::RichText::new("↑ ↓ 이동 · Enter 키 편집").weak()).truncate())
                    .on_hover_text("Shift+Enter 키 추가 · Tab 목록 이동 · ← → 키 선택 · Delete 삭제");
            });
        }
        self.footer(ui, width, !commands.is_empty())
    }
}
