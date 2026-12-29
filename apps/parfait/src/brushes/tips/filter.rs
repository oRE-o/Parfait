//! Filtering never changes a selection or the input order.
use super::{Item, Source, egui, ui_text, widgets};
use crate::settings::search;

#[derive(Default)]
pub(super) struct Filter {
    query: String,
    started: bool,
    selected_only: bool,
    image_only: bool,
    input: search::SearchInput,
    cursor: Option<usize>,
    edited: Option<usize>,
}

pub(super) struct Matches {
    pub indices: Vec<usize>,
    pub reset: bool,
    pub cursor: Option<usize>,
    pub scroll_to_cursor: bool,
    pub masks_changed: bool,
    pub edit_spacing: bool,
    pub toggle_visible: bool,
    pub isolate: Option<usize>,
}

impl Filter {
    pub(super) fn checked_only(&self) -> bool {
        self.selected_only
    }

    pub(super) fn keep_position(&mut self, items: &[Item]) {
        let matches = self.matches(items);
        let anchor =
            self.cursor.and_then(|pos| matches.get(pos).copied()).or_else(
                || matches.into_iter().find(|&index| items[index].selected),
            );
        self.edited = anchor;
        self.refocus();
    }

    pub(super) fn refocus(&mut self) {
        self.started = false;
    }

    pub(super) fn reveal_after_edit(&mut self, index: usize) {
        self.edited = Some(index);
    }

