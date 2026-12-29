pub(super) mod exchange;
use super::Command;
use eframe::egui::{self, Key};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chord {
    #[serde(
        serialize_with = "serialize_key",
        deserialize_with = "deserialize_key"
    )]
    pub key: Key,
    pub primary: bool,
    /// Physical Control in addition to portable primary (Command on macOS).
    /// Other desktop targets use primary for their Control key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

fn serialize_key<S: Serializer>(
    key: &Key,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(key.name())
}
fn deserialize_key<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Key, D::Error> {
    let name = String::deserialize(deserializer)?;
    if name.len() <= 32
        && let Some(key) = Key::from_name(&name)
    {
        return Ok(key);
    }
    Err(serde::de::Error::custom("Unsupported shortcut key"))
}

impl Chord {
    pub fn new(key: Key, primary: bool, shift: bool, alt: bool) -> Self {
        let key = if key == Key::Equals && shift { Key::Plus } else { key };
        Self {
            key,
            primary,
            control: false,
            shift: shift && key != Key::Plus,
            alt,
        }
    }
    pub fn control(key: Key, shift: bool, alt: bool) -> Self {
        if cfg!(target_os = "macos") {
            Self { control: true, ..Self::new(key, false, shift, alt) }
        } else {
            Self::new(key, true, shift, alt)
        }
    }
    pub fn from_event(key: Key, modifiers: egui::Modifiers) -> Self {
        let mut chord = Self::new(
            key,
            modifiers.command || (!cfg!(target_os = "macos") && modifiers.ctrl),
            modifiers.shift,
            modifiers.alt,
        );
        chord.control = cfg!(target_os = "macos") && modifiers.ctrl;
        chord
    }
    pub fn validate(self) -> bool {
        self == Self {
            control: self.control,
            ..Self::new(self.key, self.primary, self.shift, self.alt)
        } && (!self.control || cfg!(target_os = "macos"))
            && !matches!(
                self.key,
                Key::Space
                    | Key::Escape
                    | Key::Enter
                    | Key::Copy
                    | Key::Cut
                    | Key::Paste
            )
            && !(self.primary && self.key == Key::Q)
            && !(cfg!(target_os = "macos")
                && self.primary
                && !self.control
                && self.key == Key::Tab)
            && !(self.alt && self.key == Key::F4)
    }
    pub fn label(self) -> String {
        let mut label = String::new();
        if self.control {
            label.push_str("Ctrl+");
        }
        if self.primary {
            label.push_str(if cfg!(target_os = "macos") {
                "Cmd+"
            } else {
                "Ctrl+"
            });
        }
        if self.alt {
            label.push_str(if cfg!(target_os = "macos") {
                "Option+"
            } else {
                "Alt+"
            });
        }
        if self.shift {
            label.push_str("Shift+");
        }
        label.push_str(match self.key {
            Key::OpenBracket => "[",
            Key::CloseBracket => "]",
            Key::Equals => "=",
            Key::Minus => "-",
            Key::Plus => "Plus",
            Key::Slash => "/",
            _ => self.key.name(),
        });
        label
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Binding {
    command: Command,
    chord: Chord,
}

#[derive(Clone, Default)]
struct Hint {
    keys: String,
    summary: String,
    tooltip: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Keymap {
    bindings: Vec<Binding>,
    #[serde(skip)]
    hints: std::collections::HashMap<Command, Hint>,
    #[serde(skip)]
    preset_labels: Vec<String>,
}
impl PartialEq for Keymap {
    fn eq(&self, other: &Self) -> bool {
        self.bindings == other.bindings
    }
}
impl Eq for Keymap {}

#[derive(Debug, PartialEq, Eq)]
pub enum AssignmentError {
    Reserved,
    Missing,
    Limit,
    Duplicate,
    Conflict,
}
impl AssignmentError {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Reserved => {
                "탐색·대화상자·텍스트 입력 또는 운영체제에서 사용하는 예약 키입니다."
            }
            Self::Missing => "선택한 키 지정이 더 이상 존재하지 않습니다.",
            Self::Limit => {
                "명령 하나에는 단축키를 최대 4개까지 지정할 수 있습니다."
            }
            Self::Duplicate => "이 명령에 이미 지정된 단축키입니다.",
            Self::Conflict => {
                "다른 명령이 사용 중인 키입니다. ‘기존 지정 바꾸기’를 선택하거나 다른 키를 입력해 주세요."
            }
        }
    }
}

impl Default for Keymap {
    fn default() -> Self {
        use Command::*;
        let primary = true;
        let mut bindings = Vec::new();
        for (command, key, primary, shift, alt) in [
            (NewDrawing, Key::N, primary, false, false),
            (OpenProject, Key::O, primary, false, false),
            (SaveProject, Key::S, primary, false, false),
            (SaveAs, Key::S, primary, true, false),
            (ExportPng, Key::E, primary, true, false),
            (ImportBrushes, Key::B, primary, true, false),
            (ShowQuickMenu, Key::Q, false, false, false),
            (CycleTools, Key::T, false, false, false),
            (EditCut, Key::X, primary, false, false),
            (EditCopy, Key::C, primary, false, false),
            (SwitchInk, Key::X, false, false, false),
            (ToggleTransparentInk, Key::C, false, false, false),
            (EditPaste, Key::V, false, false, true),
            (NextCanvas, Key::Tab, primary, false, false),
            (PreviousCanvas, Key::Tab, primary, true, false),
            (CloseCanvas, Key::W, primary, false, false),
            (Undo, Key::Z, primary, false, false),
            (SelectAll, Key::A, primary, false, false),
            (Deselect, Key::D, primary, false, false),
            (Reselect, Key::D, primary, true, false),
            (InvertSelection, Key::I, primary, true, false),
            (Redo, Key::Y, primary, false, false),
            (Redo, Key::Z, primary, true, false),
            (ClearEditingTarget, Key::Delete, false, false, false),
            (ClearEditingTarget, Key::Backspace, false, false, false),
            (NewLayer, Key::N, primary, true, false),
            (SelectLayerAbove, Key::CloseBracket, false, false, true),
            (SelectLayerBelow, Key::OpenBracket, false, false, true),
            (ZoomIn, Key::Plus, primary, false, false),
            (ZoomIn, Key::Equals, primary, false, false),
            (ZoomOut, Key::Minus, primary, false, false),
            (ActualSize, Key::Num0, primary, false, true),
            (FitCanvas, Key::Num0, primary, false, false),
            (ResetDisplay, Key::Num0, primary, true, false),
            (RotateLeft, Key::ArrowLeft, false, true, false),
            (RotateRight, Key::ArrowRight, false, true, false),
            (FlipHorizontal, Key::H, false, true, false),
            (FlipVertical, Key::V, false, true, false),
            (RulerBar, Key::R, primary, false, false),
            (PixelGrid, Key::G, primary, true, false),
            (DisplaySettings, Key::K, primary, false, false),
            (ShortcutSettings, Key::K, primary, true, true),
            (HidePalettes, Key::Tab, false, false, false),
            (ToolInk, Key::P, false, false, false),
            (ToolSketch, Key::K, false, false, false),
            (ToolPaint, Key::B, false, false, false),
            (ToolAirbrush, Key::A, false, false, false),
            (ToolEraser, Key::E, false, false, false),
            (ToolBlend, Key::J, false, false, false),
            (ToolHand, Key::H, false, false, false),
            (ToolPicker, Key::I, false, false, false),
            (ToolRectangleSelect, Key::M, false, false, false),
            (ToolEllipseSelect, Key::M, false, false, false),
            (ToolLasso, Key::L, false, false, false),
            (ToolPolylineSelect, Key::L, false, false, false),
            (ToolAutoAll, Key::W, false, false, false),
            (ToolFillAll, Key::G, false, false, false),
            (ToolLinearGradient, Key::G, false, false, false),
            (ToolRectangle, Key::U, false, false, false),
            (ToolEllipse, Key::U, false, false, false),
            (BrushSmaller, Key::OpenBracket, false, false, false),
            (BrushLarger, Key::CloseBracket, false, false, false),
            (ShortcutGuide, Key::F1, false, false, false),
        ] {
            bindings.push(Binding {
                command,
                chord: if matches!(command, NextCanvas | PreviousCanvas) {
                    Chord::control(key, shift, alt)
                } else {
                    Chord::new(key, primary, shift, alt)
                },
            });
        }
        let mut keymap = Self {
            bindings,
            hints: Default::default(),
            preset_labels: Vec::new(),
        };
        keymap.refresh();
        keymap
    }
}

impl Keymap {
    // Only fill unused keys. Keep alternate assignments and shared cycles.
    pub(crate) fn upgrade_ink_keys(&mut self) {
        for (command, key) in [
            (Command::SwitchInk, Key::X),
            (Command::ToggleTransparentInk, Key::C),
        ] {
            let chord = Chord::new(key, false, false, false);
            if self.owners(chord).next().is_none()
                && self.chords(command).next().is_none()
            {
                self.bindings.push(Binding { command, chord });
            }
        }
    }

