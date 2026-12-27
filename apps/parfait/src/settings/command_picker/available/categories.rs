use super::{
    Available, Category, Command, CommandQuery, Keymap, Navigation, Ui, egui,
};

impl Available {
    // The category and the query belong to the picker draft. Changing either
    // must refresh both the available list and the existing-command shortcut.
    pub(super) fn result_header(
        &mut self,
        ui: &mut Ui,
        map: &Keymap,
        items: &[Command],
        tools: bool,
        nav: &mut Navigation,
        row: f32,
    ) -> bool {
        ui.horizontal(|ui| {
            let narrow = ui.available_width() < row * 13.;
            if !tools {
                let old = self.category;
                let combo = egui::ComboBox::from_id_salt("picker_category")
                    .width((row * 4.6).min(ui.available_width() * 0.45))
                    .height((ui.ctx().content_rect().height() * 0.44).min(340.))
                    .truncate()
                    .selected_text(
                        self.category.map_or("모든 분류", Category::label),
                    )
                    .show_ui(ui, |ui| {
                        for option in std::iter::once(None)
                            .chain(Category::ALL.iter().copied().map(Some))
                        {
                            let label =
                                option.map_or("모든 분류", Category::label);
                            let entry = ui.selectable_value(
                                &mut self.category,
                                option,
                                label,
                            );
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new((
                                        "picker_category_item",
                                        label,
                                    )),
                                    entry.rect,
                                )
                            });
                            if entry.clicked() {
                                ui.close();
                            }
                        }
                    })
                    .response;
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("picker_category"), combo.rect)
                });
                combo.on_hover_text("추가할 명령 분류 · 검색어는 유지됩니다.");
                if self.category != old {
                    self.reset_results();
                    *nav = Navigation::default();
                }
            }
            let refresh = self.registered.as_deref() != Some(items);
            if refresh {
                self.refresh(map, items, tools);
            }
            if self.existing.is_some() {
                ui.strong(if narrow {
                    "이미 등록됨"
                } else {
                    "이미 등록한 명령"
                });
                return refresh;
            }
            let count = self.candidates.len();
            ui.strong(format!("추가 {count}개"));
            let (label, hint) = if items.len() >= 16 {
                (
                    "16개 등록됨",
                    "등록한 명령을 지우면 다른 명령을 추가할 수 있습니다.",
                )
            } else {
                (
                    if narrow {
                        "Enter"
                    } else {
                        "↑ ↓ 이동 · Enter 등록"
                    },
                    "검색란에서 ↑ ↓로 선택하고 Enter로 등록합니다.",
                )
            };
            if count > 0 {
                ui.add(
                    egui::Label::new(egui::RichText::new(label).weak())
                        .truncate(),
                )
                .on_hover_text(hint);
            }
            refresh
        })
        .inner
    }

    pub(super) fn reset_results(&mut self) {
        self.registered = None;
        self.offset = 0.;
        self.selected = (!self.committed.trim().is_empty()).then_some(0);
    }

    fn refresh(&mut self, map: &Keymap, items: &[Command], tools: bool) {
        let query = CommandQuery::new(&self.committed);
        let matches = |command: Command| {
            (!tools
                || (command.is_tool()
                    && !matches!(command, Command::BrushPreset(_))))
                && self
                    .category
                    .is_none_or(|category| command.category() == category)
                && query.matches(command, map)
        };
        self.candidates.clear();
        self.candidates.extend(map.commands().filter(|&command| {
            (!self.quick || command != Command::ShowQuickMenu)
                && !items.contains(&command)
                && matches(command)
        }));
        self.existing = None;
        if self.candidates.is_empty() && !self.committed.trim().is_empty() {
            let mut existing =
                items.iter().copied().filter(|&command| matches(command));
            self.existing =
                existing.next().filter(|_| existing.next().is_none());
        }
        self.registered = Some(items.to_vec());
    }
}
