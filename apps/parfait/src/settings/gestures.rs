use super::{Command, Options, Parfait, egui};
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

    fn value(self, options: &mut Options) -> &mut bool {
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

impl Options {
    pub(super) fn gesture_controls(
        &mut self,
        ui: &mut egui::Ui,
        reveal: &mut Option<Gesture>,
        shown: &[Gesture],
    ) {
        let narrow = ui.available_width()
            < ui.text_style_height(&egui::TextStyle::Body) * 16.;
        let mut rows = |ui: &mut egui::Ui| {
            for &gesture in shown {
                let (label, keys) = gesture.labels();
                let enabled = gesture.value(self);
                let response = ui.checkbox(enabled, label);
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
                        ui.add_enabled(*enabled, egui::Label::new(keys));
                    });
                } else {
                    ui.add_enabled(*enabled, egui::Label::new(keys));
                    ui.end_row();
                }
            }
        };
        if narrow {
            rows(ui);
        } else {
            egui::Grid::new(("canvas_modifiers", shown))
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
        let label = if shown.len() == Gesture::ALL.len() {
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
                *gesture.value(self) = gesture.enabled(&defaults);
            }
        }
    }

    pub(crate) fn gesture_hint(&self) -> &'static str {
        let mac = cfg!(target_os = "macos");
        match (self.space_pan, self.space_rotate, self.alt_picker) {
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
    pub(crate) fn command_tooltip(&self, command: Command) -> Cow<'_, str> {
        let label = self.keymap.tooltip(command);
        let gesture = match command {
            Command::ToolHand if self.options.space_pan => PAN,
            Command::ToolPicker if self.options.alt_picker => PICK,
            _ => return Cow::Borrowed(label),
        };
        Cow::Owned(format!("{label}\n일시 전환 · {gesture}"))
    }
}