    /// v32 had a single Ctrl/Command bit. Tab was effectively Control on Mac
    /// because the OS owns Command+Tab. Preserve that usable gesture and owner.
    pub(crate) fn upgrade_mac_control_tab(&mut self) {
        if cfg!(target_os = "macos") {
            for binding in &mut self.bindings {
                if binding.chord.key == Key::Tab
                    && binding.chord.primary
                    && !binding.chord.control
                {
                    binding.chord.primary = false;
                    binding.chord.control = true;
                }
            }
        }
    }
    pub fn preferences(&self) -> Self {
        Self {
            bindings: self.bindings.clone(),
            hints: Default::default(),
            preset_labels: Vec::new(),
        }
    }
    pub(crate) fn commands(&self) -> impl Iterator<Item = Command> {
        Command::ALL.iter().copied().chain(
            (0..self.preset_labels.len())
                .map(|i| Command::BrushPreset(i as u8)),
        )
    }
    pub(crate) fn label(&self, command: Command) -> &str {
        if let Command::BrushPreset(i) = command
            && let Some(label) = self.preset_labels.get(usize::from(i))
        {
            label
        } else {
            crate::menus::menu_label(command)
        }
    }
    /// Narrow buttons should lead with the actual brush name.
    pub(crate) fn button_label(&self, command: Command) -> &str {
        let label = self.label(command);
        if matches!(command, Command::BrushPreset(_)) {
            label.strip_prefix("브러시 · ").unwrap_or(label)
        } else {
            label
        }
    }

