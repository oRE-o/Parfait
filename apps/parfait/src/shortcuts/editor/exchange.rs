//! Review imports independently of both the draft and the saved keymap.
use super::*;
use crate::named_presets::{Change, Manager};
use crate::shortcuts::keymap::exchange::{Import, ShortcutFile};
use crate::{settings_file, widgets::dialog_keys};
mod links;
use crate::{brushes::Preset, file_dialog::GuardedDialog};
use std::path::Path;

#[derive(Default)]
pub(super) struct Exchange {
    filename: Option<String>,
    keys: dialog_keys::DialogKeys,
    preview: Option<Keymap>,
    relink: Option<Import>,
    picker: links::Picker,
    local: Option<Manager<ShortcutFile>>,
    feedback: Option<anyhow::Result<&'static str>>,
    include_same: bool,
    reset_scroll: bool,
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Parfait 단축키", &["pkeys"])
}

fn keys(map: &Keymap, command: Command) -> &str {
    let keys = map.hint(command);
    if keys.is_empty() { "미지정" } else { keys }
}

impl Parfait {
    pub(crate) fn keymap_drop_reason(
        &self,
        ctx: &egui::Context,
    ) -> Option<&'static str> {
        if self.file_opens.waiting()
            || !self.tabs.pending.is_empty()
            || self.tabs.in_flight.is_some()
        {
            return Some("파일 열기가 끝나면 단축키 파일을 놓아 주세요.");
        }
        if self.error.is_none()
            && let Some(editor) = &self.shortcut_editor
        {
            if editor.is_capturing()
                || editor.presets.is_some()
                || editor.composing
                || egui::Popup::is_any_open(ctx)
            {
                return Some("키 입력이나 하위 창을 먼저 마쳐 주세요.");
            }
            if let Some(exchange) = &editor.exchange {
                if exchange.local.as_ref().is_some_and(Manager::confirming) {
                    return Some("프리셋 삭제 확인을 마쳐 주세요.");
                }
                if exchange.relink.as_ref().is_some_and(|source| {
                    source
                        .links()
                        .iter()
                        .any(|link| !link.automatic && link.slot.is_some())
                }) {
                    return Some(
                        "현재 브러시 연결을 반영하거나 미리보기를 닫아 주세요.",
                    );
                }
            }
            return None;
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 먼저 닫아 주세요.");
        }
        if self.documents.is_empty() {
            return Some("그림을 연 뒤 단축키 파일을 놓아 주세요.");
        }
        self.command_disabled_reason(Command::ShortcutPresets)
    }

    pub(crate) fn preview_keymap_drop(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if let Some(reason) = self.keymap_drop_reason(ctx) {
            self.notice = Some(reason.into());
            return;
        }
        if self.shortcut_editor.is_none() {
            self.execute_command(Command::ShortcutPresets, ctx);
        }
        if let Some(editor) = &mut self.shortcut_editor {
            if editor.exchange.is_none() {
                editor.show_exchange();
            }
            editor.preview_shortcut_file(path, &self.presets);
            ctx.memory_mut(|m| m.stop_text_input());
            ctx.request_repaint();
        }
    }
}

impl Exchange {
    pub(super) fn read(&mut self, path: &Path, brushes: &[Preset]) {
        if let Some(local) = &mut self.local {
            local.clear();
        }
        self.stage(Import::read(path, brushes), brushes);
        self.filename = Some(settings_file::display_filename(path));
    }

    fn stage(&mut self, import: anyhow::Result<Import>, brushes: &[Preset]) {
        self.picker = Default::default();
        self.preview = None;
        self.relink = None;
        self.include_same = false;
        self.reset_scroll = true;
        self.feedback = import
            .and_then(|source| {
                self.preview = source.resolve(brushes)?;
                if self.preview.is_none() {
                    self.relink = Some(source);
                }
                Ok(())
            })
            .err()
            .map(Err);
    }

    fn presets(
        &mut self,
        ui: &mut egui::Ui,
        draft: &Keymap,
        brushes: &[Preset],
        profile_file: &Path,
    ) {
        let local = self.local.get_or_insert_with(|| {
            Manager::open(profile_file.with_file_name("shortcut-presets.json"))
        });
        let change = local.show(ui, || draft.portable(brushes));
        self.feedback = match change {
            Change::None => return,
            Change::Preview(file) => {
                let source = Import::prepare(file, brushes);
                self.stage(source, brushes);
                return;
            }
            Change::Saved => {
                self.preview = Some(draft.clone());
                Some(Ok("초안을 새 프리셋으로 저장했습니다."))
            }
            Change::Deleted => {
                self.preview = None;
                Some(Ok("프리셋을 삭제했습니다. 현재 초안은 유지됩니다."))
            }
            Change::Clear => {
                self.preview = None;
                None
            }
            Change::Failed(e) => {
                self.feedback = Some(Err(e));
                self.reset_scroll = true;
                return;
            }
        };
        self.relink = None;
        self.include_same = false;
        self.reset_scroll = true;
    }

