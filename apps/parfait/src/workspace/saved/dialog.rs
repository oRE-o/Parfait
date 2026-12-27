use super::*;
use crate::widgets::{action_button, action_row};
use egui::{Key, Modifiers};

pub(crate) struct Dialog {
    command: Command,
    draft: Library,
    templates: bool,
    picker: presets::Picker,
    exchange: Option<exchange::Exchange>,
    selected: usize,
    name: String,
    focus: bool,
    reveal: bool,
    focus_row: bool,
    composing: bool,
    keys: crate::widgets::dialog_keys::DialogKeys,
    confirm: Option<Change>,
    message: Option<&'static str>,
}

#[derive(Clone, Copy)]
enum Change {
    Delete,
    Replace,
}

enum Action {
    Keep,
    Cancel,
    Save,
    Switch,
}

impl Dialog {
    pub(crate) fn preview_file(
        &mut self,
        path: &std::path::Path,
        screen: egui::Rect,
    ) {
        if let Some(files) = &mut self.exchange {
            files.read(path, &self.draft, screen);
        }
    }

    fn show_exchange(&mut self) {
        self.exchange = Some(exchange::Exchange::default());
    }

    pub(super) fn new(
        command: Command,
        library: &Library,
        current: &Workspace,
    ) -> Self {
        let selected = library
            .0
            .iter()
            .position(|entry| entry.layout.same_preferences(current))
            .unwrap_or(0);
        let register = command == Command::RegisterWorkspace;
        Self {
            command: if register { command } else { Command::ManageWorkspaces },
            draft: library.clone(),
            templates: !register
                && (!matches!(
                    command,
                    Command::ManageWorkspaces | Command::WorkspaceFiles
                ) || library.0.is_empty()),
            picker: presets::Picker::new(current, command),
            exchange: (command == Command::WorkspaceFiles)
                .then(exchange::Exchange::direct),
            selected,
            name: if register {
                String::new()
            } else {
                library
                    .0
                    .get(selected)
                    .map(|e| e.name.clone())
                    .unwrap_or_default()
            },
            focus: register,
            reveal: !register,
            focus_row: !register,
            composing: false,
            keys: Default::default(),
            confirm: None,
            message: None,
        }
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
        self.reveal = true;
        self.name =
            self.draft.0.get(index).map(|e| e.name.clone()).unwrap_or_default();
        self.confirm = None;
        self.message = None;
    }