    pub(crate) fn set_presets(&mut self, presets: &[crate::brushes::Preset]) {
        self.preset_labels = presets
            .iter()
            .take(64)
            .map(|p| {
                format!(
                    "브러시 · {}",
                    crate::brushes::brush_label(&crate::ui_text::display_name(
                        &p.name
                    ))
                )
            })
            .collect();
        self.refresh();
    }
    pub(super) fn copy_labels(&mut self, other: &Self) {
        self.preset_labels.clone_from(&other.preset_labels);
        self.refresh();
    }
    pub(crate) fn remove_preset(
        &mut self,
        index: usize,
        presets: &[crate::brushes::Preset],
    ) {
        self.bindings
            .retain_mut(|binding| binding.command.after_preset_removal(index));
        self.set_presets(presets);
    }
    pub(crate) fn valid_presets(&self, len: usize) -> bool {
        self.bindings.iter().all(|binding| match binding.command {
            Command::BrushPreset(i) => usize::from(i) < len,
            _ => true,
        })
    }
    pub fn chords(&self, command: Command) -> impl Iterator<Item = Chord> + '_ {
        self.bindings
            .iter()
            .filter(move |binding| binding.command == command)
            .map(|binding| binding.chord)
    }
    pub fn hint(&self, command: Command) -> &str {
        self.hints.get(&command).map_or("", |hint| hint.keys.as_str())
    }
    pub fn summary(&self, command: Command) -> &str {
        self.hints.get(&command).map_or("", |hint| hint.summary.as_str())
    }
    pub fn tooltip(&self, command: Command) -> &str {
        self.hints
            .get(&command)
            .map_or(crate::menus::menu_label(command), |hint| {
                hint.tooltip.as_str()
            })
    }

