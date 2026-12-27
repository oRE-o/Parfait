//! Display aliases belong to the UI only. Saved names also identify assignments.
use super::{BrushLibrary, Preset};
use crate::{app::Parfait, shortcuts::Command, ui_text, widgets};
use eframe::egui;
use std::borrow::Cow;

pub(super) fn names(raw: &str) -> (&str, &str) {
    match raw {
        "Round pen" => ("둥근 펜", raw),
        "Soft airbrush" => ("부드러운 에어브러시", raw),
        "Dotted pen" => ("점선 펜", raw),
        "Continuous airbrush" => ("연속 에어브러시", raw),
        "Graphite pencil" => ("흑연 연필", raw),
        "Flat marker" => ("평면 마커", raw),
        "Calligraphy" => ("캘리그래피", raw),
        "Dry pencil" => ("건식 연필", raw),
        "Hard eraser" => ("단단한 지우개", raw),
        "Soft eraser" => ("부드러운 지우개", raw),
        "Color blend" => ("색 섞기", raw),
        "Local blur" => ("부분 흐리기", raw),
        "Smudge" => ("손가락", raw),
        "Capped marker" => ("농도 제한 마커", raw),
        "별 장식" => (raw, "Star decoration"),
        "원 장식" => (raw, "Circle decoration"),
        _ => (raw, ""),
    }
}

pub(crate) fn brush_label(raw: &str) -> Cow<'_, str> {
    let (ko, en) = names(raw);
    if en.is_empty() {
        Cow::Borrowed(raw)
    } else {
        Cow::Owned(format!("{ko} · {en}"))
    }
}

#[derive(Default)]
pub(super) struct Finder {
    input: crate::settings::search::SearchInput,
    cursor: usize,
}

impl BrushLibrary {
    fn results(&self, presets: &[Preset]) -> Vec<usize> {
        let needle = ui_text::search_text(&self.query);
        presets
            .iter()
            .enumerate()
            .filter_map(|(i, preset)| {
                if self.favorites_only && !preset.favorite {
                    return None;
                }
                (needle.is_empty()
                    || ui_text::search_text(&brush_label(&preset.name))
                        .contains(&needle))
                .then_some(i)
            })
            .collect()
    }
}

