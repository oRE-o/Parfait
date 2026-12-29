use crate::{
    app::Parfait, project_state::RecoveryStatus, shortcuts::Command,
    widgets::Icon,
};
use eframe::egui::{self, Color32, RichText};

mod catalog;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TopMenu {
    File,
    Edit,
    Layer,
    Select,
    View,
    Filter,
    Window,
    Help,
}

impl TopMenu {
    const ALL: [Self; 8] = [
        Self::File,
        Self::Edit,
        Self::Layer,
        Self::Select,
        Self::View,
        Self::Filter,
        Self::Window,
        Self::Help,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::File => "파일",
            Self::Edit => "편집",
            Self::Layer => "레이어",
            Self::Select => "선택",
            Self::View => "표시",
            Self::Filter => "필터",
            Self::Window => "창",
            Self::Help => "도움말",
        }
    }
}

impl Parfait {
    pub(crate) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                self.application_menu(ui);
                for menu in TopMenu::ALL {
                    let response = ui.menu_button(menu.label(), |ui| {
                        ui.set_min_width(188.);
                        self.top_menu_contents(ui, menu);
                    });
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new(("top_menu", menu)),
                            response.response.rect,
                        );
                        if response.inner.is_some() {
                            data.insert_temp(
                                egui::Id::new("open_top_menu"),
                                menu,
                            );
                        }
                    });
                    let _ = response;
                }
                let status_width = if self.documents.is_empty()
                    && self.source_saves.pending.is_empty()
                {
                    95.
                } else if !self.source_saves.pending.is_empty()
                    && self.region_tools_busy()
                {
                    440.
                } else {
                    328.
                };
                if self.settings.offer_start
                    && !self.documents.is_empty()
                    && ui.available_width() > status_width + 300.
                {
                    self.start_guide_button(ui, true);
                }
                self.window_drag(
                    ui,
                    (ui.available_width() - status_width).max(1.),
                );
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        self.window_controls(ui);
                        if self.documents.is_empty()
                            && self.source_saves.pending.is_empty()
                        {
                            return;
                        }
                        ui.separator();
                        self.save_indicators(ui);
                    },
                );
            });
        });
    }

    fn save_indicators(&mut self, ui: &mut egui::Ui) {
        let muted = crate::theme::tone(ui, 184, ui.visuals().weak_text_color());
        let accent = ui.visuals().selection.stroke.color;
        let state = self.recovery_state();
        if state != RecoveryStatus::Empty {
            let (icon, color) = match state {
                RecoveryStatus::Failed => {
                    (Icon::Information, Color32::LIGHT_RED)
                }
                RecoveryStatus::Pending => (Icon::Clock, accent),
                RecoveryStatus::Disabled => {
                    (Icon::Information, ui.visuals().warn_fg_color)
                }
                _ => (Icon::Shield, muted),
            };
            let status = self.status_button(ui, icon, state.label(), color);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("menu_save_status"), status.rect)
            });
            self.save_details(&status, true);
            ui.separator();
        }
        let busy = self.region_tools_busy();
        if busy {
            self.region_progress_ui(ui);
        }
        if !self.source_saves.pending.is_empty() {
            self.source_save_status_ui(ui);
        } else if !busy && !self.documents.is_empty() {
            let color = if self.project_is_modified() { accent } else { muted };
            let status = self.status_button(
                ui,
                Icon::Save,
                self.project_status(),
                color,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("project_save_status"), status.rect)
            });
            self.save_details(&status, false);
        }
    }

    fn status_button(
        &self,
        ui: &mut egui::Ui,
        icon: Icon,
        label: &str,
        color: Color32,
    ) -> egui::Response {
        let glyph = RichText::new(icon.glyph())
            .family(egui::FontFamily::Name("icons".into()))
            .size(12.)
            .color(color);
        let caption = RichText::new(label).size(11.).color(color);
        let button =
            egui::Button::new((glyph, caption)).frame_when_inactive(false);
        let response = ui.add_enabled(
            !self.dialog_open()
                && !self.workspace.has_drag()
                && !self.workspace.resizing,
            button,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                response.enabled(),
                format!("{label} · 저장 상태 보기"),
            )
        });
        response
    }

    fn save_details(&mut self, response: &egui::Response, recovery: bool) {
        let hint = if recovery {
            "앱을 다시 열 때 쓰는 복구 기록 · Local recovery"
        } else {
            "작업 파일의 저장 위치와 변경 상태 · File status"
        };
        response.clone().on_hover_text(hint);
        egui::Popup::menu(response).show(|ui| {
            ui.set_width((ui.ctx().content_rect().width() - 48.).clamp(120., 310.));
            let session = &self.documents.active_session;
            ui.strong(self.project_status());
            if let Some(path) = &session.project {
                let path = crate::ui_text::display_name(&path.to_string_lossy());
                egui::ScrollArea::vertical()
                    .id_salt(("save_location", session.key))
                    .max_height(95.)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(path).wrap().selectable(true));
                    });
            } else {
                ui.label("저장할 파일을 아직 지정하지 않았습니다.");
            }
            ui.separator();
            ui.strong(self.recovery_status());
            ui.label(match self.recovery_state() {
                RecoveryStatus::Failed => "복구 기록을 갱신하지 못했습니다. 작업 파일을 저장해 주세요.",
                RecoveryStatus::Disabled => "이 세션에서는 자동 복구를 사용할 수 없습니다. 작업 파일을 직접 저장해 주세요.",
                RecoveryStatus::Pristine => "처음 편집하면 이 기기에 복구 기록을 만듭니다.",
                RecoveryStatus::Saved if !self.project_is_modified() => "현재 편집 내용이 작업 파일과 이 기기의 복구 기록에 저장되어 있습니다.",
                _ => "이 기기의 복구 기록은 작업 파일과 별도로 저장됩니다.",
            });
            ui.separator();
            if self.pending_source_for(session.key).is_some() {
                ui.label("저장을 요청한 뒤에 편집한 내용은 저장이 끝나면 다시 저장해 주세요.");
            } else {
                self.command_menu_item(ui, Command::SaveProject);
                self.command_menu_item(ui, Command::SaveAs);
            }
        });
    }

    fn application_menu(&mut self, ui: &mut egui::Ui) {
        let response = ui.menu_button("   ", |ui| {
            ui.set_min_width(250.);
            let enabled = !self.dialog_open()
                && !crate::file_dialog::input_blocked(ui.ctx());
            ui.add_enabled_ui(enabled, |ui| {
                self.start_guide_button(ui, false);
                self.top_menu_command(ui, Command::About);
                ui.separator();
                for command in [
                    Command::EditPreferences,
                    Command::EditPrivacySettings,
                    Command::EditCommandBarSettings,
                    Command::ShortcutSettings,
                    Command::EditModifierSettings,
                ] {
                    self.top_menu_command(ui, command);
                }
                ui.separator();
                ui.menu_button("프리셋", |ui| {
                    for command in [
                        Command::PreferencePresets,
                        Command::ShortcutPresets,
                        Command::ToolKeyPresets,
                    ] {
                        self.top_menu_command(ui, command);
                    }
                });
                self.top_menu_command(ui, Command::EditFontSettings);
                ui.separator();
                ui.menu_button("외부 컨트롤러", |ui| {
                    for command in [
                        Command::EditControllerSettings,
                        Command::EditQuickSettings,
                        Command::EditToolCycleSettings,
                        Command::EditExternalDevice,
                        Command::EditControllerAdd,
                    ] {
                        self.top_menu_command(ui, command);
                    }
                });
                self.top_menu_command(ui, Command::EditPressure);
                self.top_menu_command(ui, Command::EditSystemServices);
                ui.separator();
                self.top_menu_command(ui, Command::Notices);
                ui.separator();
                self.top_menu_command(ui, Command::Quit);
            });
        });
        let trigger = &response.response;
        crate::chrome::mark::paint(
            ui,
            trigger.rect,
            trigger.hovered()
                || trigger.has_focus()
                || response.inner.is_some(),
        );
        trigger.clone().on_hover_text("Parfait · 환경설정과 단축키");
        response.response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                "Parfait 설정 메뉴",
            )
        });
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("application_menu"),
                response.response.rect,
            )
        });
    }

    fn top_menu_contents(&mut self, ui: &mut egui::Ui, menu: TopMenu) {
        if menu == TopMenu::View {
            self.display_menu(ui);
        } else {
            self.catalog_menu(
                ui,
                catalog::entries(menu),
                egui::Id::new(("catalog_root", menu)),
            );
        }
    }

    pub(crate) fn expanded_view_menu(&mut self, ui: &mut egui::Ui) {
        self.catalog_menu(
            ui,
            catalog::VIEW,
            egui::Id::new(("catalog_root", TopMenu::View)),
        );
    }

    fn catalog_menu(
        &mut self,
        ui: &mut egui::Ui,
        items: &'static [catalog::MenuItem],
        path: egui::Id,
    ) {
        ui.set_min_width(252.);
        let height =
            (ui.ctx().content_rect().height() - 112.).clamp(100., 680.);
        let output = ui.scope(|ui| {
            ui.set_max_height(height);
            egui::ScrollArea::vertical()
            .id_salt(path)
            .max_height(height)
            .show(ui, |ui| {
                // Keep original indices for submenu IDs, even when entire sections disappear.
                let mut has_rows = false;
                let mut pending_separator = false;
                for (index, item) in items.iter().enumerate() {
                    if matches!(item, catalog::MenuItem::Separator) {
                        pending_separator = has_rows;
                        continue;
                    }
                    if !item.visible(self.options.show_planned_menu_items) {
                        continue;
                    }
                    if pending_separator {
                        ui.separator();
                        pending_separator = false;
                    }
                    has_rows = true;
                    let id = path.with(index);
                    ui.push_id(id, |ui| match item {
                        catalog::MenuItem::StartGuide => self.start_guide_button(ui, false),
                        catalog::MenuItem::Action(command) => {
                            self.top_menu_command(ui, *command);
                            if *command == Command::ManageWorkspaces {
                                self.saved_workspace_menu(ui);
                            }
                        }
                        catalog::MenuItem::Toggle(command) => {
                            let selected = self.command_selected(*command);
                            self.top_menu_toggle(ui, *command, selected);
                        }
                        catalog::MenuItem::Planned(label) => {
                            let response = ui.add_enabled(
                                false,
                                egui::Button::new(*label).shortcut_text("미구현"),
                            );
                            #[cfg(test)]
                            ui.data_mut(|data| {
                                data.insert_temp(
                                    egui::Id::new(("unsupported_menu", *label)),
                                    (response.rect, response.enabled()),
                                );
                                data.insert_temp(
                                    egui::Id::new(("catalog_planned", id)),
                                    (response.rect, response.enabled()),
                                );
                            });
                            response.on_disabled_hover_text(
                                "아직 구현되거나 이 메뉴에 연결되지 않은 항목입니다. 실행 및 단축키 지정은 지원하지 않습니다.",
                            );
                        }
                        catalog::MenuItem::Group(label, children) => {
                            let response = ui.menu_button(*label, |ui| {
                                self.catalog_menu(ui, children, id);
                                if *label=="캔버스" {ui.separator();self.canvas_menu_entries(ui);}
                            });
                            #[cfg(test)]
                            ui.data_mut(|data| {
                                data.insert_temp(
                                    egui::Id::new(("catalog_group", id)),
                                    (response.response.rect, response.inner.is_some()),
                                );
                            });
                            let _ = response;
                        }
                        catalog::MenuItem::SelectionLauncher(settings) => {
                            if *settings { if ui.button("선택 범위 런처 설정…").clicked() {self.selection_launcher.settings_open=true;ui.close();} }
                            else {ui.checkbox(&mut self.display.selection_launcher.visible,"선택 범위 런처");}
                        }
                        catalog::MenuItem::RecentFiles => {
                            ui.menu_button("최근 사용 파일", |ui| self.recent_files_menu(ui));
                        }
                        catalog::MenuItem::Separator => unreachable!(),
                    });
                }
            })
        }).inner;
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new(("catalog_viewport", path)),
                output.inner_rect,
            );
        });
        let _ = output;
    }

    pub(crate) fn command_selected(&self, command: Command) -> bool {
        if self.documents.is_empty() {
            return false;
        }
        if let Command::BrushPreset(index) = command {
            return self.navigation_tool == 0
                && self.presets.get(usize::from(index)).is_some_and(|p| {
                    p.name == self.tip_name
                        && p.brush.operation() == self.brush.operation()
                });
        }
        if command.is_tool() {
            return self.active_tool_command() == Some(command);
        }
        if let Some(reference) = command.align_reference() {
            return self.documents.active_session.editing.align.reference
                == reference;
        }
        match command {
            Command::ToggleTransparentInk => self.tools.color_slot == 2,
            Command::QuickMask => {
                self.documents.active_session.document.quick_mask.is_some()
            }
            Command::EditTextInkBounds => {
                self.documents.active_session.editing.align.text_ink
            }
            Command::EditVectorCenters => {
                self.documents.active_session.editing.align.vector_center
            }
            Command::LayerVisibility => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .visible
            }
            Command::LayerLock => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .locked
            }
            Command::LayerAlphaLock => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .alpha_locked
            }
            Command::LayerClipping => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .clipped
            }
            Command::LayerReference => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .reference
            }
            Command::LayerDraft => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .draft
            }
            Command::LayerMaskEnabled => {
                self.documents.active_session.document.layers
                    [self.documents.active_session.document.active]
                    .mask
                    .as_ref()
                    .is_some_and(|mask| mask.enabled)
            }
            Command::ParentPaletteColor | Command::CanvasPaletteColor => {
                self.palette_display_checked(command)
            }
            Command::ShowMaskArea => self.active_mask_overlay().is_some(),
            Command::DrawingGrid => self.display.grid.visible,
            Command::SnapGrid => self.display.grid.snap,
            Command::SnapCanvasEdges => self.display.grid.snap_edges,
            Command::SnapCanvasCenter => self.display.grid.snap_center,
            Command::ShowSnapGuides => self.display.grid.show_guides,
            Command::TransformLauncher => self.display.transform_launcher,
            Command::SelectionEdges => {
                !self.documents.active_session.view.hide_selection_edges
            }
            Command::RulerBar => self.display.rulers,
            Command::CanvasScrollbars => self.display.scrollbars,
            Command::PixelGrid => self.display.pixel_grid,
            Command::ActualSize => {
                (self.documents.active_session.view.zoom - 1.).abs() < 0.001
            }
            Command::DoubleSize => {
                (self.documents.active_session.view.zoom - 2.).abs() < 0.001
            }
            Command::FitToNavigator => {
                self.documents.active_session.view.auto_fit
            }
            Command::FlipHorizontal => {
                self.documents.active_session.view.flip_horizontal
            }
            Command::FlipVertical => {
                self.documents.active_session.view.flip_vertical
            }
            Command::View90 | Command::View180 | Command::View270 => {
                let target = match command {
                    Command::View90 => 90.,
                    Command::View180 => 180.,
                    _ => 270.,
                };
                let angle = self.documents.active_session.view.angle_degrees();
                (angle.rem_euclid(360.) - target).abs() < 0.001
            }
            Command::LockDockWidth => self.options.dock_locks.width,
            Command::LockDockHeight => self.options.dock_locks.height,
            Command::LockPalettePlacement => self.options.dock_locks.placement,
            Command::HidePalettes => self.hide_panels,
            Command::AlwaysShowTabs => self.display.always_show_tabs,
            Command::ShowCommandBar => self.options.show_command_bar,
            _ => command.palette().is_some_and(|palette| {
                self.workspace.panels.iter().any(|placement| {
                    placement.palette == palette && placement.visible
                })
            }),
        }
    }

    pub(crate) fn top_menu_command(
        &mut self,
        ui: &mut egui::Ui,
        command: Command,
    ) {
        self.command_menu_item_named(ui, command, menu_label(command));
    }

    pub(crate) fn top_menu_toggle(
        &mut self,
        ui: &mut egui::Ui,
        command: Command,
        selected: bool,
    ) {
        self.command_toggle_named(ui, command, selected, menu_label(command));
    }
}

