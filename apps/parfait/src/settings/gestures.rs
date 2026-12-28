use super::{Command, Options, Parfait, egui};
use crate::tools::ToolCategory;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

const PICK: &str =
    if cfg!(target_os = "macos") { "Option + 클릭" } else { "Alt + 클릭" };
const PAN: &str = "Space + 드래그";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(crate) enum Gesture {
    Pan,
    Rotate,
    Zoom,
    Pick,
    Layer,
    Middle,
}

impl Gesture {
    pub(crate) const ALL: [Self; 6] = [
        Self::Pan,
        Self::Rotate,
        Self::Zoom,
        Self::Pick,
        Self::Layer,
        Self::Middle,
    ];

    pub(crate) fn labels(self) -> (&'static str, &'static str) {
        let mac = cfg!(target_os = "macos");
        match self {
            Self::Pan => ("캔버스 이동", PAN),
            Self::Rotate => ("보기 회전", "Shift + Space + 드래그"),
            Self::Zoom => (
                "확대·축소",
                if mac {
                    "Cmd + Space + 드래그"
                } else {
                    "Ctrl + Space + 드래그"
                },
            ),
            Self::Pick => ("캔버스 색 추출", PICK),
            Self::Layer => (
                "레이어 선택",
                if mac {
                    "Cmd + Shift + 클릭"
                } else {
                    "Ctrl + Shift + 클릭"
                },
            ),
            Self::Middle => ("마우스로 이동", "가운데 버튼 + 드래그"),
        }
    }

    pub(crate) fn enabled(self, options: &Options) -> bool {
        match self {
            Self::Pan => options.space_pan,
            Self::Rotate => options.space_rotate,
            Self::Zoom => options.space_zoom,
            Self::Pick => options.alt_picker,
            Self::Layer => options.layer_picker,
            Self::Middle => options.middle_pan,
        }
    }

    pub(super) fn value(self, options: &mut Options) -> &mut bool {
        match self {
            Self::Pan => &mut options.space_pan,
            Self::Rotate => &mut options.space_rotate,
            Self::Zoom => &mut options.space_zoom,
            Self::Pick => &mut options.alt_picker,
            Self::Layer => &mut options.layer_picker,
            Self::Middle => &mut options.middle_pan,
        }
    }
}

// Array positions follow Gesture::ALL. Missing entries inherit the common switch.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Overrides(Vec<(ToolCategory, [Option<bool>; 6])>);

impl Overrides {
    pub(super) fn valid(&self) -> bool {
        self.0.len() <= ToolCategory::ALL.len()
            && self.0.iter().enumerate().all(|(i, (category, _))| {
                !self.0[..i].iter().any(|(c, _)| c == category)
            })
    }
    pub(crate) fn custom(&self, category: ToolCategory) -> bool {
        self.0.iter().any(|(c, values)| {
            *c == category && values.iter().any(Option::is_some)
        })
    }
    pub(super) fn get(
        &self,
        category: ToolCategory,
        gesture: Gesture,
    ) -> Option<bool> {
        self.0.iter().find(|(c, _)| *c == category)?.1[gesture as usize]
    }
    fn set(
        &mut self,
        category: ToolCategory,
        gesture: Gesture,
        value: Option<bool>,
    ) {
        if let Some((_, row)) = self.0.iter_mut().find(|(c, _)| *c == category)
        {
            row[gesture as usize] = value;
            if row.iter().all(Option::is_none) {
                self.0.retain(|(c, _)| *c != category);
            }
        } else if value.is_some() {
            let mut row = [None; 6];
            row[gesture as usize] = value;
            self.0.push((category, row));
        }
    }
}

impl Options {
    pub(crate) fn gesture(
        &self,
        category: ToolCategory,
        gesture: Gesture,
    ) -> bool {
        self.modifier_overrides
            .get(category, gesture)
            .unwrap_or_else(|| gesture.enabled(self))
    }

