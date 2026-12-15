//! Small local history. Entries are recorded only after a successful user operation.
use crate::{app::Parfait, file_opens::Kind};
use eframe::egui;
use parfait_storage::NativePath;
use serde::{Deserialize, Serialize};
use std::path::Path;

const LIMIT: usize = 20;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub path: NativePath,
    pub kind: Kind,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct RecentFiles {
    entries: Vec<Entry>,
}
impl RecentFiles {
    pub(crate) fn validate(&self) -> bool {
        self.entries.len() <= LIMIT
            && self.entries.iter().all(|entry| {
                entry.path.decode().is_ok_and(|p| p.as_os_str().len() <= 4096)
            })
    }
}
impl Parfait {
    pub(crate) fn remember_file(&mut self, path: &Path, kind: Kind) {
        if !self.options.remember_recent_files || path.as_os_str().len() > 4096
        {
            return;
        }
        let resolved = crate::project_paths::resolved(path)
            .unwrap_or_else(|_| path.to_owned());
        if resolved.as_os_str().len() > 4096 {
            return;
        }
        let Ok(path) = NativePath::encode(&resolved) else {
            return;
        };
        // Resolve only this successful operation, never old entries. Equality
        // must not touch disconnected volumes while updating or drawing history.
        self.recent_files.entries.retain(|entry| entry.path != path);
        self.recent_files.entries.insert(0, Entry { path, kind });
        self.recent_files.entries.truncate(LIMIT);
        self.persist_preferences(false);
    }
    pub(crate) fn clear_recent_files(&mut self) {
        if self.preferences_read_failed {
            self.notice = Some(
                "기존 설정 파일을 보호 중이라 목록을 변경하지 않았습니다."
                    .into(),
            );
            return;
        }
        let previous = std::mem::take(&mut self.recent_files);
        self.persist_preferences(true);
        if !self
            .preferences_saved
            .as_ref()
            .is_some_and(|saved| saved.matches(self))
        {
            self.recent_files = previous;
        }
    }
    pub(crate) fn recent_files_menu(&mut self, ui: &mut egui::Ui) {
        let enabled = !self.dialog_open()
            && self.tabs.enabled
            && self.workspace.dragging.is_none()
            && !self.workspace.resizing;
        ui.set_width(360.);
        if !self.options.remember_recent_files {
            ui.weak("최근 파일 기록이 꺼져 있습니다");
        } else if self.recent_files.entries.is_empty() {
            ui.weak("최근 사용한 파일이 없습니다");
        }
        // Do not stat/canonicalize every entry during menu rendering.
        let entries = self.recent_files.entries.clone();
        let mut chosen = None;
        egui::ScrollArea::vertical()
            .max_height(
                (ui.ctx().content_rect().height() - 150.).clamp(100., 480.),
            )
            .show(ui, |ui| {
                if self.options.remember_recent_files {
                    for (index, entry) in entries.into_iter().enumerate() {
                        let Ok(path) = entry.path.decode() else {
                            continue;
                        };
                        let name = path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy();
                        let parent = path
                            .parent()
                            .and_then(Path::file_name)
                            .unwrap_or_default()
                            .to_string_lossy();
                        let label = crate::ui_text::display_name(&format!(
                            "{}  {}  ·  {}",
                            index + 1,
                            name,
                            parent
                        ));
                        let response = ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(label)
                                    .truncate()
                                    .min_size(egui::vec2(350., 22.)),
                            )
                            .on_hover_text(crate::ui_text::display_name(
                                &path.to_string_lossy(),
                            ));
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("recent_file", index)),
                                response.rect,
                            )
                        });
                        if response.clicked() {
                            chosen = Some((path, entry.kind));
                            ui.close();
                        }
                    }
                }
            });
        ui.separator();
        let clear = ui.add_enabled(
            !self.recent_files.entries.is_empty()
                && !self.preferences_read_failed,
            egui::Button::new("최근 파일 목록 비우기"),
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("recent_files_clear"), clear.rect)
        });
        if clear.clicked() {
            self.clear_recent_files();
            ui.close();
        }
        if let Some((path, kind)) = chosen {
            let display = path.display().to_string();
            if let Err(error) = self.queue_recent_file(path, kind) {
                self.error = Some(format!(
                    "최근 파일을 열 수 없습니다.\n{display}\n파일이 이동·삭제되었는지 확인해 주세요.\n{error:#}"
                ));
            }
        }
    }
}
#[cfg(test)]
mod tests;
