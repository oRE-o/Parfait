pub(crate) mod palette;
mod scratch;

use crate::{
    app::Parfait,
    brushes::pressure_graph,
    widgets::{self, Icon},
};
use eframe::egui;
use parfait_core::{Brush, BrushOperation, BrushTip, OpacityMode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyLayout {
    visible: [bool; 9],
    #[serde(default)]
    blending_visible: [bool; 2],
}
impl Default for PropertyLayout {
    fn default() -> Self {
        Self {
            visible: [
                true, true, true, true, false, false, false, false, false,
            ],
            blending_visible: [false; 2],
        }
    }
}
impl PropertyLayout {
    pub fn blending(blur: bool) -> Self {
        Self { blending_visible: [!blur, blur], ..Default::default() }
    }
    fn visibility(&self, property: Property) -> bool {
        if (property as usize) < 9 {
            self.visible[property as usize]
        } else {
            self.blending_visible[property as usize - 9]
        }
    }
    fn visibility_mut(&mut self, property: Property) -> &mut bool {
        if (property as usize) < 9 {
            &mut self.visible[property as usize]
        } else {
            &mut self.blending_visible[property as usize - 9]
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Property {
    #[default]
    Size,
    Opacity,
    Flow,
    Smoothing,
    Minimum,
    Hardness,
    Roundness,
    Angle,
    Spacing,
    Stretch,
    BlurRadius,
}
impl Property {
    const ALL: [Self; 11] = [
        Self::Size,
        Self::Opacity,
        Self::Flow,
        Self::Smoothing,
        Self::Minimum,
        Self::Hardness,
        Self::Roundness,
        Self::Angle,
        Self::Spacing,
        Self::Stretch,
        Self::BlurRadius,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Size => "브러시 크기",
            Self::Opacity => "불투명도",
            Self::Flow => "브러시 농도",
            Self::Smoothing => "손떨림 보정",
            Self::Minimum => "최소 크기",
            Self::Hardness => "경도",
            Self::Roundness => "원형도",
            Self::Angle => "각도",
            Self::Spacing => "간격",
            Self::Stretch => "색 늘이기",
            Self::BlurRadius => "고정 흐림 반경",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Self::Size => {
                "문서의 픽셀을 기준으로 한 브러시 지름입니다. 화면을 확대해도 실제 선 두께는 바뀌지 않습니다. 미리보기 지름은 최대 38 px입니다."
            }
            Self::Opacity => {
                "찍을 때마다 색을 쌓거나 한 획의 최대 불투명도를 제한합니다. 한 획 제한에서도 펜을 뗐다가 다시 그으면 색이 쌓입니다. 필압은 이미 진하게 그린 부분을 지우지 않습니다. 혼색 도구에서는 효과의 세기를 조절합니다."
            }
            Self::Flow => {
                "브러시 끝이 한 번 찍힐 때 쌓이는 색의 양입니다. 농도가 낮으면 천천히 진해집니다. 한 획 제한에서는 불투명도 상한을 넘지 않으며, 혼색 도구에서는 효과의 세기로 사용합니다."
            }
            Self::Smoothing => {
                "펜 위치의 움직임을 부드럽게 보정합니다. 값을 높이면 선이 매끄러워지지만 커서를 늦게 따라갈 수 있습니다. 정지된 미리보기에는 반영되지 않습니다."
            }
            Self::Minimum => {
                "가장 약한 필압에서 남기는 브러시 크기의 비율입니다. 필압으로 크기를 조절할 때 사용합니다."
            }
            Self::Hardness => {
                "원형 브러시 끝의 가장자리 선명도를 조절합니다. 부드러움·연필·납작함·가져온 이미지 끝에는 적용하지 않습니다."
            }
            Self::Roundness => {
                "브러시 끝을 타원으로 눌러 모양을 바꿉니다. 100%는 원래 비율이며, 각도로 회전할 수 있습니다."
            }
            Self::Angle => {
                "브러시 끝의 회전 각도입니다. 납작하거나 타원인 끝, 비대칭 이미지 끝에서 차이가 잘 보입니다."
            }
            Self::Spacing => {
                "고정 방식에서 브러시가 찍히는 간격입니다. 최대 지름의 비율로 정하며 필압 설정에서 별도 곡선으로 바꿀 수 있습니다. 다른 간격 방식에서는 이 값을 기억해 둡니다. 간격이 좁으면 더 자주 찍습니다."
            }
            Self::Stretch => {
                "혼색은 주변의 평균색을, 손가락은 주변 픽셀 모양을 끌어갑니다. 값을 높이면 시작한 색이나 질감을 더 멀리 유지합니다. 그리기색을 더하지 않으며, 손가락은 움직일 때 효과가 납니다."
            }
            Self::BlurRadius => {
                "부분 흐리기의 반경을 문서 픽셀로 정합니다. 흐림 크기 자동 조절을 끈 경우에 사용하며, 자동 모드에서도 값을 기억해 둡니다."
            }
        }
    }
    fn settings(self) -> (std::ops::RangeInclusive<f32>, f32, &'static str) {
        match self {
            Self::Size => (1. ..=512., 1., " px"),
            Self::Flow => (0.01..=1., 100., "%"),
            Self::Smoothing => (0. ..=0.95, 100., "%"),
            Self::Roundness => (0.1..=1., 100., "%"),
            Self::Angle => (-180. ..=180., 1., "°"),
            Self::Spacing => (0.01..=10., 100., "%"),
            Self::BlurRadius => (1. ..=32., 1., " px"),
            _ => (0. ..=1., 100., "%"),
        }
    }
    fn value(self, brush: &mut Brush) -> &mut f32 {
        match self {
            Self::Size => &mut brush.size,
            Self::Opacity => &mut brush.opacity,
            Self::Flow => &mut brush.flow,
            Self::Smoothing => &mut brush.smoothing,
            Self::Minimum => &mut brush.minimum_size,
            Self::Hardness => &mut brush.hardness,
            Self::Roundness => &mut brush.aspect,
            Self::Angle => &mut brush.angle,
            Self::Spacing => &mut brush.spacing,
            Self::Stretch => &mut brush.color_stretch,
            Self::BlurRadius => &mut brush.blur_radius,
        }
    }
    fn enabled(self, brush: &Brush) -> bool {
        match self {
            Self::Hardness => matches!(brush.tip, BrushTip::Round),
            Self::Minimum => brush.pressure,
            Self::Spacing => brush.gap_mode == parfait_core::GapMode::Fixed,
            Self::Stretch => matches!(
                brush.operation(),
                BrushOperation::Blend | BrushOperation::Smudge
            ),
            Self::BlurRadius => {
                brush.operation() == BrushOperation::Blur
                    && !brush.blur_automatic
            }
            _ => true,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Category {
    #[default]
    Size,
    Ink,
    Tip,
    Stroke,
    Correction,
    Pressure,
}
impl Category {
    fn summary(self) -> &'static str {
        match self {
            Self::Size => "브러시 크기와 필압에 따른 변화를 설정합니다.",
            Self::Ink => "그리기·지우기·혼색 방식과 효과의 세기를 설정합니다.",
            Self::Tip => "브러시 끝의 모양과 방향을 설정합니다.",
            Self::Stroke => "브러시가 찍히는 간격과 연속 분사를 설정합니다.",
            Self::Correction => "펜 위치의 움직임을 부드럽게 보정합니다.",
            Self::Pressure => {
                "필압에 따른 크기·불투명도·간격의 반응을 각각 설정합니다."
            }
        }
    }
    const ALL: [Self; 6] = [
        Self::Size,
        Self::Ink,
        Self::Tip,
        Self::Stroke,
        Self::Correction,
        Self::Pressure,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Size => "브러시 크기",
            Self::Ink => "잉크",
            Self::Tip => "브러시 끝",
            Self::Stroke => "스트로크",
            Self::Correction => "보정",
            Self::Pressure => "필압",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Self::Size => {
                "브러시 지름과 약한 필압에서 남길 최소 크기를 설정합니다. 눈 아이콘으로 도구 속성에 표시할 항목을 고릅니다."
            }
            Self::Ink => {
                "그리기와 지우기는 색의 양을 바꿉니다. 혼색은 평균색을 섞고 손가락은 픽셀 모양을 끌며 부분 흐리기는 주변을 흐립니다. 혼색 계열은 활성 레이어의 색을 사용합니다."
            }
            Self::Tip => {
                "기본 끝 모양을 고르거나 가져온 이미지를 사용합니다. 경도·원형도·각도를 조절할 수 있습니다. 이미지 끝은 보조 도구 관리에서 가져옵니다."
            }
            Self::Stroke => {
                "간격 방식을 고르거나 고정 간격을 직접 설정합니다. 연속 분사를 켜면 펜을 멈추고 있어도 효과가 쌓입니다. 좁은 간격과 높은 분사 속도는 더 많은 처리가 필요합니다."
            }
            Self::Correction => {
                "브러시를 찍기 전에 펜 위치를 부드럽게 보정합니다. 보정을 강하게 하면 선이 커서보다 늦게 따라갈 수 있습니다."
            }
            Self::Pressure => {
                "장치 필압 보정 뒤에 속성별 곡선을 적용합니다. 크기·불투명도·간격은 각각 조절하며 마우스는 최대 필압으로 입력합니다."
            }
        }
    }
    fn properties(self) -> &'static [Property] {
        match self {
            Self::Size => &[Property::Size, Property::Minimum],
            Self::Ink => &[Property::Opacity],
            Self::Tip => &[
                Property::Hardness,
                Property::Roundness,
                Property::Angle,
                Property::Flow,
            ],
            Self::Stroke => &[Property::Spacing],
            Self::Correction => &[Property::Smoothing],
            Self::Pressure => &[],
        }
    }
}

#[derive(Default)]
pub struct BrushDetails {
    pub open: bool,
    pub properties: PropertyLayout,
    dynamics: Option<Property>,
    category: Category,
    pressure_target: Property,
    help: Option<Property>,
    preview: Option<(Brush, egui::TextureHandle)>,
    scratch: Option<Box<scratch::Pad>>,
    #[cfg(test)]
    pin_targets: Vec<(Property, egui::Rect)>,
    #[cfg(test)]
    category_targets: Vec<egui::Rect>,
    #[cfg(test)]
    dynamics_targets: Option<(egui::Rect, egui::Rect)>,
}
impl BrushDetails {
    pub fn clear_help(&mut self) {
        self.help = None;
    }
    pub fn open_scratchpad(&mut self) {
        self.open = true;
        self.scratch = Some(Box::new(scratch::Pad::new()));
    }
    pub fn open_stroke_settings(&mut self) {
        self.open = true;
        self.category = Category::Stroke;
    }
    pub fn dialog_open(&self) -> bool {
        self.open || self.dynamics.is_some()
    }
    pub fn open_pressure_dynamics(&mut self) {
        self.dynamics = Some(Property::Size);
    }
}

/// Edit a temporary response so opening a dialog never modifies a legacy preset.
fn pressure_response_editor(
    ui: &mut egui::Ui,
    brush: &mut Brush,
    property: Property,
    pressure: f32,
) -> egui::Rect {
    let mut curve = match property {
        Property::Opacity => brush.effective_opacity_curve().clone(),
        Property::Spacing => brush.spacing_curve.clone(),
        _ => brush.pressure_curve.clone(),
    };
    let plot = ui
        .push_id(property.label(), |ui| {
            pressure_graph(ui, &mut curve, pressure)
        })
        .inner;
    ui.horizontal_wrapped(|ui| {
        for (name, samples) in [
            ("선형", [0., 0.25, 0.5, 0.75, 1.]),
            ("부드럽게", [0., 0.5, 0.71, 0.87, 1.]),
            ("강하게", [0., 0.06, 0.25, 0.56, 1.]),
        ] {
            if ui.small_button(name).clicked() {
                curve = if name == "선형" {
                    Default::default()
                } else {
                    samples.into()
                };
            }
        }
        if property == Property::Spacing && ui.small_button("반전").clicked()
        {
            curve = [1., 0.75, 0.5, 0.25, 0.].into();
        }
    });
    match property {
        Property::Opacity => {
            brush.set_opacity_curve(curve);
        }
        Property::Spacing => {
            brush.spacing_curve = curve;
        }
        _ => {
            brush.set_size_curve(curve);
        }
    }
    plot
}

fn property_control(
    ui: &mut egui::Ui,
    brush: &mut Brush,
    property: Property,
    layout: Option<&mut PropertyLayout>,
    help: &mut Option<Property>,
) -> bool {
    let parameter_layout = if layout.is_some() {
        crate::brush_widgets::ParameterLayout::Detail
    } else {
        crate::brush_widgets::ParameterLayout::Palette
    };
    ui.push_id(property.label(), |ui| {
        if property == Property::Spacing {
            crate::brush_stroke::gap_selector(ui, brush);
        }
        let enabled = property.enabled(brush);
        let dynamics = match property {
            Property::Size => Some(brush.pressure),
            Property::Opacity => Some(brush.pressure_opacity),
            Property::Spacing => Some(brush.pressure_spacing),
            _ => None,
        };
        let (range, scale, unit) = property.settings();
        let value = property.value(brush);
        let mut shown = *value * scale;
        let bounds = (*range.start() * scale)..=(*range.end() * scale);
        let mut dynamics_clicked = false;
        let row = ui
            .horizontal(|ui| {
                if let Some(layout) = layout {
                    ui.spacing_mut().interact_size.y = 28.;
                    let visible = layout.visibility_mut(property);
                    let response = widgets::flat_icon(
                        ui,
                        if *visible { Icon::Eye } else { Icon::EyeSlash },
                        *visible,
                        &format!(
                            "도구 속성에 {} {}",
                            property.label(),
                            if *visible { "숨기기" } else { "표시" }
                        ),
                        20.,
                    );
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new((
                                "brush_property_pin",
                                property as usize,
                            )),
                            response.rect,
                        )
                    });
                    if response.clicked() {
                        *visible = !*visible;
                    }
                }
                ui.add_enabled_ui(enabled, |ui| {
                    let control = crate::brush_widgets::parameter(
                        ui,
                        &mut shown,
                        crate::brush_widgets::Parameter {
                            label: property.label(),
                            range: bounds,
                            decimals: usize::from(
                                property == Property::Size
                                    || property == Property::Angle,
                            ),
                            unit,
                            logarithmic: property == Property::Size,
                            dynamics,
                            layout: parameter_layout,
                        },
                    );
                    dynamics_clicked = control.dynamics_clicked;
                    if control.response.changed() {
                        *help = Some(property);
                    }
                });
            })
            .response
            .on_hover_text(property.help());
        if row.hovered() || row.contains_pointer() {
            *help = Some(property);
        }
        *value = shown / scale;
        dynamics_clicked
    })
    .inner
}

