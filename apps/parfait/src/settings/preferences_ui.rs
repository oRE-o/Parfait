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
    Canvas,
    File,
    Fonts,
    Privacy,
}
impl Page {
    const ALL: [(Self, &'static str); 10] = [
        (Self::Tools, "도구 / 수식 키"),
        (Self::Tablet, "태블릿"),
        (Self::Command, "커맨드"),
        (Self::Interface, "인터페이스"),
        (Self::Performance, "퍼포먼스"),
        (Self::Cursor, "커서"),
        (Self::Canvas, "캔버스"),
        (Self::File, "파일 / 복구"),
        (Self::Fonts, "글꼴"),
        (Self::Privacy, "개인정보"),
    ];
    fn sections(self) -> &'static [Section] {
        use Section::*;
        match self {
            Self::Tools => &[Modifiers],
            Self::Tablet => &[Pressure],
            Self::Command => &[Toolbar],
            Self::Interface => &[Appearance, Floating],
            Self::Performance => &[Memory, Delay],
            Self::Cursor => &[BrushCursor],
            Self::Canvas => &[Display, Rotation, Zoom, Navigator],
            Self::File => &[Recovery],
            Self::Fonts => &[Typeface],
            Self::Privacy => &[History],
        }
    }

    fn matches(self, label: &str, query: &str) -> bool {
        self.matches_page(label, query)
            || self.sections().iter().any(|s| s.matches(query))
    }

    fn matches_page(self, label: &str, query: &str) -> bool {
        let english = match self {
            Self::Tools => "tools",
            Self::Tablet => "tablet",
            Self::Command => "command",
            Self::Interface => "interface",
            Self::Performance => "performance",
            Self::Cursor => "cursor",
            Self::Canvas => "canvas",
            Self::File => "file",
            Self::Fonts => "fonts",
            Self::Privacy => "privacy",
        };
        query.is_empty()
            || english.contains(query)
            || search_text(label).contains(query)
    }
}

mod sections;
#[cfg(test)]
mod tests;
use crate::ui_text::search_text;
use sections::Section;

#[derive(Default)]
pub(super) struct PageSearch {
    query: String,
    composing: bool,
    committed: String,
}

struct SectionList {
    sections: Vec<Section>,
    filtered: bool,
    reset_scroll: bool,
}

