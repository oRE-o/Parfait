//! Display aliases belong to the UI only. Saved names also identify assignments.
use super::{BrushLibrary, BrushSamples, Preset};
use crate::{app::Parfait, shortcuts::Command, ui_text, widgets};
use eframe::egui::{self, Rect, vec2};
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
    fn results(
        &self,
        presets: &[Preset],
        tools: &crate::tools::ToolSettings,
        recent: bool,
    ) -> Vec<usize> {
        let needle = ui_text::search_text(&self.query);
        presets
            .iter()
            .enumerate()
            .filter_map(|(i, preset)| {
                if (recent && !self.imported.contains(&i))
                    || (!recent && self.favorites_only && !preset.favorite)
                {
                    return None;
                }
                if needle.is_empty()
                    || ui_text::search_text(&brush_label(&preset.name))
                        .contains(&needle)
                {
                    return Some(i);
                }
                // Include custom brushes filed under a tool such as Navigation.
                let category = tools.preset_category(preset);
                (ui_text::search_text(category.label()) == needle
                    || ui_text::search_text(category.english()) == needle)
                    .then_some(i)
            })
            .collect()
    }
}

impl Parfait {
    pub(crate) fn preview_recent_brushes(&mut self, ctx: &egui::Context) {
        // Screenshot mode only. Stand-ins do not add or modify any presets.
        self.brush_library.imported = (0..self.presets.len().min(6)).collect();
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("capture_recent_brushes"), true)
        });
    }

    pub(super) fn try_brush(&mut self, index: usize, ctx: &egui::Context) {
        let command = Command::BrushPreset(index as u8);
        if self.dialog_open()
            || self.settings.reordering_bar()
            || self.spring_tool.is_some()
            || crate::file_dialog::input_blocked(ctx)
            || self.command_disabled_reason(command).is_some()
        {
            return;
        }
        self.execute_command(command, ctx);
        if self.navigation_tool == 0
            && self.tip_name == self.presets[index].name
        {
            self.brush_library.reveal = Some(index);
            self.brush_details.open_scratchpad();
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(super) fn brush_finder(
        &mut self,
        ui: &mut egui::Ui,
        recent: bool,
        can_render: &mut bool,
    ) {
        let (icon, label, capture) = if recent {
            (
                widgets::Icon::Clock,
                "최근 가져온 브러시 · Last import",
                "capture_recent_brushes",
            )
        } else {
            (
                widgets::Icon::Search,
                "전체 브러시 찾기 · 이름, 분류, 즐겨찾기 · Find brushes",
                "capture_brush_finder",
            )
        };
        let button = widgets::icon(ui, icon, false, label);
        #[cfg(test)]
        self.brush_library.targets.push((
            if recent { "Recent" } else { "Finder" }.into(),
            button.rect,
        ));
        let screen = ui.ctx().content_rect();
        let font = egui::TextStyle::Button.resolve(ui.style());
        let preferred: f32 = if recent { 416. } else { 360. };
        let width = (screen.width() - 28.).clamp(
            100.,
            preferred.max(font.size * 20. + if recent { 56. } else { 0. }),
        );
        let mut popup = egui::Popup::menu(&button)
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if screen.height() < 520. {
            popup = popup
                .at_position(screen.min + egui::vec2(6., 6.))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
        }
        let preview = ui
            .data_mut(|d| d.remove_temp::<bool>(egui::Id::new(capture)))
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
                        [(width - if recent { 28. } else { 56. }).max(1.), 25.],
                        egui::TextEdit::singleline(&mut library.query)
                            .id(id)
                            .char_limit(80)
                            .hint_text(if width < 260. {
                                "검색"
                            } else if recent {
                                "최근 가져온 브러시 찾기"
                            } else {
                                "브러시 이름 · 분류 찾기"
                            }),
                    );
                    let clear = ui
                        .add_enabled_ui(
                            !library.query.is_empty()
                                && !library.finder.input.composing,
                            |ui| {
                                widgets::icon(
                                    ui,
                                    widgets::Icon::Close,
                                    false,
                                    "검색어 지우기 · Clear search",
                                )
                            },
                        )
                        .inner;
                    #[cfg(test)]
                    library.targets.push(("Clear search".into(), clear.rect));
                    if clear.clicked() {
                        library.query.clear();
                    }
                    let mut reset = opening || clear.clicked();
                    if !recent {
                        let favorites = widgets::icon(
                            ui,
                            widgets::Icon::Favorite,
                            library.favorites_only,
                            "즐겨찾기만 표시 · Favorites only",
                        );
                        #[cfg(test)]
                        library
                            .targets
                            .push(("Favorites".into(), favorites.rect));
                        if favorites.clicked() {
                            library.favorites_only ^= true;
                            reset = true;
                        }
                    }
                    if reset || nav.enter {
                        input.request_focus();
                    }
                    reset || input.changed()
                })
                .inner;
            let results =
                self.brush_library.results(&self.presets, &self.tools, recent);
            ui.separator();
            if results.is_empty() {
                ui.weak(if !recent && self.brush_library.favorites_only {
                    "일치하는 즐겨찾기가 없습니다."
                } else {
                    "일치하는 브러시가 없습니다."
                });
                if !recent && self.brush_library.favorites_only {
                    let all = ui.button("전체에서 찾기").on_hover_text(
                        "검색어를 유지하고 즐겨찾기 필터 해제 · Search all",
                    );
                    #[cfg(test)]
                    self.brush_library
                        .targets
                        .push(("Search all".into(), all.rect));
                    if all.clicked() {
                        self.brush_library.favorites_only = false;
                        self.brush_library.finder.cursor = 0;
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                }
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
            let scope = if recent {
                "최근 가져옴"
            } else if self.brush_library.favorites_only {
                "즐겨찾기"
            } else {
                "전체"
            };
            let hint = "↑ ↓ 이동   Enter 선택   Esc 취소";
            let compact = width < 258.;
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{scope}  {} / {}",
                        *cursor + 1,
                        results.len()
                    ))
                    .size(12.)
                    .color(ui.visuals().selection.stroke.color),
                );
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(if compact {
                                    "↑ ↓  Enter  Esc"
                                } else {
                                    hint
                                })
                                .weak()
                                .size(12.),
                            )
                            .truncate(),
                        )
                        .on_hover_text(hint);
                    },
                );
            });
            let mut list = egui::ScrollArea::vertical()
                .id_salt("brush_matches")
                .max_height((screen.height() - 118.).clamp(36., 386.));
            if reset {
                list = list.vertical_scroll_offset(0.);
            }
            let _scroll = list.show(ui, |ui| {
                for index in results {
                    ui.push_id(index, |ui| {
                        let (row, bounds) = self.finder_row(
                            ui,
                            index,
                            candidate == index,
                            recent,
                            can_render,
                            id,
                        );
                        if candidate == index && (nav.direction != 0 || reset) {
                            ui.scroll_to_rect_animation(
                                bounds,
                                None,
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                        if row.clicked() {
                            pick = Some(index);
                        }
                    });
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
                self.brush_library.reveal = Some(index);
                ui.close();
            }
        });
    }

    fn finder_row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        highlight: bool,
        recent: bool,
        can_render: &mut bool,
        search_id: egui::Id,
    ) -> (egui::Response, Rect) {
        use widgets::Icon;
        let command = Command::BrushPreset(index as u8);
        // Leave room for fractional point rounding at the scrollbar edge.
        let width = (ui.available_width() - 1.).max(1.);
        let gap = ui.spacing().item_spacing.x;
        let count = if recent { 4 } else { 2 };
        let actions_width = (25. + gap) * count as f32;
        let stacked = width - actions_width < 124.;
        let name_width = if stacked { width } else { width - actions_width };
        let title = egui::TextStyle::Button.resolve(ui.style());
        let detail =
            egui::FontId::proportional((title.size * 0.8).clamp(11., 16.));
        let height = (ui.text_style_height(&egui::TextStyle::Button)
            + detail.size * 1.25
            + 8.)
            .max(40.);
        ui.spacing_mut().interact_size.y = height;
        let row = ui.horizontal_wrapped(|ui| {
            let preset = &self.presets[index];
            let active =
                self.navigation_tool == 0 && preset.name == self.tip_name;
            let category = self.tools.preset_category(preset);
            let (local, alias) = names(&preset.name);
            let (r, button) = ui.allocate_exact_size(
                vec2(name_width, height),
                egui::Sense::click(),
            );
            button.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::SelectableLabel,
                    ui.is_enabled(),
                    highlight,
                    format!(
                        "{} · {}",
                        brush_label(&preset.name),
                        category.label()
                    ),
                )
            });
            if ui.is_rect_visible(r) {
                let mode = self.brush_library.preview_mode;
                let show_sample =
                    mode != BrushSamples::Name && name_width >= 185.;
                let side = if !show_sample {
                    22.
                } else if mode == BrushSamples::Tip {
                    height - 8.
                } else {
                    (name_width * 0.30).min(98.)
                };
                let mark = Rect::from_center_size(
                    r.left_center() + vec2(side / 2. + 7., 0.),
                    vec2(side, height - 8.),
                );
                let painter = ui.painter_at(r);
                let visuals = ui.visuals();
                let hot = button.hovered() || button.has_focus();
                let fill = if highlight {
                    visuals.selection.bg_fill
                } else if hot {
                    visuals.widgets.hovered.bg_fill
                } else {
                    visuals.faint_bg_color
                };
                let radius =
                    if crate::theme::classic_defaults(ui) { 0. } else { 4. };
                painter.rect_filled(r, radius, fill);
                if active {
                    painter.rect_filled(
                        Rect::from_min_max(
                            r.min + vec2(0., 6.),
                            r.left_bottom() + vec2(3., -6.),
                        ),
                        1.,
                        visuals.selection.stroke.color,
                    );
                }
                if button.has_focus() {
                    painter.rect_stroke(
                        r,
                        radius,
                        visuals.selection.stroke,
                        egui::StrokeKind::Inside,
                    );
                }
                if show_sample
                    && let Some(texture) = self.brush_library.sample(
                        ui,
                        index,
                        &preset.brush,
                        can_render,
                    )
                {
                    let size = texture.size_vec2();
                    let fitted = size * (mark.size() / size).min_elem();
                    painter.image(
                        texture.id(),
                        Rect::from_center_size(mark.center(), fitted),
                        Rect::from_min_max(
                            egui::Pos2::ZERO,
                            egui::pos2(1., 1.),
                        ),
                        egui::Color32::WHITE,
                    );
                } else {
                    widgets::paint_flat_icon(
                        ui,
                        Rect::from_center_size(mark.center(), vec2(22., 22.)),
                        category.icon(),
                        highlight,
                        22.,
                    );
                }
                let x = mark.right() + 7.;
                let available = (r.right() - x - 5.).max(1.);
                let ink = visuals.text_color();
                let name = ui_text::fit_name(
                    ui,
                    &ui_text::display_name(local),
                    available,
                    title,
                    ink,
                );
                let subtitle = if alias.is_empty() {
                    format!(
                        "{}  ·  {:.1} px",
                        category.label(),
                        preset.brush.size
                    )
                } else {
                    format!("{}  ·  {alias}", category.label())
                };
                let muted =
                    if highlight { ink } else { visuals.weak_text_color() };
                let meta =
                    ui_text::fit_name(ui, &subtitle, available, detail, muted);
                let y =
                    r.center().y - (name.size().y + meta.size().y + 1.) / 2.;
                let meta_y = y + name.size().y + 1.;
                painter.galley(egui::pos2(x, y), name, ink);
                painter.galley(egui::pos2(x, meta_y), meta, muted);
            }
            let button =
                button.on_hover_text(self.command_tooltip(command).as_ref());
            #[cfg(test)]
            self.brush_library.targets.push((format!("Find {index}"), r));
            ui.spacing_mut().interact_size.y = 25.;
            // Each icon has a scoped style. Explicitly break before these
            // child UIs, whose outer size is unknown until they are painted.
            if stacked {
                ui.end_row();
                ui.set_row_height(25.);
            }
            for (icon, action) in [
                (Icon::Brush, "시험 그리기 · Test brush"),
                (Icon::Favorite, "즐겨찾기 · Favorite"),
                (Icon::Rename, "이름 변경 · Rename"),
                (Icon::Keyboard, "단축키 설정 · Shortcut"),
            ]
            .into_iter()
            .take(count)
            {
                let selected =
                    icon == Icon::Favorite && self.presets[index].favorite;
                let mut label =
                    format!("{action} · {}", self.presets[index].name);
                if icon == Icon::Keyboard {
                    let keys = self.keymap.summary(command);
                    if !keys.is_empty() {
                        label.push_str(&format!("  {keys}"));
                    }
                }
                let response = ui
                    .scope(|ui| {
                        if !selected && !highlight {
                            ui.visuals_mut().override_text_color =
                                Some(ui.visuals().weak_text_color());
                        }
                        widgets::icon(ui, icon, selected, &label)
                    })
                    .inner;
                #[cfg(test)]
                self.brush_library
                    .targets
                    .push((format!("{icon:?} {index}"), response.rect));
                if response.clicked() {
                    match icon {
                        Icon::Brush => self.try_brush(index, ui.ctx()),
                        Icon::Favorite => {
                            self.presets[index].favorite ^= true;
                            ui.memory_mut(|m| m.request_focus(search_id));
                            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                            continue;
                        }
                        Icon::Rename => {
                            self.begin_brush_name(Some(index), ui.ctx())
                        }
                        Icon::Keyboard => self.open_tool_shortcut(command),
                        _ => unreachable!(),
                    }
                    ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                    ui.close();
                }
            }
            button
        });
        (row.inner, row.response.rect)
    }
}