    pub fn refresh(&mut self) {
        self.bindings.sort_by_key(|binding| {
            (
                binding.command,
                binding.chord.key,
                binding.chord.primary,
                binding.chord.control,
                binding.chord.shift,
                binding.chord.alt,
            )
        });
        self.hints = self.commands().map(|command| {
                let labels: Vec<_> = self.chords(command).map(Chord::label).collect();
                let summary = match labels.as_slice() {
                    [] => String::new(),
                    [only] => only.clone(),
                    [first, rest @ ..] => format!("{first} (+{})", rest.len()),
                };
                let keys = labels.join(" / ");
                let mut tooltip = if keys.is_empty() {
                    self.label(command).into()
                } else {
                    format!("{} · {keys}", self.label(command))
                };
                match command {
                    Command::ZoomIn | Command::ZoomOut | Command::FitCanvas => tooltip.push_str(&format!(" · {}", command.label())),
                    Command::FitToNavigator => tooltip.push_str(" · Auto fit\n창과 팔레트 크기를 따라 맞춥니다. 수동 확대·이동 시 해제됩니다."),
                    Command::ActualSize => tooltip.push_str(" · Actual size"),
                    Command::DoubleSize => tooltip.push_str(" · Double size"),
                    Command::ResetRotation => tooltip.push_str(" · Reset rotation\n우클릭으로 보기 각도 지정 · Right-click for angles"),
                    Command::RotateLeft | Command::RotateRight | Command::ResetOrientation
                    | Command::View90 | Command::View180 | Command::View270 | Command::FlipHorizontal | Command::FlipVertical
                    => {
                        tooltip.push_str(&format!(" · {}\n화면 표시만 바뀝니다. 원본은 그대로 유지합니다.", command.label()));
                    }
                    Command::EditCanvasRotateLeft | Command::EditCanvasRotateRight | Command::EditCanvasRotateHalf
                    | Command::EditCanvasFlipX | Command::EditCanvasFlipY => {
                        tooltip.push_str(&format!(" · {}\n그림 전체와 모든 레이어를 변경합니다.", command.label()));
                    }
                    Command::LayerMaskOutsideSelection => tooltip.push_str(&format!(" · {}\n선택한 부분을 남기고 바깥을 가립니다. 선택이 없으면 모두 표시합니다.",command.label())),
                    Command::LayerMaskSelection => tooltip.push_str(&format!(" · {}\n선택한 부분을 가리고 바깥을 남깁니다. 선택이 없으면 모두 표시합니다.",command.label())),
                    Command::NewDrawing => tooltip.push_str(" · New drawing"),
                    Command::OpenProject => tooltip.push_str(" · Open project"),
                    Command::CanvasScrollbars => tooltip.push_str(" · Canvas scrollbars\n화면 아래와 오른쪽에 이동 막대를 표시합니다."),
                    Command::AlwaysShowTabs => tooltip.push_str(" · Always show canvas tabs\n끄면 그림이 하나일 때 탭을 숨깁니다. 파일을 열거나 저장할 때는 다시 표시합니다."),
                    Command::NextCanvas => tooltip.push_str(" · Next canvas"),
                    Command::PreviousCanvas => tooltip.push_str(" · Previous canvas"),
                    Command::CloseCanvas => tooltip.push_str(" · Close canvas"),
                    Command::WorkspaceFiles => tooltip.push_str(" · Workspace files\n배치 파일을 미리 보거나 현재 화면과 내 배치를 .playout으로 저장합니다."),
                    Command::TransformLauncher => tooltip.push_str(" · Transform launcher\n변형 중 캔버스에 확인·취소·초기화 버튼을 표시합니다."),
                    Command::EditTransformApply => tooltip.push_str(" · Apply transform · Enter"),
                    Command::EditTransformCancel => tooltip.push_str(" · Cancel transform · Esc"),
                    Command::ExpandSelection => tooltip.push_str(" · Expand selection"),
                    Command::ShrinkSelection => tooltip.push_str(" · Contract selection"),
                    Command::FeatherSelection => tooltip.push_str(" · Feather selection"),
                    Command::EditBorder => tooltip.push_str(" · Stroke selection"),
                    Command::SaveSelectionLayer => tooltip.push_str(" · Save selection as layer"),
                    Command::EditClearOutside => tooltip.push_str(" · Clear outside selection"),
                    Command::EditTransformScaleRotate => tooltip.push_str(" · Scale and rotate"),
                    Command::EditCrop => tooltip.push_str(" · Crop to selection"),
                    Command::EditCut => tooltip.push_str(" · Cut"),
                    Command::DefineBrush => tooltip.push_str(" · Define Brush Preset"),
                    Command::EditCopy => tooltip.push_str(" · Copy"),
                    Command::EditFill => tooltip.push_str(" · Fill"),
                    Command::Deselect | Command::InvertSelection | Command::ClearEditingTarget
                    | Command::LayerMaskHideAll | Command::LayerSelectionCreate
                    | Command::MoveLayerUp | Command::MoveLayerDown | Command::TransferLayerDown
                    | Command::LayerDetails | Command::LayerLock | Command::LayerDraft
                    | Command::LayerVisibility | Command::LayerAlphaLock | Command::LayerClipping
                    | Command::LayerReference | Command::LayerMaskRevealAll | Command::LayerMaskEnabled
                    | Command::ShowMaskArea | Command::PaletteLayerProperties
                    | Command::BrushLarger | Command::BrushSmaller => tooltip.push_str(&format!(" · {}",command.label())),
                    _ => {}
                }
                if matches!(command, Command::IllustrationWorkspace | Command::ComicWorkspace | Command::WorkspacePresets) {
                    tooltip.push_str(&format!(" · {}\n추천 배치를 미리 봅니다. 전환 전에는 현재 배치를 유지합니다.", command.label()));
                }
                if command == Command::Reselect {
                    tooltip.push_str("\n이 그림에서 마지막으로 해제한 선택 범위를 복원합니다. 캔버스 크기가 바뀌거나 그림을 다시 열면 기억을 비웁니다.");
                }
                if matches!(command, Command::MinimizeWindow | Command::ToggleMaximizeWindow) {
                    tooltip.push_str("\n메인 그림 창에 적용합니다.");
                }
                if command == Command::BringAllWindowsForward {
                    tooltip.push_str("\n메인 창과 표시 중인 독립 팔레트를 앞으로 가져옵니다. 숨긴 팔레트는 열지 않습니다.");
                }
                if command == Command::LayerAlphaLock {
                    tooltip.push_str("\n기존 픽셀의 투명도를 유지하며 색만 바꿉니다.\n지우개는 투명하게 지우는 대신 흰색으로 칠합니다.");
                }
                if command == Command::LayerClipping {
                    tooltip.push_str("\n아래 기준 레이어의 불투명한 영역에만 표시합니다.\n영역 밖의 원본 픽셀은 지우지 않습니다.");
                }
                if command == Command::LayerReference {
                    tooltip.push_str("\n선택한 레이어를 참조 대상으로 표시합니다.\n자동 선택과 참조 레이어 채우기의 참조 대상으로 사용합니다.");
                }
                if command == Command::LayerDraft {
                    tooltip.push_str("\n캔버스에는 보이고 PNG 출력에서는 제외됩니다.\n작업 파일과 복구 기록에는 그대로 저장합니다.");
                }
                if command == Command::ParentPaletteColor {
                    tooltip.push_str("\n표시를 켠 자식 중 맨 위 레이어의 색을 부모 폴더에 표시합니다. 폴더 자체의 색이 우선합니다.\n이 탭에서만 적용됩니다.");
                }
                if command == Command::CanvasPaletteColor {
                    tooltip.push_str("\n표시를 켠 레이어 중 맨 위 색을 캔버스에 반투명하게 덧씌웁니다.\n이 탭에서만 보이며 스포이트와 저장 결과는 그대로입니다.");
                }
                if command == Command::ShowMaskArea {
                    tooltip.push_str("\n활성 레이어의 숨긴 마스크 범위를 표시합니다. 환경설정 → 레이어에서 색과 불투명도를 바꿀 수 있습니다.\n비활성 마스크도 진단하며, 저장·내보내기에는 포함하지 않습니다.\n다른 레이어와 재시작 시 표시 범위가 달라질 수 있는 세션 표시입니다.");
                }
                if command == Command::ClearEditingTarget {
                    tooltip.push_str("\n마스크 선택 중에는 활성 마스크를 모두 표시하도록 비웁니다.\n원본 선택 중에는 선택 레이어의 원본 픽셀을 비웁니다.");
                }
                if command == Command::ClearLayerMask {
                    tooltip.push_str("\n활성 마스크만 모두 표시 상태로 비웁니다. 원본 픽셀은 유지합니다.");
                }
                if command == Command::ConvertToDrawingColor {
                    tooltip.push_str("\n활성 레이어 원본 전체의 색을 현재 그리기색으로 바꿉니다.\n알파·마스크·다른 레이어는 유지하며 선택 영역 제한은 아직 지원하지 않습니다.");
                }
                if command == Command::BrightnessToOpacity {
                    tooltip.push_str("\n활성 원본 전체에서 흰색은 투명하게, 어두운 부분은 검정 선으로 변환합니다.\n기존 알파에 역휘도를 곱하며 마스크는 유지합니다. 선택 영역 제한은 아직 지원하지 않습니다.");
                }
                (command, Hint { keys, summary, tooltip })
            })
            .collect();
    }

