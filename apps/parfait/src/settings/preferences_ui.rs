use super::*;
use crate::file_dialog::GuardedDialog;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Page {
    Tools,
    Tablet,
    Command,
    Interface,
    Performance,
    Cursor,
    Layers,
    Canvas,
    File,
    Fonts,
    Privacy,
}
impl Page {
    const ALL: [(Self, &'static str); 11] = [
        (Self::Tools, "도구 / 수식 키"),
        (Self::Tablet, "태블릿"),
        (Self::Command, "커맨드"),
        (Self::Interface, "인터페이스"),
        (Self::Performance, "퍼포먼스"),
        (Self::Cursor, "커서"),
        (Self::Layers, "레이어"),
        (Self::Canvas, "캔버스"),
        (Self::File, "파일 / 복구"),
        (Self::Fonts, "글꼴"),
        (Self::Privacy, "개인정보"),
    ];
    fn sections(self) -> &'static [Section] {
        use Section::*;
        match self {
            Self::Tools => &[Modifiers, ToolShift, SubtoolDensity],
            Self::Tablet => &[Pressure],
            Self::Command => &[Toolbar],
            Self::Interface => &[Skin, Accent, Appearance, DockLocks, Floating],
            Self::Performance => &[Memory, Delay],
            Self::Cursor => &[BrushCursor],
            Self::Layers => &[LayerDensity, CopyName, FolderBlend, Mask],
            Self::Canvas => &[Display, Grid, Rotation, Zoom, Navigator],
            Self::File => &[Recovery],
            Self::Fonts => &[Typeface],
            Self::Privacy => &[History],
        }
    }

    fn visible_sections(
        self,
        query: &str,
        gesture_results: bool,
    ) -> (Vec<Section>, bool) {
        let filtered = !self.matches_page(query);
        let sections = self
            .sections()
            .iter()
            .copied()
            .filter(|s| {
                !filtered
                    || s.matches(query)
                    || (*s == Section::Modifiers && gesture_results)
            })
            .collect();
        (sections, filtered)
    }

    fn matches(self, query: &str) -> bool {
        self.matches_page(query)
            || self.sections().iter().any(|s| s.matches(query))
    }

    fn matches_page(self, query: &str) -> bool {
        let english = match self {
            Self::Tools => "tools",
            Self::Tablet => "tablet",
            Self::Command => "command",
            Self::Interface => "interface",
            Self::Performance => "performance",
            Self::Cursor => "cursor",
            Self::Layers => "layers",
            Self::Canvas => "canvas",
            Self::File => "file",
            Self::Fonts => "fonts",
            Self::Privacy => "privacy",
        };
        query.is_empty()
            || english.contains(query)
            || Self::ALL.iter().any(|&(page, label)| {
                page == self && search_text(label).contains(query)
            })
    }
}

mod changes;
mod exchange;
pub(super) use exchange::SkinExchange;
mod folder_blend;
mod layer_names;
mod mask;
mod navigation;
mod opacity;
pub(super) mod profiles;
mod sections;
mod skin;
#[cfg(test)]
mod tests;
use crate::ui_text::search_text;
use sections::Section;

#[derive(Default)]
pub(super) struct PageSearch {
    query: String,
    input: search::SearchInput,
    committed: String,
    matched_gestures: Vec<Gesture>,
    reveal: Option<Section>,
}

impl SettingsDialog {
    fn valid_accent(&self) -> bool {
        self.accent_hex
            .as_deref()
            .is_none_or(|s| crate::color_settings::parse_hex(s).is_some())
    }

    pub(super) fn validate_accent_input(&mut self) -> bool {
        if !self.valid_accent() {
            self.page_search.clear();
            self.page_search.reveal = Some(Section::Accent);
            self.page = Page::Interface;
            return false;
        }
        true
    }
}

struct SectionList {
    sections: Vec<Section>,
    filtered: bool,
    reset_scroll: bool,
}

impl PageSearch {
    fn clear(&mut self) {
        self.query.clear();
        self.input.composing = false;
    }