pub(crate) fn menu_label(command: Command) -> &'static str {
    match command {
        Command::SwitchInk => "메인 컬러와 서브 컬러 전환",
        Command::ToggleTransparentInk => "투명색 전환",
        Command::ColorSettings => "색상 값 입력…",
        Command::ParentPaletteColor => "팔레트 색을 부모 폴더에 표시",
        Command::CanvasPaletteColor => "팔레트 색을 캔버스에 표시",
        Command::SearchLayers => "레이어 검색…",
        Command::ColorMixing => "색 혼합 팔레트…",
        Command::ColorSlider => "컬러 슬라이더…",
        Command::ColorSet => "컬러 세트…",
        Command::ColorHistory => "컬러 히스토리…",
        Command::IntermediateColor => "중간색…",
        Command::ApproximateColor => "유사색…",
        Command::NewDrawing => "새 그림…",
        Command::NewFromClipboard => "클립보드에서 새 그림",
        Command::OpenProject => "열기…",
        Command::SaveProject => "저장",
        Command::SaveAs => "다른 이름으로 저장…",
        Command::RevertProject => "저장된 상태로 되돌리기…",
        Command::ExportPng => "PNG로 내보내기…",
        Command::ExportJpeg => "JPEG로 내보내기…",
        Command::Undo => "실행 취소",
        Command::Redo => "다시 실행",
        Command::ConvertToDrawingColor => "선 색을 그리기색으로 변경",
        Command::BrightnessToOpacity => "휘도를 투명도로 변환",
        Command::NewLayer => "새 래스터 레이어",
        Command::DuplicateLayer => "레이어 복제",
        Command::DeleteLayer => "레이어 삭제",
        Command::TransferLayerDown => "아래 레이어로 전송",
        Command::MergeLayerDown => "아래 레이어와 결합",
        Command::MergeSelectedLayers => "선택 레이어 결합",
        Command::MergeVisibleLayers => "표시 레이어 결합",
        Command::CopyVisibleLayers => "표시 레이어 복사본 결합",
        Command::FlattenImage => "이미지 통합",
        Command::ClearLayer => "선택 레이어 비우기",
        Command::MoveLayerUp => "위로 이동",
        Command::MoveLayerDown => "아래로 이동",
        Command::LayerVisibility => "레이어 표시",
        Command::LayerLock => "레이어 잠금",
        Command::LayerAlphaLock => "투명 픽셀 잠금",
        Command::LayerClipping => "아래 레이어에 클리핑",
        Command::RenameLayer => "레이어 이름 변경…",
        Command::LayerReference => "참조 레이어로 설정",
        Command::LayerDraft => "밑그림 레이어로 설정",
        Command::LayerDetails => "레이어 기본 설정…",
        Command::NewLayerFolder => "새 레이어 폴더",
        Command::GroupLayersInFolder => "폴더를 만들어 레이어 넣기",
        Command::UngroupLayerFolder => "레이어 폴더 해제",
        Command::LayerSelectionCreate => "선택 범위 만들기",
        Command::LayerSelectionAdd => "선택 범위에 추가",
        Command::LayerSelectionSubtract => "선택 범위에서 빼기",
        Command::LayerSelectionIntersect => "선택 범위와 교차",
        Command::LayerMaskOutsideSelection => "선택 범위 이외를 마스크",
        Command::LayerMaskSelection => "선택 범위를 마스크",
        Command::SelectAll => "전체 선택",
        Command::Deselect => "선택 해제",
        Command::InvertSelection => "선택 범위 반전",
        Command::MoveActiveLayerUp => "앞으로",
        Command::MoveActiveLayerDown => "뒤로",
        Command::MoveActiveLayerToTop => "맨 위로 이동",
        Command::MoveActiveLayerToBottom => "맨 아래로 이동",
        Command::SelectLayerAbove => "위 레이어",
        Command::SelectLayerBelow => "아래 레이어",
        Command::LayerMaskRevealAll => "마스크 만들기 — 모두 표시",
        Command::LayerMaskHideAll => "마스크 만들기 — 모두 숨기기",
        Command::DeleteLayerMask => "마스크 삭제",
        Command::ApplyLayerMask => "마스크를 레이어에 적용",
        Command::LayerMaskEnabled => "마스크 활성화",
        Command::ClearLayerMask => "마스크 비우기",
        Command::ClearEditingTarget => "편집 대상 비우기",
        Command::ShowMaskArea => "마스크 범위 표시",
        Command::ShortcutSettings => "단축키 설정…",
        Command::DefineBrush => "레이어로 브러시 만들기…",
        Command::ExportBrushSet => "브러시 묶음 내보내기…",
        Command::ExportBrush => "현재 프리셋 내보내기…",
        Command::FormatHub => "파일 형식·가져오기 도구…",
        Command::ImportBrushes => "브러시 끝·프리셋 가져오기…",
        Command::PreferencePresets => "환경 설정 프리셋·파일…",
        Command::ShortcutPresets => "단축키 프리셋·파일…",
        Command::ToolKeyPresets => "도구 키 배치 비교…",
        Command::ZoomIn => "확대",
        Command::ZoomOut => "축소",
        Command::ActualSize => "100% 표시",
        Command::DoubleSize => "200% 표시",
        Command::FitCanvas => "화면에 맞추기",
        Command::FitToNavigator => "피팅 · 창 크기 따라 맞추기",
        Command::ResetDisplay => "표시 초기화",
        Command::View90 => "보기 각도 90°",
        Command::View180 => "보기 각도 180°",
        Command::View270 => "보기 각도 270°",
        Command::RotateLeft => "왼쪽으로 회전",
        Command::RotateRight => "오른쪽으로 회전",
        Command::ResetRotation => "회전 초기화",
        Command::ResetOrientation => "회전 / 반전 초기화",
        Command::EditCanvasRotateLeft => "캔버스 반시계 방향 90° 회전",
        Command::EditCanvasRotateRight => "캔버스 시계 방향 90° 회전",
        Command::EditCanvasRotateHalf => "캔버스 180° 회전",
        Command::EditCanvasFlipX => "캔버스 좌우 반전",
        Command::EditCanvasFlipY => "캔버스 상하 반전",
        Command::FlipHorizontal => "좌우 반전",
        Command::FlipVertical => "상하 반전",
        Command::DrawingGrid => "그리드",
        Command::SnapGrid => "그리드에 스냅",
        Command::SnapCanvasEdges => "캔버스 가장자리에 스냅",
        Command::SnapCanvasCenter => "캔버스 중심선에 스냅",
        Command::ShowSnapGuides => "스냅 중 안내선 표시",
        Command::SelectionEdges => "선택 범위 경계선",
        Command::TransformLauncher => "변형 런처",
        Command::GridSettings => "그리드 / 눈금자 설정…",
        Command::RulerBar => "눈금자",
        Command::CanvasScrollbars => "스크롤 바",
        Command::PixelGrid => "픽셀 격자 (800% 이상)",
        Command::DisplaySettings => "표시 설정…",
        Command::IllustrationWorkspace => "일러스트 배치…",
        Command::ComicWorkspace => "코믹 배치…",
        Command::WorkspacePresets => "카테고리별 배치…",
        Command::WorkspaceFiles => "배치 가져오기 / 내보내기…",
        Command::PaletteTools => "도구 팔레트",
        Command::PaletteBrushes => "보조 도구",
        Command::PaletteProperties => "도구 속성",
        Command::PaletteSizes => "브러시 크기",
        Command::PaletteColor => "컬러 휠",
        Command::PaletteQuickAccess => "퀵 액세스",
        Command::PaletteAlignment => "정렬 / 분포",
        Command::PaletteWorkInfo => "작업 정보",
        Command::PaletteSubView => "서브 뷰",
        Command::PaletteLayerProperties => "레이어 속성",
        Command::PaletteToolSliders => "도구 슬라이더",
        Command::PaletteSliders => "컬러 슬라이더 팔레트",
        Command::PaletteSwatches => "색상 견본",
        Command::PaletteNavigator => "내비게이터",
        Command::PaletteLayers => "레이어",
        Command::PaletteHistory => "작업 내역",
        Command::LockDockWidth => "도크 폭 고정",
        Command::LockDockHeight => "도크 높이 고정",
        Command::LockPalettePlacement => "팔레트 배치 고정",
        Command::HidePalettes => "모든 팔레트 숨기기",
        Command::AlwaysShowTabs => "캔버스 탭 항상 표시",
        Command::ShowCommandBar => "커맨드 바",
        Command::ResetPaletteLayout => "팔레트 배치 초기화",
        Command::SubToolDetail => "보조 도구 상세…",
        Command::ToolInk => "펜",
        Command::ToolSketch => "연필",
        Command::ToolPaint => "붓 / 마커",
        Command::ToolAirbrush => "에어브러시",
        Command::ToolEraser => "지우개",
        Command::ToolBlend => "색 혼합 / 흐리기 / 손가락",
        Command::ToolHand => "손바닥",
        Command::ToolPicker => "스포이드",
        Command::ToolRotate => "보기 회전 도구",
        Command::ToolZoomIn => "줌 인 도구",
        Command::ToolZoomOut => "줌 아웃 도구",
        Command::ToolObject => "오브젝트 도구",
        Command::ToolMoveLayer => "레이어 이동 도구",
        Command::ToolRectangleSelect => "직사각형 선택",
        Command::ToolEllipseSelect => "타원 선택",
        Command::ToolLasso => "올가미 선택",
        Command::ToolPolylineSelect => "꺾은선 선택",
        Command::ToolSelectionPen => "선택 펜",
        Command::ToolSelectionEraser => "선택 지우개",
        Command::ToolAutoAll => "자동 선택 · 다른 레이어 참조",
        Command::ToolAutoLayer => "자동 선택 · 편집 레이어",
        Command::ToolAutoReference => "자동 선택 · 참조 레이어",
        Command::ToolPickerLayer => "편집 레이어 색 추출",
        Command::ToolFillAll => "채우기 · 다른 레이어 참조",
        Command::ToolFillLayer => "채우기 · 편집 레이어",
        Command::ToolFillReference => "채우기 · 참조 레이어",
        Command::ToolLinearGradient => "선형 그라데이션",
        Command::ToolRadialGradient => "원형 그라데이션",
        Command::ToolLine => "직선 도구",
        Command::ToolRectangle => "직사각형 도구",
        Command::ToolEllipse => "타원 도구",
        Command::ToolText => "텍스트 도구",

        Command::BrushSmaller => "브러시 크기 줄이기",
        Command::BrushLarger => "브러시 크기 키우기",
        Command::ShortcutGuide => "키보드 단축키 안내",
        Command::About => "Parfait 정보…",
        Command::Notices => "오픈소스 라이선스",
        _ => command.label(),
    }
}