impl Parfait {
    pub(super) fn brush_finder(&mut self, ui: &mut egui::Ui) {
        let button = widgets::icon(
            ui,
            widgets::Icon::Search,
            false,
            "전체 브러시 찾기 · 한글, 영어, 즐겨찾기",
        );
        #[cfg(test)]
        self.brush_library.targets.push(("Finder".into(), button.rect));
        let screen = ui.ctx().content_rect();
        let width = (screen.width() - 28.).clamp(100., 272.);
        let mut popup = egui::Popup::menu(&button)
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if screen.height() < 450. {
            popup = popup
                .at_position(screen.min + egui::vec2(6., 6.))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
        }
        let preview = ui
            .data_mut(|d| {
                d.remove_temp::<bool>(egui::Id::new("capture_brush_finder"))
            })
            .unwrap_or(false);
        if preview {
            egui::Popup::open_id(
                ui.ctx(),
                egui::Popup::default_response_id(&button),
            );
        }
        let opening = button.clicked() || preview;
        if opening {
            self.brush_library.query.clear();
            self.brush_library.finder = Default::default();
        }
        popup.show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(3., 3.);
            let id = button.id.with("finder_search");
            let library = &mut self.brush_library;
            let nav =
                library.finder.input.read_popup(ui, id, &mut library.query);
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                ui.memory_mut(|m| m.surrender_focus(id));
                ui.close();
                return;
            }
            let reset = ui
                .horizontal(|ui| {
                    let input = ui.add_sized(
                        [(width - 56.).max(1.), 25.],
                        egui::TextEdit::singleline(&mut library.query)
                            .id(id)
                            .char_limit(80)
                            .hint_text("전체 브러시 찾기"),
                    );
                    let clear = ui
                        .add_enabled(
                            !library.query.is_empty()
                                && !library.finder.input.composing,
                            egui::Button::new("×")
                                .min_size(egui::vec2(22., 22.)),
                        )
                        .on_hover_text("검색어 지우기");
                    let favorites = widgets::icon(
                        ui,
                        widgets::Icon::Favorite,
                        library.favorites_only,
                        "즐겨찾기만 표시",
                    );
                    #[cfg(test)]
                    {
                        library
                            .targets
                            .push(("Favorites".into(), favorites.rect));
                        library
                            .targets
                            .push(("Clear search".into(), clear.rect));
                    }
                    if clear.clicked() {
                        library.query.clear();
                    }
                    if favorites.clicked() {
                        library.favorites_only ^= true;
                    }
                    let reset =
                        opening || clear.clicked() || favorites.clicked();
                    if reset || nav.enter {
                        input.request_focus();
                    }
                    reset || input.changed()
                })
                .inner;
            let results = self.brush_library.results(&self.presets);
            ui.separator();
            if results.is_empty() {
                ui.weak(if self.brush_library.favorites_only {
                    "일치하는 즐겨찾기가 없습니다. 별을 눌러 전체를 확인하세요."
                } else {
                    "일치하는 브러시가 없습니다."
                });
                return;
            }
            let cursor = &mut self.brush_library.finder.cursor;
            if reset {
                *cursor = 0;
            }
            *cursor = cursor
                .saturating_add_signed(nav.direction)
                .min(results.len() - 1);
            let candidate = results[*cursor];
            let mut pick = nav.enter.then_some(candidate);
            let hint = format!(
                "{} / {}   ↑ ↓ 이동 · Enter 선택 · Esc 취소",
                *cursor + 1,
                results.len()
            );
            ui.add(
                egui::Label::new(egui::RichText::new(&hint).weak().small())
                    .truncate(),
            )
            .on_hover_text(hint);
            let row_height =
                (ui.text_style_height(&egui::TextStyle::Button) + 5.).max(24.);
            let mut list = egui::ScrollArea::vertical()
                .max_height((screen.height() - 122.).clamp(36., 290.));
            if reset {
                list = list.vertical_scroll_offset(0.);
            }
            let _scroll = list.show(ui, |ui| {
                for index in results {
                    let preset = &self.presets[index];
                    let command = Command::BrushPreset(index as u8);
                    let used = self.navigation_tool == 0
                        && preset.name == self.tip_name;
                    let label = brush_label(&preset.name);
                    let mut option =
                        egui::Button::selectable(candidate == index, "")
                            .left_text(label.as_ref())
                            .truncate();
                    if ui.available_width() > row_height * 8. {
                        option = option.shortcut_text(
                            self.tools.preset_category(preset).label(),
                        );
                    }
                    let row = ui
                        .add_sized([ui.available_width(), row_height], option)
                        .on_hover_text(self.command_tooltip(command).as_ref());
                    if used {
                        ui.painter().rect_filled(
                            egui::Rect::from_center_size(
                                row.rect.left_center() + egui::vec2(1.5, 0.),
                                egui::vec2(3., row_height * 0.65),
                            ),
                            1.,
                            ui.visuals().selection.stroke.color,
                        );
                    }
                    if index == candidate && (nav.direction != 0 || reset) {
                        row.scroll_to_me_animation(
                            None,
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    #[cfg(test)]
                    self.brush_library
                        .targets
                        .push((format!("Find {index}"), row.rect));
                    if row.clicked() {
                        pick = Some(index);
                    }
                }
            });
            #[cfg(test)]
            self.brush_library
                .targets
                .push(("Results".into(), _scroll.inner_rect));
            if let Some(index) = pick {
                self.execute_command(
                    Command::BrushPreset(index as u8),
                    ui.ctx(),
                );
                ui.close();
            }
        });
    }
}
