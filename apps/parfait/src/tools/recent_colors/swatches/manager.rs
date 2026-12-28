use super::super::exchange::Format;
use super::*;
use crate::file_dialog::GuardedDialog;
use crate::tools::recent_colors::sets::{MAX_SETS, NAME_LEN};
use egui::{Event, ImeEvent, Modifiers};

// A single bounded checkpoint. Browsing sets does not invalidate it.
pub(super) struct LastImport {
    before: ColorSets,
    after: ColorSets,
    format: Format,
    history_first: bool,
    selected: Option<usize>,
    source: Option<Ink>,
    use_color: Option<Ink>,
}

#[derive(Default)]
pub(super) struct Manager {
    rename: Option<String>,
    notice: Option<String>,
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
        self.manager.notice = None;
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

    pub(super) fn has_message(&self) -> bool {
        self.error.is_some()
            || self.manager.notice.is_some()
            || self.last_import.is_some()
    }

    pub(super) fn ready_for_import(&self) -> bool {
        self.manager.rename.is_none() && self.can_apply()
    }

    pub(super) fn stage_palette(&mut self, path: &std::path::Path) {
        self.error = None;
        self.manager.notice = None;
        let before = self.draft.clone();
        match self.draft.import_palette(path) {
            Ok((colors, sets)) => {
                self.last_import = Some(Box::new(LastImport {
                    before,
                    after: self.draft.clone(),
                    format: self.export_format,
                    history_first: self.history_first,
                    selected: self.selected,
                    source: self.source,
                    use_color: self.use_color,
                }));
                self.export_format =
                    Format::for_input(path).unwrap_or_default();
                self.reset_selection();
                self.use_color = self.draft.pins().0.first().copied();
                self.history_first = false;
                let note = if self.export_format == Format::Act {
                    " · 투명 정보 제외"
                } else {
                    ""
                };
                self.manager.notice =
                    Some(format!("{colors}색 · {sets}세트 · 저장 전{note}"));
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn import_status(&mut self, ui: &mut Ui) {
        self.last_import = self
            .last_import
            .take()
            .filter(|last| last.after.same_contents(&self.draft));
        if !self.has_message() {
            return;
        }
        ui.horizontal(|ui| {
            if self.last_import.is_some()
                && set_button(
                    ui,
                    Icon::Undo,
                    "마지막 색상표 가져오기 취소 · Undo import",
                    self.ready_for_import(),
                    "이름 변경이나 삭제를 먼저 마쳐 주세요.",
                )
                && let Some(last) = self.last_import.take()
            {
                self.draft = last.before;
                self.export_format = last.format;
                self.history_first = last.history_first;
                self.selected = last.selected;
                self.source = last.source;
                self.use_color = last.use_color;
                self.manager = Manager::default();
                self.manager.notice =
                    Some("마지막에 가져온 색상표를 취소했습니다.".into());
                self.error = None;
            }
            if let Some(error) = &self.error {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(error)
                            .color(ui.visuals().error_fg_color),
                    )
                    .truncate(),
                )
                .on_hover_text(error);
            } else {
                let notice = self
                    .manager
                    .notice
                    .as_deref()
                    .unwrap_or("마지막 색상표 가져오기 취소");
                ui.add(egui::Label::new(notice).truncate())
                    .on_hover_text(notice);
            }
        });
    }

    fn exchange_ui(&mut self, ui: &mut Ui) {
        let ready = self.ready_for_import();
        let (import, export) = ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            ui.spacing_mut().interact_size.y = button_height(ui);
            let width = ((ui.available_width() - 88.) / 2.).min(124.);
            let import = exchange_button(
                ui, width, "가져오기…", ready, self.draft.len() < MAX_SETS,
                concat!("Photoshop RGB (.aco) · ACT · GPL · JASC PAL · HEX\n",
                    "RGB 순서대로 새 세트를 만듭니다. 24색 또는 중복색에서 나눕니다.\n",
                    "ACO는 8비트로 반올림합니다. 이름·열 수·ACT 투명 정보는 제외합니다.\nHEX는 한 줄에 RRGGBB 또는 #RRGGBB 한 색입니다."),
                "최대 16세트까지 저장할 수 있습니다.",
            );
            let export = exchange_button(
                ui, width, "내보내기…", ready, !self.draft.pins().0.is_empty(),
                "현재 세트를 오른쪽 형식으로 저장합니다. 편집을 취소해도 파일은 유지됩니다.",
                "먼저 견본을 추가하세요.",
            );
            let w = ui.available_width();
            let combo = egui::ComboBox::from_id_salt("export_format")
                .selected_text(self.export_format.extension().to_uppercase())
                .width(w)
                .truncate()
                .show_ui(ui, |ui| {
                    for format in Format::ALL {
                        let choice = ui.selectable_value(
                            &mut self.export_format,
                            format,
                            format!("{} · .{}", format.description(), format.extension()),
                        );
                        #[cfg(test)]
                        ui.data_mut(|d| d.insert_temp(egui::Id::new(("format", format.extension())), choice.rect));
                        let _ = choice;
                    }
                }).response.on_hover_text("내보낼 형식 · GPL / ACO / ACT / JASC PAL / HEX");
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new("export_format"), combo.rect));
            let _ = combo;
            (import, export)
        }).inner;
        if !import && !export {
            return;
        }
        let picker = rfd::FileDialog::new();
        if import {
            let Some(path) = picker
                .add_filter(
                    "RGB 색상표 · Swatches",
                    &Format::ALL.map(Format::extension),
                )
                .add_filter("Adobe · Photoshop RGB", &["aco", "act"])
                .add_filter("GIMP · JASC · HEX", &["gpl", "pal", "hex"])
                .set_title("견본 가져오기")
                .guarded(ui.ctx())
                .pick_file()
            else {
                return;
            };
            self.stage_palette(&path);
            return;
        }
        let result = {
            let filename: String = self
                .draft
                .name()
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || matches!(c, '-' | '_' | ' ') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let format = self.export_format;
            let ext = format.extension();
            let Some(path) = picker
                .add_filter(format.description(), &[ext])
                .set_title("현재 세트 내보내기")
                .set_file_name(format!("Parfait-{filename}.{ext}"))
                .guarded(ui.ctx())
                .save_file()
            else {
                return;
            };
            self.draft.export_palette(&path, format).map(|()| {
                format!(
                    "{}색을 .{ext} 파일에 저장했습니다.",
                    self.draft.pins().0.len()
                )
            })
        };
        self.error = None;
        self.manager.notice = None;
        match result {
            Ok(message) => self.manager.notice = Some(message),
            Err(error) => self.error = Some(error.to_string()),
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
            let width = (ui.available_width() - 118.).max(64.);
            if self.draft.selector(ui, width, "set_combo") {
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
        self.exchange_ui(ui);
        self.import_status(ui);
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

fn exchange_button(
    ui: &mut Ui,
    width: f32,
    label: &'static str,
    ready: bool,
    enabled: bool,
    help: &str,
    why: &str,
) -> bool {
    let response = ui
        .add_enabled_ui(ready && enabled, |ui| {
            ui.add_sized([width, 24.], egui::Button::new(label).truncate())
        })
        .inner
        .on_hover_text(help)
        .on_disabled_hover_text(if ready {
            why
        } else {
            "이름 변경이나 삭제를 먼저 마쳐 주세요."
        });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(
            egui::Id::new(("set_action", label)),
            (response.rect, response.enabled()),
        )
    });
    response.clicked()
}