    fn scope_ui(
        &self,
        ui: &mut egui::Ui,
        scope: &mut Option<ToolCategory>,
        current: ToolCategory,
    ) {
        ui.horizontal_wrapped(|ui| {
            let general = ui.selectable_value(scope, None, "공통");
            let active = ui.selectable_value(
                scope,
                Some(current),
                format!("현재 · {}", current.label()),
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("gesture_common"), general.rect);
                d.insert_temp(egui::Id::new("gesture_current"), active.rect);
            });
            general
                .on_hover_text("별도로 지정하지 않은 모든 도구에 적용합니다.");
            active.on_hover_text("현재 도구 분류의 보조키를 변경합니다.");
            let label = scope
                .filter(|c| *c != current)
                .map_or("도구별", ToolCategory::label);
            egui::ComboBox::from_id_salt("gesture_scope")
                .selected_text(label)
                .width(95.)
                .show_ui(ui, |ui| {
                    for category in ToolCategory::ALL {
                        let mark = if self.modifier_overrides.custom(category) {
                            " •"
                        } else {
                            ""
                        };
                        ui.selectable_value(
                            scope,
                            Some(category),
                            format!("{}{mark}", category.label()),
                        );
                    }
                });
        });
        if let Some(category) = scope {
            ui.weak(format!(
                "{} · 별도 지정한 항목만 공통 설정보다 우선합니다.",
                category.label()
            ));
        }
    }

    pub(super) fn gesture_controls(
        &mut self,
        ui: &mut egui::Ui,
        reveal: &mut Option<Gesture>,
        shown: &[Gesture],
        scope: &mut Option<ToolCategory>,
        current: ToolCategory,
    ) {
        self.scope_ui(ui, scope, current);
        let narrow = ui.available_width()
            < ui.text_style_height(&egui::TextStyle::Body) * 16.;
        let mut rows = |ui: &mut egui::Ui| {
            for &gesture in shown {
                let (label, keys) = gesture.labels();
                let custom =
                    scope.and_then(|c| self.modifier_overrides.get(c, gesture));
                let mut enabled =
                    custom.unwrap_or_else(|| gesture.enabled(self));
                let response = ui.checkbox(&mut enabled, label);
                if response.changed() {
                    if let Some(category) = *scope {
                        self.modifier_overrides.set(
                            category,
                            gesture,
                            Some(enabled),
                        );
                    } else {
                        *gesture.value(self) = enabled;
                    }
                }
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(("gesture_toggle", gesture)),
                        response.rect,
                    )
                });
                if *reveal == Some(gesture) && !ui.is_sizing_pass() {
                    response.request_focus();
                    response.scroll_to_me_animation(
                        Some(egui::Align::Center),
                        egui::style::ScrollAnimation::none(),
                    );
                    *reveal = None;
                }
                if narrow {
                    ui.indent(label, |ui| {
                        ui.add_enabled(enabled, egui::Label::new(keys));
                    });
                } else {
                    ui.add_enabled(enabled, egui::Label::new(keys));
                }
                if let Some(category) = *scope {
                    if custom.is_some() {
                        let inherit = ui.small_button("공통으로");
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("gesture_inherit", gesture)),
                                inherit.rect,
                            )
                        });
                        if inherit.clicked() {
                            self.modifier_overrides
                                .set(category, gesture, None);
                        }
                    } else {
                        ui.weak("공통");
                    }
                }
                if !narrow {
                    ui.end_row();
                }
            }
        };
        if narrow {
            rows(ui);
        } else {
            egui::Grid::new(("canvas_modifiers", shown, scope.is_some()))
                .spacing([20., 6.])
                .show(ui, rows);
        }
        if cfg!(target_os = "macos")
            && (shown.contains(&Gesture::Zoom)
                || shown.contains(&Gesture::Layer))
        {
            ui.weak("Cmd 대신 Ctrl도 사용할 수 있습니다.");
        }
        ui.add_space(4.);
        let label = if scope.is_some() {
            format!("표시된 {}개를 공통으로", shown.len())
        } else if shown.len() == Gesture::ALL.len() {
            "보조키만 기본값으로".to_owned()
        } else {
            format!("검색된 보조키 {}개만 초기화", shown.len())
        };
        let reset = ui.button(label);
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(egui::Id::new("gesture_reset"), reset.rect)
        });
        if reset.clicked() {
            let defaults = Self::default();
            for &gesture in shown {
                if let Some(category) = *scope {
                    self.modifier_overrides.set(category, gesture, None);
                } else {
                    *gesture.value(self) = gesture.enabled(&defaults);
                }
            }
        }
    }

    pub(crate) fn gesture_hint(&self, category: ToolCategory) -> &'static str {
        let mac = cfg!(target_os = "macos");
        match (
            self.gesture(category, Gesture::Pan),
            self.gesture(category, Gesture::Rotate),
            self.gesture(category, Gesture::Pick),
        ) {
            (true, true, true) if mac => {
                "Space 이동 · Shift+Space 회전 · Option 색 추출"
            }
            (true, true, true) => "Space 이동 · Shift+Space 회전 · Alt 색 추출",
            (true, true, _) => "Space 이동 · Shift+Space 회전",
            (true, _, _) => "Space 이동 · 단축키 안내",
            (_, true, _) => "Shift+Space 회전 · 단축키 안내",
            (_, _, true) if mac => "Option 색 추출 · 단축키 안내",
            (_, _, true) => "Alt 색 추출 · 단축키 안내",
            _ => "키보드 단축키와 보조키 안내",
        }
    }
}

