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
            self.draft.refresh();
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
                    .map(crate::menus::menu_label)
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
        let width = width.min((ui.available_width() - 24.) / 5.);
        let mut outcome = Outcome::Keep;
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
        widgets::action_row(ui, |ui| {
            let mut button = |enabled: bool, label: &str, help: &str| {
                ui.add_enabled_ui(enabled, |ui| {
                    widgets::action_button(ui, label, width)
                        .on_hover_text(help)
                        .on_disabled_hover_text(help)
                        .clicked()
                })
                .inner
            };
            if button(
                idle && self.draft.validate(),
                "적용 후 닫기",
                "현재 단축키를 저장합니다.",
            ) {
                outcome = Outcome::Apply;
            }
            if button(true, "취소", "편집한 내용을 저장하지 않고 닫습니다.")
            {
                outcome = Outcome::Cancel;
            }
            if button(
                idle && self.previous.is_some(),
                "되돌리기",
                "직전 단축키 변경 한 번을 취소합니다. 교체된 다른 명령의 키도 복원합니다.",
            ) {
                self.undo_edit();
            }
            if button(idle && custom, "선택 기본값", &hint) {
                self.reset_selected();
            }
            if button(
                idle && self.draft != self.defaults,
                "전체 기본값",
                "모든 단축키를 기본값으로 되돌립니다. 적용 후 닫기를 눌러야 저장됩니다.",
            ) {
                self.previous = Some(self.snapshot());
                self.draft = self.defaults.clone();
                self.slot = 0;
                self.message = None;
                self.reset_scroll = true;
            }
        });
        outcome
    }
}