impl PageSearch {
    fn sidebar(
        &mut self,
        ui: &mut egui::Ui,
        page: &mut Page,
        height: f32,
    ) -> Option<SectionList> {
        let id = ui.id().with("preferences_search");
        let focused =
            ui.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id));
        let mut ime = self.composing && focused;
        if !focused {
            self.composing = false;
        } else {
            ui.input(|input| {
                for event in &input.events {
                    match event {
                        egui::Event::Ime(egui::ImeEvent::Preedit {
                            text,
                            ..
                        }) => {
                            self.composing = !text.is_empty();
                            ime = true;
                        }
                        egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                            self.composing = false;
                            ime = true;
                        }
                        _ => {}
                    }
                }
            });
        }
        let find = !ime
            && ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)
            });
        if focused
            && (ime || !self.query.is_empty())
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            if !ime {
                self.query.clear();
            }
            ui.memory_mut(|m| m.request_focus(id));
        }
        // The OS may forward candidate keys alongside preedit events. Do
        // not let TextEdit collapse its preedit selection or lose focus.
        let direction = if ui.memory(|m| m.has_focus(id))
            && !egui::Popup::is_any_open(ui.ctx())
        {
            ui.input_mut(|i| {
                if ime {
                    for key in [
                        egui::Key::ArrowUp,
                        egui::Key::ArrowDown,
                        egui::Key::ArrowLeft,
                        egui::Key::ArrowRight,
                        egui::Key::Enter,
                    ] {
                        i.consume_key(egui::Modifiers::NONE, key);
                    }
                    0
                } else if i
                    .consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                {
                    1
                } else if i
                    .consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                {
                    -1
                } else {
                    0
                }
            })
        } else {
            0
        };
        if direction != 0 {
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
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
            if find {
                search.request_focus();
                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0), egui::text::CCursor::new(self.query.chars().count()),
                    )));
                    state.store(ui.ctx(), id);
                }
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
                self.query.clear();
                self.composing = false;
                search.request_focus();
            }
        });
        // Preedit text belongs to the input method. Keep the previous results
        // until the IME commits or dismisses it.
        let changed = if self.composing {
            false
        } else {
            let next = search_text(&self.query);
            let changed = next != self.committed;
            self.committed = next;
            changed
        };
        let query = self.committed.as_str();
        let results: Vec<_> = Page::ALL
            .into_iter()
            .filter(|(p, label)| p.matches(label, query))
            .collect();
        if results.is_empty() {
            return None;
        }
        let old = *page;
        let current =
            results.iter().position(|(p, _)| *p == *page).unwrap_or(0);
        let index = (current as isize + direction)
            .rem_euclid(results.len() as isize) as usize;
        *page = results[index].0;
        let row =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(27.);
        egui::ScrollArea::vertical()
            .id_salt("preferences_pages")
            .max_height(
                (height - search_row.response.rect.height() - 8.).max(45.),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                for &(entry, label) in &results {
                    let response = ui
                        .push_id(entry, |ui| {
                            ui.add_sized(
                                [ui.available_width(), row],
                                egui::Button::selectable(*page == entry, label)
                                    .truncate(),
                            )
                        })
                        .inner;
                    if response.clicked() {
                        *page = entry;
                    }
                    if entry == *page && (changed || direction != 0) {
                        response.scroll_to_me(None);
                    }
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new(("preference_page", label)),
                            response.rect,
                        )
                    });
                }
            });
        let label = results.iter().find(|(p, _)| *p == *page)?.1;
        let filtered = !page.matches_page(label, query);
        let sections = page
            .sections()
            .iter()
            .copied()
            .filter(|s| !filtered || s.matches(query))
            .collect();
        Some(SectionList {
            sections,
            filtered,
            reset_scroll: old != *page || changed,
        })
    }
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
        ui.horizontal_top(|ui| {
            // A vertical separator otherwise inherits last frame's whole window height,
            // pushing the footer down by one row on every pass.
            ui.set_height(body_height);
            let search = ui
                .vertical(|ui| {
                    ui.set_width(
                        (ui.text_style_height(&egui::TextStyle::Button) * 7.)
                            .clamp(168., 226.),
                    );
                    dialog.page_search.sidebar(
                        ui,
                        &mut dialog.page,
                        body_height,
                    )
                })
                .inner;
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.set_height(body_height);
                let Some(list) = search else {
                    ui.strong("일치하는 설정이 없습니다.");
                    ui.label(
                        "필압, 자동 저장, 캔버스처럼 짧은 단어로 찾아보세요.",
                    );
                    return;
                };
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt(("preferences_body", dialog.page))
                    .max_height(body_height)
                    .auto_shrink([false, false]);
                if list.reset_scroll {
                    scroll = scroll.vertical_scroll_offset(0.);
                }
                scroll.show(ui, |ui| {
                    for section in list.sections {
                        ui.push_id(section, |ui| {
                            ui.group(|ui| {
                                ui.set_min_width(ui.available_width());
                                let heading =
                                    egui::RichText::new(section.title())
                                        .strong();
                                ui.label(if list.filtered {
                                    heading.color(crate::theme::ACCENT)
                                } else {
                                    heading
                                });
                                ui.add_space(4.);
                                self.preference_section(ui, section, dialog);
                            });
                        });
                        ui.add_space(6.);
                    }
                });
            });
        });
        if let Some(error) = &dialog.error {
            egui::ScrollArea::vertical()
                .id_salt("preferences_error")
                .max_height(44.)
                .show(ui, |ui| {
                    ui.colored_label(egui::Color32::LIGHT_RED, error);
                });
        }
    }

    fn preference_section(
        &self,
        ui: &mut egui::Ui,
        section: Section,
        dialog: &mut SettingsDialog,
    ) {
        match section {
            Section::Modifiers => {
                dialog.candidate.gesture_controls(ui);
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
                ui.label("상단에 표시할 명령과 순서");
                command_list(
                    ui,
                    &mut dialog.candidate.toolbar,
                    &mut dialog.filter,
                    false,
                );
            }
            Section::Appearance => {
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.candidate.font_size,
                    8. ..=24.,
                    "UI 글꼴 크기",
                    1,
                    "",
                );
                ui.checkbox(
                    &mut dialog.candidate.show_planned_menu_items,
                    "메뉴에 미구현 항목도 표시",
                )
                .on_hover_text("아직 사용할 수 없는 예정 기능을 회색으로 표시합니다. 레이어 잠금 등으로 잠시 사용할 수 없는 명령은 항상 표시됩니다.");
            }
            Section::Floating => {
                ui.label("마우스 밖 불투명도 · 마우스를 올리면 100%로 복원");
                for placement in &mut dialog.workspace.panels {
                    ui.horizontal(|ui| {
                        let h = ui.text_style_height(&egui::TextStyle::Body);
                        ui.add_sized(
                            [(h * 5.5).max(110.), h.max(20.)],
                            egui::Label::new(placement.palette.title()),
                        );
                        ui.add(placement.opacity_slider());
                    });
                }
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
            Section::Display => {
                ui.checkbox(&mut dialog.display.rulers, "눈금자 표시");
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
                ui.label(
                    dialog
                        .candidate
                        .font_path
                        .as_ref()
                        .map_or("Pretendard".into(), |p| {
                            p.display().to_string()
                        }),
                );
                if ui.button("글꼴 파일 선택…").clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("OpenType", &["ttf", "otf"])
                        .guarded(ui.ctx())
                        .pick_file()
                {
                    dialog.candidate.font_path = Some(path);
                }
                if ui.button("기본 글꼴로 복원").clicked() {
                    dialog.candidate.font_path = None;
                }
                crate::widgets::numeric_slider(
                    ui,
                    &mut dialog.candidate.font_size,
                    8. ..=24.,
                    "UI 글꼴 크기",
                    1,
                    "",
                );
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
                    "이미지·SVG 쓰기 허용",
                );
                ui.label("계정이나 원격 전송 서비스는 사용하지 않습니다.");
            }
        }
    }
}