    fn name_field(&mut self, ui: &mut egui::Ui) {
        let field = ui
            .horizontal(|ui| {
                ui.label("이름");
                ui.add(
                    egui::TextEdit::singleline(&mut self.name)
                        .char_limit(NAME_LIMIT)
                        .hint_text("예) 선화, 채색")
                        .desired_width(ui.available_width()),
                )
            })
            .inner;
        if self.composing {
            field.request_focus();
        }
        if self.focus {
            field.request_focus();
            if let Some(mut state) =
                egui::TextEdit::load_state(ui.ctx(), field.id)
            {
                state.cursor.set_char_range(Some(
                    egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(self.name.chars().count()),
                    ),
                ));
                state.store(ui.ctx(), field.id);
            }
            self.focus = false;
        }
        if field.changed() {
            self.message = None;
        }
    }

    fn editing_name(&self) -> bool {
        self.draft
            .0
            .get(self.selected)
            .is_some_and(|entry| entry.name != self.name)
    }

    fn rename(&mut self) {
        match self.draft.name(&self.name, Some(self.selected)) {
            Ok(name) => {
                self.draft.0[self.selected].name = name;
                self.select(self.selected);
            }
            Err(reason) => {
                self.message = Some(reason);
                self.focus = true;
            }
        }
    }

    fn navigate(&mut self, ctx: &egui::Context) {
        let Some(last) = self.draft.0.len().checked_sub(1) else {
            return;
        };
        if self.confirm.is_some() || self.editing_name() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
            self.focus = true;
            self.reveal = true;
            return;
        }
        if ctx.text_edit_focused() {
            return;
        }
        let target = ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::Home) {
                Some(0)
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                Some(last)
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                Some(self.selected.saturating_sub(1))
            } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                Some((self.selected + 1).min(last))
            } else {
                None
            }
        });
        if let Some(index) = target {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            self.select(index);
            self.focus_row = true;
        }
    }

    fn manager(
        &mut self,
        ui: &mut egui::Ui,
        current: &Workspace,
        ime: bool,
        action: &mut Action,
    ) {
        if self.draft.0.is_empty() {
            ui.label("등록된 배치가 없습니다.");
            ui.weak("창 → 워크스페이스 → 워크스페이스 등록에서 현재 배치를 저장하세요.");
            return;
        }
        let row =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(25.);
        let height = (ui.ctx().content_rect().height() - 400.).clamp(70., 172.);
        let mut clicked = None;
        let mut selected_rect = None;
        let selectable = !ime && !self.editing_name() && self.confirm.is_none();
        let list = egui::ScrollArea::vertical()
            .id_salt("workspace_entries")
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (index, entry) in self.draft.0.iter().enumerate() {
                    let count = entry
                        .layout
                        .panels
                        .iter()
                        .filter(|p| p.visible)
                        .count();
                    let summary = if entry.layout.same_preferences(current) {
                        "현재 배치".to_owned()
                    } else {
                        format!("팔레트 {count}개")
                    };
                    let response = ui
                        .add_enabled_ui(selectable, |ui| {
                            ui.add_sized(
                                [ui.available_width(), row],
                                egui::Button::selectable(
                                    index == self.selected,
                                    entry.name.as_str(),
                                )
                                .shortcut_text(summary)
                                .truncate(),
                            )
                        })
                        .inner
                        .on_hover_text(format!(
                            "{} · 두 번 눌러 전환 · F2 이름 변경",
                            entry.name
                        ));
                    if index == self.selected {
                        selected_rect = Some(response.rect);
                        if self.focus_row && selectable && !self.focus {
                            response.request_focus();
                            self.focus_row = false;
                        }
                        if self.reveal {
                            response.scroll_to_me_animation(
                                None,
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                    }
                    if response.clicked() {
                        clicked = Some(index);
                        if index == self.selected
                            && (response.double_clicked()
                                || response.has_focus()
                                    && ui.input(|i| i.key_pressed(Key::Enter)))
                        {
                            *action = Action::Switch;
                        }
                    }
                }
            });
        if selected_rect.is_some_and(|r| list.inner_rect.contains(r.center())) {
            self.reveal = false;
        }
        if let Some(index) = clicked {
            self.select(index);
            // Keep the row under the pointer for a second click.
            self.reveal = false;
        }
        let entry = &self.draft.0[self.selected];
        entry.layout.layout_preview(ui);
        if let Some(change) = self.confirm {
            let (prompt, button) = match change {
                Change::Delete => {
                    ("선택한 배치를 목록에서 삭제할까요?", "삭제 확인")
                }
                Change::Replace => (
                    "선택한 배치를 현재 팔레트 구성으로 바꿀까요?",
                    "교체 확인",
                ),
            };
            ui.add(
                egui::Label::new(format!("‘{}’ · {prompt}", entry.name)).wrap(),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button(button).clicked() {
                    match change {
                        Change::Delete => {
                            self.draft.0.remove(self.selected);
                            self.select(
                                self.selected
                                    .min(self.draft.0.len().saturating_sub(1)),
                            );
                        }
                        Change::Replace => {
                            self.draft.0[self.selected].layout =
                                current.snapshot();
                            self.confirm = None;
                        }
                    }
                }
                if ui.button("돌아가기").clicked() {
                    self.confirm = None;
                }
            });
            return;
        }
        self.name_field(ui);
        let renamed = self.editing_name();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(renamed && !ime, egui::Button::new("이름 변경"))
                .clicked()
            {
                self.rename();
            }
            if renamed && !ime && ui.button("이름 되돌리기").clicked() {
                self.select(self.selected);
            }
            if ui
                .add_enabled(
                    !renamed && !ime,
                    egui::Button::new("현재 배치로 교체"),
                )
                .clicked()
            {
                self.confirm = Some(Change::Replace);
            }
            if ui
                .add_enabled(!renamed && !ime, egui::Button::new("삭제"))
                .clicked()
            {
                self.confirm = Some(Change::Delete);
            }
        });
        if self.draft.0.len() > 1 && !renamed && self.confirm.is_none() {
            ui.horizontal_wrapped(|ui| {
                ui.weak("순서");
                let last = self.draft.0.len() - 1;
                for (label, target) in [
                    ("위로", self.selected.saturating_sub(1)),
                    ("아래로", (self.selected + 1).min(last)),
                ] {
                    if ui
                        .add_enabled(
                            !ime && target != self.selected,
                            egui::Button::new(label),
                        )
                        .clicked()
                    {
                        self.draft.0.swap(target, self.selected);
                        self.select(target);
                        ui.ctx().request_repaint();
                    }
                }
            });
        }
        if self.message.is_none() {
            ui.weak(if renamed {
                "Enter로 이름 변경 · Esc로 이름 되돌리기"
            } else {
                "변경은 저장하거나 전환할 때 반영됩니다."
            });
        }
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        current: &Workspace,
        saved: &Library,
    ) -> Action {
        if let Some(mut exchange) = self.exchange.take() {
            match exchange.show(ctx, current, &self.draft, self.selected) {
                exchange::Action::Keep => self.exchange = Some(exchange),
                exchange::Action::Back => self.focus_row = true,
                exchange::Action::Cancel => return Action::Cancel,
                exchange::Action::Add(entry) => {
                    self.draft.0.push(*entry);
                    self.templates = false;
                    self.select(self.draft.0.len() - 1);
                    self.focus_row = true;
                }
            }
            return Action::Keep;
        }
        let register = self.command == Command::RegisterWorkspace;
        let mut action = Action::Keep;
        let mut open = true;
        let mut ime = self.composing;
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit {
                        text, ..
                    }) => {
                        self.composing = !text.is_empty();
                        ime = true;
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        self.composing = false;
                        ime = true;
                    }
                    _ => {}
                }
            }
        });
        let submit = self.keys.apply_shortcut(ctx)
            && !ime
            && self.confirm.is_none()
            && !ctx.input(|i| i.key_pressed(Key::Escape));
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            && !ime
        {
            if !register && self.editing_name() {
                self.select(self.selected);
                self.focus_row = true;
            } else if self.confirm.take().is_none() {
                return Action::Cancel;
            }
        }
        if self.templates && !ime {
            self.focus_row |= self.picker.navigate(ctx);
        } else if !register && !ime {
            self.navigate(ctx);
            if self.editing_name()
                && (submit
                    || (ctx.text_edit_focused()
                        && ctx.input_mut(|i| {
                            i.consume_key(Modifiers::NONE, Key::Enter)
                        })))
            {
                self.rename();
                if !self.editing_name() {
                    ctx.memory_mut(|m| m.stop_text_input());
                    self.focus_row = true;
                }
            }
        }
        if ime {
            // A candidate confirmation must not register or close the dialog.
            ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Enter);
                i.consume_key(Modifiers::NONE, Key::ArrowUp);
                i.consume_key(Modifiers::NONE, Key::ArrowDown);
            });
        }
        let enter = register
            && !ime
            && ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let width = (ctx.content_rect().width() - 44.).clamp(260., 540.);
        crate::editor_window::window(ctx, self.command, width)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(width);
                if !register {
                    ui.horizontal_wrapped(|ui| {
                        let can_switch = !ime && !self.editing_name()
                            && self.confirm.is_none() && &self.draft == saved;
                        let mine = ui.selectable_label(!self.templates, format!("내 배치  {}", self.draft.0.len()));
                        if mine.clicked() && self.templates && can_switch {
                            self.templates = false;
                            self.focus_row = true;
                            self.reveal = true;
                        }
                        let tab = ui.add_enabled(can_switch,
                            egui::Button::selectable(self.templates,"추천 배치"))
                            .on_disabled_hover_text("내 배치 변경을 저장하거나 취소한 뒤 선택하세요.");
                        if tab.clicked() && !self.templates {
                            self.templates = true;
                            self.focus_row = true;
                        }
                        let files=ui.add_enabled(!ime && self.confirm.is_none() && !self.editing_name(), egui::Button::new("파일…"))
                            .on_hover_text("배치 하나를 가져오거나 내보냅니다 (.playout).");
                        if files.clicked() {
                            ctx.memory_mut(|m|m.stop_text_input());
                            self.show_exchange();
                        }
                    });
                    ui.separator();
                }
                let available = (ctx.content_rect().bottom()
                    - ui.cursor().top() - 70.).max(120.);
                let _body = egui::ScrollArea::vertical()
                    .id_salt(("workspace_details",self.templates))
                    .max_height(available)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if register {
                            current.layout_preview(ui);
                            ui.label("팔레트의 위치, 크기, 표시 상태와 불투명도를 저장합니다.");
                            self.name_field(ui);
                            let count = self.draft.0.len();
                            ui.weak(format!(
                                "{count} / {LIMIT}개 등록됨 · 그림과 단축키는 유지됩니다."
                            ));
                        } else if self.templates {
                            let focus = std::mem::take(&mut self.focus_row);
                            if self.picker.show(ui, focus) && !ime {
                                action = Action::Switch;
                            }
                        } else {
                            ui.label("↑ ↓ 선택 · F2 이름 변경 · Enter 또는 두 번 눌러 전환");
                            self.manager(ui, current, ime, &mut action);
                        }
                        if let Some(reason) = self.message {
                            ui.colored_label(egui::Color32::LIGHT_RED, reason);
                        }
                    });
                #[cfg(test)]
                ui.data_mut(|d|d.insert_temp(egui::Id::new("workspace_width"),(_body.content_size.x,_body.inner_rect.width())));
                ui.separator();
                let ready = self.confirm.is_none() && !ime
                    && (register || !self.editing_name());
                action_row(ui, |ui| {
                    let key=crate::widgets::dialog_keys::APPLY;
                    let dirty=&self.draft!=saved;
                    let cancel = action_button(ui, "취소", 76.).on_hover_text("변경 취소 · Esc").clicked();
                    let switch = !register && ui.add_enabled_ui(
                        ready && (self.templates || !self.draft.0.is_empty()),
                        |ui| crate::widgets::primary_button(ui, "전환", 76.)
                            .on_hover_text("목록 변경을 저장하고 선택한 배치로 전환합니다.")
                    ).inner.clicked();
                    let save = !self.templates && ui.add_enabled_ui(ready,|ui|{
                        if register {
                            crate::widgets::primary_button(ui,"등록",76.).on_hover_text(format!("현재 배치 등록 · {key}"))
                        } else {
                            action_button(ui,"저장",76.).on_hover_text(format!("작업 화면을 유지하고 목록만 저장 · {key}"))
                        }
                    }).inner.clicked();
                    if ui.available_width()>120. {
                        if dirty && !register {
                            ui.colored_label(ui.visuals().selection.stroke.color,"변경됨");
                        } else if self.templates {
                            ui.weak(format!("{key} 전환"));
                        } else {
                            ui.weak(key);
                        }
                    }
                    if cancel {
                        action = Action::Cancel;
                    } else if switch || (ready && submit && self.templates) {
                        action = Action::Switch;
                    } else if save || (ready && (enter || submit)) {
                        action = Action::Save;
                    }
                });
            });
        if !open {
            return Action::Cancel;
        }
        if register && matches!(action, Action::Save) {
            match self.draft.name(&self.name, None) {
                Ok(name) => self
                    .draft
                    .0
                    .push(Entry { name, layout: current.snapshot() }),
                Err(reason) => {
                    self.message = Some(reason);
                    self.focus = true;
                    return Action::Keep;
                }
            }
        }
        action
    }
}

impl Parfait {
    pub(crate) fn workspace_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.layouts.dialog.take() else {
            return;
        };
        let action = dialog.ui(ctx, &self.workspace, &self.layouts.library);
        match action {
            Action::Cancel => return,
            Action::Keep => {}
            Action::Save | Action::Switch => {
                let switch = matches!(action, Action::Switch).then(|| {
                    if dialog.templates {
                        dialog.picker.layout(&self.workspace)
                    } else {
                        dialog.draft.0[dialog.selected].layout.clone()
                    }
                });
                if self.commit_layouts(ctx, dialog.draft.clone(), switch) {
                    return;
                }
                if dialog.command == Command::RegisterWorkspace {
                    dialog.draft.0.pop();
                }
                dialog.message = Some(
                    "저장하지 못했습니다. 기존 배치를 유지합니다. 다시 시도해 주세요.",
                );
                self.error = None;
            }
        }
        self.layouts.dialog = Some(dialog);
    }
}
