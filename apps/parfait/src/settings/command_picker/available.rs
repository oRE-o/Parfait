use super::{Command, Keymap, egui};
use crate::{
    settings::search::{self, Navigation, SearchInput},
    shortcuts::CommandQuery,
};
use egui::Ui;

pub(in crate::settings) fn search_id(dialog: Command) -> egui::Id {
    egui::Id::new(("command_picker_search", dialog))
}

#[derive(Default)]
pub(in crate::settings) struct Available {
    input: SearchInput,
    committed: String,
    // Each dialog has one list type and a fixed keymap until it closes.
    registered: Option<Vec<Command>>,
    candidates: Vec<Command>,
    existing: Option<Command>,
    selected: Option<usize>,
    offset: f32,
}

impl Available {
    pub(super) fn search(
        &mut self,
        ui: &mut Ui,
        text: &mut String,
        dialog: Command,
        row: f32,
    ) -> Navigation {
        let id = search_id(dialog);
        let mut nav = self.input.read(ui, id, text, true);
        let tools = dialog == Command::EditToolCycleSettings;
        const HINT: &str = "한글·영어 이름이나 현재 단축키로 검색합니다. ↑ ↓ 이동 · Enter 등록 · Esc 검색 지우기";
        ui.horizontal(|ui| {
            let clear_width = row.max(25.);
            let response = ui
                .add(
                    egui::TextEdit::singleline(text)
                        .id(id)
                        .char_limit(128)
                        .desired_width(
                            (ui.available_width()
                                - clear_width
                                - ui.spacing().item_spacing.x)
                                .max(1.),
                        )
                        .hint_text(if tools {
                            "도구 이름 또는 단축키 검색"
                        } else {
                            "명령 이름 또는 단축키 검색"
                        }),
                )
                .on_hover_text(HINT);
            if nav.find {
                search::select_all(&response, text);
                response.scroll_to_me(None);
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("command_picker_search"),
                    response.rect,
                )
            });
            let clear = ui
                .add_enabled(
                    !text.is_empty(),
                    egui::Button::new("×")
                        .min_size(egui::vec2(clear_width, row)),
                )
                .on_hover_text("명령 검색 지우기");
            clear.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    clear.enabled(),
                    "명령 검색 지우기",
                )
            });
            if clear.clicked() {
                text.clear();
                self.input.composing = false;
                response.request_focus();
                nav = Navigation::default();
            }
        });
        if !self.input.composing && text != &self.committed {
            self.committed.clone_from(text);
            self.registered = None;
            self.selected = (!text.trim().is_empty()).then_some(0);
        }
        nav
    }

    pub(super) fn results(
        &mut self,
        ui: &mut Ui,
        map: &Keymap,
        items: &[Command],
        tools: bool,
        nav: Navigation,
        row: f32,
        height: f32,
    ) -> Option<Command> {
        let refresh = self.registered.as_deref() != Some(items);
        if refresh {
            let query = CommandQuery::new(&self.committed);
            self.candidates.clear();
            self.candidates.extend(Command::ALL.iter().copied().filter(
                |&command| {
                    (!tools || command.is_tool())
                        && !items.contains(&command)
                        && query.matches(command, map)
                },
            ));
            self.existing = None;
            if self.candidates.is_empty() && !self.committed.trim().is_empty() {
                let mut existing = items
                    .iter()
                    .copied()
                    .filter(|&command| query.matches(command, map));
                self.existing =
                    existing.next().filter(|_| existing.next().is_none());
            }
            self.registered = Some(items.to_vec());
        }
        let count = self.candidates.len();
        self.selected = if count == 0 {
            None
        } else if nav.direction != 0 {
            Some(
                self.selected
                    .map_or(0, |index| {
                        index.saturating_add_signed(nav.direction)
                    })
                    .min(count - 1),
            )
        } else {
            self.selected
                .or_else(|| (!self.committed.trim().is_empty()).then_some(0))
                .map(|index| index.min(count - 1))
        };
        let enabled = items.len() < 16;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("command_picker_candidates"),
                self.candidates.clone(),
            );
            d.insert_temp(
                egui::Id::new("command_picker_selected"),
                self.selected,
            );
        });
        ui.horizontal(|ui| {
            if self.existing.is_some() {
                ui.strong("이미 등록한 명령");
                return;
            }
            let narrow = ui.available_width() < row * 13.;
            ui.strong(if narrow { "추가" } else { "추가할 명령" });
            ui.weak(format!("{count}개"));
            if !enabled {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(if narrow {
                            "16개 등록됨 · 해제 필요"
                        } else {
                            "16개 등록됨 · 하나를 해제해 주세요."
                        })
                        .weak(),
                    )
                    .truncate(),
                )
                .on_hover_text(
                    "등록한 명령을 지우면 다른 명령을 추가할 수 있습니다.",
                );
            } else {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(if narrow {
                            "↑ ↓ · Enter 등록"
                        } else {
                            "↑ ↓ 이동 · Enter 등록"
                        })
                        .weak(),
                    )
                    .truncate(),
                );
            }
        });
        let mut add = None;
        egui::Frame::group(ui.style()).inner_margin(4.).show(ui, |ui| {
            if count == 0 {
                ui.set_height(height);
                if let Some(command) = self.existing {
                    let label = crate::menus::menu_label(command);
                    let button = ui
                        .add(
                            egui::Button::new(format!(
                                "등록 위치 보기 · {label}"
                            ))
                            .truncate()
                            .min_size(egui::vec2(ui.available_width(), row)),
                        )
                        .on_hover_text(format!(
                            "{label} 선택 · Shift + ↑ ↓로 순서 변경"
                        ));
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new("command_picker_existing"),
                            button.rect,
                        )
                    });
                    if button.clicked() {
                        add = Some(command);
                    }
                } else {
                    ui.weak("추가할 명령이 없습니다.");
                }
                self.offset = 0.;
                return;
            }
            // Keep the selected row visible without building offscreen buttons.
            let mut list = egui::ScrollArea::vertical()
                .id_salt("available_commands")
                .min_scrolled_height(row)
                .max_height(height)
                .auto_shrink([false, false]);
            if refresh || nav.direction != 0 || nav.find {
                let top = self.selected.unwrap_or(0) as f32
                    * (row + ui.spacing().item_spacing.y);
                let offset =
                    self.offset.clamp((top + row - height).clamp(0., top), top);
                list = list.vertical_scroll_offset(offset);
            }
            let out = list.show_rows(ui, row, count, |ui, range| {
                for index in range {
                    let command = self.candidates[index];
                    let selected = self.selected == Some(index);
                    let label =
                        format!("＋ {}", crate::menus::menu_label(command));
                    let shortcut = map.summary(command);
                    let width = ui.available_width();
                    let fits = !shortcut.is_empty()
                        && ui
                            .painter()
                            .layout_no_wrap(
                                format!("{label}   {shortcut}"),
                                egui::TextStyle::Button.resolve(ui.style()),
                                ui.visuals().text_color(),
                            )
                            .size()
                            .x
                            + 24.
                            <= width;
                    let mut button = egui::Button::new(label)
                        .selected(selected)
                        .truncate()
                        .min_size(egui::vec2(width, row));
                    if fits {
                        button = button.shortcut_text(shortcut);
                    }
                    let response = ui
                        .push_id(command, |ui| ui.add_enabled(enabled, button))
                        .inner
                        .on_hover_text(format!(
                            "{} 추가",
                            map.tooltip(command)
                        ));
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("command_picker_add", command)),
                            (response.rect, response.enabled(), ui.clip_rect()),
                        )
                    });
                    if response.clicked() {
                        add = Some(command);
                    }
                }
            });
            self.offset = out.state.offset.y;
        });
        if nav.enter && enabled && ui.is_enabled() {
            add = self.selected.map(|index| self.candidates[index]);
        }
        add
    }
}
