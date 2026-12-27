//! Named palette layouts are independent of artwork, brushes and shortcuts.
use super::{Location, Workspace, egui};
use crate::{app::Parfait, shortcuts::Command, ui_text::display_name};
use serde::{Deserialize, Serialize};

mod dialog;
mod exchange;
mod presets;
mod preview;
use dialog::Dialog;
#[cfg(test)]
mod tests;

const LIMIT: usize = 16;
const NAME_LIMIT: usize = 40;

#[derive(Default)]
pub(crate) struct Layouts {
    pub(crate) library: Library,
    pub(crate) dialog: Option<Dialog>,
    previous: Option<Workspace>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Library(Vec<Entry>);

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    name: String,
    layout: Workspace,
}

impl PartialEq for Library {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self.0.iter().zip(&other.0).all(|(a, b)| {
                a.name == b.name && a.layout.same_preferences(&b.layout)
            })
    }
}

impl Workspace {
    // Don't carry pointer grabs, frame geometry or pending native changes into
    // a restored workspace even when switching without restarting the app.
    fn snapshot(&self) -> Self {
        let mut panels = self.panels.clone();
        for p in &mut panels {
            p.scroll_offset = 0.;
            p.restore = None;
        }
        Self {
            panels,
            left_width: self.left_width,
            right_width: self.right_width,
            ..Self::default()
        }
    }
}

impl Library {
    fn name(
        &self,
        text: &str,
        except: Option<usize>,
    ) -> Result<String, &'static str> {
        let name = display_name(text.trim());
        if name.is_empty() {
            return Err("이름을 입력해 주세요.");
        }
        if name.chars().count() > NAME_LIMIT
            || name.chars().any(char::is_control)
        {
            return Err("이름은 줄바꿈 없이 40자까지 사용할 수 있습니다.");
        }
        let key = name.to_lowercase();
        if self
            .0
            .iter()
            .enumerate()
            .any(|(i, e)| Some(i) != except && e.name.to_lowercase() == key)
        {
            return Err("이미 등록된 이름입니다. 다른 이름을 입력해 주세요.");
        }
        Ok(name)
    }

    pub(crate) fn upgrade_panels(&mut self, version: u32) {
        for entry in &mut self.0 {
            entry.layout.upgrade_panels(version);
        }
    }

    pub(crate) fn valid(&self) -> bool {
        self.0.len() <= LIMIT
            && self.0.iter().enumerate().all(|(i, e)| {
                e.layout.validate()
                    && self.name(&e.name, Some(i)).as_ref() == Ok(&e.name)
            })
    }
}

impl Parfait {
    pub(crate) fn workspace_disabled_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        if self.dialog_open() {
            return Some("현재 편집 창을 마쳐 주세요.");
        }
        if self.workspace.has_drag() || self.workspace.resizing {
            return Some("팔레트 이동·크기 조절을 마쳐 주세요.");
        }
        #[cfg(any(target_os = "macos", test))]
        if !self.workspace.native_changes.is_empty() {
            return Some("독립 팔레트 이동을 마쳐 주세요.");
        }
        if self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.editing.layer_edit.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
            || self.tools.drag.is_some()
        {
            return Some("그리기나 드래그를 먼저 마쳐 주세요.");
        }
        if self.preferences_read_failed
            && command != Command::ResetPaletteLayout
        {
            return Some(
                "기존 설정을 읽지 못해 저장된 작업 공간을 보호하고 있습니다.",
            );
        }
        if command == Command::PreviousWorkspace
            && self.layouts.previous.is_none()
        {
            return Some(
                "다른 배치로 전환하거나 초기화한 뒤 사용할 수 있습니다.",
            );
        }
        if command == Command::RegisterWorkspace
            && self.layouts.library.0.len() >= LIMIT
        {
            return Some(
                "최대 16개입니다. 워크스페이스 관리에서 기존 배치를 삭제해 주세요.",
            );
        }
        None
    }

    pub(crate) fn workspace_command(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        match command {
            Command::IllustrationWorkspace
            | Command::ComicWorkspace
            | Command::WorkspacePresets
            | Command::RegisterWorkspace
            | Command::WorkspaceFiles
            | Command::ManageWorkspaces => {
                self.layouts.dialog = Some(Dialog::new(
                    command,
                    &self.layouts.library,
                    &self.workspace,
                ));
            }
            Command::ResetPaletteLayout => {
                // Reset remains available for the session when a newer
                // preference file is protected against writes.
                if self.preferences_read_failed {
                    self.workspace = Workspace::default();
                    self.hide_panels = false;
                    return;
                }
                self.commit_layouts(
                    ctx,
                    self.layouts.library.clone(),
                    Some(Workspace::default()),
                );
            }
            Command::PreviousWorkspace => {
                if let Some(previous) = self.layouts.previous.clone() {
                    self.commit_layouts(
                        ctx,
                        self.layouts.library.clone(),
                        Some(previous),
                    );
                }
            }
            _ => unreachable!(),
        }
    }

    fn commit_layouts(
        &mut self,
        ctx: &egui::Context,
        library: Library,
        switch: Option<Workspace>,
    ) -> bool {
        if self.preferences_read_failed
            || !library.valid()
            || switch.as_ref().is_some_and(|s| !s.validate())
        {
            self.error = Some(
                "워크스페이스를 저장할 수 없습니다. 기존 설정은 유지됩니다."
                    .into(),
            );
            return false;
        }
        let previous_library =
            std::mem::replace(&mut self.layouts.library, library);
        let previous = switch.map(|layout| {
            std::mem::replace(&mut self.workspace, layout.snapshot())
        });
        self.persist_preferences(true);
        if !self
            .preferences_saved
            .as_ref()
            .is_some_and(|saved| saved.matches(self))
        {
            self.layouts.library = previous_library;
            if let Some(previous) = previous {
                self.workspace = previous;
            }
            return false;
        }
        if let Some(previous) = previous {
            self.workspace.prepare_window_restore(&previous);
            if !self.workspace.same_preferences(&previous) {
                self.layouts.previous = Some(previous.snapshot());
            }
            self.hide_panels = false;
            ctx.data_mut(|data| {
                for dock in ["dock_left", "dock_right", "dock_top"] {
                    data.remove::<egui::containers::panel::PanelState>(
                        egui::Id::new(dock),
                    );
                }
            });
            ctx.request_repaint();
        }
        true
    }

    pub(crate) fn saved_workspace_menu(&mut self, ui: &mut egui::Ui) {
        if self.layouts.library.0.is_empty() {
            return;
        }
        let reason = self.command_disabled_reason(Command::ManageWorkspaces);
        ui.separator();
        let mut chosen = None;
        for (index, entry) in self.layouts.library.0.iter().enumerate() {
            let active = !self.hide_panels
                && entry.layout.same_preferences(&self.workspace);
            let response = ui
                .push_id(("layout", index), |ui| {
                    ui.add_enabled(
                        reason.is_none(),
                        egui::Button::selectable(active, entry.name.as_str())
                            .truncate(),
                    )
                })
                .inner;
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new(("saved_layout", index)),
                    response.rect,
                )
            });
            if response.clicked() {
                chosen = Some(index);
            }
            if let Some(reason) = reason {
                response.on_disabled_hover_text(reason);
            } else {
                response.on_hover_text(&entry.name);
            }
        }
        if let Some(index) = chosen {
            ui.close();
            let entry = &self.layouts.library.0[index];
            self.commit_layouts(
                ui.ctx(),
                self.layouts.library.clone(),
                Some(entry.layout.clone()),
            );
        }
    }
}
