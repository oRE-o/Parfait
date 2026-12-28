//! Filtering never changes a selection or the input order.
use super::{Item, Source, egui, ui_text, widgets};
use crate::settings::search;

#[derive(Default)]
pub(super) struct Filter {
    query: String,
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
}

impl Filter {
    pub(super) fn reveal_after_edit(&mut self, index: usize) {
        self.edited = Some(index);
    }

    pub(super) fn matches(&self, items: &[Item]) -> Vec<usize> {
        let needle = ui_text::search_text(&self.query);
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
                (needle.is_empty()
                    || [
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
                    .iter()
                    .any(|s| ui_text::search_text(s).contains(&needle)))
                .then_some(index)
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
    ) -> Matches {
        if items.len() == 1 {
            return Matches {
                indices: vec![0],
                reset: false,
                cursor: None,
                scroll_to_cursor: false,
                masks_changed: false,
                edit_spacing: false,
            };
        }
        let id = egui::Id::new("import-brush-filter");
        let before = self.query.clone();
        let old_mode = (self.selected_only, self.image_only);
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
                "Esc 검색어 지우기 · Ctrl/Cmd+P 획 보기"
            ),
            scope
        );
        if !packing {
            hint.push_str(
                "\nF2 이름·크기·간격 편집 · Edit name, size and spacing",
            );
        }
        let edited = self.edited.take();
        let batch =
            items.iter().filter(|item| item.masks.is_some()).take(2).count()
                == 2;
        let (indices, masks_changed, edit_spacing) = ui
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
                if nav.find {
                    search::select_all(&field, &self.query);
                }
                if nav.enter || edited.is_some() {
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
            scroll_to_cursor: nav.direction != 0
                || nav.enter
                || edited.is_some(),
            masks_changed,
            edit_spacing,
        }
    }
}
