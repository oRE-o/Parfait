//! Filtering never changes a selection or the input order.
use super::{Item, Source, egui, ui_text, widgets};
use crate::settings::search;

#[derive(Default)]
pub(super) struct Filter {
    query: String,
    selected_only: bool,
    input: search::SearchInput,
    cursor: Option<usize>,
}

pub(super) struct Matches {
    pub indices: Vec<usize>,
    pub reset: bool,
    pub cursor: Option<usize>,
    pub scroll_to_cursor: bool,
}

impl Filter {
    fn matches(&self, items: &[Item]) -> Vec<usize> {
        let needle = ui_text::search_text(&self.query);
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                if self.selected_only && !item.selected {
                    return None;
                }
                let aliases = match item.source {
                    Source::Gbr | Source::Gih => "GIMP 김프",
                    Source::Abr => "Photoshop 포토샵",
                    Source::Bundle => "Krita 크리타",
                    Source::Image => "Image 그림",
                    Source::Preset => "Parfait 파페 프리셋",
                };
                (needle.is_empty()
                    || [
                        &item.preset.name[..],
                        &item.filename,
                        item.bundle.as_deref().unwrap_or_default(),
                        if item.bundle.is_some() {
                            "Krita 크리타 bundle 묶음"
                        } else {
                            ""
                        },
                        if item.duplicate.is_some() {
                            "같은 모양 중복 duplicate"
                        } else {
                            ""
                        },
                        item.duplicate.as_deref().unwrap_or_default(),
                        item.source.label(),
                        aliases,
                    ]
                    .iter()
                    .any(|s| ui_text::search_text(s).contains(&needle)))
                .then_some(index)
            })
            .collect()
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        items: &mut [Item],
        slots: usize,
        count: &mut usize,
    ) -> Matches {
        if items.len() == 1 {
            return Matches {
                indices: vec![0],
                reset: false,
                cursor: None,
                scroll_to_cursor: false,
            };
        }
        let id = egui::Id::new("import-brush-filter");
        let before = self.query.clone();
        let old_mode = self.selected_only;
        let nav = self.input.read(ui, id, &mut self.query, true);
        let hint = concat!(
            "이름·파일·형식 · Find · Ctrl/Cmd+F\n",
            "↑ ↓ 이동 · Enter 선택 · Esc 검색어 지우기"
        );
        ui.horizontal(|ui| {
            let field = ui
                .add_sized(
                    [(ui.available_width() - 72.).max(72.), 26.],
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .char_limit(80)
                        .hint_text("이름·파일·형식 찾기"),
                )
                .on_hover_text(hint);
            if nav.find {
                search::select_all(&field, &self.query);
            }
            if nav.enter {
                field.request_focus();
            }
            if widgets::icon(
                ui,
                widgets::Icon::Close,
                false,
                "검색어와 필터 지우기 · Clear filters",
            )
            .clicked()
                && !self.input.composing
            {
                self.query.clear();
                self.selected_only = false;
                field.request_focus();
            }
            let selected = widgets::icon(
                ui,
                widgets::Icon::Check,
                self.selected_only,
                "선택한 항목만 보기 · Show selected only",
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("tip-filter", "selected")),
                    selected.rect,
                )
            });
            if selected.clicked() {
                self.selected_only ^= true;
            }
        });
        let reset = before != self.query || old_mode != self.selected_only;
        let indices = self.matches(items);
        let focused = ui.memory(|m| m.has_focus(id));
        if reset || !focused {
            self.cursor = None;
        }
        if !indices.is_empty() && (nav.direction != 0 || nav.enter) {
            let row = match self.cursor {
                None if nav.direction < 0 => indices.len() - 1,
                None => 0,
                Some(pos) => pos
                    .saturating_add_signed(nav.direction)
                    .min(indices.len() - 1),
            };
            self.cursor = Some(row);
            if nav.enter && !self.input.composing {
                let item = &mut items[indices[row]];
                if item.selected {
                    item.selected = false;
                    *count -= 1;
                } else if *count < slots {
                    item.selected = true;
                    *count += 1;
                }
                ui.ctx().request_repaint();
            }
        }
        Matches {
            indices,
            reset,
            cursor: self.cursor,
            scroll_to_cursor: nav.direction != 0 || nav.enter,
        }
    }
}
