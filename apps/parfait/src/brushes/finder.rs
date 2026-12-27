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
        if button.clicked() {
            self.brush_library.query.clear();
        }
        popup.show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(3., 3.);
            let (input, reset) = ui
                .horizontal(|ui| {
                    let input = ui.add_sized(
                        [(width - 28.).max(1.), 25.],
                        egui::TextEdit::singleline(
                            &mut self.brush_library.query,
                        )
                        .char_limit(80)
                        .hint_text("전체 브러시 찾기"),
                    );
                    if button.clicked() {
                        input.request_focus();
                    }
                    let favorites = widgets::icon(
                        ui,
                        widgets::Icon::Favorite,
                        self.brush_library.favorites_only,
                        "즐겨찾기만 표시",
                    );
                    #[cfg(test)]
                    self.brush_library
                        .targets
                        .push(("Favorites".into(), favorites.rect));
                    if favorites.clicked() {
                        self.brush_library.favorites_only ^= true;
                        input.request_focus();
                    }
                    let reset = button.clicked()
                        || favorites.clicked()
                        || input.changed();
                    (input, reset)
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
            let enter = input.lost_focus()
                && ui.input(|i| {
                    i.key_pressed(egui::Key::Enter)
                        && !i
                            .events
                            .iter()
                            .any(|event| matches!(event, egui::Event::Ime(_)))
                });
            let mut pick = enter.then_some(results[0]);
            let mut list = egui::ScrollArea::vertical()
                .max_height((screen.height() - 90.).clamp(36., 290.));
            if reset {
                list = list.vertical_scroll_offset(0.);
            }
            list.show(ui, |ui| {
                for index in results {
                    let preset = &self.presets[index];
                    let command = Command::BrushPreset(index as u8);
                    let row = ui
                        .add_sized(
                            [ui.available_width(), 24.],
                            egui::Button::selectable(
                                self.navigation_tool == 0
                                    && preset.name == self.tip_name,
                                "",
                            )
                            .left_text(brush_label(&preset.name).as_ref())
                            .shortcut_text(
                                self.tools.preset_category(preset).label(),
                            )
                            .truncate(),
                        )
                        .on_hover_text(self.command_tooltip(command).as_ref());
                    #[cfg(test)]
                    self.brush_library
                        .targets
                        .push((format!("Find {index}"), row.rect));
                    if row.clicked() {
                        pick = Some(index);
                    }
                }
            });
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
