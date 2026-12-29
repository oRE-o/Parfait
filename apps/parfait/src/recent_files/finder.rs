//! Transient filter for the last-tab screen. Never scan the filesystem.
use super::{Command, Icon, Kind, Parfait, egui, widgets};
use crate::{settings::search, ui_text::search_text};
use egui::{Id, RichText, Ui, vec2};
use std::path::Path;

#[derive(Default)]
pub(crate) struct Finder {
    query: String,
    committed: String,
    input: search::SearchInput,
    kind: Option<Kind>,
    cursor: usize,
}

pub(super) struct Matches {
    pub rows: Vec<usize>,
    pub selected: Option<usize>,
    pub open: bool,
    pub reveal: bool,
    pub filtered: bool,
}

impl Finder {
    fn matches(&self, path: &Path, kind: Kind) -> bool {
        let category = match kind {
            Kind::Project => "parfait 파르페 프로젝트",
            Kind::Image => "image 이미지",
            Kind::Psd => "photoshop 포토샵 psd",
        };
        search_text(&path.to_string_lossy()).contains(&self.committed)
            || search_text(category).contains(&self.committed)
    }
}

impl Parfait {
    pub(super) fn find_recent(
        &mut self,
        ui: &mut Ui,
        enabled: bool,
    ) -> Matches {
        let finder = &mut self.recent_finder;
        let id = Id::new("recent_file_search");
        let nav = if enabled {
            finder.input.read(ui, id, &mut finder.query, true)
        } else {
            Default::default()
        };
        let mut reset = false;
        let mut focused = false;
        let mut reveal = false;
        ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal(|ui| {
                let find =
                    if cfg!(target_os = "macos") { "Cmd+F" } else { "Ctrl+F" };
                ui.spacing_mut().item_spacing.x = 6.;
                let (slot, _) = ui
                    .allocate_exact_size(vec2(20., 24.), egui::Sense::hover());
                widgets::paint_flat_icon(ui, slot, Icon::Search, false, 18.);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut finder.query)
                        .id(id)
                        .desired_width((ui.available_width() - 46.).max(68.))
                        .margin(egui::Margin::symmetric(7, 5))
                        .char_limit(128)
                        .hint_text(format!(
                            "파일명 · 폴더 · 형식 검색   {find}"
                        )),
                );
                if nav.find {
                    search::select_all(&search, &finder.query);
                }
                focused = search.has_focus() || nav.enter;
                reveal = search.gained_focus();
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(Id::new("recent_search"), search.rect)
                });
                search.on_hover_text(
                    "↑ ↓ 결과 이동 · Enter 열기 · Esc 검색 지우기",
                );
                if (!finder.query.is_empty() || finder.kind.is_some())
                    && widgets::flat_icon(
                        ui,
                        Icon::Close,
                        false,
                        "검색과 형식 필터 지우기",
                        24.,
                    )
                    .clicked()
                {
                    *finder = Finder::default();
                    reset = true;
                    ui.memory_mut(|m| m.request_focus(id));
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                for (kind, label) in [
                    (None, "전체"),
                    (Some(Kind::Project), "Parfait"),
                    (Some(Kind::Psd), "PSD"),
                    (Some(Kind::Image), "이미지"),
                ] {
                    let r = ui.selectable_label(
                        finder.kind == kind,
                        RichText::new(label).size(
                            egui::TextStyle::Body
                                .resolve(ui.style())
                                .size
                                .clamp(11., 17.),
                        ),
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(Id::new(("recent_filter", label)), r.rect)
                    });
                    if r.clicked() {
                        finder.kind = kind;
                        reset = true;
                    }
                }
            });
        });
        if !finder.input.composing {
            let query = search_text(&finder.query);
            reset |= query != finder.committed;
            finder.committed = query;
        }
        let rows: Vec<_> = self
            .recent_files
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                if finder.kind.is_some_and(|k| k != e.kind) {
                    return None;
                }
                if finder.committed.is_empty() {
                    return Some(i);
                }
                let path = e.path.decode().ok()?;
                finder.matches(&path, e.kind).then_some(i)
            })
            .collect();
        if reset {
            finder.cursor = 0;
        }
        let len = rows.len().max(1);
        finder.cursor = (finder.cursor.min(len - 1) as isize + nav.direction)
            .rem_euclid(len as isize) as usize;
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(Id::new("recent_results"), rows.clone()));
        let selected =
            rows.get(finder.cursor).copied().filter(|_| focused && enabled);
        Matches {
            rows,
            selected,
            open: nav.enter && selected.is_some(),
            reveal: reset || reveal || nav.find || nav.direction != 0,
            filtered: finder.kind.is_some() || !finder.committed.is_empty(),
        }
    }

    pub(super) fn home_actions(&mut self, ui: &mut Ui) {
        let width = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
        let row = ui.text_style_height(&egui::TextStyle::Body);
        let disabled = egui::Popup::is_any_open(ui.ctx())
            || self.dialog_open()
            || crate::file_dialog::input_blocked(ui.ctx());
        ui.horizontal(|ui| {
            for (cmd, label, icon) in [
                (Command::NewDrawing, "새 그림…", Icon::Plus),
                (Command::OpenProject, "그림 열기…", Icon::Folder),
            ] {
                let shortcut = self.keymap.summary(cmd);
                let show_hint = !shortcut.is_empty() && width >= 215.;
                let mut button = egui::Button::new("")
                    .min_size(vec2(width, (row + 18.).max(42.)));
                if cmd == Command::NewDrawing {
                    button = button
                        .fill(ui.visuals().selection.bg_fill)
                        .stroke(ui.visuals().selection.stroke);
                }
                let r = ui.add_enabled(!disabled, button);
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        r.enabled(),
                        label,
                    )
                });
                let rect = r.rect;
                let slot = egui::Rect::from_center_size(
                    rect.left_center() + vec2(20., 0.),
                    vec2(22., 22.),
                );
                widgets::paint_flat_icon(
                    ui,
                    slot,
                    icon,
                    cmd == Command::NewDrawing,
                    20.,
                );
                let v = ui.visuals();
                let p = ui.painter_at(rect);
                let font = egui::FontId::proportional(
                    egui::TextStyle::Body
                        .resolve(ui.style())
                        .size
                        .clamp(13., 20.),
                );
                let text = p.text(
                    rect.left_center() + vec2(39., 0.),
                    egui::Align2::LEFT_CENTER,
                    label,
                    font,
                    v.strong_text_color(),
                );
                if show_hint {
                    let g = p.layout_no_wrap(
                        shortcut.into(),
                        egui::FontId::proportional(12.),
                        v.weak_text_color(),
                    );
                    if text.right() + g.size().x + 24. < rect.right() {
                        p.galley(
                            rect.right_center()
                                - vec2(g.size().x + 12., g.size().y * 0.5),
                            g,
                            v.weak_text_color(),
                        );
                    }
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(Id::new(("action_button", label)), rect)
                });
                if r.on_hover_text(self.keymap.tooltip(cmd)).clicked() {
                    self.execute_command(cmd, ui.ctx());
                }
            }
        });
    }
}
