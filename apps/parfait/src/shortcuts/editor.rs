use super::{Category, Chord, Command, Keymap};
use crate::{app::Parfait, widgets};
mod changes;
mod exchange;
mod navigation;
mod presets;
mod search;
mod ui;
use eframe::egui::{self, Key};
use search::AssignmentFilter;

pub struct ShortcutEditor {
    pub draft: Keymap,
    pub query: String,
    pub category: Option<Category>,
    pub selected: Command,
    pub slot: usize,
    assignment: AssignmentFilter,
    defaults: Keymap,
    previous: Option<changes::Snapshot>,
    presets: Option<presets::Preview>,
    exchange: Option<exchange::Exchange>,
    focus_search: bool,
    reset_scroll: bool,
    row_id: Option<egui::Id>,
    focus_row: bool,
    composing: bool,
    capture: Option<Capture>,
    message: Option<String>,
}
struct Capture {
    old: Option<Chord>,
    candidate: Option<Chord>,
}
enum Outcome {
    Keep,
    Apply,
    Cancel,
}

impl ShortcutEditor {
    pub fn new(keymap: &Keymap) -> Self {
        let mut defaults = Keymap::default();
        defaults.copy_labels(keymap);
        Self {
            draft: keymap.clone(),
            query: String::new(),
            category: None,
            selected: Command::Undo,
            slot: 0,
            assignment: AssignmentFilter::All,
            defaults,
            previous: None,
            presets: None,
            exchange: None,
            focus_search: true,
            reset_scroll: true,
            row_id: None,
            focus_row: false,
            composing: false,
            capture: None,
            message: None,
        }
    }
    pub(crate) fn show_exchange(&mut self) {
        self.exchange = Some(exchange::Exchange::default());
    }
    pub(crate) fn show_tool_presets(&mut self) {
        self.presets = Some(presets::Preview::new(&self.draft, &self.defaults));
    }

    pub(crate) fn is_capturing(&self) -> bool {
        self.capture.is_some()
    }
    fn begin_capture(&mut self, old: Option<Chord>) {
        self.composing = false;
        self.capture = Some(Capture { old, candidate: None });
        self.message = None;
    }
    pub(crate) fn preview_shortcut_file(
        &mut self,
        path: &std::path::Path,
        brushes: &[crate::brushes::Preset],
    ) {
        if let Some(exchange) = &mut self.exchange {
            exchange.read(path, brushes);
        }
    }

    pub(crate) fn preview_swap(&mut self) {
        let old = self.draft.chords(self.selected).next();
        self.begin_capture(old);
        self.capture.as_mut().unwrap().candidate =
            Some(Chord::new(Key::Y, true, false, false));
    }

    fn swap_candidate(&mut self) {
        let Some(Capture { old: Some(old), candidate: Some(candidate) }) =
            self.capture
        else {
            return;
        };
        let previous = self.snapshot();
        match self.draft.swap(self.selected, old, candidate) {
            Ok(()) => self.finish_assignment(previous, candidate),
            Err(_) => {
                self.message = Some(
                    "두 명령이 각각 단독으로 사용하는 키만 교환할 수 있습니다."
                        .into(),
                )
            }
        }
    }

    fn finish_assignment(
        &mut self,
        previous: changes::Snapshot,
        candidate: Chord,
    ) {
        self.remember(previous);
        self.slot = self
            .draft
            .chords(self.selected)
            .position(|chord| chord == candidate)
            .unwrap_or(0);
        self.capture = None;
        self.message = None;
    }

    fn assign_candidate(&mut self, replace: bool) {
        let Some(Capture { old, candidate: Some(candidate) }) = self.capture
        else {
            return;
        };
        let previous = self.snapshot();
        match self.draft.assign(self.selected, old, candidate, replace) {
            Ok(()) => self.finish_assignment(previous, candidate),
            Err(error) => self.message = Some(error.label().into()),
        }
    }
}

impl Parfait {
    pub(crate) fn open_tool_shortcut(&mut self, command: Command) {
        if self.dialog_open() {
            return;
        }
        let mut editor = ShortcutEditor::new(&self.keymap);
        editor.category = Some(Category::Tools);
        editor.selected = command;
        editor.query = self.keymap.label(command).to_owned();
        self.shortcut_editor = Some(editor);
    }

    pub fn open_shortcut_settings(&mut self) {
        self.show_help = false;
        self.shortcut_editor = Some(ShortcutEditor::new(&self.keymap));
    }
    pub fn shortcut_settings_ui(&mut self, ctx: &egui::Context) {
        let Some(mut editor) = self.shortcut_editor.take() else {
            return;
        };
        match editor.ui(
            ctx,
            &self.keymap,
            &self.presets,
            self.error.is_none(),
            &self.recovery_path,
        ) {
            Outcome::Cancel => {}
            Outcome::Keep => self.shortcut_editor = Some(editor),
            Outcome::Apply => {
                if self.preferences_read_failed {
                    editor.message = Some("기존 설정을 읽지 못해 파일을 보호하고 있습니다. 단축키는 적용하지 않았습니다.".into());
                    self.shortcut_editor = Some(editor);
                    return;
                }
                let previous =
                    std::mem::replace(&mut self.keymap, editor.draft.clone());
                self.persist_preferences(true);
                if !self
                    .preferences_saved
                    .as_ref()
                    .is_some_and(|saved| saved.matches(self))
                {
                    self.keymap = previous;
                    editor.message = Some("설정을 저장하지 못했습니다. 기존 단축키를 유지하며 변경 내용은 다시 적용할 수 있습니다.".into());
                    self.shortcut_editor = Some(editor);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