impl Parfait {
    pub(crate) fn gesture_enabled(&self, gesture: Gesture) -> bool {
        self.options.gesture(self.tools.category, gesture)
    }
    pub(crate) fn command_tooltip(&self, command: Command) -> Cow<'_, str> {
        if command == Command::ImportBrushes {
            let hint = self.keymap.hint(command);
            return if hint.is_empty() {
                Cow::Borrowed(crate::brushes::IMPORT_TIPS)
            } else {
                Cow::Owned(format!("{}\n{hint}", crate::brushes::IMPORT_TIPS))
            };
        }
        let note = match command {
            Command::FormatHub => {
                "브러시·색상표·설정·배치 파일을 놓거나 형식을 검색하세요. · Drop files or search formats"
            }
            Command::DefineBrush => {
                "선택 영역으로 브러시를 만듭니다. 선택이 없으면 현재 레이어의 빈 여백을 자릅니다."
            }
            Command::ExportBrushSet => {
                "저장된 브러시를 ZIP(PBRUSH·PNG·GBR), GIH 또는 PNG 시트로 내보냅니다. · Export brush set"
            }
            Command::ExportBrush => {
                "현재 설정은 PBRUSH로, 이미지 브러시 끝은 PNG 또는 GBR로 저장합니다. · Export brush"
            }
            Command::ToolKeyPresets => {
                "Parfait · CSP · Photoshop 도구 키를 비교하고 원하는 키만 추가합니다."
            }
            Command::ShortcutPresets => {
                "단축키 배치를 저장하거나 .pkeys 파일을 비교합니다. 적용 전까지 현재 키를 유지합니다."
            }
            Command::PreferencePresets => {
                "프리셋이나 .pprefs 파일의 화면·도구·캔버스·레이어 설정을 비교합니다. 확인 전까지 취소할 수 있습니다."
            }
            _ => {
                return self.options.tool_hint(
                    &self.keymap,
                    self.tools.category,
                    command,
                );
            }
        };
        Cow::Owned(format!("{}\n{note}", self.keymap.tooltip(command)))
    }
}

impl Options {
    pub(crate) fn tool_hint<'a>(
        &self,
        keymap: &'a crate::shortcuts::Keymap,
        category: ToolCategory,
        command: Command,
    ) -> Cow<'a, str> {
        let label = keymap.tooltip(command);
        let mut text = Cow::Borrowed(label);
        let gesture = match command {
            Command::ToolHand if self.gesture(category, Gesture::Pan) => {
                Some(PAN)
            }
            Command::ToolPicker if self.gesture(category, Gesture::Pick) => {
                Some(PICK)
            }
            _ => None,
        };
        if let Some(gesture) = gesture {
            text = Cow::Owned(format!("{label}\n일시 전환 · {gesture}"));
        }
        if command.is_tool()
            && self.spring_tools
            && !keymap.hint(command).is_empty()
        {
            text.to_mut().push_str(&format!(
                "\n{} ms 이상 길게 누르면 키를 뗄 때 이전 도구로 복귀",
                self.spring_delay_ms
            ));
        }
        text
    }
}

#[cfg(test)]
mod tests;
