//! Tool containers are independent of their input operation and brush tip.
use crate::{
    app::Parfait,
    brushes::{BrushGroup, Preset},
    document_session::SessionKey,
    widgets::{self, Icon},
};
use eframe::egui::{self, Color32, Rect, Vec2};
use serde::{Deserialize, Serialize};

mod color_readout;
pub(crate) mod eyedropper;
#[cfg(test)]
mod polyline_tests;
mod rail;
mod recent_colors;
pub(crate) use recent_colors::{ColorGrid, MixedSheet, Mixing, SwatchDialog};
mod selection_antialias;
#[cfg(test)]
mod selection_brush_tests;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ToolCategory {
    Operation,
    Move,
    Selection,
    AutoSelect,
    Picker,
    #[default]
    Pen,
    Pencil,
    Brush,
    Airbrush,
    Decoration,
    Eraser,
    Blend,
    Fill,
    Gradient,
    Figure,
    Text,
}
impl ToolCategory {
    pub const ALL: [Self; 16] = [
        Self::Operation,
        Self::Move,
        Self::Selection,
        Self::AutoSelect,
        Self::Picker,
        Self::Pen,
        Self::Pencil,
        Self::Brush,
        Self::Airbrush,
        Self::Decoration,
        Self::Eraser,
        Self::Blend,
        Self::Fill,
        Self::Gradient,
        Self::Figure,
        Self::Text,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Operation => "조작",
            Self::Move => "이동",
            Self::Selection => "선택 범위",
            Self::AutoSelect => "자동 선택",
            Self::Picker => "스포이드",
            Self::Pen => "펜",
            Self::Pencil => "연필",
            Self::Brush => "붓",
            Self::Airbrush => "에어브러시",
            Self::Decoration => "데코레이션",
            Self::Eraser => "지우개",
            Self::Blend => "색 혼합",
            Self::Fill => "채우기",
            Self::Gradient => "그라데이션",
            Self::Figure => "도형",
            Self::Text => "텍스트",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Operation => Icon::Move,
            Self::Move => Icon::Hand,
            Self::Selection => Icon::Select,
            Self::AutoSelect => Icon::Magic,
            Self::Picker => Icon::Picker,
            Self::Pen => Icon::Pen,
            Self::Pencil => Icon::Pencil,
            Self::Brush => Icon::Brush,
            Self::Airbrush => Icon::Airbrush,
            Self::Decoration => Icon::Material,
            Self::Eraser => Icon::Eraser,
            Self::Blend => Icon::Blend,
            Self::Fill => Icon::Fill,
            Self::Gradient => Icon::Gradient,
            Self::Figure => Icon::Shape,
            Self::Text => Icon::Text,
        }
    }
    pub fn from_brush(group: BrushGroup) -> Self {
        match group {
            BrushGroup::Ink => Self::Pen,
            BrushGroup::Sketch => Self::Pencil,
            BrushGroup::Paint => Self::Brush,
            BrushGroup::Airbrush => Self::Airbrush,
            BrushGroup::Eraser => Self::Eraser,
            BrushGroup::Blend => Self::Blend,
            BrushGroup::Materials => Self::Decoration,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ToolKind {
    Hand = 1,
    Picker = 2,
    Rotate = 3,
    ZoomIn = 4,
    ZoomOut = 5,
    Object = 6,
    MoveLayer = 7,
    RectangleSelect = 8,
    EllipseSelect = 9,
    Lasso = 10,
    AutoAll = 11,
    AutoLayer = 12,
    AutoReference = 13,
    FillAll = 14,
    FillLayer = 15,
    LinearGradient = 16,
    RadialGradient = 17,
    Line = 18,
    Rectangle = 19,
    Ellipse = 20,
    Text = 21,
    PickerLayer = 22,
    FillReference = 23,
    PolylineSelect = 24,
    SelectionPen = 25,
    SelectionEraser = 26,
}
impl ToolKind {
    pub(crate) fn command(self) -> crate::shortcuts::Command {
        use crate::shortcuts::Command;
        match self {
            Self::Hand => Command::ToolHand,
            Self::Picker => Command::ToolPicker,
            Self::Rotate => Command::ToolRotate,
            Self::ZoomIn => Command::ToolZoomIn,
            Self::ZoomOut => Command::ToolZoomOut,
            Self::Object => Command::ToolObject,
            Self::MoveLayer => Command::ToolMoveLayer,
            Self::RectangleSelect => Command::ToolRectangleSelect,
            Self::EllipseSelect => Command::ToolEllipseSelect,
            Self::Lasso => Command::ToolLasso,
            Self::PolylineSelect => Command::ToolPolylineSelect,
            Self::SelectionPen => Command::ToolSelectionPen,
            Self::SelectionEraser => Command::ToolSelectionEraser,
            Self::AutoAll => Command::ToolAutoAll,
            Self::AutoLayer => Command::ToolAutoLayer,
            Self::AutoReference => Command::ToolAutoReference,
            Self::PickerLayer => Command::ToolPickerLayer,
            Self::FillAll => Command::ToolFillAll,
            Self::FillLayer => Command::ToolFillLayer,
            Self::FillReference => Command::ToolFillReference,
            Self::LinearGradient => Command::ToolLinearGradient,
            Self::RadialGradient => Command::ToolRadialGradient,
            Self::Line => Command::ToolLine,
            Self::Rectangle => Command::ToolRectangle,
            Self::Ellipse => Command::ToolEllipse,
            Self::Text => Command::ToolText,
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Hand => Icon::Hand,
            Self::Picker | Self::PickerLayer => Icon::Picker,
            Self::Rotate => Icon::Rotate,
            Self::ZoomIn => Icon::ZoomIn,
            Self::ZoomOut => Icon::ZoomOut,
            Self::Object | Self::MoveLayer => Icon::Move,
            Self::RectangleSelect => Icon::Select,
            Self::EllipseSelect => Icon::SelectEllipse,
            Self::Lasso => Icon::SelectLasso,
            Self::PolylineSelect => Icon::SelectPolygon,
            Self::SelectionPen => Icon::SelectionPen,
            Self::SelectionEraser => Icon::SelectionEraser,
            Self::AutoAll | Self::AutoLayer | Self::AutoReference => {
                Icon::Magic
            }
            Self::FillAll | Self::FillLayer | Self::FillReference => Icon::Fill,
            Self::LinearGradient | Self::RadialGradient => Icon::Gradient,
            Self::Line => Icon::Line,
            Self::Rectangle => Icon::Rectangle,
            Self::Ellipse => Icon::Ellipse,
            Self::Text => Icon::Text,
        }
    }
    pub fn is_selection(self) -> bool {
        matches!(
            self,
            Self::RectangleSelect
                | Self::EllipseSelect
                | Self::Lasso
                | Self::PolylineSelect
                | Self::SelectionPen
                | Self::SelectionEraser
                | Self::AutoAll
                | Self::AutoLayer
                | Self::AutoReference
        )
    }
    pub fn is_geometric_selection(self) -> bool {
        matches!(
            self,
            Self::RectangleSelect
                | Self::EllipseSelect
                | Self::Lasso
                | Self::PolylineSelect
        )
    }
    pub(crate) fn has_size(self) -> bool {
        self.is_selection_brush()
            || matches!(
                self,
                Self::Line | Self::Rectangle | Self::Ellipse | Self::Text
            )
    }
    pub fn is_selection_brush(self) -> bool {
        matches!(self, Self::SelectionPen | Self::SelectionEraser)
    }
}
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AreaScalingMode {
    #[default]
    Round,
    Square,
}
impl AreaScalingMode {
    fn label(self) -> &'static str {
        match self {
            Self::Round => "둥글게",
            Self::Square => "사각형",
        }
    }
    pub(crate) fn shape(self) -> parfait_core::SelectionShape {
        match self {
            Self::Round => parfait_core::SelectionShape::Round,
            Self::Square => parfait_core::SelectionShape::Square,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NativeOptions {
    size: f32,
    opacity: f32,
    tolerance: f32,
    area_scaling: f32,
    area_scaling_mode: AreaScalingMode,
    gap_closing: f32,
    fill_narrow_areas: bool,
    contiguous: bool,
    anti_alias: bool,
    selection_antialias: parfait_core::SelectionAntialias,
    selection_mode: u8,
    shape_fill: bool,
    zoom_drag: bool,
    size_pressure: bool,
    selection_overlay: bool,
}
impl NativeOptions {
    fn for_tool(kind: ToolKind) -> Self {
        let mut options = Self::default();
        if kind == ToolKind::Text {
            options.size = 32.;
        } else if kind.is_selection_brush() {
            options.size = 20.;
            options.selection_mode = 1;
        }
        options
    }
}
impl Default for NativeOptions {
    fn default() -> Self {
        Self {
            size: 4.,
            opacity: 1.,
            tolerance: 10.,
            area_scaling: 0.,
            area_scaling_mode: AreaScalingMode::Round,
            gap_closing: 0.,
            fill_narrow_areas: true,
            contiguous: true,
            anti_alias: false,
            selection_antialias: parfait_core::SelectionAntialias::None,
            selection_mode: 0,
            shape_fill: false,
            zoom_drag: true,
            size_pressure: false,
            selection_overlay: true,
        }
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SubTool {
    pub id: u64,
    pub name: String,
    pub kind: ToolKind,
    pub category: ToolCategory,
    #[serde(default)]
    pub options: NativeOptions,
    #[serde(default)]
    sample_size: eyedropper::SampleSize,
    #[serde(default)]
    sampler: eyedropper::Reference,
    #[serde(default)]
    hide_sample_ring: bool,
}
#[derive(Clone, PartialEq)]
pub struct ToolDrag {
    pub owner: SessionKey,
    pub revision: u64,
    pub kind: ToolKind,
    pub start: Vec2,
    pub end: Vec2,
    pub points: Vec<[f32; 2]>,
    pub mode: parfait_core::SelectionMode,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolSettings {
    pub category: ToolCategory,
    pub subtools: Vec<SubTool>,
    pub assignments: Vec<(String, ToolCategory)>,
    pub remembered: Vec<(ToolCategory, String)>,
    pub active_id: Option<u64>,
    pub size: f32,
    pub opacity: f32,
    pub tolerance: f32,
    pub area_scaling: f32,
    pub area_scaling_mode: AreaScalingMode,
    pub gap_closing: f32,
    pub fill_narrow_areas: bool,
    pub contiguous: bool,
    pub anti_alias: bool,
    pub selection_antialias: parfait_core::SelectionAntialias,
    pub zoom_drag: bool,
    pub size_pressure: bool,
    pub selection_overlay: bool,
    pub selection_mode: u8,
    pub shape_fill: bool,
    pub primary: [u8; 3],
    pub secondary: [u8; 3],
    pub color_slot: u8,
    pub color_readout_rgb: bool,
    pub(crate) slider_model: crate::color_settings::Model,
    pub(crate) recent_colors: recent_colors::Swatches,
    #[serde(deserialize_with = "recent_colors::read_sets")]
    pinned_colors: recent_colors::ColorSets,
    #[serde(default)]
    pub front_color: u8,
    #[serde(skip)]
    pub drag: Option<ToolDrag>,
}
impl Default for ToolSettings {
    fn default() -> Self {
        use ToolCategory as C;
        use ToolKind as K;
        let definitions = [
            ("오브젝트", K::Object, C::Operation),
            ("레이어 이동", K::MoveLayer, C::Operation),
            ("손바닥", K::Hand, C::Move),
            ("회전", K::Rotate, C::Move),
            ("줌 인", K::ZoomIn, C::Move),
            ("줌 아웃", K::ZoomOut, C::Move),
            ("직사각형 선택", K::RectangleSelect, C::Selection),
            ("타원 선택", K::EllipseSelect, C::Selection),
            ("올가미", K::Lasso, C::Selection),
            ("다른 레이어 참조 선택", K::AutoAll, C::AutoSelect),
            ("편집 레이어만 참조 선택", K::AutoLayer, C::AutoSelect),
            ("참조 레이어용 선택", K::AutoReference, C::AutoSelect),
            ("표시 색 취득", K::Picker, C::Picker),
            ("편집 레이어에서 취득", K::PickerLayer, C::Picker),
            ("다른 레이어 참조", K::FillAll, C::Fill),
            ("편집 레이어만 참조", K::FillLayer, C::Fill),
            ("참조 레이어 채우기", K::FillReference, C::Fill),
            ("선형 그라데이션", K::LinearGradient, C::Gradient),
            ("원형 그라데이션", K::RadialGradient, C::Gradient),
            ("직선", K::Line, C::Figure),
            ("직사각형", K::Rectangle, C::Figure),
            ("타원", K::Ellipse, C::Figure),
            ("텍스트", K::Text, C::Text),
            ("꺾은선 선택", K::PolylineSelect, C::Selection),
            ("선택 펜", K::SelectionPen, C::Selection),
            ("선택 지우개", K::SelectionEraser, C::Selection),
        ];
        Self {
            category: C::Pen,
            subtools: definitions
                .into_iter()
                .enumerate()
                .map(|(i, (name, kind, category))| SubTool {
                    id: i as u64 + 1,
                    name: name.into(),
                    kind,
                    category,
                    sample_size: Default::default(),
                    sampler: Default::default(),
                    hide_sample_ring: false,
                    options: NativeOptions::for_tool(kind),
                })
                .collect(),
            assignments: vec![],
            remembered: vec![],
            active_id: None,
            size: 4.,
            opacity: 1.,
            tolerance: 10.,
            area_scaling: 0.,
            area_scaling_mode: AreaScalingMode::Round,
            gap_closing: 0.,
            fill_narrow_areas: true,
            contiguous: true,
            anti_alias: false,
            selection_antialias: parfait_core::SelectionAntialias::None,
            zoom_drag: true,
            size_pressure: false,
            selection_overlay: true,
            selection_mode: 0,
            shape_fill: false,
            primary: [46, 43, 54],
            secondary: [255; 3],
            color_slot: 0,
            color_readout_rgb: false,
            slider_model: Default::default(),
            recent_colors: Default::default(),
            pinned_colors: Default::default(),
            front_color: 0,
            drag: None,
        }
    }
}
// Runtime gestures do not participate in preference comparisons.

impl ToolSettings {
    pub(crate) fn native_options(&self) -> NativeOptions {
        NativeOptions {
            size: self.size,
            opacity: self.opacity,
            tolerance: self.tolerance,
            area_scaling: self.area_scaling,
            area_scaling_mode: self.area_scaling_mode,
            gap_closing: self.gap_closing,
            fill_narrow_areas: self.fill_narrow_areas,
            contiguous: self.contiguous,
            anti_alias: self.anti_alias,
            selection_antialias: self.selection_antialias,
            selection_mode: self.selection_mode,
            shape_fill: self.shape_fill,
            zoom_drag: self.zoom_drag,
            size_pressure: self.size_pressure,
            selection_overlay: self.selection_overlay,
        }
    }
    pub(crate) fn apply_native_options(&mut self, options: NativeOptions) {
        self.size = options.size;
        self.opacity = options.opacity;
        self.tolerance = options.tolerance;
        self.area_scaling = options.area_scaling;
        self.area_scaling_mode = options.area_scaling_mode;
        self.gap_closing = options.gap_closing;
        self.fill_narrow_areas = options.fill_narrow_areas;
        self.contiguous = options.contiguous;
        self.anti_alias = options.anti_alias;
        self.selection_antialias = options.selection_antialias;
        self.selection_mode = options.selection_mode;
        self.shape_fill = options.shape_fill;
        self.zoom_drag = options.zoom_drag;
        self.size_pressure = options.size_pressure;
        self.selection_overlay = options.selection_overlay;
    }

    pub(crate) fn upgrade_selection_brushes(&mut self) {
        for mut tool in Self::default()
            .subtools
            .into_iter()
            .filter(|t| t.kind.is_selection_brush())
        {
            if self.subtools.len() >= 128
                || self.subtools.iter().any(|t| t.kind == tool.kind)
            {
                continue;
            }
            tool.id = (1..=129)
                .find(|id| !self.subtools.iter().any(|t| t.id == *id))
                .unwrap();
            self.subtools.push(tool);
        }
    }
    pub(crate) fn upgrade_polyline(&mut self) {
        if self.subtools.len() >= 128
            || self.subtools.iter().any(|t| t.kind == ToolKind::PolylineSelect)
        {
            return;
        }
        let mut tool = Self::default()
            .subtools
            .into_iter()
            .find(|t| t.kind == ToolKind::PolylineSelect)
            .unwrap();
        tool.id = (1..=129)
            .find(|id| !self.subtools.iter().any(|t| t.id == *id))
            .unwrap();
        self.subtools.push(tool);
    }
    pub fn validate(&self) -> bool {
        self.subtools.len() <= 128
            && self.assignments.len() <= 64
            && self.remembered.len() <= 16
            && self.size.is_finite()
            && (1. ..=512.).contains(&self.size)
            && self.opacity.is_finite()
            && (0. ..=1.).contains(&self.opacity)
            && self.tolerance.is_finite()
            && (0. ..=100.).contains(&self.tolerance)
            && self.area_scaling.is_finite()
            && (-64. ..=64.).contains(&self.area_scaling)
            && self.gap_closing.is_finite()
            && (0. ..=16.).contains(&self.gap_closing)
            && self
                .active_id
                .is_none_or(|id| self.subtools.iter().any(|t| t.id == id))
            && self.color_slot <= 2
            && self.recent_colors.valid()
            && self.pinned_colors.valid()
            && self.front_color <= 1
            && self.selection_mode <= 3
            && self.subtools.iter().enumerate().all(|(i, t)| {
                t.id > 0
                    && t.id <= 1_000_000_000
                    && !t.name.trim().is_empty()
                    && t.name.len() <= 128
                    && t.options.size.is_finite()
                    && (1. ..=512.).contains(&t.options.size)
                    && t.options.opacity.is_finite()
                    && (0. ..=1.).contains(&t.options.opacity)
                    && t.options.tolerance.is_finite()
                    && (0. ..=100.).contains(&t.options.tolerance)
                    && t.options.area_scaling.is_finite()
                    && (-64. ..=64.).contains(&t.options.area_scaling)
                    && t.options.gap_closing.is_finite()
                    && (0. ..=16.).contains(&t.options.gap_closing)
                    && t.options.selection_mode <= 3
                    && !self.subtools[..i].iter().any(|p| p.id == t.id)
            })
            && self.assignments.iter().all(|(s, _)| s.len() <= 128)
            && self
                .remembered
                .iter()
                .all(|(s, n)| ToolCategory::ALL.contains(s) && n.len() <= 128)
    }
    pub fn preset_category(&self, preset: &Preset) -> ToolCategory {
        self.assignments
            .iter()
            .find(|(name, _)| *name == preset.name)
            .map_or_else(
                || ToolCategory::from_brush(BrushGroup::of(&preset.brush)),
                |(_, c)| *c,
            )
    }
    pub fn assign(&mut self, name: String, category: ToolCategory) {
        if let Some(entry) =
            self.assignments.iter_mut().find(|(n, _)| *n == name)
        {
            entry.1 = category;
        } else if self.assignments.len() < 64 {
            self.assignments.push((name, category));
        }
    }
}
impl Parfait {
    // Native commands target an operation even after renaming or moving
    // its subtool. Prefer the active or last-used duplicate within a group.
    pub(crate) fn native_tool_target(
        &self,
        kind: ToolKind,
    ) -> Option<(ToolCategory, u64)> {
        self.tools
            .subtools
            .iter()
            .filter(|t| t.kind == kind)
            .min_by_key(|t| {
                (
                    Some(t.id) != self.tools.active_id,
                    t.category != self.tools.category,
                    !self
                        .tools
                        .remembered
                        .iter()
                        .any(|(c, name)| *c == t.category && name == &t.name),
                )
            })
            .map(|t| (t.category, t.id))
    }

    pub(crate) fn active_tool(&self) -> Option<ToolKind> {
        if self.navigation_tool == 0 {
            return None;
        }
        self.tools
            .subtools
            .iter()
            .find(|t| {
                t.id == self.tools.active_id.unwrap_or(0)
                    && t.kind as u8 == self.navigation_tool
            })
            .map(|t| t.kind)
            .or_else(|| {
                use ToolKind::*;
                Some(match self.navigation_tool {
                    1 => Hand,
                    2 => Picker,
                    3 => Rotate,
                    4 => ZoomIn,
                    5 => ZoomOut,
                    6 => Object,
                    7 => MoveLayer,
                    8 => RectangleSelect,
                    9 => EllipseSelect,
                    10 => Lasso,
                    11 => AutoAll,
                    12 => AutoLayer,
                    13 => AutoReference,
                    14 => FillAll,
                    15 => FillLayer,
                    16 => LinearGradient,
                    17 => RadialGradient,
                    18 => Line,
                    19 => Rectangle,
                    20 => Ellipse,
                    21 => Text,
                    22 => PickerLayer,
                    23 => FillReference,
                    24 => PolylineSelect,
                    25 => SelectionPen,
                    26 => SelectionEraser,
                    _ => return None,
                })
            })
    }
    pub(crate) fn remember_native_options(&mut self) {
        if self.navigation_tool == 0 {
            return;
        }
        let options = self.tools.native_options();
        if let Some(t) = self
            .tools
            .subtools
            .iter_mut()
            .find(|t| Some(t.id) == self.tools.active_id)
        {
            t.options = options;
        }
    }
    pub(crate) fn choose_subtool(&mut self, id: u64) {
        self.spring_tool = None;
        self.remember_native_options();
        if let Some(tool) =
            self.tools.subtools.iter().find(|t| t.id == id).cloned()
        {
            self.finish_stroke();
            self.tools.drag = None;
            self.tools.apply_native_options(tool.options);
            self.navigation_tool = tool.kind as u8;
            self.tools.active_id = Some(id);
            self.remember_tool(tool.name);
        }
    }
    pub(crate) fn remember_tool(&mut self, name: String) {
        if let Some(entry) = self
            .tools
            .remembered
            .iter_mut()
            .find(|(c, _)| *c == self.tools.category)
        {
            entry.1 = name;
        } else {
            self.tools.remembered.push((self.tools.category, name));
        }
    }
    pub(crate) fn choose_tool_category(&mut self, category: ToolCategory) {
        self.spring_tool = None;
        self.finish_stroke();
        self.tools.drag = None;
        self.tools.category = category;
        let name = self
            .tools
            .remembered
            .iter()
            .find(|(c, _)| *c == category)
            .map(|(_, n)| n.clone());
        if let Some(i) = self.presets.iter().position(|p| {
            self.tools.preset_category(p) == category
                && name.as_ref() == Some(&p.name)
        }) {
            self.select_preset(i);
            return;
        }
        if let Some(id) = self
            .tools
            .subtools
            .iter()
            .find(|t| t.category == category && name.as_ref() == Some(&t.name))
            .map(|t| t.id)
        {
            self.choose_subtool(id);
            return;
        }
        if let Some(id) = self
            .tools
            .subtools
            .iter()
            .find(|t| t.category == category)
            .map(|t| t.id)
        {
            self.choose_subtool(id);
        } else if let Some(i) = self
            .presets
            .iter()
            .position(|p| self.tools.preset_category(p) == category)
        {
            self.select_preset(i);
        }
    }
    pub(crate) fn native_property_actions(&mut self, ui: &mut egui::Ui) {
        use crate::shortcuts::Command;
        use ToolKind as K;
        let Some(kind) = self.active_tool() else {
            return;
        };
        match kind {
            K::Object | K::MoveLayer => return,
            K::Hand => {
                for command in [
                    Command::FitCanvas,
                    Command::ActualSize,
                    Command::ResetRotation,
                    Command::FlipHorizontal,
                ] {
                    if ui.available_width() >= 24. {
                        self.view_button(ui, command, 24., false);
                    }
                }
                return;
            }
            K::Picker | K::PickerLayer => {
                self.eyedropper_reset(ui, kind);
                return;
            }
            K::Rotate => {
                self.view_button(ui, Command::ResetRotation, 24., false);
                return;
            }
            _ => {}
        }
        let defaults = NativeOptions::for_tool(kind);
        ui.add_enabled_ui(self.tools.native_options() != defaults, |ui| {
            if widgets::flat_icon(
                ui,
                Icon::Undo,
                false,
                "보조 도구 설정 초기화",
                24.,
            )
            .clicked()
            {
                self.tools.apply_native_options(defaults);
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
    pub(crate) fn tool_properties(&mut self, ui: &mut egui::Ui) {
        use ToolKind as K;
        let Some(kind) = self.active_tool() else {
            return;
        };
        let name = self
            .tools
            .subtools
            .iter()
            .find(|t| Some(t.id) == self.tools.active_id && t.kind == kind)
            .map_or_else(
                || self.keymap.label(kind.command()),
                |t| t.name.as_str(),
            );
        crate::brush_details::palette::heading(
            ui,
            kind.icon(),
            name,
            &format!("{}\n{}", name, self.keymap.tooltip(kind.command())),
            false,
        );
        ui.separator();
        match kind {
            K::Hand | K::Object | K::MoveLayer => {
                ui.add_space(4.);
                ui.weak(match kind {
                    K::Hand => "드래그하여 캔버스 보기 이동",
                    K::Object => {
                        "누른 위치의 레이어를 선택하고 드래그하여 이동"
                    }
                    _ => "드래그하여 현재 레이어 이동",
                });
            }
            K::Rotate => {
                let view = &mut self.documents.active_session.view;
                let original = view.angle_degrees();
                let mut degrees = original;
                tool_parameter_row(
                    ui,
                    "회전각",
                    &mut degrees,
                    -180. ..=180.,
                    1,
                    "°",
                );
                if degrees != original {
                    view.rotate_to(degrees.to_radians());
                }
            }
            K::ZoomIn | K::ZoomOut => {
                ui.checkbox(&mut self.tools.zoom_drag, "드래그로 확대/축소");
            }
            K::Picker | K::PickerLayer => self.eyedropper_controls(ui, kind),
            K::Text => {
                tool_parameter_row(
                    ui,
                    "글자 크기",
                    &mut self.tools.size,
                    1. ..=512.,
                    1,
                    "px",
                );
            }
            _ => {
                if kind.is_selection() && kind != K::SelectionEraser {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("작성 방법");
                        for (i, (icon, label)) in [
                            (Icon::SelectionNew, "새 선택"),
                            (Icon::SelectionAdd, "선택 추가 (Shift)"),
                            (Icon::SelectionSubtract, "선택 빼기"),
                            (Icon::SelectionIntersect, "선택 교차 (Shift+Alt)"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            if widgets::flat_icon(
                                ui,
                                icon,
                                self.tools.selection_mode == i as u8,
                                label,
                                23.,
                            )
                            .clicked()
                            {
                                self.tools.selection_mode = i as u8;
                            }
                        }
                    });
                }
                if kind == K::PolylineSelect {
                    ui.label(egui::RichText::new("클릭: 점 추가 · 시작점/두 번 클릭 또는 Enter: 확정 · Delete/Backspace: 마지막 점 삭제 · Esc: 취소").small());
                }
                if kind.is_geometric_selection() || kind.is_selection_brush() {
                    selection_antialias::controls(
                        ui,
                        &mut self.tools.selection_antialias,
                    );
                }
                if kind.is_selection_brush() {
                    tool_parameter_row(
                        ui,
                        "브러시 크기",
                        &mut self.tools.size,
                        1. ..=512.,
                        1,
                        "px",
                    );
                    ui.checkbox(
                        &mut self.tools.size_pressure,
                        "크기에 필압 적용",
                    );
                    let mut opacity = self.tools.opacity * 100.;
                    tool_parameter_row(
                        ui,
                        "선택 농도",
                        &mut opacity,
                        0. ..=100.,
                        1,
                        "%",
                    );
                    self.tools.opacity = opacity / 100.;
                    if ui.checkbox(&mut self.tools.selection_overlay, "선택 범위 색상 표시")
                        .on_hover_text("선택 범위를 파란색으로 표시합니다. 희미한 선택도 확인할 수 있게 표시하며 그림과 실제 선택 농도는 바꾸지 않습니다.").changed() {
                        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                    }
                    ui.label(
                        egui::RichText::new(if kind == K::SelectionEraser {
                            "드래그: 선택 범위 지우기 · Esc: 이번 획 취소"
                        } else {
                            "드래그: 선택 범위 칠하기 · Esc: 이번 획 취소"
                        })
                        .small(),
                    );
                }
                if matches!(
                    kind,
                    K::AutoAll
                        | K::AutoLayer
                        | K::AutoReference
                        | K::FillAll
                        | K::FillLayer
                        | K::FillReference
                ) {
                    tool_parameter_row(
                        ui,
                        "색의 오차",
                        &mut self.tools.tolerance,
                        0. ..=100.,
                        1,
                        "",
                    );
                    ui.checkbox(&mut self.tools.contiguous, "인접 픽셀 선택");
                    ui.checkbox(&mut self.tools.anti_alias, "안티에일리어싱")
                        .on_hover_text("선택·채우기 경계의 계단 모서리를 부드럽게 합니다. 가로·세로의 곧은 경계는 유지합니다. 픽셀 단위 경계를 원하면 끄세요.");
                    ui.add_enabled_ui(self.tools.contiguous, |ui| {
                        tool_parameter_row(ui, "틈 닫기", &mut self.tools.gap_closing, 0. ..=16., 0, " px")
                            .on_hover_text("좁은 통로를 막는 반경입니다. 0은 끔입니다. 인접 픽셀 선택에만 적용하며, 선을 직접 고치지 않고 선택·채우기 경계를 계산합니다.");
                        ui.add_enabled_ui(self.tools.gap_closing > 0., |ui| {
                            ui.checkbox(&mut self.tools.fill_narrow_areas, "좁은 영역 채우기")
                                .on_hover_text("선 안쪽의 모서리와 가느다란 가지까지 채웁니다. 해석이 모호한 열린 통로에서는 틈 닫기 반경을 줄이거나 영역 안쪽을 눌러 주세요.");
                        });
                    });
                    tool_parameter_row(
                        ui, "영역 확대/축소", &mut self.tools.area_scaling,
                        -64. ..=64., 0, " px",
                    ).on_hover_text("양수는 경계를 넓히고 음수는 줄입니다. 0은 원래 영역을 사용합니다. 기존 선택과 합치거나 선택 안을 채우기 전에 적용합니다.");
                    ui.add_enabled_ui(self.tools.area_scaling != 0., |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.set_min_height(23.);
                            ui.label("확대 방식");
                            for mode in [AreaScalingMode::Round, AreaScalingMode::Square] {
                                ui.selectable_value(&mut self.tools.area_scaling_mode, mode, mode.label())
                                    .on_hover_text("확대·축소할 경계의 모서리 모양입니다. 둥글게는 원형 반경, 사각형은 가로·세로 반경을 사용합니다.");
                            }
                        });
                    });
                }
                if !kind.is_selection() {
                    let mut opacity = self.tools.opacity * 100.;
                    tool_parameter_row(
                        ui,
                        "불투명도",
                        &mut opacity,
                        0. ..=100.,
                        1,
                        "%",
                    );
                    self.tools.opacity = opacity / 100.;
                }
                if matches!(kind, K::Line | K::Rectangle | K::Ellipse) {
                    tool_parameter_row(
                        ui,
                        "선 두께",
                        &mut self.tools.size,
                        1. ..=512.,
                        1,
                        "px",
                    );
                    if kind != K::Line {
                        ui.checkbox(&mut self.tools.shape_fill, "내부 채우기");
                    }
                }
            }
        }
    }
    pub(crate) fn select_ink_slot(&mut self, slot: u8, ctx: &egui::Context) {
        // Capture the live brush even when the color palettes are hidden.
        let (colors, front) = self.drawing_inks();
        [self.tools.primary, self.tools.secondary] = colors;
        self.tools.color_slot = slot;
        self.tools.front_color = if slot == 2 { front as u8 } else { slot };
        self.brush.color = colors[usize::from(self.tools.front_color)];
        ctx.request_repaint();
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    pub(crate) fn color_slots(&mut self, ui: &mut egui::Ui, vertical: bool) {
        use crate::shortcuts::Command;
        let (inks, front) = self.drawing_inks();
        [self.tools.primary, self.tools.secondary] = inks;
        self.tools.front_color = front as u8;
        let compact = vertical || ui.available_width() < 320.;
        let square = if vertical { 20. } else { 25. };
        let offset = if vertical { 8. } else { 12. };
        let size = if compact {
            egui::vec2(square + offset, square + offset + 15.)
        } else {
            egui::vec2(112., 24.)
        };
        let (bounds, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let rects = if compact {
            [
                Rect::from_min_size(bounds.min, egui::vec2(square, square)),
                Rect::from_min_size(
                    bounds.min + egui::vec2(offset, offset),
                    egui::vec2(square, square),
                ),
                Rect::from_min_size(
                    bounds.min + egui::vec2(0., square + offset + 5.),
                    egui::vec2(size.x, 10.),
                ),
            ]
        } else {
            std::array::from_fn(|i| {
                Rect::from_min_size(
                    bounds.min + egui::vec2(i as f32 * 38., 0.),
                    egui::vec2(36., 24.),
                )
            })
        };
        let front = self.tools.front_color;
        let labels = [
            "메인 컬러 (색상 1) · Main color",
            "서브 컬러 (색상 2) · Sub color",
            "투명색 · Transparent",
        ];
        let radius = if crate::theme::classic_defaults(ui) { 1. } else { 4. };
        let mut edit_slot = None;
        // Register the exposed part of the rear swatch only. Overlapping ink
        // buttons never both receive the same click, even in a batched frame.
        for slot in [1 - front, front, 2] {
            let r = rects[slot as usize];
            let rear = compact && slot == 1 - front;
            let targets = if rear {
                let f = rects[front as usize];
                if slot == 1 {
                    [
                        Rect::from_min_max(
                            egui::pos2(f.right(), r.top()),
                            r.max,
                        ),
                        Rect::from_min_max(
                            egui::pos2(r.left(), f.bottom()),
                            egui::pos2(f.right(), r.bottom()),
                        ),
                    ]
                } else {
                    [
                        Rect::from_min_max(
                            r.min,
                            egui::pos2(r.right(), f.top()),
                        ),
                        Rect::from_min_max(
                            egui::pos2(r.left(), f.top()),
                            egui::pos2(f.left(), r.bottom()),
                        ),
                    ]
                }
            } else {
                [r, Rect::NOTHING]
            };
            let mut clicked = false;
            let mut hovered = false;
            let mut focused = false;
            for (part, target) in targets.into_iter().enumerate() {
                if !target.is_positive() {
                    continue;
                }
                // The thin strip has a larger pen target without covering the
                // overlapping colors. Give the two rear pieces one tab stop.
                let target = if compact && slot == 2 {
                    target.expand2(egui::vec2(0., 3.)).intersect(ui.clip_rect())
                } else {
                    target
                };
                let response = ui.interact(
                    target,
                    ui.id().with(("ink", slot, part)),
                    if part == 0 {
                        egui::Sense::click()
                    } else {
                        egui::Sense::CLICK
                    },
                );
                hovered |= response.hovered();
                focused |= response.has_focus();
                if part == 0 {
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::SelectableLabel,
                            ui.is_enabled(),
                            self.tools.color_slot == slot,
                            labels[slot as usize],
                        )
                    });
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("color_swatch", slot, part)),
                        response.rect,
                    )
                });
                clicked |= response.clicked();
                if slot < 2 && response.double_clicked() {
                    edit_slot = Some(slot);
                }
                let response = response.on_hover_ui(|ui| {
                    ui.strong(labels[slot as usize]);
                    if slot < 2 {
                        ui.label(color_readout::hex_text(inks[slot as usize]));
                        ui.label("두 번 클릭하여 색상 값 입력 · Double-click to edit");
                    }
                    let command = if slot == 2 {
                        Command::ToggleTransparentInk
                    } else {
                        Command::SwitchInk
                    };
                    ui.weak(self.keymap.tooltip(command));
                });
                response.context_menu(|ui| {
                    if slot < 2
                        && ui.button("색상 값 입력… · Edit color").clicked()
                    {
                        edit_slot = Some(slot);
                        ui.close();
                    }
                    self.command_menu_item(ui, Command::SwitchInk);
                    self.command_toggle(
                        ui,
                        Command::ToggleTransparentInk,
                        self.tools.color_slot == 2,
                    );
                });
            }
            ui.painter().rect_filled(
                r,
                radius,
                crate::theme::tone(ui, 58, ui.visuals().extreme_bg_color),
            );
            if slot == 2 {
                for y in 0..(r.height() / 5.).ceil() as usize {
                    for x in 0..(r.width() / 5.).ceil() as usize {
                        let cell = Rect::from_min_size(
                            r.min + egui::vec2(x as f32 * 5., y as f32 * 5.),
                            egui::vec2(5., 5.),
                        )
                        .intersect(r.shrink(2.));
                        if cell.is_positive() {
                            ui.painter().rect_filled(
                                cell,
                                0.,
                                Color32::from_gray(if (x + y) % 2 == 0 {
                                    220
                                } else {
                                    140
                                }),
                            );
                        }
                    }
                }
            } else {
                let [red, green, blue] = inks[slot as usize];
                ui.painter().rect_filled(
                    r.shrink(2.5),
                    (radius - 2.).max(0.),
                    Color32::from_rgb(red, green, blue),
                );
            }
            let active = self.tools.color_slot == slot;
            let edge = if focused {
                ui.visuals().strong_text_color()
            } else if active {
                ui.visuals().selection.stroke.color
            } else if hovered {
                ui.visuals().text_color()
            } else {
                ui.visuals().weak_text_color().gamma_multiply(0.65)
            };
            ui.painter().rect_stroke(
                r.shrink(0.5),
                radius,
                egui::Stroke::new(
                    if active || focused { 2. } else { 1. },
                    edge,
                ),
                egui::StrokeKind::Inside,
            );
            if clicked
                && self.command_disabled_reason(Command::SwitchInk).is_none()
            {
                self.select_ink_slot(slot, ui.ctx());
            }
        }
        let mut readout_left = bounds.right() + 8.;
        if !vertical {
            let top = if compact { bounds.top() + 2. } else { bounds.top() };
            // In a wide row keep two recent swatches and the pin action.
            // A wider host can also show the one-click HEX chip.
            let reserve = if compact {
                0.
            } else if ui.max_rect().right() - readout_left >= 266. {
                174.
            } else {
                108.
            };
            let right = ui.max_rect().right() - reserve;
            let area = Rect::from_min_max(
                egui::pos2(readout_left, top),
                egui::pos2(right, top + 24.),
            );
            self.recent_colors_ui(ui, area);
            if !compact {
                readout_left = right + 4.;
            }
        }
        if !vertical
            && color_readout::show(
                ui,
                Rect::from_min_max(
                    egui::pos2(readout_left, bounds.bottom() - 20.),
                    egui::pos2(ui.max_rect().right(), bounds.bottom()),
                ),
                self.brush.color,
                self.live_hsv(),
                &mut self.tools.color_readout_rgb,
                self.tools.color_slot < 2,
            )
        {
            edit_slot = Some(self.tools.color_slot);
        }
        if let Some(slot) = edit_slot
            && self.command_disabled_reason(Command::SwitchInk).is_none()
        {
            self.open_color_settings(slot, ui.ctx());
        }
    }

    pub(crate) fn nonbrush_rows(&mut self, ui: &mut egui::Ui) {
        let height =
            self.preview_options().subtool_density.subtool_height(ui, false);
        let ids: Vec<_> = self
            .tools
            .subtools
            .iter()
            .filter(|t| t.category == self.tools.category)
            .map(|t| t.id)
            .collect();
        for id in ids {
            let t = self
                .tools
                .subtools
                .iter()
                .find(|t| t.id == id)
                .unwrap()
                .clone();
            ui.push_id(("subtool", id), |ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), height),
                    egui::Sense::hover(),
                );
                let response = widgets::brush_row(
                    ui,
                    rect,
                    &t.name,
                    self.navigation_tool == t.kind as u8
                        && self.tools.active_id == Some(id),
                    t.kind.icon(),
                    crate::settings::BrushSamples::Name,
                    None,
                );
                if response.clicked() {
                    self.choose_subtool(id);
                }
                let command = t.kind.command();
                response.on_hover_text(self.command_tooltip(command).as_ref()).context_menu(|ui| {
                    if let Some(tool) =
                        self.tools.subtools.iter_mut().find(|s| s.id == id)
                    {
                        ui.add(
                            egui::TextEdit::singleline(&mut tool.name)
                                .char_limit(40),
                        );
                    }
                    if ui.button("도구 단축키 설정…").on_hover_text("같은 종류의 보조 도구가 공유하는 단축키를 편집합니다.").clicked() {
                        self.open_tool_shortcut(command);
                        ui.close();
                    }
                    ui.menu_button("다른 분류로 이동", |ui| {
                        for c in ToolCategory::ALL {
                            if ui.button(c.label()).clicked() {
                                self.tools
                                    .subtools
                                    .iter_mut()
                                    .find(|s| s.id == id)
                                    .unwrap()
                                    .category = c;
                                ui.close();
                            }
                        }
                    });
                    if ui.button("보조 도구 복제").clicked()
                        && self.tools.subtools.len() < 128
                    {
                        let mut t = t.clone();
                        t.id = self
                            .tools
                            .subtools
                            .iter()
                            .map(|t| t.id)
                            .max()
                            .unwrap_or(0)
                            + 1;
                        t.name.push_str(" 복사");
                        self.tools.subtools.push(t);
                        ui.close();
                    }
                    if ui.button("보조 도구 삭제").clicked() {
                        self.tools.subtools.retain(|s| s.id != id);
                        if self.tools.active_id == Some(id) {
                            self.tools.active_id = None;
                            self.navigation_tool = 0;
                            self.choose_tool_category(self.tools.category);
                        }
                        ui.close();
                    }
                });
            });
        }
    }
    pub(crate) fn subtool_add_menu(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
    ) -> egui::Response {
        let glyph = egui::RichText::new(Icon::Plus.glyph()).font(
            egui::FontId::new(13., egui::FontFamily::Name("icons".into())),
        );
        let menu = egui::containers::menu::MenuButton::from_button(
            egui::Button::new((glyph, label)).min_size(egui::vec2(25., 25.)),
        );
        let (response, _) = menu.ui(ui, |ui| {
            ui.set_max_height(360.);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.strong("브러시 / 소재");
                for i in 0..self.presets.len() {
                    let name = self.presets[i].name.clone();
                    if ui
                        .button(crate::brushes::brush_label(&name).as_ref())
                        .clicked()
                    {
                        self.tools.assign(name, self.tools.category);
                        self.select_preset(i);
                        ui.close();
                    }
                }
                ui.separator();
                ui.strong("기본 보조 도구");
                for mut t in ToolSettings::default().subtools {
                    if ui.button(&t.name).clicked()
                        && self.tools.subtools.len() < 128
                    {
                        t.id = self
                            .tools
                            .subtools
                            .iter()
                            .map(|t| t.id)
                            .max()
                            .unwrap_or(0)
                            + 1;
                        t.category = self.tools.category;
                        let id = t.id;
                        self.tools.subtools.push(t);
                        self.choose_subtool(id);
                        ui.close();
                    }
                }
            });
        });
        let hint = "이 분류에 보조 도구 추가 · Add sub tool";
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                response.enabled(),
                hint,
            )
        });
        response.on_hover_text(hint)
    }
}
fn tool_parameter_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    decimals: usize,
    unit: &str,
) -> egui::Response {
    ui.push_id(label, |ui| {
        crate::brush_widgets::parameter(
            ui,
            value,
            crate::brush_widgets::Parameter {
                label,
                range,
                decimals,
                unit,
                logarithmic: false,
                dynamics: None,
                layout: crate::brush_widgets::ParameterLayout::Palette,
            },
        )
        .response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn region_options_are_per_subtool_persistent_and_old_profiles_default_to_disabled()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let auto = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::AutoLayer)
            .unwrap()
            .id;
        let fill = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::FillAll)
            .unwrap()
            .id;
        app.choose_subtool(auto);
        app.tools.area_scaling = 12.;
        app.tools.area_scaling_mode = AreaScalingMode::Square;
        app.tools.gap_closing = 2.;
        app.tools.fill_narrow_areas = false;
        app.tools.anti_alias = true;
        app.choose_subtool(fill);
        assert_eq!(app.tools.area_scaling, 0.);
        assert_eq!(app.tools.area_scaling_mode, AreaScalingMode::Round);
        assert_eq!(app.tools.gap_closing, 0.);
        assert!(app.tools.fill_narrow_areas);
        assert!(!app.tools.anti_alias);
        app.tools.area_scaling = -3.;
        app.tools.gap_closing = 4.;
        app.choose_subtool(auto);
        assert_eq!(app.tools.area_scaling, 12.);
        assert_eq!(app.tools.area_scaling_mode, AreaScalingMode::Square);
        assert_eq!(app.tools.gap_closing, 2.);
        assert!(!app.tools.fill_narrow_areas);
        assert!(app.tools.anti_alias);
        app.persist_preferences(true);
        let expected_keys = app.keymap.clone();
        drop(app);
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!app.preferences_read_failed);
        assert_eq!(app.tools.area_scaling, 12.);
        assert_eq!(app.tools.area_scaling_mode, AreaScalingMode::Square);
        assert_eq!(app.tools.gap_closing, 2.);
        assert!(!app.tools.fill_narrow_areas);
        assert!(app.tools.anti_alias);
        app.choose_subtool(fill);
        assert_eq!(app.tools.area_scaling, -3.);
        assert_eq!(app.tools.gap_closing, 4.);
        assert!(app.tools.fill_narrow_areas);
        assert!(!app.tools.anti_alias);
        app.persist_preferences(true);
        let mut previous: serde_json::Value =
            serde_json::from_str(&app.saved_preferences_json()).unwrap();
        previous["version"] = 35.into();
        previous["tools"].as_object_mut().unwrap().remove("area_scaling_mode");
        previous["tools"].as_object_mut().unwrap().remove("anti_alias");
        for tool in previous["tools"]["subtools"].as_array_mut().unwrap() {
            tool["options"].as_object_mut().unwrap().remove("anti_alias");
            tool["options"]
                .as_object_mut()
                .unwrap()
                .remove("area_scaling_mode");
        }
        drop(app);
        parfait_storage::save_preferences(
            &dir.path().join("preferences.sqlite"),
            &previous.to_string(),
        )
        .unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!app.preferences_read_failed);
        assert_eq!(app.tools.area_scaling, -3.);
        assert_eq!(app.tools.gap_closing, 4.);
        assert!(
            app.tools
                .subtools
                .iter()
                .all(|t| t.options.area_scaling_mode == AreaScalingMode::Round)
        );
        assert_eq!(app.tools.area_scaling_mode, AreaScalingMode::Round);
        assert!(app.keymap == expected_keys);
        app.choose_subtool(auto);
        assert_eq!(app.tools.area_scaling, 12.);
        assert_eq!(app.tools.gap_closing, 2.);
        assert!(!app.tools.fill_narrow_areas);
        assert_eq!(app.tools.area_scaling_mode, AreaScalingMode::Round);
        assert!(!app.tools.anti_alias);
        assert!(app.tools.subtools.iter().all(|t| !t.options.anti_alias));
        app.choose_subtool(fill);
        app.persist_preferences(true);
        let mut old: serde_json::Value =
            serde_json::from_str(&app.saved_preferences_json()).unwrap();
        assert_eq!(old["version"], crate::preferences::VERSION);
        old["version"] = 33.into();
        for field in [
            "area_scaling",
            "area_scaling_mode",
            "gap_closing",
            "fill_narrow_areas",
            "anti_alias",
        ] {
            old["tools"].as_object_mut().unwrap().remove(field);
        }
        for tool in old["tools"]["subtools"].as_array_mut().unwrap() {
            for field in [
                "area_scaling",
                "area_scaling_mode",
                "gap_closing",
                "fill_narrow_areas",
                "anti_alias",
            ] {
                tool["options"].as_object_mut().unwrap().remove(field);
            }
        }
        drop(app);
        parfait_storage::save_preferences(
            &dir.path().join("preferences.sqlite"),
            &old.to_string(),
        )
        .unwrap();
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!app.preferences_read_failed);
        assert_eq!(app.tools.area_scaling, 0.);
        assert_eq!(app.tools.gap_closing, 0.);
        assert!(app.tools.fill_narrow_areas);
        assert!(!app.tools.anti_alias);
        assert!(app.tools.subtools.iter().all(|t| t.options.area_scaling
            == 0.
            && t.options.area_scaling_mode == AreaScalingMode::Round
            && t.options.gap_closing == 0.
            && t.options.fill_narrow_areas));
        assert!(app.keymap == expected_keys);
        let mut unknown = serde_json::to_value(&app.tools).unwrap();
        unknown["area_scaling_mode"] = "unknown_future_mode".into();
        assert!(serde_json::from_value::<ToolSettings>(unknown).is_err());
        let mut invalid = app.tools.clone();
        invalid.area_scaling = f32::NAN;
        assert!(!invalid.validate());
        invalid.area_scaling = 0.;
        invalid.subtools[0].options.area_scaling = 65.;
        assert!(!invalid.validate());
        invalid.subtools[0].options.area_scaling = 0.;
        invalid.gap_closing = 17.;
        assert!(!invalid.validate());
        invalid.gap_closing = 0.;
        invalid.subtools[0].options.gap_closing = f32::NAN;
        assert!(!invalid.validate());
    }
    #[test]
    fn brush_in_move_category_survives_restart_and_native_tools_restore() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let name = app.presets[0].name.clone();
        app.tools.assign(name.clone(), ToolCategory::Move);
        app.tools.category = ToolCategory::Move;
        app.select_preset(0);
        assert_eq!(app.navigation_tool, 0);
        app.choose_tool_category(ToolCategory::Pen);
        app.choose_tool_category(ToolCategory::Move);
        assert_eq!(app.tip_name, name);
        assert_eq!(app.navigation_tool, 0);
        let hand = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::Hand)
            .unwrap()
            .id;
        let brush = app.brush.clone();
        app.choose_subtool(hand);
        app.tools.size = 81.;
        app.tools.opacity = 0.31;
        let picker = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::Picker)
            .unwrap()
            .id;
        app.choose_subtool(picker);
        assert_eq!(app.tools.size, 4.);
        app.choose_subtool(hand);
        assert_eq!(app.tools.size, 81.);
        assert_eq!(app.tools.opacity, 0.31);
        assert!(app.brush == brush);
        app.persist_preferences(true);
        drop(app);
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!app.preferences_read_failed);
        assert_eq!(app.tools.category, ToolCategory::Move);
        assert_eq!(
            app.tools.preset_category(&app.presets[0]),
            ToolCategory::Move
        );
        assert_eq!(app.active_tool(), Some(ToolKind::Hand));
    }
    #[test]
    fn selection_and_shape_gestures_cancel_and_keep_single_history_entry() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let select = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::RectangleSelect)
            .unwrap()
            .id;
        app.choose_subtool(select);
        let before = app.documents.active_session.document.clone();
        assert!(app.tool_pointer_down(egui::vec2(2., 2.), Default::default()));
        let ctx = egui::Context::default();
        app.tool_pointer_up(egui::vec2(12., 10.), false, &ctx);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(10);
        while app.region_tools_busy() {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                app.poll_region_tools(ui.ctx())
            });
            output.textures_delta.clear();
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }

        assert_eq!(
            app.documents
                .active_session
                .document
                .selection_value(2 * before.width as usize + 2),
            255
        );
        assert_eq!(app.documents.active_session.document.selection_value(0), 0);
        assert!(Arc::ptr_eq(
            &app.documents.active_session.document.layers[1].pixels,
            &before.layers[1].pixels
        ));
        let mut invalid = app.tools.clone();
        invalid.subtools[1].id = invalid.subtools[0].id;
        assert!(!invalid.validate());
    }
}
