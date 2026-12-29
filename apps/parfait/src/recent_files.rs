//! Small local history. Entries are recorded only after a successful user operation.
use crate::{
    app::Parfait,
    file_opens::Kind,
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui;
use parfait_storage::NativePath;
use serde::{Deserialize, Serialize};
use std::path::Path;

mod finder;
pub(crate) use finder::Finder;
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
        self.recent_finder = Finder::default();
        self.persist_preferences(false);
    }
    pub(crate) fn clear_recent_files(&mut self) {
        self.remove_recent(None);
    }
    fn remove_recent(&mut self, index: Option<usize>) {
        if self.preferences_read_failed {
            self.notice = Some(
                "기존 설정 파일을 보호 중이라 목록을 변경하지 않았습니다."
                    .into(),
            );
            return;
        }
        let previous = self.recent_files.clone();
        if let Some(i) = index {
            if i >= previous.entries.len() {
                return;
            }
            self.recent_files.entries.remove(i);
        } else {
            self.recent_files.entries.clear();
        }
        self.persist_preferences(true);
        if !self
            .preferences_saved
            .as_ref()
            .is_some_and(|saved| saved.matches(self))
        {
            self.recent_files = previous;
        } else if self.recent_files.entries.is_empty() {
            self.recent_finder = Finder::default();
        }
    }
    pub(crate) fn recent_files_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_width((ui.ctx().content_rect().width() - 60.).clamp(210., 390.));
        let height =
            (ui.ctx().content_rect().height() - 150.).clamp(100., 480.);
        self.recent_list(ui, height, true);
    }

    pub(crate) fn empty_workspace(&mut self, ui: &mut egui::Ui) {
        let width = (ui.available_width() - 8.).min(650.);
        let x = (ui.available_width() - width) * 0.5;
        let history = self.options.remember_recent_files
            && !self.recent_files.entries.is_empty();
        if !history {
            self.recent_finder = Finder::default();
        }
        let target = if history { 600. } else { 260. };
        let y = ((ui.available_height() - target) * 0.38).max(0.);
        ui.add_space(y);
        ui.horizontal_top(|ui| {
            ui.add_space(x);
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 7.;
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(
                        egui::Vec2::splat(26.),
                        egui::Sense::hover(),
                    );
                    crate::chrome::mark::paint(ui, mark, false);
                    ui.heading("Parfait");
                    if width >= 430. {
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let hint = if history {
                                    "그림을 놓아 새 탭으로 열기"
                                } else {
                                    "Parfait   /   PSD   /   이미지"
                                };
                                ui.label(
                                    egui::RichText::new(hint).size(13.).weak(),
                                );
                            },
                        );
                    }
                });
                self.home_actions(ui);
                if let Some(message) = &self.notice {
                    ui.add(egui::Label::new(message).truncate())
                        .on_hover_text(message);
                }
                ui.add_space(4.);
                ui.horizontal(|ui| {
                    ui.strong("최근 사용 파일");
                    if history {
                        ui.weak(self.recent_files.entries.len().to_string());
                    }
                });
                if !history {
                    egui::Frame::group(ui.style())
                        .fill(ui.visuals().faint_bg_color)
                        .inner_margin(14)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.strong(
                                "그림 파일을 이곳에 놓아도 열 수 있습니다.",
                            );
                            if self.options.remember_recent_files {
                                ui.weak(
                                    "열거나 저장한 파일이 여기에 표시됩니다.",
                                );
                            } else {
                                ui.weak("최근 파일 기록이 꺼져 있습니다");
                            }
                        });
                    return;
                }
                self.recent_list(
                    ui,
                    (ui.available_height() - 60.).max(65.),
                    false,
                );
            });
        });
    }

    fn recent_list(&mut self, ui: &mut egui::Ui, height: f32, menu: bool) {
        let enabled = (menu || !egui::Popup::is_any_open(ui.ctx()))
            && !self.dialog_open()
            && !crate::file_dialog::input_blocked(ui.ctx())
            && self.tabs.enabled
            && !self.workspace.has_drag()
            && !self.workspace.resizing;
        if !self.options.remember_recent_files {
            ui.weak("최근 파일 기록이 꺼져 있습니다");
            return;
        }
        if self.recent_files.entries.is_empty() {
            ui.weak("최근 사용한 파일이 없습니다");
            return;
        }
        let mut chosen = None;
        let mut remove = None;
        let start = ui.cursor().top();
        let matches = if menu {
            finder::Matches {
                rows: (0..self.recent_files.entries.len()).collect(),
                selected: None,
                open: false,
                reveal: false,
                filtered: false,
            }
        } else {
            self.find_recent(ui, enabled)
        };
        let room = (height - (ui.cursor().top() - start)).max(45.);
        if matches.rows.is_empty() {
            ui.weak("일치하는 파일이 없습니다.");
            return;
        }
        // No filesystem access until a row is explicitly activated.
        let count = matches.rows.len();
        egui::ScrollArea::vertical()
            .id_salt(("recent_rows", menu))
            .max_height(room)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = if menu { 2. } else { 4. };
                for index in matches.rows {
                    let entry = &self.recent_files.entries[index];
                    let Ok(path) = entry.path.decode() else { continue };
                    let selected = matches.selected == Some(index);
                    ui.push_id(&path, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.;
                            let open = recent_button(
                                ui, &path, entry.kind, enabled, selected, menu,
                            );
                            if (selected && matches.reveal) || open.gained_focus() {
                                open.scroll_to_me(None);
                            }
                            let forget = ui.add_enabled_ui(
                                !self.preferences_read_failed && enabled,
                                |ui| widgets::flat_icon(
                                    ui, Icon::Close, false,
                                    "목록에서만 제거 · Remove from recent files", 24.,
                                ),
                            ).inner;
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(egui::Id::new(("recent_file", index)), open.rect);
                                d.insert_temp(egui::Id::new(("forget_file", index)), forget.rect);
                            });
                            if enabled && (open.clicked() || (matches.open && selected)) {
                                chosen = Some((path.clone(), entry.kind));
                            }
                            if forget.clicked() {
                                remove = Some(index);
                            }
                        });
                    });
                }
            });
        ui.separator();
        let mut clear_all = false;
        ui.horizontal(|ui| {
            if matches.filtered {
                ui.weak(format!("검색 결과 {count}개"));
            } else {
                let clear = ui
                    .add_enabled(
                        enabled && !self.preferences_read_failed,
                        egui::Button::new("최근 파일 목록 비우기"),
                    )
                    .on_hover_text(
                        "기록만 지우고 파일은 유지합니다 · Clear history",
                    );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("recent_files_clear"),
                        clear.rect,
                    )
                });
                clear_all = clear.clicked();
            }
            if !menu && ui.available_width() > 180. {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new("↑ ↓ 이동   ·   Enter 열기")
                                .size(12.)
                                .weak(),
                        );
                    },
                );
            }
        });
        if let Some(index) = remove {
            self.remove_recent(Some(index));
        } else if clear_all {
            self.clear_recent_files();
            if menu {
                ui.close();
            }
        } else if let Some((path, kind)) = chosen {
            if menu {
                ui.close();
            }
            let display = path.display().to_string();
            if let Err(error) = self.queue_recent_file(path, kind) {
                self.error = Some(format!(
                    "최근 파일을 열 수 없습니다.\n{display}\n파일이 이동·삭제되었는지 확인해 주세요.\n{error:#}"
                ));
            }
        }
    }
}
fn recent_button(
    ui: &mut egui::Ui,
    path: &Path,
    kind: Kind,
    enabled: bool,
    selected: bool,
    menu: bool,
) -> egui::Response {
    let display = |path: &Path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        crate::ui_text::display_name(&name).replace(char::is_control, " ")
    };
    let name = display(path);
    let parent = path.parent().map(display).unwrap_or_default();
    let (icon, kind) = match kind {
        Kind::Project => (Icon::Layers, "Parfait"),
        Kind::Psd => (Icon::PsdFile, "Photoshop · PSD"),
        Kind::Image => (Icon::Material, "이미지 · Image"),
    };
    let line = ui.text_style_height(&egui::TextStyle::Button);
    let h = if menu { line.max(19.) + 9. } else { line + 31. };
    let w = (ui.available_width() - 30.).max(80.);
    let sense =
        if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (r, response) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            enabled,
            format!("{name} · {kind} · {parent}"),
        )
    });
    if !ui.is_rect_visible(r) {
        return response;
    }
    let hot = selected || response.hovered() || response.has_focus();
    if hot && enabled {
        ui.painter().rect_filled(
            r,
            ui.visuals().menu_corner_radius,
            ui.visuals().selection.bg_fill,
        );
    }
    if !menu && !hot {
        ui.painter().rect_filled(
            r,
            ui.visuals().widgets.inactive.corner_radius,
            ui.visuals().faint_bg_color,
        );
    }
    let slot = egui::Rect::from_center_size(
        r.left_center() + egui::vec2(14., 0.),
        egui::Vec2::splat(24.),
    );
    widgets::paint_flat_icon(ui, slot, icon, hot, 22.);
    let mut inner = r.shrink2(egui::vec2(5., 1.));
    inner.min.x += 24.;
    let v = ui.visuals();
    let p = ui.painter_at(inner);
    let folder_width = if menu && !parent.is_empty() {
        (inner.width() * 0.3).min(125.)
    } else {
        0.
    };
    if folder_width > 0. {
        let folder = crate::ui_text::fit_name(
            ui,
            &parent,
            folder_width,
            egui::FontId::proportional(line.clamp(11., 15.)),
            v.weak_text_color(),
        );
        p.galley(
            inner.right_center()
                - egui::vec2(folder.size().x, folder.size().y * 0.5),
            folder,
            v.weak_text_color(),
        );
    }
    let title = crate::ui_text::fit_name(
        ui,
        &name,
        inner.width() - 8. - folder_width,
        egui::TextStyle::Button.resolve(ui.style()),
        v.text_color(),
    );
    let y = if menu {
        inner.center().y - title.size().y / 2.
    } else {
        inner.top() + 5.
    };
    p.galley(egui::pos2(inner.left() + 4., y), title, v.text_color());
    if !menu {
        let secondary = if parent.is_empty() {
            kind.to_owned()
        } else {
            format!("{kind}  ·  {parent}")
        };
        let subtitle = crate::ui_text::fit_name(
            ui,
            &secondary,
            inner.width() - 8.,
            egui::FontId::proportional((line * 0.72).clamp(11., 14.)),
            v.weak_text_color(),
        );
        p.galley(
            egui::pos2(
                inner.left() + 4.,
                inner.bottom() - subtitle.size().y - 4.,
            ),
            subtitle,
            v.weak_text_color(),
        );
    }
    response.on_hover_text(format!(
        "{kind}\n{}",
        crate::ui_text::display_name(&path.to_string_lossy())
    ))
}

#[cfg(test)]
mod tests;
