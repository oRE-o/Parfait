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
    fn terms(self) -> &'static [&'static str] {
        match self {
            Self::Tools => &[
                "tools",
                "보조키",
                "modifier",
                "space",
                "손바닥",
                "이동",
                "회전",
                "확대",
                "스포이드",
                "색추출",
                "레이어선택",
                "가운데버튼",
            ],
            Self::Tablet => &[
                "tablet",
                "타블렛",
                "태블렛",
                "펜",
                "필압",
                "압력",
                "penpressure",
                "감도",
                "보정",
                "곡선",
            ],
            Self::Command => &[
                "commandbar",
                "툴바",
                "toolbar",
                "도구모음",
                "명령",
                "커맨드바",
            ],
            Self::Interface => &[
                "interface",
                "ui",
                "메뉴",
                "미구현",
                "분리",
                "팔레트",
                "불투명도",
                "opacity",
                "palette",
                "글꼴크기",
            ],
            Self::Performance => {
                &["performance", "성능", "메모리", "memory", "복구지연"]
            }
            Self::Cursor => &["cursor", "brush", "윤곽", "브러시", "브러쉬"],
            Self::Canvas => &[
                "canvas",
                "zoom",
                "배율",
                "확대",
                "축소",
                "눈금자",
                "ruler",
                "격자",
                "그리드",
                "grid",
                "회전",
                "내비게이터",
                "네비게이터",
                "navigator",
                "배경",
                "밝기",
            ],
            Self::File => &[
                "file",
                "저장",
                "자동저장",
                "자동복구",
                "autosave",
                "recovery",
                "백업",
                "저장위치",
            ],
            Self::Fonts => &["fonts", "글씨", "폰트", "글꼴크기", "ttf", "otf"],
            Self::Privacy => &[
                "privacy",
                "최근파일",
                "최근사용파일",
                "클립보드",
                "clipboard",
                "recent",
                "기록",
            ],
        }
    }
}

#[derive(Default)]
pub(super) struct PageSearch {
    query: String,
    composing: bool,
}

