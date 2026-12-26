use super::{Command, Options, Parfait, egui};
use std::borrow::Cow;

const PICK: &str =
    if cfg!(target_os = "macos") { "Option + 클릭" } else { "Alt + 클릭" };
const PAN: &str = "Space + 드래그";

impl Options {
    // Both editors operate on a draft. The guide reads the applied values.
    pub(crate) fn gesture_rows(
        &mut self,
    ) -> [(&'static str, &'static str, &mut bool); 6] {
        let (zoom, layer) = if cfg!(target_os = "macos") {
            ("Cmd + Space + 드래그", "Cmd + Shift + 클릭")
        } else {
            ("Ctrl + Space + 드래그", "Ctrl + Shift + 클릭")
        };
        [
            ("캔버스 이동", PAN, &mut self.space_pan),
            ("보기 회전", "Shift + Space + 드래그", &mut self.space_rotate),
            ("확대·축소", zoom, &mut self.space_zoom),
            ("캔버스 색 추출", PICK, &mut self.alt_picker),
            ("레이어 선택", layer, &mut self.layer_picker),
            ("마우스로 이동", "가운데 버튼 + 드래그", &mut self.middle_pan),
        ]
    }

    pub(super) fn gesture_controls(&mut self, ui: &mut egui::Ui) {
        if ui.available_width()
            < ui.text_style_height(&egui::TextStyle::Body) * 16.
        {
            for (label, keys, enabled) in self.gesture_rows() {
                ui.checkbox(enabled, label);
                ui.indent(label, |ui| {
                    ui.add_enabled(*enabled, egui::Label::new(keys));
                });
            }
        } else {
            egui::Grid::new("canvas_modifiers").spacing([20., 6.]).show(
                ui,
                |ui| {
                    for (label, keys, enabled) in self.gesture_rows() {
                        ui.checkbox(enabled, label);
                        ui.add_enabled(*enabled, egui::Label::new(keys));
                        ui.end_row();
                    }
                },
            );
        }
        if cfg!(target_os = "macos") {
            ui.weak("확대·축소와 레이어 선택에는 Cmd 대신 Ctrl도 사용할 수 있습니다.");
        }
        ui.add_space(4.);
        if ui.button("보조키만 기본값으로").clicked() {
            for ((_, _, value), (_, _, default)) in self
                .gesture_rows()
                .into_iter()
                .zip(Self::default().gesture_rows())
            {
                *value = *default;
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