    fn toolbar(
        &mut self,
        ui: &mut egui::Ui,
        draft: &Keymap,
        brushes: &[Preset],
    ) {
        let compact = ui.available_width() < 350.;
        ui.horizontal(|ui| {
            let import = widgets::labeled_action(
                ui,
                widgets::Icon::Import,
                if compact { "열기…" } else { "가져오기…" },
                ".pkeys 파일을 미리 봅니다. · Preview shortcuts · Ctrl/Cmd+O",
                false,
                true,
            );
            if (import.clicked() || settings_file::open_shortcut(ui))
                && let Some(path) = picker()
                    .set_title("단축키 가져오기")
                    .guarded(ui.ctx())
                    .pick_file()
            {
                self.read(&path, brushes);
            }
            let export = widgets::labeled_action(
                ui,
                widgets::Icon::SaveAs,
                if compact {
                    "내보내기…"
                } else {
                    "초안 내보내기…"
                },
                concat!(
                    "현재 초안 전체를 새 .pkeys 파일에 저장합니다.",
                    " · Export current draft"
                ),
                false,
                true,
            );
            if ui.available_width() > 100. {
                ui.weak(".pkeys");
            }
            if export.clicked()
                && let Some(path) = picker()
                    .set_title("단축키 내보내기")
                    .set_file_name("Parfait.pkeys")
                    .guarded(ui.ctx())
                    .save_file()
            {
                self.reset_scroll = true;
                self.feedback = Some(
                    draft
                        .export_file(path, brushes)
                        .map(|_| "편집 중인 단축키를 새 파일에 저장했습니다."),
                );
            }
        });
    }

