use super::*;
use crate::widgets::{action_button, action_row};
use egui::{Key, Modifiers};

pub(crate) struct Dialog {
    command: Command,
    draft: Library,
    selected: usize,
    name: String,
    focus: bool,
    composing: bool,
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
            command,
            draft: library.clone(),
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
            composing: false,
            confirm: None,
            message: None,
        }
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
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
            self.focus = false;
        }
        if field.changed() {
            self.message = None;
        }
    }

    fn manager(&mut self, ui: &mut egui::Ui, current: &Workspace) {
        if self.draft.0.is_empty() {
            ui.label("등록된 배치가 없습니다.");
            ui.weak("창 → 워크스페이스 → 워크스페이스 등록에서 현재 배치를 저장하세요.");
            return;
        }
        let row =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(25.);
        let height = (ui.ctx().content_rect().height() - 400.).clamp(70., 172.);
        let mut clicked = None;
        egui::ScrollArea::vertical()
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
                        .add_sized(
                            [ui.available_width(), row],
                            egui::Button::selectable(
                                index == self.selected,
                                entry.name.as_str(),
                            )
                            .shortcut_text(summary)
                            .truncate(),
                        )
                        .on_hover_text(&entry.name);
                    if response.clicked() {
                        clicked = Some(index);
                    }
                }
            });
        if let Some(index) = clicked {
            self.select(index);
        }
        let entry = &self.draft.0[self.selected];
        let detached = entry
            .layout
            .panels
            .iter()
            .filter(|p| {
                p.visible
                    && matches!(
                        p.location,
                        Location::Window | Location::Floating
                    )
            })
            .count();
        ui.weak(format!(
            "왼쪽 {:.0} · 오른쪽 {:.0} · 분리 팔레트 {detached}개",
            entry.layout.left_width, entry.layout.right_width
        ));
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
            ui.label(prompt);
            ui.horizontal(|ui| {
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
        let renamed = self.name != self.draft.0[self.selected].name;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(renamed, egui::Button::new("이름 변경")).clicked()
            {
                match self.draft.name(&self.name, Some(self.selected)) {
                    Ok(name) => {
                        self.draft.0[self.selected].name = name;
                        self.select(self.selected);
                    }
                    Err(reason) => self.message = Some(reason),
                }
            }
            if ui
                .add_enabled(!renamed, egui::Button::new("현재 배치로 교체"))
                .clicked()
            {
                self.confirm = Some(Change::Replace);
            }
            if ui.add_enabled(!renamed, egui::Button::new("삭제")).clicked() {
                self.confirm = Some(Change::Delete);
            }
        });
        if self.message.is_none() && renamed {
            ui.weak("이름 변경을 눌러 새 이름을 반영하세요.");
        }
    }

    fn ui(&mut self, ctx: &egui::Context, current: &Workspace) -> Action {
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
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            && !ime
            && self.confirm.take().is_none()
        {
            return Action::Cancel;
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
        let width = (ctx.content_rect().width() - 60.).clamp(340., 540.);
        crate::editor_window::window(ctx,self.command,width)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(width);
                let available = (ctx.content_rect().bottom() - ui.cursor().top() - 70.).max(120.);
                egui::ScrollArea::vertical()
                    .id_salt("workspace_details")
                    .max_height(available)
                    .auto_shrink([false,true])
                    .show(ui, |ui| {
                        if register {
                            ui.label("현재 팔레트의 위치, 크기, 표시 상태와 불투명도를 저장합니다.");
                            self.name_field(ui);
                            let count = self.draft.0.len();
                            ui.weak(format!("{count} / {LIMIT}개 등록됨 · 그림과 단축키는 유지됩니다."));
                        } else {
                            ui.label("변경은 저장하거나 전환할 때 반영됩니다.");
                            self.manager(ui,current);
                        }
                        if let Some(reason) = self.message {
                            ui.colored_label(egui::Color32::LIGHT_RED,reason);
                        }
                    });
                ui.separator();
                let selected = self.draft.0.get(self.selected);
                let ready = self.confirm.is_none() && !ime
                    && (register || selected.is_none_or(|entry|entry.name==self.name));
                action_row(ui, |ui| {
                    let button = |ui:&mut egui::Ui, label, enabled| {
                        ui.add_enabled_ui(enabled,|ui| action_button(ui,label,76.)).inner.clicked()
                    };
                    if action_button(ui,"취소",76.).clicked() {
                        action = Action::Cancel;
                    } else if !register && button(ui,"전환",ready && selected.is_some()) {
                        action = Action::Switch;
                    } else if button(ui,if register{"등록"}else{"저장"},ready)
                        || (ready && enter) {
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
        let action = dialog.ui(ctx, &self.workspace);
        match action {
            Action::Cancel => return,
            Action::Keep => {}
            Action::Save | Action::Switch => {
                let switch = matches!(action, Action::Switch)
                    .then(|| dialog.draft.0[dialog.selected].layout.clone());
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