    fn navigation(
        &mut self,
        ui: &mut egui::Ui,
        page: &mut Page,
        height: Option<f32>,
        changed_pages: &[Page],
    ) -> Option<SectionList> {
        let id = egui::Id::new("preferences_search");
        // Cmd/Ctrl+F targets the category search unless the nested
        // command search is already being edited.
        let find_here = !ui.memory(|m| {
            m.has_focus(command_picker::search_id(Command::EditPreferences))
        });
        let nav = self.input.read(ui, id, &mut self.query, find_here);
        let direction = nav.direction;
        let search_row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            let search = ui
                .add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .char_limit(80)
                        .desired_width(ui.available_width() - 36.)
                        .hint_text("설정 검색"),
                )
                .on_hover_text("설정 이름과 한영 별칭으로 검색합니다. ↑ ↓ 분류 이동 · Esc 검색 지우기");
            if nav.find {
                search::select_all(&search, &self.query);
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("preference_search"), search.rect)
            });
            if ui
                .add_enabled(
                    !self.query.is_empty(),
                    egui::Button::new("×").min_size(egui::vec2(24., 22.)),
                )
                .on_hover_text("검색 지우기")
                .clicked()
            {
                self.clear();
                search.request_focus();
            }
        });
        // Preedit text belongs to the input method. Keep the previous results
        // until the IME commits or dismisses it.
        let changed = if self.input.composing {
            false
        } else {
            let next = search_text(&self.query);
            let changed = next != self.committed;
            self.committed = next;
            changed
        };
        let query = self.committed.as_str();
        if changed {
            self.matched_gestures.clear();
            if !query.is_empty() {
                let term = gesture_search::normalized(query);
                self.matched_gestures.extend(Gesture::ALL.into_iter().filter(
                    |&gesture| gesture_search::rank(gesture, &term).is_some(),
                ));
            }
        }
        let gesture_results = !self.matched_gestures.is_empty();
        let mut results: Vec<_> =
            Page::ALL.into_iter().filter(|(p, _)| p.matches(query)).collect();
        // Preserve category matches first. In particular "zoom" should still
        // lead to canvas zoom settings, with temporary zoom also available.
        if gesture_results
            && !results.iter().any(|(page, _)| *page == Page::Tools)
        {
            results.extend(
                Page::ALL.into_iter().filter(|(p, _)| *p == Page::Tools),
            );
        }
        if results.is_empty() {
            return None;
        }
        let old = *page;
        let current =
            results.iter().position(|(p, _)| *p == *page).unwrap_or(0);
        let index = (current as isize + direction)
            .rem_euclid(results.len() as isize) as usize;
        *page = results[index].0;
        let (sections, filtered) = if let Some(height) = height {
            let caption = ui.scope(|ui| {
                navigation::search_caption(ui, query, results.len())
            });
            let (jump, sections, filtered) = egui::ScrollArea::vertical()
                .id_salt("preferences_pages")
                .max_height(
                    (height
                        - search_row.response.rect.height()
                        - caption.response.rect.height()
                        - 14.)
                        .max(45.),
                )
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    for &(entry, label) in &results {
                        let response = ui
                            .push_id(entry, |ui| {
                                entry.row(
                                    ui,
                                    label,
                                    *page == entry,
                                    changed_pages.contains(&entry),
                                )
                            })
                            .inner;
                        if response.clicked() {
                            *page = entry;
                        }
                        if response.gained_focus()
                            || (entry == *page
                                && (changed
                                    || direction != 0
                                    || self.reveal.is_some()))
                        {
                            response.scroll_to_me(None);
                        }
                    }
                    let (sections, filtered) =
                        page.visible_sections(query, gesture_results);
                    let jump =
                        navigation::jumps(ui, &sections, !query.is_empty());
                    (jump, sections, filtered)
                })
                .inner;
            if let Some(section) = jump {
                self.clear();
                self.committed.clear();
                self.matched_gestures.clear();
                self.reveal = Some(section);
                ui.ctx().request_repaint();
                return Some(SectionList {
                    sections: page.sections().to_vec(),
                    filtered: false,
                    reset_scroll: true,
                });
            }
            (sections, filtered)
        } else {
            compact_navigation(ui, page, &results, index, changed_pages);
            page.visible_sections(query, gesture_results)
        };
        Some(SectionList {
            sections,
            filtered,
            reset_scroll: old != *page || changed,
        })
    }
}
fn compact_navigation(
    ui: &mut egui::Ui,
    page: &mut Page,
    results: &[(Page, &str)],
    index: usize,
    changed_pages: &[Page],
) {
    ui.horizontal(|ui| {
        let size =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(28.);
        let choice_width = (ui.available_width()
            - 2. * (size + ui.spacing().item_spacing.x))
            .max(80.);
        let step = |ui: &mut egui::Ui, symbol: &str, hint: &str| {
            let button = ui
                .add_enabled(
                    results.len() > 1,
                    egui::Button::new(symbol).min_size(egui::Vec2::splat(size)),
                )
                .on_hover_text(hint);
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(hint), button.rect));
            button.clicked()
        };
        let previous = step(ui, "‹", "이전 분류");
        let combo = egui::ComboBox::from_id_salt("preferences_category")
            .width(choice_width)
            .height((ui.ctx().content_rect().height() * 0.45).min(340.))
            .truncate()
            .selected_text(format!(
                "{}   {}/{}",
                results[index].1,
                index + 1,
                results.len()
            ))
            .show_ui(ui, |ui| {
                ui.set_min_width((choice_width - 20.).max(90.));
                for &(entry, label) in results {
                    let response = ui
                        .push_id(entry, |ui| {
                            entry.row(
                                ui,
                                label,
                                *page == entry,
                                changed_pages.contains(&entry),
                            )
                        })
                        .inner;
                    if response.clicked() {
                        *page = entry;
                        ui.close();
                    }
                }
            })
            .response;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("preference_combo"), combo.rect)
        });
        combo.on_hover_text("검색 결과에서 분류 선택");
        let next = step(ui, "›", "다음 분류");
        if previous || next {
            let offset = if previous { results.len() - 1 } else { 1 };
            *page = results[(index + offset) % results.len()].0;
        }
    });
}