    pub fn validate(&self) -> bool {
        if self.bindings.len() > (Command::ALL.len() + 64) * 4
            || !self.valid_presets(64)
        {
            return false;
        }
        for (index, binding) in self.bindings.iter().enumerate() {
            if !binding.chord.validate()
                || self.chords(binding.command).count() > 4
            {
                return false;
            }
            for previous in &self.bindings[..index] {
                if previous.chord == binding.chord
                    && (previous.command == binding.command
                        || !previous.command.is_tool()
                        || !binding.command.is_tool())
                {
                    return false;
                }
            }
        }
        true
    }

    pub fn owners(&self, chord: Chord) -> impl Iterator<Item = Command> + '_ {
        self.bindings
            .iter()
            .filter(move |binding| binding.chord == chord)
            .map(|binding| binding.command)
    }
    pub fn conflicts(&self, command: Command, chord: Chord) -> bool {
        self.owners(chord).any(|owner| {
            owner != command && !(owner.is_tool() && command.is_tool())
        })
    }
    // Do not pick one tool from a cycle, or give its shared key to a
    // non-tool. Only swap two unambiguous bindings, leaving all aliases intact.
    pub(super) fn swap_partner(
        &self,
        command: Command,
        old: Chord,
        new: Chord,
    ) -> Option<Command> {
        let mut source = self.owners(old);
        let mut target = self.owners(new);
        let other = target.next()?;
        (old.validate()
            && new.validate()
            && other != command
            && source.next() == Some(command)
            && source.next().is_none()
            && target.next().is_none())
        .then_some(other)
    }

    pub(super) fn swap(
        &mut self,
        command: Command,
        old: Chord,
        new: Chord,
    ) -> Result<(), AssignmentError> {
        self.swap_partner(command, old, new)
            .ok_or(AssignmentError::Conflict)?;
        for binding in &mut self.bindings {
            if binding.chord == old {
                binding.chord = new;
            } else if binding.chord == new {
                binding.chord = old;
            }
        }
        self.refresh();
        Ok(())
    }

    pub fn assign(
        &mut self,
        command: Command,
        old: Option<Chord>,
        chord: Chord,
        replace: bool,
    ) -> Result<(), AssignmentError> {
        if !chord.validate() {
            return Err(AssignmentError::Reserved);
        }
        if old.is_some_and(|old| {
            !self.chords(command).any(|existing| existing == old)
        }) {
            return Err(AssignmentError::Missing);
        }
        if self
            .chords(command)
            .any(|existing| existing == chord && Some(existing) != old)
        {
            return Err(AssignmentError::Duplicate);
        }
        if old.is_none() && self.chords(command).count() >= 4 {
            return Err(AssignmentError::Limit);
        }
        if self.conflicts(command, chord) && !replace {
            return Err(AssignmentError::Conflict);
        }
        self.bindings.retain(|binding| {
            !(binding.command == command && Some(binding.chord) == old)
                && !(replace
                    && binding.command != command
                    && binding.chord == chord)
        });
        self.bindings.push(Binding { command, chord });
        self.refresh();
        Ok(())
    }
    pub fn remove(&mut self, command: Command, chord: Chord) {
        self.bindings.retain(|binding| {
            binding.command != command || binding.chord != chord
        });
        self.refresh();
    }
    pub fn resolve(
        &self,
        chord: Chord,
        current: Option<Command>,
    ) -> Option<Command> {
        fn choose(
            commands: impl Iterator<Item = Command>,
            current: Option<Command>,
        ) -> Option<Command> {
            let mut first = None;
            let mut after_current = false;
            for command in commands {
                first.get_or_insert(command);
                if after_current {
                    return Some(command);
                }
                after_current = Some(command) == current;
            }
            first
        }
        choose(self.owners(chord), current).or_else(|| {
            // A plain V move tool must not capture native Paste, including
            // image-only paste events that carry no semantic payload.
            if chord.key == Key::V && chord.primary {
                return None;
            }
            let bare = Chord::new(chord.key, false, false, false);
            choose(
                self.owners(bare)
                    .filter(|command| command.allows_modifier_fallback()),
                current,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_control_and_command_have_exact_owners_and_tab_hints() {
        let mut map = Keymap::default();
        let control = Chord::control(Key::L, true, false);
        let primary = Chord::new(Key::L, true, true, false);
        assert_eq!(
            map.resolve(Chord::control(Key::Tab, false, false), None),
            Some(Command::NextCanvas)
        );
        assert_eq!(map.hint(Command::NextCanvas), "Ctrl+Tab");
        assert_eq!(map.hint(Command::PreviousCanvas), "Ctrl+Shift+Tab");
        assert!(
            map.tooltip(Command::NextCanvas).contains("Ctrl+Tab · Next canvas")
        );
        assert!(
            map.tooltip(Command::AlwaysShowTabs)
                .contains("캔버스 탭 항상 표시 · Always show canvas tabs")
        );
        let physical_control = egui::Modifiers {
            ctrl: true,
            shift: true,
            command: !cfg!(target_os = "macos"),
            ..Default::default()
        };
        assert_eq!(Chord::from_event(Key::L, physical_control), control);
        if !cfg!(target_os = "macos") {
            assert_eq!(control, primary);
            return;
        }
        let command = egui::Modifiers {
            command: true,
            mac_cmd: true,
            shift: true,
            ..Default::default()
        };
        assert_eq!(Chord::from_event(Key::L, command), primary);
        assert_ne!(control, primary);
        assert_eq!(control.label(), "Ctrl+Shift+L");
        assert_eq!(primary.label(), "Cmd+Shift+L");
        assert_eq!(
            map.resolve(Chord::new(Key::Tab, true, false, false), None),
            None
        );
        assert!(!Chord::new(Key::Tab, true, false, false).validate());
        assert_eq!(
            map.resolve(Chord::control(Key::Tab, false, true), None),
            None
        );
        map.assign(Command::NewLayer, None, control, false).unwrap();
        map.assign(Command::Undo, None, primary, false).unwrap();
        let both = Chord::from_event(
            Key::L,
            egui::Modifiers { ctrl: true, ..command },
        );
        assert_ne!(both, control);
        assert_ne!(both, primary);
        map.assign(Command::Redo, None, both, false).unwrap();
        for (chord, expected) in [
            (control, Command::NewLayer),
            (primary, Command::Undo),
            (both, Command::Redo),
        ] {
            assert_eq!(map.resolve(chord, None), Some(expected));
            assert!(chord.validate());
        }
        let restored: Keymap = serde_json::from_str(
            &serde_json::to_string(&map.preferences()).unwrap(),
        )
        .unwrap();
        assert!(restored.validate());
        assert!(restored == map);
        let legacy: Chord = serde_json::from_str(
            r#"{"key":"S","primary":true,"shift":false,"alt":false}"#,
        )
        .unwrap();
        assert_eq!(legacy, Chord::new(Key::S, true, false, false));
        assert!(!Chord::new(Key::Q, true, false, false).validate());
        assert!(Chord::control(Key::Q, false, false).validate());
    }

    #[test]
    fn defaults_cache_and_serialization_stay_in_catalog_order() {
        let map = Keymap::default();
        assert!(map.validate());
        for (index, &command) in Command::ALL.iter().enumerate() {
            assert_eq!(map.commands().nth(index), Some(command));
            let keys = map
                .chords(command)
                .map(Chord::label)
                .collect::<Vec<_>>()
                .join(" / ");
            assert_eq!(map.hint(command), keys);
            assert!(
                map.tooltip(command)
                    .starts_with(crate::menus::menu_label(command))
            );
        }
        let json = serde_json::to_string(&map.preferences()).unwrap();
        assert!(!json.contains("hints"));
        let mut restored: Keymap = serde_json::from_str(&json).unwrap();
        assert!(restored.validate());
        restored.refresh();
        assert!(restored == map);
        assert_eq!(restored.hint(Command::Redo), map.hint(Command::Redo));
    }

    #[test]
    fn conflicts_are_atomic_and_replacement_removes_previous_owner() {
        let mut map = Keymap::default();
        let before = map.clone();
        let undo = Chord::new(Key::Z, true, false, false);
        let redo = Chord::new(Key::Y, true, false, false);
        assert_eq!(
            map.assign(Command::Undo, Some(undo), redo, false),
            Err(AssignmentError::Conflict)
        );
        assert!(map == before);
        map.assign(Command::Undo, Some(undo), redo, true).unwrap();
        assert_eq!(map.resolve(redo, None), Some(Command::Undo));
        assert_eq!(map.resolve(undo, None), None);
        assert_eq!(map.chords(Command::Redo).count(), 1);
        assert!(map.validate());
    }

    #[test]
    fn swap_preserves_alternate_keys_and_rejects_ambiguous_or_stale_owners() {
        use Command::*;
        let mut map = Keymap::default();
        let before = map.clone();
        let undo = Chord::new(Key::Z, true, false, false);
        let redo = Chord::new(Key::Y, true, false, false);
        let alternate = Chord::new(Key::Z, true, true, false);
        let shared = Chord::new(Key::M, false, false, false);
        for (cmd, a, b) in [
            (Undo, undo, shared),
            (ToolRectangleSelect, shared, undo),
            (Undo, redo, undo),
            (Undo, undo, undo),
            (Redo, redo, alternate),
            (Undo, undo, Chord::new(Key::Space, false, false, false)),
        ] {
            assert!(map.swap(cmd, a, b).is_err());
            assert!(map == before);
        }
        map.swap(Undo, undo, redo).unwrap();
        assert_eq!(map.resolve(undo, None), Some(Redo));
        assert_eq!(map.resolve(redo, None), Some(Undo));
        assert_eq!(map.resolve(alternate, None), Some(Redo));
        assert_eq!(map.hint(Undo), redo.label());
        assert!(map.validate());
        map.swap(Undo, redo, undo).unwrap();
        assert!(map == before);
        let p = Chord::new(Key::P, false, false, false);
        let b = Chord::new(Key::B, false, false, false);
        assert!(!map.conflicts(ToolInk, b));
        map.swap(ToolInk, p, b).unwrap();
        assert_eq!(map.resolve(p, None), Some(ToolPaint));
        assert_eq!(map.resolve(b, None), Some(ToolInk));
        assert!(map.validate());
    }

    #[test]
    fn shared_tools_cycle_without_restoring_removed_keys() {
        let mut map = Keymap::default();
        let pen = Chord::new(Key::P, false, false, false);
        let eraser = Chord::new(Key::E, false, false, false);
        map.assign(Command::ToolInk, Some(pen), eraser, false).unwrap();
        assert_eq!(map.resolve(eraser, None), Some(Command::ToolInk));
        assert_eq!(
            map.resolve(eraser, Some(Command::ToolInk)),
            Some(Command::ToolEraser)
        );
        assert_eq!(
            map.resolve(eraser, Some(Command::ToolEraser)),
            Some(Command::ToolInk)
        );
        assert_eq!(map.resolve(pen, None), None);
        let modified = Chord::new(Key::E, true, false, true);
        assert_eq!(
            map.resolve(modified, Some(Command::ToolInk)),
            Some(Command::ToolEraser)
        );
        map.remove(Command::ToolInk, eraser);
        map.remove(Command::ToolEraser, eraser);
        assert_eq!(map.resolve(modified, None), None);
    }

    #[test]
    fn limits_reserved_keys_and_invalid_serialized_maps_are_rejected() {
        let mut map = Keymap::default();
        for key in [Key::F5, Key::F6, Key::F7, Key::F8] {
            map.assign(
                Command::Notices,
                None,
                Chord::new(key, false, false, false),
                false,
            )
            .unwrap();
        }
        assert_eq!(
            map.assign(
                Command::Notices,
                None,
                Chord::new(Key::F9, false, false, false),
                false
            ),
            Err(AssignmentError::Limit)
        );
        for key in [Key::Space, Key::Escape, Key::Enter] {
            assert_eq!(
                map.assign(
                    Command::Undo,
                    None,
                    Chord::new(key, false, false, false),
                    false
                ),
                Err(AssignmentError::Reserved)
            );
        }
        let mut invalid = map.clone();
        invalid.bindings.push(invalid.bindings[0]);
        assert!(!invalid.validate());
        assert!(serde_json::from_str::<Keymap>(r#"{"bindings":[{"command":"undo","chord":{"key":"unknown","primary":false,"shift":false,"alt":false}}]}"#).is_err());
        assert_eq!(
            Chord::new(Key::Equals, true, true, false),
            Chord::new(Key::Plus, true, false, false)
        );
        let empty: Keymap = serde_json::from_str(r#"{"bindings":[]}"#).unwrap();
        assert!(empty.validate());
        assert_eq!(
            empty.resolve(Chord::new(Key::B, false, false, false), None),
            None
        );
    }
}