    fn contents(
        &mut self,
        ui: &mut egui::Ui,
        draft: &Keymap,
        brushes: &[Preset],
        deleting: bool,
    ) {
        ui.set_width(ui.available_width());
        // Leave space for pixel rounding at the top of the scroll clip.
        ui.add_space(2.);
        if let Some(message) = &self.feedback {
            match message {
                Ok(text) => {
                    ui.label(*text);
                }
                Err(error) => {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        error.to_string(),
                    );
                }
            }
            ui.separator();
        }
        if let Some(source) = &mut self.relink {
            if ui
                .add_enabled_ui(!deleting, |ui| {
                    self.picker.show(ui, source, brushes, draft)
                })
                .inner
            {
                self.preview = None;
                self.feedback = match source.resolve(brushes) {
                    Ok(next) => {
                        self.preview = next;
                        None
                    }
                    Err(err) => Some(Err(err)),
                };
                ui.ctx().request_repaint();
            }
            if self.preview.is_none() {
                ui.weak("연결할 브러시를 선택하세요. 이름이 같은 브러시가 여럿이면 먼저 이름을 바꿔 주세요.");
                return;
            }
        }
        if self.preview.as_ref() == Some(draft) {
            ui.weak("현재 초안과 같은 키 배치입니다. ‘전체 보기’로 키를 확인하세요.");
        } else if self.preview.is_some() {
            ui.label("초안 전체를 교체합니다. 포함되지 않은 키는 해제됩니다.");
            ui.weak("‘적용 후 닫기’에서 실제 키 배치가 바뀝니다. 브러시는 이름으로 연결합니다.");
        } else {
            ui.label(
                "‘초안 저장’은 현재 편집 중인 키 배치를 이 기기에 저장합니다.",
            );
            ui.weak("다른 기기에는 .pkeys 파일로 옮기세요. 브러시는 이름으로 연결합니다.");
        }
        ui.separator();
        let after = self.preview.as_ref().unwrap_or(draft);
        for command in draft.commands() {
            let changed = draft.hint(command) != after.hint(command);
            if self.preview.is_none() {
                if draft.hint(command).is_empty() {
                    continue;
                }
            } else if !changed && !self.include_same {
                continue;
            }
            let name = draft.label(command);
            let detail = if changed {
                format!("{}  →  {}", keys(draft, command), keys(after, command))
            } else {
                keys(after, command).to_owned()
            };
            let wide = ui.available_width()
                > ui.text_style_height(&egui::TextStyle::Button) * 29.;
            if wide {
                let half = ui.available_width() * 0.45;
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        ui.label(name);
                    });
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.strong(detail);
                    });
                });
            } else {
                ui.label(name);
                ui.strong(detail);
            }
            ui.separator();
        }
    }

    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        editor: &mut ShortcutEditor,
        brushes: &[Preset],
        enabled: bool,
        profile_file: &Path,
    ) -> bool {
        let popup = egui::Popup::is_any_open(ctx);
        let confirming = self.local.as_ref().is_some_and(Manager::confirming);
        let screen = ctx.content_rect();
        let width = (screen.width() - 40.).clamp(240., 624.);
        let height = (screen.height() - 84.).clamp(290., 530.);
        let mut open = true;
        let mut cancel = false;
        let mut accept = false;
        let editing = ctx.text_edit_focused();
        let apply_key =
            enabled && !confirming && self.keys.apply_shortcut(ctx) && !editing;
        egui::Window::new("단축키 프리셋과 파일")
            .open(&mut open)
            .enabled(enabled)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                screen.center() - egui::vec2(width, height + 40.) * 0.5,
            )
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 4.;
                let top = ui.cursor().top();
                let draft = &editor.draft;
                if !confirming {
                    self.toolbar(ui, draft, brushes);
                }
                if let Some(name) = &self.filename {
                    if settings_file::preview_header(ui, name, "pkeys_clear") {
                        self.filename = None;
                        self.preview = None;
                        self.relink = None;
                        self.picker = Default::default();
                        self.feedback = None;
                        self.reset_scroll = true;
                        ctx.request_repaint();
                    }
                } else {
                    self.presets(ui, draft, brushes, profile_file);
                }
                let deleting =
                    self.local.as_ref().is_some_and(Manager::confirming);
                ui.separator();
                let mut changes = 0;
                if let Some(preview) = &self.preview {
                    changes = draft
                        .commands()
                        .filter(|cmd| draft.hint(*cmd) != preview.hint(*cmd))
                        .count();
                    ui.horizontal(|ui| {
                        ui.strong(format!("변경 {changes}개"));
                        if ui
                            .checkbox(&mut self.include_same, "전체 보기")
                            .changed()
                        {
                            self.reset_scroll = true;
                        }
                    });
                } else if let Some(source) = &self.relink {
                    let unresolved = source
                        .links()
                        .iter()
                        .filter(|link| link.slot.is_none())
                        .count();
                    ui.strong(format!("브러시 연결 필요 · {unresolved}개"));
                } else {
                    let count = draft
                        .commands()
                        .filter(|c| !draft.hint(*c).is_empty())
                        .count();
                    ui.strong(format!("현재 초안 · 지정된 명령 {count}개"));
                }
                let line =
                    ui.text_style_height(&egui::TextStyle::Button).max(24.);
                let remaining =
                    (height - (ui.cursor().top() - top) - line - 28.).max(70.);
                let mut list = egui::ScrollArea::vertical()
                    .id_salt("shortcut_file_rows")
                    .auto_shrink([false, false])
                    .max_height(remaining);
                if std::mem::take(&mut self.reset_scroll) {
                    list = list.vertical_scroll_offset(0.);
                }
                list.show(ui, |ui| self.contents(ui, draft, brushes, deleting));
                ui.separator();
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        let w = ((width - 6.) / 2.).min(164.);
                        cancel =
                            widgets::action_button(ui, "돌아가기", w).clicked();
                        accept = ui
                            .add_enabled_ui(changes > 0 && !deleting, |ui| {
                                widgets::primary_button(ui, "초안 교체", w)
                                    .on_hover_text(format!(
                                        "초안 전체 교체 · Replace draft · {}",
                                        dialog_keys::APPLY
                                    ))
                                    .clicked()
                            })
                            .inner;
                        accept |= apply_key
                            && changes > 0
                            && !deleting
                            && !crate::file_dialog::input_blocked(ctx);
                    },
                );
            });
        if enabled
            && !popup
            && !confirming
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, Key::Escape)
            })
        {
            cancel = true;
        }
        if !open || cancel {
            return true;
        }
        if accept && let Some(preview) = self.preview.take() {
            editor.previous = Some(editor.snapshot());
            editor.draft = preview;
            editor.slot = 0;
            editor.message = None;
            return true;
        }
        false
    }
}