impl Parfait {
    pub(super) fn preferences_contents(
        &self,
        ui: &mut egui::Ui,
        dialog: &mut SettingsDialog,
        height: f32,
    ) {
        let body_height =
            (height - if dialog.error.is_some() { 54. } else { 0. }).max(100.);
        let sidebar = (ui.text_style_height(&egui::TextStyle::Button) * 7.)
            .clamp(168., 226.);
        let changed_pages: Vec<_> = Page::ALL
            .into_iter()
            .map(|(p, _)| p)
            .filter(|page| {
                page.sections().iter().any(|s| s.changed(self, dialog))
            })
            .collect();
        if ui.available_width() < sidebar + 464. {
            let start = ui.cursor().top();
            let search = dialog.page_search.navigation(
                ui,
                &mut dialog.page,
                None,
                &changed_pages,
            );
            let remaining =
                (body_height - (ui.cursor().top() - start)).max(36.);
            self.preference_body(ui, dialog, search, remaining);
        } else {
            ui.horizontal_top(|ui| {
                ui.set_height(body_height);
                let search = ui
                    .vertical(|ui| {
                        ui.set_width(sidebar);
                        dialog.page_search.navigation(
                            ui,
                            &mut dialog.page,
                            Some(body_height),
                            &changed_pages,
                        )
                    })
                    .inner;
                ui.separator();
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(body_height);
                    self.preference_body(ui, dialog, search, body_height);
                });
            });
        }
        if let Some(error) = &dialog.error {
            egui::ScrollArea::vertical()
                .id_salt("preferences_error")
                .max_height(44.)
                .show(ui, |ui| {
                    ui.colored_label(egui::Color32::LIGHT_RED, error);
                });
        }
    }

    fn preference_body(
        &self,
        ui: &mut egui::Ui,
        dialog: &mut SettingsDialog,
        search: Option<SectionList>,
        body_height: f32,
    ) {
        let Some(list) = search else {
            ui.vertical(|ui| {
                ui.set_height(body_height);
                let heading = ui.strong("일치하는 설정이 없습니다.");
                let room = (body_height
                    - heading.rect.height()
                    - ui.spacing().item_spacing.y)
                    .max(1.);
                egui::ScrollArea::vertical()
                    .id_salt("empty_settings")
                    .min_scrolled_height(1.)
                    .max_height(room)
                    .show(ui, |ui| {
                        ui.add_space(3.);
                        ui.weak("검색어를 줄이거나 아래 항목을 선택하세요.");
                        ui.horizontal_wrapped(|ui| {
                            for (label, query) in [
                                ("전체 보기", ""),
                                ("필압", "필압"),
                                ("스킨", "스킨"),
                                ("자동 저장", "자동 저장"),
                            ] {
                                let button = ui.button(label);
                                #[cfg(test)]
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new((
                                            "preference_suggestion",
                                            label,
                                        )),
                                        button.rect,
                                    )
                                });
                                if button.clicked() {
                                    dialog.page_search.clear();
                                    dialog.page_search.query = query.into();
                                    ui.ctx().request_repaint();
                                }
                            }
                        });
                    });
            });
            return;
        };
        let mut scroll = egui::ScrollArea::both()
            .max_width(ui.available_width())
            .id_salt(("preferences_body", dialog.page))
            .max_height(body_height)
            .auto_shrink([false, false]);
        if list.reset_scroll {
            scroll = scroll.scroll_offset(egui::Vec2::ZERO);
        }
        let result = scroll.show(ui, |ui| {
            let top = ui.cursor().top();
            for section in list.sections {
                let changed = section.changed(self, dialog);
                let group = ui.push_id(section, |ui| {
                    let visuals = ui.visuals();
                    let mut frame =
                        egui::Frame::group(ui.style()).inner_margin(6);
                    if !crate::theme::classic_defaults(ui) {
                        frame = frame.fill(visuals.faint_bg_color);
                        if changed {
                            frame = frame.stroke(egui::Stroke::new(
                                1.,
                                visuals.selection.stroke.color,
                            ));
                        }
                    }
                    frame.show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let heading =
                            egui::RichText::new(section.title()).strong().size(
                                (egui::TextStyle::Body
                                    .resolve(ui.style())
                                    .size
                                    + 1.)
                                    .clamp(11., 24.),
                            );
                        ui.horizontal_wrapped(|ui| {
                            ui.label(if list.filtered || changed {
                                heading
                                    .color(ui.visuals().selection.stroke.color)
                            } else {
                                heading
                            });
                            if changed {
                                ui.weak("· 변경됨");
                            }
                            if section == Section::Skin {
                                exchange::buttons(ui, dialog);
                            }
                        });
                        if section == Section::Skin {
                            exchange::feedback(ui, dialog);
                        }
                        let remaining =
                            body_height - (ui.cursor().top() - top) - 20.;
                        self.preference_section(ui, section, dialog, remaining);
                    });
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("preference_section", section)),
                        group.response.rect,
                    )
                });
                let reveal = dialog.page_search.reveal == Some(section)
                    && !ui.is_sizing_pass();
                // A jump can leave the scroll offset unchanged when all panels fit.
                // Still indicate the target without shifting the controls.
                navigation::highlight(ui, section, group.response.rect, reveal);
                if reveal {
                    ui.scroll_to_rect_animation(
                        group.response.rect,
                        Some(egui::Align::Min),
                        egui::style::ScrollAnimation::none(),
                    );
                    dialog.page_search.reveal = None;
                }
            }
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("settings_body_width"),
                (result.content_size.x, result.inner_rect.width()),
            );
            d.insert_temp(
                egui::Id::new("settings_body_rect"),
                result.inner_rect,
            )
        });
        let _ = result;
    }

    pub(crate) fn open_grid_settings(&mut self, ctx: &egui::Context) {
        self.execute_command(Command::EditPreferences, ctx);
        if let Some(dialog) = &mut self.settings.dialog {
            dialog.page = Page::Canvas;
            dialog.page_search.query = Section::Grid.title().into();
        }
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    pub(crate) fn canvas_display(&self) -> DisplaySettings {
        self.settings
            .dialog
            .as_ref()
            .filter(|d| d.command == Command::EditPreferences)
            .map_or(self.display, |d| d.display)
    }

    pub(crate) fn open_subtool_density(&mut self, ctx: &egui::Context) {
        self.execute_command(Command::EditPreferences, ctx);
        if let Some(dialog) = &mut self.settings.dialog {
            dialog.page = Page::Tools;
            dialog.page_search.query = Section::SubtoolDensity.title().into();
        }
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    fn preference_section(
        &self,
        ui: &mut egui::Ui,
        section: Section,
        dialog: &mut SettingsDialog,
        remaining: f32,
    ) {
        match section {
            Section::Modifiers => {
                let shown = match dialog.page_search.matched_gestures.as_slice()
                {
                    [] => &Gesture::ALL[..],
                    matches => matches,
                };
                dialog.candidate.gesture_controls(
                    ui,
                    &mut dialog.reveal_gesture,
                    shown,
                    &mut dialog.modifier_scope,
                    self.tools.category,
                );
            }
            Section::ToolShift => {
                let options = &mut dialog.candidate;
                let toggle = ui.checkbox(
                    &mut options.spring_tools,
                    "누르는 동안만 도구 전환",
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("spring_toggle"), toggle.rect)
                });
                toggle.on_hover_text("메인 창과 독립 팔레트에서 사용할 수 있습니다. 키를 누른 창을 닫거나 포커스를 옮기면 임시 전환을 취소합니다.");
                ui.add_enabled_ui(options.spring_tools, |ui| {
                    crate::widgets::numeric_slider(
                        ui,
                        &mut options.spring_delay_ms,
                        Options::SPRING_RANGE,
                        "길게 누르는 시간",
                        0,
                        " ms",
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    let reset = ui.button("기본값으로");
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(egui::Id::new("spring_reset"), reset.rect)
                    });
                    if reset.clicked() {
                        options.spring_tools = true;
                        options.spring_delay_ms = Options::SPRING_DELAY;
                    }
                    if let Some(key) =
                        self.keymap.chords(Command::ToolEraser).next()
                    {
                        ui.weak(format!("{} · 지우개", key.label()));
                    }
                });
                ui.weak("짧게 누르면 선택을 유지합니다. 길게 눌렀다 떼면 획을 마친 뒤 이전 도구로 돌아갑니다.");
            }
            Section::LayerDensity => {
                dialog.candidate.layer_density.controls(ui, true)
            }
            Section::SubtoolDensity => {
                dialog.candidate.subtool_density.controls(ui, false);
                dialog.candidate.brush_samples.controls(ui);
            }
            Section::FolderBlend => {
                folder_blend::controls(ui, &mut dialog.candidate.folder_through)
            }
            Section::Mask => self.mask_controls(ui, dialog),
            Section::CopyName => {
                self.copy_name_controls(ui, &mut dialog.candidate.copy_naming)
            }
            Section::Pressure => {
                ui.label("모든 브러시의 개별 필압 곡선보다 먼저 적용합니다.");
                crate::curve_editor::edit(
                    ui,
                    "preferences_pressure",
                    &mut dialog.calibration.points,
                    &mut dialog.pressure_point,
                    crate::curve_editor::Options {
                        input: "장치 입력",
                        output: "보정 필압",
                        side: 200.,
                        marker: Some(self.pressure),
                        ..Default::default()
                    },
                );
                if ui.button("직선으로 복원").clicked() {
                    dialog.calibration = Default::default();
                    dialog.pressure_point = None;
                }
            }
            Section::Toolbar => {
                command_list(ui, dialog, &self.keymap, remaining);
            }
            Section::Skin => {
                skin::controls(ui, &mut dialog.candidate, &self.options)
            }
            Section::Accent => skin::accents(
                ui,
                dialog.candidate.skin,
                &mut dialog.candidate.accent,
                self.options.accent,
                &mut dialog.accent_hex,
            ),
            Section::Appearance => {
                ui.horizontal_wrapped(|ui| {
                    let full_width = ui.available_width();
                    ui.vertical(|ui| {
                        ui.set_width(full_width.min(280.));
                        crate::widgets::numeric_slider(
                            ui,
                            &mut dialog.candidate.font_size,
                            8. ..=24.,
                            "UI 글꼴 크기",
                            1,
                            "",
                        );
                    });
                    ui.checkbox(
                        &mut dialog.candidate.show_planned_menu_items,
                        "메뉴에 미구현 항목도 표시",
                    )
                    .on_hover_text("아직 사용할 수 없는 예정 기능을 회색으로 표시합니다. 레이어 잠금 등으로 잠시 사용할 수 없는 명령은 항상 표시됩니다.");
                });
            }
            Section::DockLocks => {
                let locks = &mut dialog.candidate.dock_locks;
                ui.horizontal_wrapped(|ui| {
                    for (command, value, hint) in [
                        (Command::LockDockWidth, &mut locks.width, "도크 바깥 경계와 열 사이의 폭 조절을 막습니다."),
                        (Command::LockDockHeight, &mut locks.height, "팔레트 사이의 높이 조절을 막습니다."),
                        (Command::LockPalettePlacement, &mut locks.placement, "도구 막대와 팔레트가 빠지거나 도크에 붙지 않게 합니다."),
                    ] {
                        let response = ui.checkbox(value, crate::menus::menu_label(command)).on_hover_text(hint);
                        #[cfg(test)]
                        ui.data_mut(|d| d.insert_temp(egui::Id::new(("dock_lock", command)),response.rect));
                        let _ = response;
                    }
                });
                ui.weak("모든 작업 공간에 적용합니다. 분리 창 이동과 팔레트 접기는 그대로 쓸 수 있습니다.");
            }
            Section::Floating => {
                opacity::controls(ui, &mut dialog.workspace, &self.workspace);
            }
            Section::Memory => {
                ui.label("변경된 영역을 갱신하며, 미리보기 작업은 한 번에 하나씩 실행합니다.");
                ui.label(
                    "큰 편집과 미리보기는 메모리 여유를 확인한 뒤 실행합니다.",
                );
            }
            Section::Delay => {
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.candidate.autosave_delay_ms,
                    100..=2000,
                    "입력 종료 후 복구 제출 지연",
                    0,
                    " ms",
                );
                ui.label("종료 시 저장과 오류 후 재시도는 유지됩니다.");
            }
            Section::BrushCursor => {
                ui.checkbox(
                    &mut dialog.display.brush_cursor,
                    "브러시 크기 윤곽 표시",
                );
            }
            Section::Grid => {
                ui.checkbox(&mut dialog.display.rulers, "눈금자 표시");
                dialog.display.grid.controls(ui);
            }
            Section::Display => {
                ui.checkbox(&mut dialog.display.scrollbars, "캔버스 스크롤 바");
                ui.checkbox(
                    &mut dialog.display.pixel_grid,
                    "확대할 때 픽셀 격자 표시",
                );
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.display.background,
                    20..=96,
                    "캔버스 바깥 밝기",
                    0,
                    "",
                );
            }
            Section::Rotation => {
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.display.rotation_step,
                    1. ..=90.,
                    "회전 간격",
                    1,
                    "°",
                );
            }
            Section::Zoom => {
                dialog.zoom_editor.ui(ui, &mut dialog.display.zoom_levels);
            }
            Section::Navigator => {
                ui.checkbox(
                    &mut dialog.display.navigator_frame,
                    "캔버스 표시 테두리",
                );
                ui.checkbox(
                    &mut dialog.display.navigator_controls,
                    "하단 조작 바 표시",
                );
            }
            Section::Recovery => {
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.candidate.autosave_delay_ms,
                    100..=2000,
                    "복구 제출 지연",
                    0,
                    " ms",
                );
                ui.label(format!(
                    "복구 위치: {}",
                    self.recovery_path.parent().unwrap().display()
                ));
                ui.label("저장 오류 재시도: 3초");
                ui.label("복구 기록과 작업 파일 저장은 별도로 관리합니다.");
            }
            Section::Typeface => {
                super::typography::controls(ui, &mut dialog.candidate)
            }
            Section::History => {
                ui.checkbox(
                    &mut dialog.candidate.remember_recent_files,
                    "최근 사용 파일 기록 (끄면 기존 목록도 비웁니다)",
                );
                ui.checkbox(
                    &mut dialog.candidate.clipboard_read,
                    "이미지·SVG 읽기 허용",
                );
                ui.checkbox(
                    &mut dialog.candidate.clipboard_write,
                    "이미지·SVG·앱 정보 쓰기 허용",
                );
                ui.label("계정이나 원격 전송 서비스는 사용하지 않습니다.");
            }
        }
    }
}
