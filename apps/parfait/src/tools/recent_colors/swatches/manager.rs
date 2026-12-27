use super::*;
use crate::tools::recent_colors::sets::{MAX_SETS, NAME_LEN};
use egui::{Event, ImeEvent, Modifiers};

#[derive(Default)]
pub(super) struct Manager {
    rename: Option<String>,
    focus: bool,
    composing: bool,
    confirm: bool,
    keys: widgets::dialog_keys::DialogKeys,
}

impl SwatchDialog {
    fn reset_selection(&mut self) {
        self.selected = (!self.draft.pins().0.is_empty()).then_some(0);
        self.use_color = None;
        self.error = None;
        self.manager = Manager::default();
    }

    fn start_rename(&mut self) {
        self.manager.rename = Some(self.draft.name().to_owned());
        self.manager.focus = true;
        self.error = None;
    }

    fn finish_rename(&mut self) -> bool {
        let Some(name) = &self.manager.rename else {
            return true;
        };
        if let Err(message) = self.draft.rename(name) {
            self.error = Some(message.into());
            self.manager.focus = true;
            return false;
        }
        self.manager = Manager::default();
        self.error = None;
        true
    }

    // Escape peels off one layer. An IME confirmation must not submit a draft.
    pub(super) fn keys(&mut self, ctx: &egui::Context) -> (bool, bool) {
        if !ctx.text_edit_focused() {
            self.manager.composing = false;
        }
        let mut ime = self.manager.composing;
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    Event::Ime(ImeEvent::Preedit { text, .. }) => {
                        self.manager.composing = !text.is_empty();
                        ime = true;
                    }
                    Event::Ime(ImeEvent::Commit(_)) => {
                        self.manager.composing = false;
                        ime = true;
                    }
                    _ => {}
                }
            }
        });
        if ime {
            ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Enter);
                i.consume_key(Modifiers::COMMAND, Key::Enter);
            });
            return (false, false);
        }
        if egui::Popup::is_any_open(ctx) {
            return (false, false);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.manager.rename.is_some() || self.manager.confirm {
                self.manager = Manager::default();
                self.error = None;
                return (false, false);
            }
            return (true, false);
        }
        let save = self.manager.keys.apply_shortcut(ctx);
        if self.manager.confirm {
            return (false, false);
        }
        if self.manager.rename.is_some()
            && ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
        {
            if self.finish_rename() {
                ctx.memory_mut(|m| m.stop_text_input());
            }
        } else if self.manager.rename.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
        {
            self.start_rename();
        }
        (false, save)
    }

    pub(super) fn can_apply(&self) -> bool {
        !self.manager.confirm && !self.manager.composing
    }

    pub(super) fn prepare_save(&mut self) -> bool {
        self.can_apply() && self.finish_rename()
    }

    fn name_ui(&mut self, ui: &mut Ui) {
        let name = self.manager.rename.as_mut().unwrap();
        let field = ui.add(
            egui::TextEdit::singleline(name)
                .id_salt("swatch_set_name")
                .hint_text("세트 이름")
                .char_limit(NAME_LEN)
                .desired_width((ui.available_width() - 78.).max(60.)),
        );
        if std::mem::take(&mut self.manager.focus) {
            field.request_focus();
            if let Some(mut state) =
                egui::TextEdit::load_state(ui.ctx(), field.id)
            {
                state.cursor.set_char_range(Some(
                    egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(name.chars().count()),
                    ),
                ));
                state.store(ui.ctx(), field.id);
            }
        }
        if field.changed() {
            self.error = None;
        }
        if set_button(
            ui,
            Icon::Check,
            "이름 적용",
            !self.manager.composing,
            "입력을 마쳐 주세요.",
        ) {
            self.finish_rename();
        }
        if set_button(ui, Icon::Close, "이름 되돌리기", true, "") {
            self.manager = Manager::default();
            self.error = None;
        }
    }

    pub(super) fn manager_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            if self.manager.confirm {
                ui.add_sized(
                    [(ui.available_width() - 62.).max(60.), 25.],
                    egui::Label::new(format!(
                        "세트를 삭제할까요?  ·  {}",
                        self.draft.name()
                    ))
                    .truncate(),
                )
                .on_hover_text(self.draft.name());
                if set_button(ui, Icon::Trash, "세트 삭제 확인", true, "")
                {
                    self.draft.remove();
                    self.reset_selection();
                }
                if set_button(ui, Icon::Close, "세트 삭제 취소", true, "")
                {
                    self.manager.confirm = false;
                }
                return;
            }
            if self.manager.rename.is_some() {
                self.name_ui(ui);
                return;
            }
            let mut index = self.draft.index();
            let width = (ui.available_width() - 118.).max(64.);
            // ComboBox::width sets a minimum. Reserve the four buttons even
            // when a long set name would otherwise stretch the whole window.
            let combo = ui
                .allocate_ui(egui::vec2(width, 25.), |ui| {
                    ui.set_width(width);
                    egui::ComboBox::from_id_salt("swatch_set")
                        .width(width)
                        .truncate()
                        .selected_text(self.draft.name())
                        .show_ui(ui, |ui| {
                            ui.set_width((width - 14.).max(64.));
                            for (i, (name, count)) in
                                self.draft.labels().enumerate()
                            {
                                let option = ui
                                    .add(
                                        egui::Button::selectable(
                                            index == i,
                                            format!("{name}  ·  {count}"),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(name);
                                #[cfg(test)]
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new(("set_choice", i)),
                                        option.rect,
                                    )
                                });
                                if option.clicked() {
                                    index = i;
                                    ui.close();
                                }
                            }
                        })
                        .response
                })
                .inner
                .on_hover_text(format!(
                    "{} · {} / {MAX_SETS} 세트",
                    self.draft.name(),
                    self.draft.len()
                ));
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("set_combo"), combo.rect)
            });
            let _ = combo;
            if index != self.draft.index() {
                self.draft.select(index);
                self.reset_selection();
            }
            let room = self.draft.len() < MAX_SETS;
            let full = "세트를 16개까지 저장할 수 있습니다.";
            let new = set_button(ui, Icon::Plus, "새 세트", room, full);
            let copy = set_button(ui, Icon::Copy, "세트 복제", room, full);
            let rename =
                set_button(ui, Icon::Pencil, "이름 변경 · F2", true, "");
            if new || copy {
                self.draft.add(copy);
                self.reset_selection();
                self.start_rename();
            } else if rename {
                self.start_rename();
            }
            if set_button(
                ui,
                Icon::Trash,
                "세트 삭제",
                self.draft.len() > 1,
                "세트가 하나 이상 필요합니다.",
            ) {
                self.manager.confirm = true;
            }
        });
        if let Some(error) = &self.error {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(error)
                        .color(ui.visuals().error_fg_color),
                )
                .truncate(),
            )
            .on_hover_text(error);
        }
    }
}

fn set_button(
    ui: &mut Ui,
    kind: Icon,
    label: &'static str,
    enabled: bool,
    reason: &str,
) -> bool {
    let response = ui
        .add_enabled_ui(enabled, |ui| widgets::icon(ui, kind, false, label))
        .inner
        .on_disabled_hover_text(reason);
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(
            egui::Id::new(("set_action", label)),
            (response.rect, response.enabled()),
        )
    });
    response.clicked()
}