    pub(super) fn matches(&self, items: &[Item]) -> Vec<usize> {
        // Preserve space-insensitive matches within one field ("g br"),
        // and allow separate terms to match different parts of a result.
        let needle = ui_text::search_text(&self.query);
        let mut words: Vec<_> = self
            .query
            .split_whitespace()
            .map(ui_text::search_text)
            .map(|word| (word, false))
            .collect();
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                if (self.selected_only && !item.selected)
                    || (self.image_only && item.original == [0, 0])
                {
                    return None;
                }
                let aliases = match item.source {
                    Source::Netpbm(_) => "Netpbm PNM Image 그림 마스크 mask",
                    Source::Vbr => "GIMP 김프 생성 브러시 parametric generated",
                    Source::Pat => "GIMP 김프 패턴 무늬 pattern tile",
                    Source::Gbr | Source::Gih => "GIMP 김프",
                    Source::Apng => "Animated PNG 애니메이션 프레임 frame 그림",
                    Source::Abr => "Photoshop 포토샵",
                    Source::Psd => {
                        "Photoshop 포토샵 통합 이미지 합성 그림 composite image"
                    }
                    Source::Painting(crate::image_import::Painting::Krita) => "Krita 크리타 통합 이미지 합성 그림 composite image",
                    Source::Painting(_) => "OpenRaster 오픈래스터 통합 이미지 합성 그림 composite image",
                    Source::Zip => "ZIP 압축",
                    Source::Bundle => "Krita 크리타",
                    Source::Canvas | Source::Image => "Image 그림",
                    Source::Preset => "Parfait 파페 프리셋",
                };
                if needle.is_empty() { return Some(index); }
                let (ko,en) = super::super::finder::names(&item.preset.name);
                let fields = [
                        ko, en,
                        &item.preset.name[..],
                        item.initial.as_ref().map_or("", |v| v.name.as_str()),
                        &item.filename,
                        item.bundle.as_deref().unwrap_or_default(),
                        item.source_info.as_deref().unwrap_or_default(),
                        if item.in_zip {
                            "ZIP 압축 묶음"
                        } else if item.bundle.is_some() {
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
;
                for (_, matched) in &mut words { *matched = false; }
                for field in fields {
                    if field.is_empty() { continue; }
                    let normalized = ui_text::search_text(field);
                    if normalized.contains(&needle) { return Some(index); }
                    if words.len() > 1 {
                        for (word, matched) in &mut words {
                            if !*matched { *matched = normalized.contains(word.as_str()); }
                        }
                        if words.iter().all(|(_, matched)| *matched) { return Some(index); }
                    }
                }
                None
            })
            .collect()
    }
    pub(super) fn composing(&self, ui: &egui::Ui) -> bool {
        self.input.composing
            || ui.input(|i| {
                i.events.iter().any(|e| matches!(e, egui::Event::Ime(_)))
            })
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        items: &mut [Item],
        slots: usize,
        count: &mut usize,
        columns: usize,
        packing: bool,
        single: bool,
    ) -> Matches {
        let id = egui::Id::new("import-brush-filter");
        let can_cycle =
            !packing && (items.len() == 1 || ui.memory(|m| m.has_focus(id)));
        let allowed =
            !self.composing(ui) && !egui::Popup::is_any_open(ui.ctx());
        let only =
            allowed && items.len() > 1 && pressed(ui, egui::Key::F3, false);
        let toggle_visible = allowed && pressed(ui, egui::Key::F3, true);
        let cycle = allowed && can_cycle && pressed(ui, egui::Key::F4, false);
        if items.len() == 1 {
            return Matches {
                indices: vec![0],
                reset: false,
                cursor: None,
                isolate: None,
                scroll_to_cursor: false,
                masks_changed: cycle && items[0].cycle_mask(),
                edit_spacing: false,
                toggle_visible,
            };
        }
        let mut isolate = None;
        let before = self.query.clone();
        let old_mode = (self.selected_only, self.image_only);
        if only {
            self.selected_only ^= true;
            ui.ctx().request_repaint();
        }
        let clear_selection_filter = (self.selected_only || self.image_only)
            && self.query.is_empty()
            && !self.composing(ui)
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
        if clear_selection_filter {
            self.selected_only = false;
            self.image_only = false;
            ui.ctx().request_repaint();
        }
        let mut nav = self.input.read(ui, id, &mut self.query, true);
        if !self.composing(ui)
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.memory(|m| m.has_focus(id))
        {
            ui.input_mut(|input| {
                for (key, direction) in
                    [(egui::Key::PageDown, 1), (egui::Key::PageUp, -1)]
                {
                    if input.consume_key(egui::Modifiers::NONE, key) {
                        nav.direction += direction * columns as isize;
                    }
                }
            });
        }
        let scope =
            if packing { "이름·분류" } else { "이름·파일·형식" };
        let mut hint = format!(
            concat!(
                "{} · Find · Ctrl/Cmd+F\n",
                "↑ ↓ 한 항목 · PgUp PgDn 한 줄 · Enter 선택\n",
                "F3 선택만 · Shift+F3 결과 전체\nF8 한 항목만 선택 · Shift+F8 이전 선택 복원\nEsc 검색어 지우기 · Ctrl/Cmd+P 획 보기 · F9 격자/목록"
            ),
            scope
        );
        if !packing {
            hint.push_str(
                "\nF2 이름·크기·간격 편집 · Edit name, size and spacing\nF4 마스크 변경 · Cycle mask",
            );
        }
        let edited = self.edited.take();
        let batch =
            items.iter().filter(|item| item.masks.is_some()).take(2).count()
                == 2;
        let (mut indices, mut masks_changed, edit_spacing) = ui
            .horizontal(|ui| {
                let reserve = if batch { 147. } else { 103. };
                let field = ui
                    .add_sized(
                        [(ui.available_width() - reserve).max(72.), 26.],
                        egui::TextEdit::singleline(&mut self.query)
                            .id(id)
                            .char_limit(80)
                            .hint_text(format!("{scope} 찾기")),
                    )
                    .on_hover_text(hint);
                field.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::TextEdit,
                        true,
                        "브러시 검색 · Search brushes",
                    )
                });
                if !self.started {
                    self.started = true;
                    if !egui::Popup::is_any_open(ui.ctx()) {
                        field.request_focus();
                    }
                }
                if nav.find {
                    search::select_all(&field, &self.query);
                }
                if nav.enter || edited.is_some() || only {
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
                    self.image_only = false;
                    field.request_focus();
                }
                let selected = widgets::icon(
                    ui,
                    widgets::Icon::Check,
                    self.selected_only,
                    "선택한 항목만 보기 · Show selected only · F3",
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
                if packing {
                    let image = widgets::icon(
                        ui,
                        widgets::Icon::Material,
                        self.image_only,
                        "이미지 팁만 보기 · Image tips only · PNG / GBR",
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("tip-filter", "images")),
                            image.rect,
                        )
                    });
                    if image.clicked() {
                        self.image_only ^= true;
                    }
                }
                let indices = self.matches(items);
                let changed =
                    batch && super::masks::batch_menu(ui, items, &indices);
                let spacing = !packing
                    && super::spacing::button(
                        ui,
                        &indices,
                        items,
                        self.composing(ui),
                    );
                (indices, changed, spacing)
            })
            .inner;
        let reset = before != self.query
            || old_mode != (self.selected_only, self.image_only);
        let focused = ui.memory(|m| m.has_focus(id));
        if reset || !focused {
            self.cursor = None;
        }
        if let Some(index) = edited {
            self.cursor = indices.iter().position(|&i| i == index);
        }
        // A mouse click or select-only toggle can remove the previous row.
        self.cursor = self.cursor.filter(|&i| i < indices.len());
        if !indices.is_empty() && (nav.direction != 0 || nav.enter || cycle) {
            let row = match self.cursor {
                None if nav.direction < 0 => indices.len() - 1,
                None => 0,
                Some(pos) => pos
                    .saturating_add_signed(nav.direction)
                    .min(indices.len() - 1),
            };
            self.cursor = Some(row);
            if cycle {
                masks_changed |= items[indices[row]].cycle_mask();
            }
            if nav.enter && !self.input.composing {
                let item = &mut items[indices[row]];
                if item.selected {
                    item.selected = false;
                    *count -= 1;
                    if self.selected_only {
                        indices.remove(row);
                        self.cursor = indices
                            .len()
                            .checked_sub(1)
                            .map(|last| row.min(last));
                    }
                } else if single {
                    isolate = Some(indices[row]);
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
            isolate,
            toggle_visible,
            scroll_to_cursor: cycle
                || nav.direction != 0
                || nav.enter
                || edited.is_some(),
            masks_changed,
            edit_spacing,
        }
    }
}

// The panel owns these keys only outside popups and IME composition. A held
// function key must never toggle a selection repeatedly.
pub(super) fn pressed(ui: &egui::Ui, wanted: egui::Key, shift: bool) -> bool {
    let mods =
        if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
    ui.input_mut(|input| {
        let mut hit = false;
        input.events.retain(|event| {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } = event
                && *key == wanted
                && *modifiers == mods
            {
                hit |= !repeat;
                return false;
            }
            true
        });
        hit
    })
}