// Egui's in-window menus do not all consume Escape themselves. Give the
// current popup first refusal before either level of the brush editor closes.
fn dismiss_editor_popup(ctx: &egui::Context, was_open: bool) -> bool {
    let active = was_open || egui::Popup::is_any_open(ctx);
    if active
        && ctx.input_mut(|input| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        })
    {
        egui::Popup::close_all(ctx);
    }
    active
}

impl Parfait {
    fn opacity_mode_ui(&mut self, ui: &mut egui::Ui) {
        let supported = matches!(
            self.brush.operation(),
            BrushOperation::Paint | BrushOperation::Erase
        );
        ui.add_enabled_ui(supported, |ui| {
            ui.horizontal(|ui| {
                ui.label("색 쌓기");
                let response = egui::ComboBox::from_id_salt("opacity_accumulation")
                    .selected_text(match self.brush.opacity_mode {
                        OpacityMode::PerDab => "찍을 때마다 쌓기",
                        OpacityMode::PerStroke => "한 획의 불투명도 제한",
                    }).width(ui.available_width()).show_ui(ui, |ui| {
                        for (mode, label) in [(OpacityMode::PerDab, "찍을 때마다 쌓기"), (OpacityMode::PerStroke, "한 획의 불투명도 제한")] {
                            let response = ui.selectable_value(&mut self.brush.opacity_mode, mode, label);
                            #[cfg(test)]
                            ui.data_mut(|data| data.insert_temp(egui::Id::new(("opacity_mode", mode as u8)), response.rect));
                            let _ = response;
                        }
                    }).response.on_hover_text("한 획 제한은 펜을 뗄 때까지 불투명도 상한을 유지합니다. 새 획을 그으면 색을 더 쌓을 수 있습니다.");
                #[cfg(test)]
                ui.data_mut(|data| data.insert_temp(egui::Id::new("opacity_mode_combo"), response.rect));
                let _ = response;
            });
        });
        if !supported {
            ui.weak(
                "혼색 계열은 찍을 때마다 효과를 적용합니다. 색 쌓기 방식은 기억해 둡니다.",
            );
        }
    }
    fn brush_operation_ui(&mut self, ui: &mut egui::Ui) {
        let mut operation = self.brush.operation();
        let label = |operation| match operation {
            BrushOperation::Paint => "그리기",
            BrushOperation::Erase => "지우기",
            BrushOperation::Blend => "혼색",
            BrushOperation::Blur => "부분 흐리기",
            BrushOperation::Smudge => "손가락",
        };
        ui.horizontal(|ui| {
            ui.label("처리 방식");
            let combo = egui::ComboBox::from_id_salt("brush_operation")
                .selected_text(label(operation))
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    for choice in [
                        BrushOperation::Paint,
                        BrushOperation::Erase,
                        BrushOperation::Blend,
                        BrushOperation::Blur,
                        BrushOperation::Smudge,
                    ] {
                        let response = ui.selectable_value(
                            &mut operation,
                            choice,
                            label(choice),
                        );
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(
                                egui::Id::new((
                                    "operation_choice",
                                    label(choice),
                                )),
                                response.rect,
                            )
                        });
                        let _ = response;
                    }
                });
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("operation_combo"),
                    combo.response.rect,
                )
            });
            let _ = combo;
        });
        if operation != self.brush.operation() {
            self.brush.operation = operation;
            self.brush.erase = false;
            self.brush_details.help = None;
        }
    }
    fn preview_name(&self, ui: &mut egui::Ui) -> egui::Response {
        let mut name = crate::brushes::brush_label(&self.tip_name).into_owned();
        let changed = self.preset_modified();
        if changed {
            name.push_str(" · 변경됨");
        }
        let mut label = egui::RichText::new(&name).strong();
        if ui
            .painter()
            .layout_no_wrap(
                name.clone(),
                egui::TextStyle::Body.resolve(ui.style()),
                ui.visuals().text_color(),
            )
            .size()
            .x
            > ui.available_width()
        {
            let local = crate::brushes::display_name(&self.tip_name);
            label = egui::RichText::new(if changed {
                format!("* {local}")
            } else {
                local.to_owned()
            })
            .strong();
        }
        ui.add(egui::Label::new(label).truncate()).on_hover_text(name)
    }
    fn brush_preview(&mut self, ui: &mut egui::Ui, height: f32, detail: bool) {
        let label = if detail {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                let testing = self.brush_details.scratch.is_some();
                let toggle = ui.selectable_label(testing, "시험 그리기").on_hover_text(
                    "실제 색과 필압으로 그려 봅니다. 한 번 더 누르면 시험 그림을 버리고 견본으로 돌아갑니다."
                );
                #[cfg(test)]
                ui.data_mut(|d| d.insert_temp(egui::Id::new("test_toggle"), toggle.rect));
                if toggle.clicked() {
                    if testing {
                        self.brush_details.scratch = None;
                    } else {
                        self.brush_details.open_scratchpad();
                    }
                }
                if let Some(pad) = &mut self.brush_details.scratch {
                    pad.controls(ui);
                } else {
                    self.preview_name(ui);
                }
            }).response
        } else {
            palette::heading(
                ui,
                crate::brushes::BrushGroup::of(&self.brush).icon(),
                crate::brushes::display_name(&self.tip_name),
                &crate::brushes::brush_label(&self.tip_name),
                self.preset_modified(),
            )
        };
        let remaining =
            (height - label.rect.height() - ui.spacing().item_spacing.y)
                .max(1.);
        if detail && let Some(pad) = &mut self.brush_details.scratch {
            pad.ui(
                ui,
                remaining,
                &self.brush,
                self.tools.color_slot == 2,
                &self.calibration,
            );
            return;
        }

        let changed = self
            .brush_details
            .preview
            .as_ref()
            .is_none_or(|(brush, _)| brush != &self.brush);
        if changed
            && !ui.input(|i| i.pointer.any_down())
            && (self.documents.is_empty()
                || self.documents.active_session.editing.stroke.is_none())
        {
            let image = crate::brushes::preview_image(&self.brush);
            if let Some((cached, texture)) = &mut self.brush_details.preview {
                texture.set(image, egui::TextureOptions::LINEAR);
                *cached = self.brush.clone();
            } else {
                self.brush_details.preview = Some((
                    self.brush.clone(),
                    ui.ctx().load_texture(
                        "brush_setting_preview",
                        image,
                        egui::TextureOptions::LINEAR,
                    ),
                ));
            }
        }
        let size = egui::vec2(ui.available_width(), remaining);
        if !detail {
            self.brush_details.sample_button(ui, size);
        } else if let Some((_, texture)) = &self.brush_details.preview {
            ui.add(egui::Image::new(texture).maintain_aspect_ratio(false).fit_to_exact_size(size))
                .on_hover_text("중립색으로 브러시 모양과 필압 변화를 미리 봅니다. 혼색은 예제 색을, 손가락은 줄무늬를 사용합니다. 최대 지름은 38 px이며 지우기·장치 보정·손떨림 보정·정지 분사는 이 그림에 반영하지 않습니다.");
        } else {
            ui.allocate_space(size);
        }
    }
    pub fn brush_properties_ui(&mut self, ui: &mut egui::Ui, body_height: f32) {
        ui.spacing_mut().item_spacing.y = 1.;
        let height = (body_height - 31.).max(24.);
        egui::ScrollArea::vertical()
            .id_salt("property_controls")
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.brush_property_controls(ui);
            });
        if self.navigation_tool != 0 {
            ui.separator();
            widgets::action_row(ui, |ui| {
                if widgets::flat_icon(
                    ui,
                    Icon::Undo,
                    false,
                    "보조 도구 설정 초기화",
                    24.,
                )
                .clicked()
                {
                    self.tools.size = if self.active_tool()
                        == Some(crate::tools::ToolKind::Text)
                    {
                        32.
                    } else if self
                        .active_tool()
                        .is_some_and(crate::tools::ToolKind::is_selection_brush)
                    {
                        20.
                    } else {
                        4.
                    };
                    self.tools.opacity = 1.;
                    if self.active_tool()
                        == Some(crate::tools::ToolKind::Rotate)
                    {
                        self.documents.active_session.view.rotate_to(0.);
                    }
                    self.tools.tolerance = 10.;
                    self.tools.area_scaling = 0.;
                    self.tools.area_scaling_mode =
                        crate::tools::AreaScalingMode::Round;
                    self.tools.gap_closing = 0.;
                    self.tools.fill_narrow_areas = true;
                    self.tools.anti_alias = false;
                    self.tools.selection_antialias =
                        parfait_core::SelectionAntialias::None;
                    self.tools.contiguous = true;
                    self.tools.zoom_drag = true;
                    self.tools.size_pressure = false;
                    self.tools.selection_overlay = true;
                    self.tools.selection_mode =
                        u8::from(self.active_tool().is_some_and(
                            crate::tools::ToolKind::is_selection_brush,
                        ));
                    self.tools.shape_fill = false;
                    ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                }
            });
            return;
        }
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::flat_icon(
                ui,
                Icon::Settings,
                false,
                "보조 도구 상세",
                24.,
            )
            .clicked()
            {
                self.brush_details.open = true;
            }
            let restorable = self.preset_modified()
                && self
                    .presets
                    .iter()
                    .any(|preset| preset.name == self.tip_name);
            ui.add_enabled_ui(restorable, |ui| {
                if widgets::flat_icon(
                    ui,
                    Icon::Undo,
                    false,
                    "저장된 브러시와 표시 항목으로 복원",
                    24.,
                )
                .clicked()
                {
                    self.restore_current_preset();
                }
            });
            if widgets::flat_icon(
                ui,
                Icon::Save,
                false,
                "브러시 설정과 표시 항목 저장",
                24.,
            )
            .clicked()
            {
                self.save_current_preset();
            }
            if ui.available_width() >= 24. {
                self.brush_details.property_picker(ui);
            }
        });
    }
    fn brush_property_controls(&mut self, ui: &mut egui::Ui) {
        if self.navigation_tool != 0 {
            self.tool_properties(ui);
            return;
        }
        let height =
            (ui.text_style_height(&egui::TextStyle::Body) + 43.).max(64.);
        self.brush_preview(ui, height, false);
        for property in Property::ALL {
            if self.brush_details.properties.visibility(property)
                && property_control(
                    ui,
                    &mut self.brush,
                    property,
                    None,
                    &mut self.brush_details.help,
                )
            {
                self.brush_details.dynamics = Some(property);
            }
        }
        if !self.brush_details.properties.visible.contains(&true)
            && !self.brush_details.properties.blending_visible.contains(&true)
        {
            ui.weak("눈 아이콘으로 표시할 항목을 고르세요.");
        }
    }
    pub fn brush_details_ui(&mut self, ctx: &egui::Context) {
        let dynamics_was_open = self.brush_details.dynamics.is_some();
        let popup_was_open = egui::Popup::is_any_open(ctx);
        if !self.brush_details.open {
            self.brush_details.scratch = None;
            self.brush_dynamics_ui(ctx);
            return;
        }
        let mut open = true;
        let mut close = false;
        let calibration_open = self.calibration_dialog.is_some();
        let screen = ctx.content_rect();
        let font = egui::TextStyle::Body.resolve(&ctx.global_style()).size;
        let extra = (font - 14.).max(0.);
        let width = (410. + extra * 19.).min((screen.width() - 22.).max(410.));
        let controls_height =
            (screen.height() - 350. - extra * 7.).clamp(100., 240.);
        let origin = screen.center()
            - egui::vec2(
                width / 2.,
                (screen.height() / 2. - 10.).min(260. + extra * 5.),
            );
        #[cfg(test)]
        self.brush_details.pin_targets.clear();
        #[cfg(test)]
        self.brush_details.category_targets.clear();
        egui::Window::new("보조 도구 상세")
            .id(egui::Id::new("brush_details"))
            .open(&mut open)
            .collapsible(false)
            .frame(
                egui::Frame::window(&ctx.style_of(egui::Theme::Dark)),
            )
            .default_size([width, 480.])
            .title_frame(
                egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
                    .inner_margin(egui::Margin::symmetric(6, 0)),
            )
            .default_pos(origin)
            .constrain_to(ctx.content_rect())
            .min_width(width)
            .show(ctx, |ui| {
                ui.add_enabled_ui(!calibration_open && !dynamics_was_open, |ui| {
                    self.brush_preview(ui, 100., true);
                    ui.add_space(4.);
                    ui.horizontal_top(|ui| {
                        egui::Frame::NONE
                            .fill(crate::theme::tone(ui, 53, ui.visuals().extreme_bg_color))
                            .inner_margin(4)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(130.);
                                    for category in Category::ALL {
                                        let response =
                                            ui.add_sized(
                                                [130., 20.],
                                                egui::Button::selectable(
                                                    self.brush_details.category == category,
                                                    "",
                                                )
                                                .left_text(category.label())
                                                .fill(if self.brush_details.category == category {
                                                    ui.visuals().selection.bg_fill
                                                } else {
                                                    crate::theme::tone(ui, 53, ui.visuals().extreme_bg_color)
                                                }),
                                            );
                                        #[cfg(test)]
                                        self.brush_details.category_targets.push(response.rect);
                                        if response.clicked() {
                                            self.brush_details.category = category;
                                            self.brush_details.help = None;
                                        }
                                    }
                                });
                        });
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width().max(240.));
                            ui.add(egui::Label::new(self.brush_details.category.summary()).truncate())
                                .on_hover_text(self.brush_details.category.help());
                            ui.separator();
                            egui::ScrollArea::vertical()
                                .id_salt("brush_detail_controls")
                                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                                .max_height(controls_height)
                                .min_scrolled_height(controls_height)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if self.brush_details.category == Category::Pressure
                                        && ui.button("필압 보정…").clicked()
                                    {
                                        self.calibration_dialog =
                                            Some(crate::calibration::CalibrationDialog::new(
                                                self.calibration.clone(),
                                            ));
                                    }
                                    if self.brush_details.category == Category::Ink {
                                        self.brush_operation_ui(ui);
                                        self.opacity_mode_ui(ui);
                                    }
                                    if self.brush_details.category == Category::Tip {
                                        self.tip_shape_ui(ui);
                                    }
                                    for &property in self.brush_details.category.properties() {
                                        egui::Frame::NONE
                                            .fill(crate::theme::tone(ui, 69, ui.visuals().panel_fill))
                                            .inner_margin(egui::Margin::symmetric(2, 0))
                                            .show(ui, |ui| {
                                                if property_control(
                                                    ui,
                                                    &mut self.brush,
                                                    property,
                                                    Some(&mut self.brush_details.properties),
                                                    &mut self.brush_details.help,
                                                ) {
                                                    self.brush_details.dynamics = Some(property);
                                                }
                                                #[cfg(test)]
                                                if let Some(rect) = ui.data(|data| {
                                                    data.get_temp::<egui::Rect>(egui::Id::new((
                                                        "brush_property_pin",
                                                        property as usize,
                                                    )))
                                                }) {
                                                    self.brush_details
                                                        .pin_targets
                                                        .push((property, rect));
                                                }
                                            });
                                    }
                                    match self.brush_details.category {
                                        Category::Size => {
                                            ui.checkbox(
                                                &mut self.brush.pressure,
                                                "필압으로 크기 조절",
                                            );
                                            if ui.button("필압 설정…").clicked() {
                                                self.brush_details.category = Category::Pressure;
                                                self.brush_details.help = None;
                                            }
                                        }
                                        Category::Ink => {
                                            let property = match self.brush.operation() {
                                                BrushOperation::Blend | BrushOperation::Smudge => Some(Property::Stretch),
                                                BrushOperation::Blur => {
                                                    let automatic = ui.checkbox(&mut self.brush.blur_automatic, "흐림 크기 자동 조절");
                                                    #[cfg(test)]
                                                    ui.data_mut(|data| data.insert_temp(egui::Id::new("automatic_blur_size"), automatic.rect));
                                                    let _ = automatic;
                                                    Some(Property::BlurRadius)
                                                }
                                                _ => None,
                                            };
                                            if let Some(property) = property {
                                                property_control(ui, &mut self.brush, property, Some(&mut self.brush_details.properties), &mut self.brush_details.help);
                                            }
                                            ui.checkbox(
                                                &mut self.brush.pressure_opacity,
                                                "필압으로 불투명도 조절",
                                            );
                                        }
                                        Category::Stroke => {
                                            crate::brush_stroke::spray_controls(ui, &mut self.brush)
                                        }
                                        Category::Pressure => {
                                            ui.horizontal(|ui| {
                                                for target in [Property::Size, Property::Opacity, Property::Spacing] {
                                                    ui.selectable_value(&mut self.brush_details.pressure_target, target, target.label());
                                                }
                                            });
                                            let target = self.brush_details.pressure_target;
                                            let supported = target != Property::Spacing || self.brush.gap_mode == parfait_core::GapMode::Fixed;
                                            if !supported {
                                                ui.weak("간격 방식을 고정으로 바꾸면 필압 설정을 편집할 수 있습니다. 기존 값은 기억해 둡니다.");
                                            }
                                            ui.add_enabled_ui(supported, |ui| {
                                            let active = match target {
                                                Property::Opacity => &mut self.brush.pressure_opacity,
                                                Property::Spacing => &mut self.brush.pressure_spacing,
                                                _ => &mut self.brush.pressure,
                                            };
                                            ui.checkbox(active, "필압 사용");
                                            pressure_response_editor(ui, &mut self.brush, target, self.calibration.map(self.pressure));
                                            });
                                            ui.weak("크기·불투명도·간격의 반응 곡선을 각각 설정합니다.");
                                        }
                                        _ => {}
                                    }
                                });
                            ui.separator();
                            egui::Frame::NONE
                                .fill(crate::theme::tone(ui, 54, ui.visuals().extreme_bg_color))
                                .inner_margin(7)
                                .show(ui, |ui| {
                                    egui::ScrollArea::vertical()
                                        .id_salt("brush_detail_help")
                                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                                        .max_height(64.)
                                        .min_scrolled_height(64.)
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.strong(
                                                self.brush_details
                                                    .help
                                                    .map_or("항목 설명", Property::label),
                                            );
                                            ui.label(self.brush_details.help.map_or(
                                                "항목 위에 포인터를 올리면 설명이 표시됩니다. 변경 사항은 즉시 적용됩니다.",
                                                Property::help,
                                            ));
                                        });
                                });
                        });
                    });
                    ui.separator();
                    widgets::action_row(ui, |ui| {
                        let close_button = widgets::action_button(ui, "닫기", 56.);
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(egui::Id::new("detail_close"), close_button.rect)
                        });
                        if close_button.clicked() {
                            close = true;
                        }
                        if widgets::action_button(ui, "브러시 저장", 82.).clicked() {
                            self.save_current_preset();
                        }
                        let restorable = self.preset_modified() && self.presets.iter().any(|preset| preset.name == self.tip_name);
                        ui.add_enabled_ui(restorable, |ui| {
                            if widgets::action_button(ui, "저장 상태 복원", 96.).clicked() {
                                self.restore_current_preset();
                            }
                        });
                        let options = ui.menu_button(egui::RichText::new(Icon::More.glyph()).font(egui::FontId::new(14., egui::FontFamily::Name("icons".into()))), |ui| {
                            if ui.button("표시 항목 초기화").on_hover_text("브러시 값은 유지하고 표시 항목만 초기화합니다").clicked() {
                                self.brush_details.properties = Default::default();
                                ui.close();
                            }
                        });
                        options.response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "항목 표시 설정"));
                        options.response.on_hover_text("항목 표시 설정");
                    });
                    ui.weak("눈 아이콘: 도구 속성에 표시 · 변경 즉시 적용");
                });
            });
        let popup_active = dismiss_editor_popup(ctx, popup_was_open);
        if !calibration_open
            && !popup_active
            && !dynamics_was_open
            && ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            close = true;
        }
        self.brush_details.open = open && !close;
        if !self.brush_details.open {
            self.brush_details.scratch = None;
        }
        self.brush_dynamics_ui(ctx);
    }
    fn pressure_controls(&mut self, ui: &mut egui::Ui, property: Property) {
        let spacing = property == Property::Spacing;
        let supported =
            !spacing || self.brush.gap_mode == parfait_core::GapMode::Fixed;
        if !supported {
            ui.weak("간격 방식을 고정으로 바꾸면 필압 설정을 편집할 수 있습니다. 기존 값은 기억해 둡니다.");
        }
        ui.add_enabled_ui(supported, |ui| {
            let active = match property {
                Property::Spacing => &mut self.brush.pressure_spacing,
                Property::Opacity => &mut self.brush.pressure_opacity,
                _ => &mut self.brush.pressure,
            };
            ui.checkbox(active, "필압 사용");
            if property == Property::Size {
                property_control(
                    ui,
                    &mut self.brush,
                    Property::Minimum,
                    None,
                    &mut self.brush_details.help,
                );
            }
            if property == Property::Opacity {
                let mut percent = self.brush.minimum_opacity * 100.;
                let response = crate::brush_widgets::parameter(
                    ui,
                    &mut percent,
                    crate::brush_widgets::Parameter {
                        label: "최소 불투명도",
                        range: 0. ..=100.,
                        decimals: 0,
                        unit: "%",
                        logarithmic: false,
                        dynamics: None,
                        layout: crate::brush_widgets::ParameterLayout::Detail,
                    },
                );
                if response.response.changed() {
                    self.brush.minimum_opacity = percent / 100.;
                }
            }
            if spacing {
                let mut percent = self.brush.minimum_spacing * 100.;
                crate::brush_widgets::parameter(
                    ui,
                    &mut percent,
                    crate::brush_widgets::Parameter {
                        label: "최소 간격",
                        range: 0. ..=100.,
                        decimals: 0,
                        unit: "%",
                        logarithmic: false,
                        dynamics: None,
                        layout: crate::brush_widgets::ParameterLayout::Detail,
                    },
                );
                self.brush.minimum_spacing = percent / 100.;
            }
            ui.separator();
            let _plot = pressure_response_editor(
                ui,
                &mut self.brush,
                property,
                self.calibration.map(self.pressure),
            );
            #[cfg(test)]
            {
                self.brush_details.dynamics_targets =
                    Some((_plot, egui::Rect::NOTHING));
            }
        });
        if spacing {
            ui.label(format!(
                "필압 0%: {:.2} px · 100%: {:.2} px",
                self.brush.spacing_pixels_at(0.),
                self.brush.spacing_pixels_at(1.)
            ));
        }
        ui.separator();
        ui.collapsing("입력 방식", |ui| {
            ui.label("사각 점을 움직여 필압에 따른 값을 정하고 둥근 핸들로 곡률을 조절합니다.");
            if spacing {
                ui.label("고정 간격에서 각 지점의 필압으로 다음 간격을 정합니다. 최소 간격은 0.5 px입니다.");
            } else {
                ui.label("이 곡선은 선택한 속성에만 적용됩니다.");
            }
            ui.weak("장치 전체의 감도는 필압 보정에서 설정합니다.");
        });
    }
    fn brush_dynamics_ui(&mut self, ctx: &egui::Context) {
        let Some(property) = self.brush_details.dynamics else {
            return;
        };
        let mut open = true;
        let mut close = false;
        let popup_was_open = egui::Popup::is_any_open(ctx);
        let screen = ctx.content_rect();
        let font = egui::TextStyle::Body.resolve(&ctx.global_style()).size;
        let width = (320. + (font - 14.).max(0.) * 13.)
            .min((screen.width() - 22.).max(240.));
        let body_height = (screen.height() - 128.).max(100.);
        let half_height =
            (screen.height() / 2. - 12.).min(234. + (font - 12.).max(0.) * 8.);
        egui::Window::new(format!("{} 필압 설정", property.label()))
            .id(egui::Id::new("brush_dynamics"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(width)
            .default_pos(screen.center() - egui::vec2(width / 2., half_height))
            .constrain_to(screen)
            .frame(egui::Frame::window(&ctx.style_of(egui::Theme::Dark)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("pressure_controls", property as usize))
                    .max_height(body_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        self.pressure_controls(ui, property);
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    let response = widgets::action_button(ui, "닫기", 64.);
                    #[cfg(test)]
                    {
                        if let Some(targets) =
                            &mut self.brush_details.dynamics_targets
                        {
                            targets.1 = response.rect;
                        }
                    }
                    if response.clicked() {
                        close = true;
                    }
                    if widgets::action_button(ui, "브러시 저장", 90.).clicked()
                    {
                        self.save_current_preset();
                    }
                });
            });
        let popup_active = dismiss_editor_popup(ctx, popup_was_open);
        if self.calibration_dialog.is_none()
            && !popup_active
            && ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            close = true;
        }
        if !open || close {
            self.brush_details.dynamics = None;
        }
    }
    fn tip_shape_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("끝 모양");
            let label = match &self.brush.tip {
                BrushTip::Round => "원형",
                BrushTip::Soft => "부드러움",
                BrushTip::Pencil => "연필",
                BrushTip::Flat => "납작함",
                BrushTip::Image { .. } => "가져온 이미지",
            };
            egui::ComboBox::from_id_salt("tip_shape")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (name, tip) in [
                        ("원형", BrushTip::Round),
                        ("부드러움", BrushTip::Soft),
                        ("연필", BrushTip::Pencil),
                        ("납작함", BrushTip::Flat),
                    ] {
                        if ui.selectable_label(label == name, name).clicked() {
                            self.brush.tip = tip;
                        }
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parfait_core::Document;

    #[test]
    fn maximum_text_keeps_property_gap_buttons_pressure_plot_and_save_on_screen()
     {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let original = app.brush.clone();
        let artwork = app.documents.active_session.document.clone();
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let mut out = ctx.run_ui(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ui| {
                ui.set_width(156.);
                property_control(
                    ui,
                    &mut app.brush,
                    Property::Spacing,
                    None,
                    &mut app.brush_details.help,
                );
            },
        );
        out.textures_delta.clear();
        let mut right = 0.;
        for label in ["고정", "넓게", "표준", "좁게"] {
            let rect = ctx
                .data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new(("gap_mode", label)))
                })
                .unwrap();
            assert!(
                rect.left() >= right && rect.right() <= 156.,
                "{label} {rect:?}"
            );
            right = rect.right();
        }
        for property in [Property::Size, Property::Opacity, Property::Spacing] {
            app.brush_details.dynamics = Some(property);
            for _ in 0..4 {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| app.brush_details_ui(ui.ctx()),
                );
                out.textures_delta.clear();
            }
            let (plot, close) = app.brush_details.dynamics_targets.unwrap();
            let save = ctx
                .data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new((
                        "action_button",
                        "브러시 저장",
                    )))
                })
                .unwrap();
            assert!(plot.width() >= 190. && screen.contains_rect(plot));
            assert!(
                screen.contains_rect(close)
                    && screen.contains_rect(save)
                    && save.right() < close.left()
                    && plot.bottom() < save.top(),
                "{plot:?} {save:?} {close:?}"
            );
        }
        app.brush_details.dynamics = None;
        app.brush_details.open = true;
        for category in Category::ALL {
            app.brush_details.category = category;
            for _ in 0..3 {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| app.brush_details_ui(ui.ctx()),
                );
                out.textures_delta.clear();
            }
            let close = ctx
                .data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new("detail_close"))
                })
                .unwrap();
            assert!(
                screen.contains_rect(close),
                "{} {close:?}",
                category.label()
            );
        }
        assert!(app.brush == original);
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn detail_footer_does_not_move_with_categories_operations_or_long_help() {
        for size in [egui::vec2(960., 640.), egui::vec2(1440., 920.)] {
            let dir = tempfile::tempdir().unwrap();
            let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
            let artwork = app.documents.active_session.document.clone();
            app.brush_details.open = true;
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            let frame = |app: &mut Parfait, events| {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ui| app.brush_details_ui(ui.ctx()),
                );
                output.textures_delta.clear();
                ctx.data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::new("detail_close"))
                })
                .unwrap()
            };
            for _ in 0..4 {
                frame(&mut app, vec![]);
            }
            let close = frame(&mut app, vec![]);
            assert!(screen.contains_rect(close));
            for category in Category::ALL {
                app.brush_details.category = category;
                for operation in [
                    BrushOperation::Paint,
                    BrushOperation::Erase,
                    BrushOperation::Blend,
                    BrushOperation::Blur,
                    BrushOperation::Smudge,
                ] {
                    app.brush.operation = operation;
                    for help in
                        std::iter::once(None).chain(Property::ALL.map(Some))
                    {
                        app.brush_details.help = help;
                        for _ in 0..2 {
                            let actual = frame(&mut app, vec![]);
                            assert!(screen.contains_rect(actual));
                            assert!(
                                (actual.center() - close.center()).length()
                                    < 0.5,
                                "{size:?} {} {operation:?} {}: {close:?} -> {actual:?}",
                                category.label(),
                                help.map_or("항목 설명", Property::label),
                            );
                        }
                    }
                }
            }
            let event = |pressed| egui::Event::PointerButton {
                pos: close.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            frame(
                &mut app,
                vec![egui::Event::PointerMoved(close.center()), event(true)],
            );
            frame(&mut app, vec![event(false)]);
            assert!(!app.brush_details.open);
            assert_eq!(app.documents.active_session.document, artwork);
        }
    }

    #[test]
    fn opacity_mode_clicks_and_blending_retains_disabled_values_without_artwork_edits()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let original = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.opacity_mode_ui(ui),
            );
            output.textures_delta.clear();
        };
        let click = |app: &mut Parfait, id| {
            let rect =
                ctx.data(|data| data.get_temp::<egui::Rect>(id)).unwrap();
            let event = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            };
            frame(
                app,
                vec![egui::Event::PointerMoved(rect.center()), event(true)],
            );
            frame(app, vec![event(false)]);
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        click(&mut app, egui::Id::new("opacity_mode_combo"));
        frame(&mut app, vec![]);
        click(
            &mut app,
            egui::Id::new(("opacity_mode", OpacityMode::PerStroke as u8)),
        );
        assert_eq!(app.brush.opacity_mode, OpacityMode::PerStroke);
        app.brush.operation = BrushOperation::Blend;
        click(&mut app, egui::Id::new("opacity_mode_combo"));
        assert_eq!(app.brush.opacity_mode, OpacityMode::PerStroke);
        assert!(!ctx.any_popup_open());
        assert_eq!(app.documents.active_session.document, original);
        assert_eq!(Property::Flow.label(), "브러시 농도");
        assert!(Category::Tip.properties().contains(&Property::Flow));
        assert!(!Category::Ink.properties().contains(&Property::Flow));
    }

    #[test]
    fn spacing_dynamics_button_retains_automatic_values_and_footer_is_visible()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.brush.pressure_spacing = true;
        app.brush.spacing_curve = [1., 0.8, 0.5, 0.2, 0.].into();
        let original = app.brush.clone();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let mut clicked = false;
        let mut frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    clicked = property_control(
                        ui,
                        &mut app.brush,
                        Property::Spacing,
                        None,
                        &mut app.brush_details.help,
                    );
                },
            );
            output.textures_delta.clear();
            clicked
        };
        frame(&mut app, vec![]);
        let rect = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::new((
                    "parameter_dynamics",
                    Property::Spacing.label(),
                )))
            })
            .unwrap();
        let button = |pressed| egui::Event::PointerButton {
            pos: rect.center(),
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(rect.center()), button(true)],
        );
        assert!(frame(&mut app, vec![button(false)]));
        app.brush.gap_mode = parfait_core::GapMode::Narrow;
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(rect.center()), button(true)],
        );
        assert!(!frame(&mut app, vec![button(false)]));
        app.brush.gap_mode = parfait_core::GapMode::Fixed;
        assert!(app.brush == original);
        app.brush_details.dynamics = Some(Property::Spacing);
        for _ in 0..3 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        }
        let (plot, close) = app.brush_details.dynamics_targets.unwrap();
        assert!(screen.contains_rect(plot));
        assert!(screen.contains_rect(close));
        assert!(app.brush == original);
        assert_eq!(app.documents.active_session.document, artwork);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| app.brush_details_ui(ui.ctx()),
        );
        output.textures_delta.clear();
        assert!(app.brush_details.dynamics.is_none());
    }

    #[test]
    fn ink_operation_controls_and_pins_survive_preset_save_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        app.brush_details.open = true;
        app.brush_details.category = Category::Ink;
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        let click = |app: &mut Parfait, rect: egui::Rect| {
            assert!(screen.contains_rect(rect));
            let event = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            frame(
                app,
                vec![egui::Event::PointerMoved(rect.center()), event(true)],
            );
            frame(app, vec![event(false)]);
            frame(app, vec![]);
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        for (label, operation, property) in [
            ("혼색", BrushOperation::Blend, Property::Stretch),
            ("손가락", BrushOperation::Smudge, Property::Stretch),
            ("부분 흐리기", BrushOperation::Blur, Property::BlurRadius),
        ] {
            let combo = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::new(
                        "operation_combo",
                    ))
                })
                .unwrap();
            click(&mut app, combo);
            let target = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::new((
                        "operation_choice",
                        label,
                    )))
                })
                .unwrap();
            click(&mut app, target);
            assert_eq!(app.brush.operation(), operation);
            let eye = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::new((
                        "brush_property_pin",
                        property as usize,
                    )))
                })
                .unwrap();
            let was_visible = app.brush_details.properties.visibility(property);
            click(&mut app, eye);
            assert_ne!(
                app.brush_details.properties.visibility(property),
                was_visible
            );
            if was_visible {
                click(&mut app, eye);
            }
            assert!(app.brush_details.properties.visibility(property));
            if operation == BrushOperation::Blur {
                assert!(!property.enabled(&app.brush));
                app.brush.blur_radius = 17.;
                let automatic = ctx
                    .data(|data| {
                        data.get_temp::<egui::Rect>(egui::Id::new(
                            "automatic_blur_size",
                        ))
                    })
                    .unwrap();
                click(&mut app, automatic);
                assert!(!app.brush.blur_automatic);
                assert!(property.enabled(&app.brush));
                assert_eq!(app.brush.blur_radius, 17.);
            }
        }
        app.save_current_preset();
        app.brush_details.properties = Default::default();
        app.brush.blur_radius = 1.;
        app.brush_details.help = Some(Property::Stretch);
        app.restore_current_preset();
        assert!(app.brush_details.help.is_none());
        assert_eq!(app.brush.blur_radius, 17.);
        assert!(app.brush_details.properties.visibility(Property::Stretch));
        assert!(app.brush_details.properties.visibility(Property::BlurRadius));
        assert_eq!(app.documents.active_session.document, artwork);
        app.persist_preferences(true);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(restored.brush.operation(), BrushOperation::Blur);
        assert_eq!(restored.brush.blur_radius, 17.);
        assert!(
            restored.brush_details.properties.visibility(Property::BlurRadius)
        );
    }

    #[test]
    fn property_actions_are_below_settings_and_detail_footer_stays_on_one_row()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(
                            egui::Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(210., 600.),
                            ),
                        ),
                        |ui| {
                            ui.set_width(210.);
                            app.brush_properties_ui(ui, 310.);
                        },
                    );
                });
            },
        );
        output.textures_delta.clear();
        let actions: Vec<egui::Rect> = [
            "보조 도구 상세",
            "저장된 브러시와 표시 항목으로 복원",
            "브러시 설정과 표시 항목 저장",
        ]
        .iter()
        .map(|label| {
            ctx.data(|data| {
                data.get_temp(egui::Id::new(("flat_icon", *label))).unwrap()
            })
        })
        .collect();
        assert!(
            actions
                .iter()
                .all(|rect| rect.top() > 220. && rect.height() == 24.)
        );
        assert!(
            actions.windows(2).all(|pair| pair[1].right() <= pair[0].left())
        );
        app.brush_details.open = true;
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        }
        let buttons: Vec<egui::Rect> =
            ["닫기", "브러시 저장", "저장 상태 복원"]
                .iter()
                .map(|label| {
                    ctx.data(|data| {
                        data.get_temp(egui::Id::new(("action_button", *label)))
                            .unwrap()
                    })
                })
                .collect();
        assert!(buttons.iter().all(|rect| {
            ctx.content_rect().contains_rect(*rect)
                && rect.height() == 24.
                && rect.center().y == buttons[0].center().y
        }));
        assert!(
            buttons.windows(2).all(|pair| pair[1].right() <= pair[0].left())
        );
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn stroke_controls_and_close_are_reachable_at_minimum_window_size() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.brush_details.open_stroke_settings();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        for label in ["고정", "넓게", "표준", "좁게"] {
            assert!(
                screen.contains_rect(
                    ctx.data(|data| data.get_temp::<egui::Rect>(
                        egui::Id::new(("gap_mode", label))
                    ))
                    .unwrap()
                )
            );
        }
        let close = ctx
            .data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::new("detail_close"))
            })
            .unwrap();
        assert!(screen.contains_rect(close));
        let event = |pressed| egui::Event::PointerButton {
            pos: close.center(),
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(close.center()), event(true)],
        );
        frame(&mut app, vec![event(false)]);
        assert!(!app.brush_details.dialog_open());
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn free_curve_dialog_keeps_close_visible_after_adding_a_point_at_minimum_window_size()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.brush_details.open_pressure_dynamics();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let (plot, close) = app.brush_details.dynamics_targets.unwrap();
        assert!(screen.contains_rect(close));
        let position = plot.center();
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(position), button(position, true)],
        );
        frame(&mut app, vec![button(position, false)]);
        frame(&mut app, vec![]);
        assert_eq!(app.brush.pressure_curve.points.len(), 3);
        let (_, close) = app.brush_details.dynamics_targets.unwrap();
        assert!(
            screen.contains_rect(close),
            "close button outside screen: {close:?}"
        );
        frame(
            &mut app,
            vec![
                egui::Event::PointerMoved(close.center()),
                button(close.center(), true),
            ],
        );
        frame(&mut app, vec![button(close.center(), false)]);
        assert!(!app.brush_details.dialog_open());
    }

    #[test]
    fn escape_closes_dropdown_before_details_and_keeps_brush_and_artwork() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let brush = app.brush.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.brush_details.open = true;
        app.brush_details.category = Category::Ink;
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        let escape = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        for id in ["operation_combo", "opacity_mode_combo"] {
            let point = ctx
                .data(|data| data.get_temp::<egui::Rect>(egui::Id::new(id)))
                .unwrap()
                .center();
            for pressed in [true, false] {
                frame(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(point),
                        egui::Event::PointerButton {
                            pos: point,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            frame(&mut app, vec![]);
            assert!(ctx.any_popup_open());
            frame(&mut app, vec![escape()]);
            assert!(!egui::Popup::is_any_open(&ctx));
            assert!(app.brush_details.open);
            // Rendering metadata may retain a closing popup. Memory is the
            // authority for whether it can accept another input next frame.
            frame(&mut app, vec![]);
            assert!(!egui::Popup::is_any_open(&ctx));
        }
        frame(&mut app, vec![escape()]);
        assert!(!app.brush_details.dialog_open());
        assert_eq!(app.documents.active_session.document, artwork);
        assert!(app.brush == brush);
    }

    #[test]
    fn opacity_graph_input_leaves_size_and_spacing_unchanged_and_survives_restart()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let original = app.brush.clone();
        let artwork = app.documents.active_session.document.clone();
        app.brush_details.dynamics = Some(Property::Opacity);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        assert!(
            app.brush == original,
            "opening must not detach legacy pressure"
        );
        let (plot, close) = app.brush_details.dynamics_targets.unwrap();
        assert!(screen.contains_rect(close));
        let position =
            egui::pos2(plot.center().x, plot.top() + plot.height() * 0.2);
        let event = |pressed| egui::Event::PointerButton {
            pos: position,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![egui::Event::PointerMoved(position), event(true)]);
        frame(&mut app, vec![event(false)]);
        let opacity =
            app.brush.opacity_curve.clone().expect("opacity graph input");
        assert!(opacity.sample(0.5) > original.pressure_curve.sample(0.5));
        assert_eq!(app.brush.pressure_curve, original.pressure_curve);
        assert_eq!(app.brush.spacing_curve, original.spacing_curve);
        app.save_current_preset();
        app.brush = original.clone();
        app.restore_current_preset();
        assert_eq!(app.brush.opacity_curve.as_ref(), Some(&opacity));
        app.persist_preferences(true);
        drop(app);
        let reopened = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(reopened.brush.opacity_curve.as_ref(), Some(&opacity));
        assert_eq!(reopened.brush.pressure_curve, original.pressure_curve);
        assert_eq!(reopened.brush.spacing_curve, original.spacing_curve);
        assert_eq!(reopened.documents.active_session.document, artwork);
    }

    #[test]
    fn dynamics_escape_dismisses_child_before_details_and_preserves_saved_response()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.brush_details.open = true;
        app.brush_details.open_pressure_dynamics();
        app.brush.pressure_curve = [0., 0.1, 0.4, 0.8, 1.].into();
        app.save_current_preset();
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        let escape = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![escape()]);
        assert!(app.brush_details.open);
        assert!(app.brush_details.dynamics.is_none());
        frame(&mut app, vec![]);
        frame(&mut app, vec![escape()]);
        assert!(!app.brush_details.dialog_open());
        assert_eq!(app.documents.active_session.document, artwork);
        app.brush.pressure_curve = Default::default();
        app.restore_current_preset();
        assert_eq!(
            app.brush.pressure_curve,
            parfait_core::ResponseCurve::from([0., 0.1, 0.4, 0.8, 1.])
        );
        app.persist_preferences(true);
        drop(app);
        let reopened = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(
            reopened.brush.pressure_curve,
            parfait_core::ResponseCurve::from([0., 0.1, 0.4, 0.8, 1.])
        );
    }

    #[test]
    fn eye_button_changes_only_layout_and_saved_presets_restore_it_after_restart()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let brush = app.brush.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.brush_details.open = true;
        app.brush_details.category = Category::Stroke;
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let target = app
            .brush_details
            .pin_targets
            .iter()
            .find(|(property, _)| *property == Property::Spacing)
            .unwrap()
            .1;
        assert!(ctx.content_rect().contains_rect(target));
        let event = |pressed| egui::Event::PointerButton {
            pos: target.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![egui::Event::PointerMoved(target.center()), event(true)],
        );
        frame(&mut app, vec![event(false)]);
        assert!(
            app.brush_details.properties.visible[Property::Spacing as usize]
        );
        assert!(app.brush == brush);
        assert_eq!(app.documents.active_session.document, artwork);
        assert!(app.preset_modified());
        app.save_current_preset();
        app.brush_details.properties = Default::default();
        app.restore_current_preset();
        assert!(
            app.brush_details.properties.visible[Property::Spacing as usize]
        );
        app.select_brush_group(crate::brushes::BrushGroup::Eraser);
        assert!(
            !app.brush_details.properties.visible[Property::Spacing as usize]
        );
        app.select_brush_group(crate::brushes::BrushGroup::Ink);
        assert!(
            app.brush_details.properties.visible[Property::Spacing as usize]
        );
        app.persist_preferences(true);
        assert!(app.error.is_none());
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(
            restored.brush_details.properties.visible
                [Property::Spacing as usize]
        );
        assert!(
            restored.presets[0].properties.visible[Property::Spacing as usize]
        );
        let mut old: serde_json::Value =
            serde_json::from_str(&restored.saved_preferences_json()).unwrap();
        old.as_object_mut().unwrap().remove("property_layout");
        for preset in old["presets"].as_array_mut().unwrap() {
            preset.as_object_mut().unwrap().remove("properties");
        }
        drop(restored);
        parfait_storage::save_preferences(
            &dir.path().join("preferences.sqlite"),
            &serde_json::to_string(&old).unwrap(),
        )
        .unwrap();
        let legacy = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!legacy.preferences_read_failed);
        assert_eq!(legacy.brush_details.properties, PropertyLayout::default());
        assert_eq!(legacy.presets[0].properties, PropertyLayout::default());
    }

    #[test]
    fn categories_preview_cache_and_escape_preserve_artwork_and_edits() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document = Document::new(16, 16);
        let before = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        app.brush_details.open = true;
        for category in Category::ALL {
            app.brush_details.category = category;
            frame(&mut app, vec![]);
            assert!(app.brush.validate());
            assert_eq!(app.documents.active_session.document, before);
            assert_eq!(app.brush_details.category_targets.len(), 6);
            assert!(
                app.brush_details
                    .category_targets
                    .iter()
                    .all(|rect| ctx.content_rect().contains_rect(*rect))
            );
            assert!(
                app.brush_details
                    .category_targets
                    .windows(2)
                    .all(|pair| pair[0].bottom() <= pair[1].top())
            );
        }
        let texture = app.brush_details.preview.as_ref().unwrap().1.id();
        app.brush.size = 42.;
        frame(&mut app, vec![]);
        let (cached, current_texture) =
            app.brush_details.preview.as_ref().unwrap();
        assert_eq!(current_texture.id(), texture);
        assert_eq!(cached.size, 42.);
        app.save_current_preset();
        assert_eq!(
            app.presets
                .iter()
                .find(|preset| preset.name == app.tip_name)
                .unwrap()
                .brush
                .size,
            42.
        );
        frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert!(!app.brush_details.open);
        assert_eq!(app.brush.size, 42.);
        assert_eq!(app.documents.active_session.document, before);
    }
}
