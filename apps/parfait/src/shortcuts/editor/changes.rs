use super::*;

pub(super) struct Snapshot {
    keys: Keymap,
    command: Command,
    slot: usize,
}

impl ShortcutEditor {
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            keys: self.draft.preferences(),
            command: self.selected,
            slot: self.slot,
        }
    }

    pub(super) fn remember(&mut self, previous: Snapshot) {
        if self.draft != previous.keys {
            self.previous = Some(previous);
        }
    }

    fn undo_edit(&mut self) {
        if let Some(previous) = self.previous.take() {
            self.draft = previous.keys;
            self.draft.copy_labels(&self.defaults);
            self.selected = previous.command;
            self.slot = previous.slot;
            self.message = None;
            self.reset_scroll = true;
        }
    }

    fn reset_selected(&mut self) {
        let command = self.selected;
        // Preflight every default. A failed reset must not lose custom keys
        // or silently displace a shortcut assigned to a different command.
        for chord in self.defaults.chords(command) {
            if self.draft.conflicts(command, chord) {
                let owners = self
                    .draft
                    .owners(chord)
                    .filter(|&c| c != command)
                    .map(|cmd| self.draft.label(cmd))
                    .collect::<Vec<_>>()
                    .join(", ");
                self.message = Some(format!(
                    "{} 키를 {owners}에서 사용 중입니다. 해당 키를 변경한 후 다시 시도하세요.",
                    chord.label()
                ));
                return;
            }
        }
        let mut next = self.draft.clone();
        for chord in self.draft.chords(command) {
            next.remove(command, chord);
        }
        for chord in self.defaults.chords(command) {
            if let Err(error) = next.assign(command, None, chord, false) {
                self.message = Some(error.label().into());
                return;
            }
        }
        self.previous = Some(self.snapshot());
        self.draft = next;
        self.slot = 0;
        self.message = None;
        self.reset_scroll = true;
    }

    pub(super) fn footer(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
        has_results: bool,
    ) -> Outcome {
        let split = ui.available_width()
            < 6. * ui.text_style_height(&egui::TextStyle::Button) * 4.6 + 30.;
        let idle = self.capture.is_none();
        let defaults = self.defaults.hint(self.selected);
        let custom = has_results && self.draft.hint(self.selected) != defaults;
        let hint = if !has_results {
            "명령을 선택하세요.".to_owned()
        } else if defaults.is_empty() {
            "이 명령의 키 지정을 모두 해제합니다.".to_owned()
        } else {
            format!("이 명령만 기본값({defaults})으로 되돌립니다.")
        };
        let actions = |ui: &mut egui::Ui,
                       enabled: bool,
                       label: &str,
                       help: &str,
                       w: f32| {
            ui.add_enabled_ui(enabled, |ui| {
                widgets::action_button(ui, label, w)
                    .on_hover_text(help)
                    .on_disabled_hover_text(help)
                    .clicked()
            })
            .inner
        };
        let restore = |editor: &mut Self, ui: &mut egui::Ui, w: f32| {
            let mut button = |enabled, label: &str, help: &str| {
                actions(ui, enabled, label, help, w)
            };
            if button(
                idle && editor.previous.is_some(),
                "되돌리기",
                "직전 단축키 변경 한 번을 취소합니다. 교체된 다른 명령의 키도 복원합니다.",
            ) {
                editor.undo_edit();
            }
            if button(idle && custom, "선택 기본값", &hint) {
                editor.reset_selected();
            }
            if button(
                idle && editor.draft != editor.defaults,
                "전체 기본값",
                "모든 단축키를 기본값으로 되돌립니다. 적용 후 닫기를 눌러야 저장됩니다.",
            ) {
                editor.previous = Some(editor.snapshot());
                editor.draft = editor.defaults.clone();
                editor.slot = 0;
                editor.message = None;
                editor.reset_scroll = true;
            }
        };
        let mut outcome = Outcome::Keep;
        let available = ui.available_width();
        if split {
            widgets::action_row(ui, |ui| {
                restore(self, ui, (available - 12.) / 3.)
            });
        }
        let width = if split {
            (available - 12.) / 3.
        } else {
            width.min((available - 30.) / 6.)
        };
        widgets::action_row(ui, |ui| {
            let apply = ui
                .add_enabled_ui(idle && self.draft.validate(), |ui| {
                    widgets::primary_button(ui, "적용 후 닫기", width)
                })
                .inner;
            let help = "현재 단축키를 저장합니다.";
            if apply.on_hover_text(help).on_disabled_hover_text(help).clicked()
            {
                outcome = Outcome::Apply;
            }
            let mut button = |enabled, label: &str, help: &str| {
                actions(ui, enabled, label, help, width)
            };
            if button(true, "취소", "편집한 내용을 저장하지 않고 닫습니다.")
            {
                outcome = Outcome::Cancel;
            }
            if button(
                idle && !self.composing,
                "도구 키…",
                "Parfait · CSP · Photoshop 도구 키를 비교하고 필요한 키만 추가합니다.",
            ) {
                ui.ctx().memory_mut(|m| m.stop_text_input());
                self.presets =
                    Some(presets::Preview::new(&self.draft, &self.defaults));
            }
            if !split {
                restore(self, ui, width);
            }
        });
        outcome
    }
}