impl PageSearch {
    fn sidebar(
        &mut self,
        ui: &mut egui::Ui,
        page: &mut Page,
        height: f32,
    ) -> bool {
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
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            let search = ui
                .add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .char_limit(80)
                        .desired_width(ui.available_width() - 36.)
                        .hint_text("설정 검색"),
                )
                .on_hover_text("필압, 자동 저장, Zoom 등으로 검색합니다.");
            if find {
                search.request_focus();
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
                search.request_focus();
            }
        });
        let query = crate::ui_text::search_text(&self.query);
        let matches = |(p, label): &(Page, &'static str)| {
            query.is_empty()
                || crate::ui_text::search_text(label).contains(&query)
                || p.terms().iter().any(|term| term.contains(&query))
        };
        let Some((first, _)) = Page::ALL.iter().find(|entry| matches(entry))
        else {
            return false;
        };
        if !Page::ALL.iter().any(|entry| entry.0 == *page && matches(entry)) {
            *page = *first;
        }
        egui::ScrollArea::vertical()
            .id_salt("preferences_pages")
            .max_height((height - 40.).max(65.))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                for (entry, label) in Page::ALL.into_iter().filter(matches) {
                    let response = ui.add_sized(
                        [ui.available_width(), 27.],
                        egui::Button::selectable(*page == entry, label),
                    );
                    if response.clicked() {
                        *page = entry;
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
        true
    }
}
fn group(ui: &mut egui::Ui, title: &str, contents: impl FnOnce(&mut egui::Ui)) {
    ui.group(|ui| {
        ui.set_min_width(ui.available_width());
        ui.strong(title);
        ui.add_space(8.);
        contents(ui);
    });
    ui.add_space(8.);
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
            let found = ui.vertical(|ui| {
                ui.set_width(168.);
                dialog.page_search.sidebar(ui, &mut dialog.page, body_height)
            }).inner;
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.set_height(body_height);
                if !found {
                    ui.strong("일치하는 설정이 없습니다.");
                    ui.label("필압, 자동 저장, 캔버스처럼 짧은 단어로 찾아보세요.");
                    return;
                }
                egui::ScrollArea::vertical().id_salt(("preferences_body",dialog.page))
                .max_height(body_height).auto_shrink([false,false]).show(ui, |ui| {
                match dialog.page {
                    Page::Tools => group(ui,"일시 전환",|ui| {
                        for (value,label) in [
                            (&mut dialog.candidate.space_pan,"Space + 드래그: 이동"),
                            (&mut dialog.candidate.space_rotate,"Shift + Space + 드래그: 보기 회전"),
                            (&mut dialog.candidate.space_zoom,"Ctrl/Cmd + Space + 드래그: 보기 확대"),
                            (&mut dialog.candidate.alt_picker,"Alt + 클릭: 색 추출"),
                            (&mut dialog.candidate.layer_picker,"Ctrl/Cmd + Shift + 클릭: 레이어 선택"),
                            (&mut dialog.candidate.middle_pan,"가운데 버튼: 이동"),
                        ] {ui.checkbox(value,label);}
                    }),
                    Page::Tablet => group(ui,"장치 필압 응답",|ui| {
                        ui.label("모든 브러시의 개별 필압 곡선보다 먼저 적용합니다.");
                        crate::curve_editor::edit(ui,"preferences_pressure",&mut dialog.calibration.points,&mut dialog.pressure_point,crate::curve_editor::Options {
                            input:"장치 입력",output:"보정 필압",side:200.,marker:Some(self.pressure),..Default::default()
                        });
                        if ui.button("직선으로 복원").clicked() {dialog.calibration=Default::default();dialog.pressure_point=None;}
                    }),
                    Page::Command => group(ui,"커맨드 바",|ui| {
                        ui.label("상단에 표시할 명령과 순서");
                        command_list(ui,&mut dialog.candidate.toolbar,&mut dialog.filter,false);
                    }),
                    Page::Interface => {
                        group(ui,"표시",|ui| {
                            crate::widgets::numeric_slider(ui,&mut dialog.candidate.font_size,8. ..=24.,"UI 글꼴 크기",1,"");
                            ui.checkbox(&mut dialog.candidate.show_planned_menu_items, "메뉴에 미구현 항목도 표시")
                                .on_hover_text("아직 사용할 수 없는 예정 기능을 회색으로 표시합니다. 레이어 잠금 등으로 잠시 사용할 수 없는 명령은 항상 표시됩니다.");
                        });
                        group(ui,"분리 팔레트",|ui| {
                            ui.label("마우스 밖 불투명도 · 마우스를 올리면 100%로 복원");
                            for placement in &mut dialog.workspace.panels {
                                ui.horizontal(|ui| {
                                    ui.add_sized([110.,20.],egui::Label::new(placement.palette.title()));
                                    ui.add(egui::Slider::new(&mut placement.inactive_opacity,0.2..=1.).custom_formatter(|value,_|format!("{:.0}%",value*100.)));
                                });
                            }
                        });
                    }
                    Page::Performance => {
                        group(ui,"그리기 / 메모리",|ui| {
                            ui.label("변경된 영역을 갱신하며, 미리보기 작업은 한 번에 하나씩 실행합니다.");
                            ui.label("큰 편집과 미리보기는 메모리 여유를 확인한 뒤 실행합니다.");
                        });
                        group(ui,"복구 저장",|ui| {
                            crate::widgets::numeric_slider(ui,&mut dialog.candidate.autosave_delay_ms,100..=2000,"입력 종료 후 복구 제출 지연",0," ms");
                            ui.label("종료 시 저장과 오류 후 재시도는 유지됩니다.");
                        });
                    }
                    Page::Cursor => group(ui,"브러시 커서",|ui| {
                        ui.checkbox(&mut dialog.display.brush_cursor,"브러시 크기 윤곽 표시");
                    }),
                    Page::Canvas => {
                        group(ui,"표시",|ui| {
                            ui.checkbox(&mut dialog.display.rulers,"눈금자 표시");
                            ui.checkbox(&mut dialog.display.pixel_grid,"확대할 때 픽셀 격자 표시");
                            crate::widgets::numeric_slider(ui,&mut dialog.display.background,20..=96,"캔버스 바깥 밝기",0,"");
                        });
                        group(ui,"표시 각도",|ui| {
                            crate::widgets::numeric_slider(ui,&mut dialog.display.rotation_step,1. ..=90.,"회전 간격",1,"°");
                        });
                        group(ui,"확대·축소 배율 단계",|ui| {
                            dialog.zoom_editor.ui(ui,&mut dialog.display.zoom_levels);
                        });
                        group(ui,"내비게이터",|ui| {
                            ui.checkbox(&mut dialog.display.navigator_frame,"캔버스 표시 테두리");
                            ui.checkbox(&mut dialog.display.navigator_controls,"하단 조작 바 표시");
                        });
                    }
                    Page::File => group(ui,"로컬 자동 복구",|ui| {
                        crate::widgets::numeric_slider(ui,&mut dialog.candidate.autosave_delay_ms,100..=2000,"복구 제출 지연",0," ms");
                        ui.label(format!("복구 위치: {}",self.recovery_path.parent().unwrap().display()));
                        ui.label("저장 오류 재시도: 3초");
                        ui.label("복구 기록과 작업 파일 저장은 별도로 관리합니다.");
                    }),
                    Page::Fonts => group(ui,"UI 글꼴",|ui| {
                        ui.label(dialog.candidate.font_path.as_ref().map_or("Pretendard".into(),|p|p.display().to_string()));
                        if ui.button("글꼴 파일 선택…").clicked() && let Some(path)=rfd::FileDialog::new().add_filter("OpenType", &["ttf","otf"]).guarded(ui.ctx()).pick_file() {dialog.candidate.font_path=Some(path);}
                        if ui.button("기본 글꼴로 복원").clicked() {dialog.candidate.font_path=None;}
                        crate::widgets::numeric_slider(ui,&mut dialog.candidate.font_size,8. ..=24.,"UI 글꼴 크기",1,"");
                    }),
                    Page::Privacy => group(ui,"로컬 기록과 클립보드",|ui| {
                        ui.checkbox(&mut dialog.candidate.remember_recent_files,"최근 사용 파일 기록 (끄면 기존 목록도 비웁니다)");
                        ui.checkbox(&mut dialog.candidate.clipboard_read,"이미지·SVG 읽기 허용");
                        ui.checkbox(&mut dialog.candidate.clipboard_write,"이미지·SVG 쓰기 허용");
                        ui.label("계정이나 원격 전송 서비스는 사용하지 않습니다.");
                    }),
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
}
