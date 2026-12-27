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
        }
    }
    pub(crate) fn recent_files_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_width((ui.ctx().content_rect().width() - 60.).clamp(210., 390.));
        let height =
            (ui.ctx().content_rect().height() - 150.).clamp(100., 480.);
        self.recent_list(ui, height, true);
    }

    pub(crate) fn empty_workspace(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width().min(540.);
        let x = (ui.available_width() - width) * 0.5;
        let y = ((ui.available_height() - 510.) * 0.34).clamp(0., 115.);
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
                });
                ui.horizontal_wrapped(|ui| {
                    let w =
                        ((width - ui.spacing().item_spacing.x) / 2.).max(90.);
                    for (cmd, label, icon) in [
                        (Command::NewDrawing, "새 그림…", Icon::Plus),
                        (Command::OpenProject, "그림 열기…", Icon::Folder),
                    ] {
                        let button = if cmd == Command::NewDrawing {
                            widgets::primary_button(ui, label, w)
                        } else {
                            widgets::action_button(ui, label, w)
                        }
                        .on_hover_text(self.keymap.tooltip(cmd));
                        if w >= 170. {
                            let slot = egui::Rect::from_center_size(
                                button.rect.left_center() + egui::vec2(18., 0.),
                                egui::Vec2::splat(22.),
                            );
                            widgets::paint_flat_icon(
                                ui, slot, icon, false, 21.,
                            );
                        }
                        if button.clicked() {
                            self.execute_command(cmd, ui.ctx());
                        }
                    }
                });
                if let Some(message) = &self.notice {
                    ui.add(egui::Label::new(message).truncate())
                        .on_hover_text(message);
                }
                ui.add_space(8.);
                ui.strong("최근 사용 파일");
                ui.separator();
                self.recent_list(
                    ui,
                    (ui.available_height() - 68.).clamp(60., 415.),
                    false,
                );
            });
        });
    }

    fn recent_list(&mut self, ui: &mut egui::Ui, height: f32, menu: bool) {
        let enabled = !self.dialog_open()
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
        // Drawing this list must not stat paths on removable or sleeping volumes.
        egui::ScrollArea::vertical()
            .id_salt("recent_rows")
            .max_height(height)
            .auto_shrink([false,true])
            .show(ui,|ui|{
                ui.spacing_mut().item_spacing.y=2.;
                for (index,entry) in self.recent_files.entries.iter().enumerate() {
                    let Ok(path)=entry.path.decode() else{continue;};
                    let (open,forget)=ui.push_id(&path,|ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x=4.;
                            let open=recent_button(ui,&path,entry.kind,enabled);
                            let forget=ui.add_enabled_ui(!self.preferences_read_failed && enabled,|ui|{
                                widgets::flat_icon(ui,Icon::Close,false,"목록에서만 제거 · Remove from recent files",24.)
                            }).inner;
                            #[cfg(test)]
                            ui.data_mut(|d|{
                                d.insert_temp(egui::Id::new(("recent_file",index)),open.rect);
                                d.insert_temp(egui::Id::new(("forget_file",index)),forget.rect);
                            });
                            (open.clicked(),forget.clicked())
                        }).inner
                    }).inner;
                    if enabled && open {chosen=Some((path,entry.kind));}
                    if forget {remove=Some(index);}
                }
            });
        ui.separator();
        let clear = ui
            .add_enabled(
                enabled && !self.preferences_read_failed,
                egui::Button::new("최근 파일 목록 비우기"),
            )
            .on_hover_text("기록만 지우고 파일은 유지합니다 · Clear history");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("recent_files_clear"), clear.rect)
        });
        if let Some(index) = remove {
            self.remove_recent(Some(index));
        } else if clear.clicked() {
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
    let h = ui.text_style_height(&egui::TextStyle::Button).max(19.) + 9.;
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
    let hot = response.hovered() || response.has_focus();
    if hot && enabled {
        ui.painter().rect_filled(
            r,
            ui.visuals().menu_corner_radius,
            ui.visuals().selection.bg_fill,
        );
    }
    let slot = egui::Rect::from_center_size(
        r.left_center() + egui::vec2(14., 0.),
        egui::Vec2::splat(24.),
    );
    widgets::paint_flat_icon(ui, slot, icon, hot, 22.);
    let mut inner = r.shrink2(egui::vec2(5., 1.));
    inner.min.x += 24.;
    let parent_width =
        if parent.is_empty() { 0. } else { (inner.width() * 0.32).min(135.) };
    let paint = |text: String, right: bool, space: f32| {
        let ink = if right {
            ui.visuals().weak_text_color()
        } else {
            ui.visuals().text_color()
        };
        let mut job = egui::text::LayoutJob::simple_singleline(
            text,
            egui::TextStyle::Button.resolve(ui.style()),
            ink,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(space.max(1.));
        let g = ui.painter().layout_job(job);
        let x = if right { inner.right() - g.size().x } else { inner.left() };
        ui.painter().with_clip_rect(ui.clip_rect().intersect(inner)).galley(
            egui::pos2(x, inner.center().y - g.size().y / 2.),
            g,
            ink,
        );
    };
    paint(name, false, inner.width() - parent_width - 5.);
    if parent_width > 0. {
        paint(parent, true, parent_width);
    }
    response.on_hover_text(format!(
        "{kind}\n{}",
        crate::ui_text::display_name(&path.to_string_lossy())
    ))
}

#[cfg(test)]
mod tests;
