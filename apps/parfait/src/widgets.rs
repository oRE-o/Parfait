//! Compact palette controls with bundled Font Awesome Free icons shared by the desktop palettes.
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

pub(crate) mod dialog_keys;
mod numeric;
mod wheel;
pub(crate) use numeric::NumericField;
pub(crate) mod tool_icons;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Export(&'static str),
    Properties,
    Sizes,
    ToolSliders,
    LayerProperties,
    LayerDetails,
    LayerDraft,
    Raster,
    MaskOutside,
    MaskInside,
    MaskHideAll,
    MaskEnabled,
    MaskOverlay,
    Palette,
    Navigator,
    Layers,
    Swatches,
    History,
    Quick,
    Alignment,
    Information,
    Tools,
    Preferences,
    Keyboard,
    Grid,
    Ruler,
    FolderPlus,
    Rename,
    SaveAs,
    Import,
    ImportBrushes,
    DefineBrush,
    ExportBrushSet,
    ExportBrush,
    PreferencePresets,
    ShortcutPresets,
    ToolKeyPresets,
    Display,
    Clock,
    Mix,
    Controller,
    Shield,
    Bar,
    Guide,
    Windows,
    WorkspacePresets,
    WorkspaceFiles,
    CanvasTabs,
    Scrollbars,
    SwapDimensions,
    MatchCanvas,
    PsdFile,
    PreviousCanvas,
    NextCanvas,
    IllustrationWorkspace,
    ComicWorkspace,
    RegisterWorkspace,
    PreviousWorkspace,
    SelectAll,
    Deselect,
    InvertSelection,
    GrowSelection,
    ShrinkSelection,
    ClearTarget,
    ClearOutside,
    ScaleRotate,
    Feather,
    InsideBorder,
    SaveSelection,
    ColorChannels,
    ColorValue,
    SwitchInk,
    TransparentInk,
    QuickMenu,
    About,
    PenPresets,
    Grip,
    Pen,
    Pencil,
    Brush,
    Airbrush,
    Eye,
    EyeSlash,
    Eraser,
    Hand,
    Picker,
    Plus,
    Minus,
    Fit,
    AutoFit,
    Undo,
    Redo,
    Save,
    Folder,
    Copy,
    Clipboard,
    Cut,
    Crop,
    Trash,
    Up,
    Down,
    Lock,
    Unlock,
    Check,
    Close,
    Maximize,
    Restore,
    ZoomIn,
    ZoomOut,
    Search,
    Favorite,
    More,
    Material,
    Settings,
    Blend,
    Transfer,
    Merge,
    AlphaLock,
    Clipping,
    Reference,
    NewLayer,
    LayerMask,
    Text,
    Vector,
    Move,
    Select,
    SelectEllipse,
    SelectLasso,
    SelectPolygon,
    SelectionPen,
    SelectionEraser,
    SelectionNew,
    SelectionAdd,
    SelectionSubtract,
    SelectionIntersect,
    Magic,
    Fill,
    Gradient,
    Shape,
    Line,
    Rectangle,
    Ellipse,
    Rotate,
    Refresh,
    ResetTransform,
    ActualSize,
    DoubleSize,
    ViewLeft,
    ViewRight,
    ViewAngle(&'static str),
    CanvasLeft,
    CanvasRight,
    CanvasHalf,
    CanvasFlipX,
    CanvasFlipY,
    BrushSmaller,
    BrushLarger,
    FlipHorizontal,
    FlipVertical,
}
impl Icon {
    pub fn glyph(self) -> &'static str {
        match self {
            Icon::Properties => "\u{f1de}",
            Icon::MaskEnabled => "\u{f205}",
            Icon::MaskOverlay => "\u{f24d}",
            Icon::LayerProperties => "\u{f022}",
            Icon::ToolSliders => "\u{f012}",
            Icon::Sizes => "\u{f192}",
            Icon::Palette => "\u{f53f}",
            Icon::Navigator => "\u{f14e}",
            Icon::Layers => "\u{f5fd}",
            Icon::Swatches => "\u{f5c3}",
            Icon::History => "\u{f1da}",
            Icon::Quick => "\u{f0e7}",
            Icon::Alignment => "\u{f036}",
            Icon::Information => "\u{f05a}",
            Icon::Tools => "\u{f7d9}",
            Icon::ColorChannels => "\u{f080}",
            Icon::ColorValue => "\u{f292}",
            Icon::QuickMenu => "\u{f0ca}",
            Icon::About => "\u{f059}",
            Icon::PenPresets => "\u{f56b}",
            Icon::Preferences => "\u{f013}",
            Icon::Keyboard => "\u{f11c}",
            Icon::Grid => "\u{f00a}",
            Icon::Ruler => "\u{f545}",
            Icon::FolderPlus => "\u{f65e}",
            Icon::Rename => "\u{f304}",
            Icon::SaveAs => "\u{f56e}",
            Icon::Import => "\u{f56f}",
            Icon::Display => "\u{f390}",
            Icon::Clock => "\u{f017}",
            Icon::Mix => "\u{f5c7}",
            Icon::Controller => "\u{f11b}",
            Icon::Shield => "\u{f3ed}",
            Icon::Bar => "\u{f0c9}",
            Icon::Guide => "\u{f02d}",
            Icon::Windows => "\u{f009}",
            Icon::Cut => "\u{f0c4}",
            Icon::Crop => "\u{f125}",
            Icon::Text => "\u{f031}",
            Icon::Vector => "\u{f5cb}",
            Icon::Move => "\u{f0b2}",
            Icon::Select => "",
            Icon::Magic => "\u{e2ca}",
            Icon::Fill => "\u{f576}",
            Icon::Gradient => "\u{f042}",
            Icon::Shape => "\u{f61f}",
            Icon::Rotate => "\u{f2f1}",
            Icon::Refresh => "\u{f021}",
            Icon::Grip => "\u{f58e}",
            Icon::Pen => "\u{f5ad}",
            Icon::Pencil => "\u{f303}",
            Icon::Brush => "\u{f55d}",
            Icon::Airbrush => "\u{f5bd}",
            Icon::Eye => "\u{f06e}",
            Icon::EyeSlash => "\u{f070}",
            Icon::Eraser => "\u{f12d}",
            Icon::Hand => "\u{f256}",
            Icon::Picker => "\u{f1fb}",
            Icon::Plus => "\u{002b}",
            Icon::Minus => "\u{f068}",
            Icon::Fit => "\u{f065}",
            Icon::Undo => "\u{f2ea}",
            Icon::Redo => "\u{f2f9}",
            Icon::Save => "\u{f0c7}",
            Icon::Folder => "\u{f07c}",
            Icon::Copy => "\u{f0c5}",
            Icon::Clipboard => "\u{f0ea}",
            Icon::Trash => "\u{f2ed}",
            Icon::Up => "\u{f062}",
            Icon::Down => "\u{f063}",
            Icon::Lock => "\u{f023}",
            Icon::Unlock => "\u{f09c}",
            Icon::Check => "\u{f00c}",
            Icon::Close => "\u{f00d}",
            Icon::Maximize => "\u{f2d0}",
            Icon::Restore => "\u{f2d2}",
            Icon::ZoomIn => "\u{f00e}",
            Icon::ZoomOut => "\u{f010}",
            Icon::Line => "\u{f715}",
            Icon::Rectangle => "\u{f5cb}",
            Icon::Ellipse => "\u{f111}",
            Icon::Search => "\u{f002}",
            Icon::Favorite => "\u{f005}",
            Icon::More => "\u{f141}",
            Icon::Material => "\u{f03e}",
            Icon::Settings => "\u{f0ad}",
            Icon::Blend => "\u{f043}",
            Icon::Export(_)
            | Icon::DefineBrush
            | Icon::ExportBrushSet
            | Icon::ExportBrush
            | Icon::ImportBrushes
            | Icon::PreferencePresets
            | Icon::ShortcutPresets
            | Icon::ToolKeyPresets
            | Icon::WorkspacePresets
            | Icon::WorkspaceFiles
            | Icon::AutoFit
            | Icon::CanvasTabs
            | Icon::Scrollbars
            | Icon::SwitchInk
            | Icon::TransparentInk
            | Icon::SwapDimensions
            | Icon::MatchCanvas
            | Icon::PsdFile
            | Icon::NextCanvas
            | Icon::PreviousCanvas
            | Icon::IllustrationWorkspace
            | Icon::ComicWorkspace
            | Icon::RegisterWorkspace
            | Icon::PreviousWorkspace
            | Icon::SelectAll
            | Icon::Deselect
            | Icon::InvertSelection
            | Icon::GrowSelection
            | Icon::ShrinkSelection
            | Icon::ClearTarget
            | Icon::ClearOutside
            | Icon::ScaleRotate
            | Icon::ResetTransform
            | Icon::Feather
            | Icon::InsideBorder
            | Icon::SaveSelection
            | Icon::Transfer
            | Icon::Merge
            | Icon::AlphaLock
            | Icon::Clipping
            | Icon::Reference
            | Icon::LayerDetails
            | Icon::LayerDraft
            | Icon::Raster
            | Icon::MaskOutside
            | Icon::MaskInside
            | Icon::MaskHideAll
            | Icon::NewLayer
            | Icon::LayerMask
            | Icon::SelectEllipse
            | Icon::SelectLasso
            | Icon::SelectPolygon
            | Icon::SelectionPen
            | Icon::SelectionEraser
            | Icon::SelectionNew
            | Icon::SelectionAdd
            | Icon::SelectionSubtract
            | Icon::SelectionIntersect
            | Icon::ActualSize
            | Icon::DoubleSize
            | Icon::ViewLeft
            | Icon::ViewRight
            | Icon::ViewAngle(_)
            | Icon::CanvasLeft
            | Icon::CanvasRight
            | Icon::CanvasHalf
            | Icon::CanvasFlipX
            | Icon::CanvasFlipY
            | Icon::BrushSmaller
            | Icon::BrushLarger
            | Icon::FlipHorizontal
            | Icon::FlipVertical => "",
        }
    }
}

/// The same two choices are available when inspecting and writing a PSD.
pub(crate) fn psd_mode(
    ui: &mut egui::Ui,
    layered: &mut bool,
    has_layers: bool,
    has_merged: bool,
) -> bool {
    let old = *layered;
    let choices = [
        (
            true,
            has_layers,
            Icon::Layers,
            "레이어 유지",
            "레이어 구성을 유지합니다 · Keep layers",
        ),
        (
            false,
            has_merged,
            Icon::Material,
            "통합 이미지",
            "한 장의 이미지로 합칩니다 · Merged image",
        ),
    ];
    ui.horizontal_wrapped(|ui| {
        for (layers, available, icon, label, tip) in choices {
            let glyph = egui::RichText::new(icon.glyph())
                .family(egui::FontFamily::Name("icons".into()));
            let button = egui::Button::new((glyph, label))
                .selected(*layered == layers)
                .min_size(egui::vec2(0., 28.));
            let response = ui
                .add_enabled(available, button)
                .on_hover_text(tip)
                .on_disabled_hover_text(
                    "이 파일에서 사용할 수 없는 방식입니다 · Unavailable",
                );
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    response.enabled(),
                    *layered == layers,
                    format!("{label} · {tip}"),
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("psd_mode", layers)),
                    response.rect,
                )
            });
            if response.clicked() {
                *layered = layers;
            }
        }
    });
    old != *layered
}

/// Keep a visible verb alongside the symbol for actions with consequences.
pub(crate) fn labeled_action(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    hint: &str,
    primary: bool,
    enabled: bool,
) -> egui::Response {
    let glyph = egui::RichText::new(icon.glyph())
        .family(egui::FontFamily::Name("icons".into()));
    let button =
        egui::Button::new((glyph, label)).min_size(egui::vec2(0., 25.));
    let response = ui.add_enabled(enabled, style_action(ui, button, primary));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            response.enabled(),
            format!("{label} · {hint}"),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("action_button", label)), response.rect)
    });
    response.on_hover_text(hint)
}

pub fn action_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
) -> egui::Response {
    dialog_button(ui, label, width, false)
}

pub fn primary_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
) -> egui::Response {
    dialog_button(ui, label, width, true)
}

fn dialog_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    primary: bool,
) -> egui::Response {
    let button = style_action(ui, egui::Button::new(label), primary);
    let response = ui.add_sized([width, 24.], button);
    #[cfg(test)]
    ui.data_mut(|data| {
        data.insert_temp(egui::Id::new(("action_button", label)), response.rect)
    });
    response
}

fn style_action<'a>(
    ui: &egui::Ui,
    mut button: egui::Button<'a>,
    primary: bool,
) -> egui::Button<'a> {
    if primary && !crate::theme::classic_defaults(ui) {
        button = button
            .fill(ui.visuals().selection.bg_fill)
            .stroke(ui.visuals().selection.stroke);
    }
    button
}

pub fn action_row<Result>(
    ui: &mut egui::Ui,
    contents: impl FnOnce(&mut egui::Ui) -> Result,
) -> egui::InnerResponse<Result> {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            ui.spacing_mut().interact_size.y = 24.;
            contents(ui)
        })
        .inner
    })
}

/// Preserve the last position even when press/move/release arrive in one frame.
pub(crate) fn track_pointer(
    ui: &egui::Ui,
    id: egui::Id,
    rect: Rect,
) -> Option<f32> {
    track_pointer_in(ui, id, rect, rect)
}
pub(crate) fn track_pointer_in(
    ui: &egui::Ui,
    id: egui::Id,
    rect: Rect,
    hit_rect: Rect,
) -> Option<f32> {
    track_axis(ui, id, rect, hit_rect, false)
}

pub(crate) fn track_axis(
    ui: &egui::Ui,
    id: egui::Id,
    rect: Rect,
    hit_rect: Rect,
    vertical: bool,
) -> Option<f32> {
    let fraction = |p: Pos2| {
        if vertical {
            (rect.bottom() - p.y) / rect.height()
        } else {
            (p.x - rect.left()) / rect.width()
        }
        .clamp(0., 1.)
    };
    let key = id.with("ordered_track");
    let mut active = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let transform = ui.ctx().layer_transform_from_global(ui.layer_id());
    let local = |p: Pos2| transform.map_or(p, |t| t * p);
    let mut value = None;
    let enabled = ui.is_enabled() && ui.input(|i| i.focused);
    active &= enabled;
    let layer_matches =
        ui.input(|i| i.pointer.press_origin()).is_none_or(|p| {
            ui.ctx().layer_id_at(p).is_none_or(|layer| layer == ui.layer_id())
        });
    ui.input(|input| {
        for event in &input.events {
            match *event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } => {
                    let point = local(pos);
                    active = enabled
                        && hit_rect.contains(point)
                        && ui.clip_rect().contains(point)
                        && layer_matches;
                    if active {
                        value = Some(fraction(point));
                    }
                }
                egui::Event::PointerMoved(pos) if active => {
                    value = Some(fraction(local(pos)));
                }
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if active => {
                    value = Some(fraction(local(pos)));
                    active = false;
                }
                egui::Event::PointerGone
                | egui::Event::WindowFocused(false) => {
                    active = false;
                    value = None;
                }
                egui::Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    ..
                } => {
                    active = false;
                    value = None;
                }
                _ => {}
            }
        }
        active &= input.pointer.primary_down() && enabled;
    });
    ui.data_mut(|d| d.insert_temp(key, active));
    value
}

pub(crate) fn numeric_slider<N: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    label: &str,
    decimals: usize,
    suffix: &str,
) -> egui::Response {
    ui.push_id(label, |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            ui.add(egui::Label::new(label).truncate());
            ui.horizontal(|ui| {
                // Leave room for four-digit millisecond values at larger UI sizes.
                let number_width = if matches!(suffix, " ms" | " px") {
                    (ui.text_style_height(&egui::TextStyle::Button) * 4.2)
                        .max(64.)
                } else {
                    // Fit signed decimals such as −179.95 at large UI sizes.
                    (egui::TextStyle::Monospace.resolve(ui.style()).size * 4.25)
                        .max(64.)
                };
                ui.spacing_mut().slider_width = (ui.available_width()
                    - number_width
                    - ui.spacing().item_spacing.x)
                    .max(24.);
                ui.spacing_mut().slider_rail_height = 3.;
                let mut slider = ui
                    .add(
                        egui::Slider::new(value, range.clone())
                            .show_value(false)
                            .clamping(egui::SliderClamping::Edits)
                            .max_decimals(decimals)
                            .handle_shape(egui::style::HandleShape::Rect {
                                aspect_ratio: 0.25,
                            })
                            .trailing_fill(false),
                    )
                    .on_hover_text(label);
                if let Some(f) = track_pointer(ui, slider.id, slider.rect) {
                    let next = N::from_f64(
                        range.start().to_f64()
                            + (range.end().to_f64() - range.start().to_f64())
                                * f64::from(f),
                    );
                    if next.to_f64() != value.to_f64() {
                        *value = next;
                        slider.mark_changed();
                    }
                }
                let speed =
                    (range.end().to_f64() - range.start().to_f64()) / 200.;
                let number = ui
                    .add_sized(
                        [number_width, 22.],
                        egui::DragValue::new(value)
                            .range(range)
                            .speed(speed)
                            .max_decimals(decimals)
                            .suffix(suffix),
                    )
                    .on_hover_text(label);
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(("numeric_slider", label)),
                        (slider.rect, number.rect),
                    );
                });
                slider.union(number)
            })
            .inner
        })
        .inner
    })
    .inner
}

pub fn menu_item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
) -> egui::Response {
    let response = ui.add(egui::Button::new(label).shortcut_text(shortcut));
    #[cfg(test)]
    ui.data_mut(|data| {
        data.insert_temp(egui::Id::new(("menu_item", label)), response.rect)
    });
    response
}

pub fn menu_toggle(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    selected: bool,
) -> egui::Response {
    let check =
        egui::RichText::new(if selected { "\u{f14a}" } else { "\u{f0c8}" })
            .family(egui::FontFamily::Name("icons".into()));
    let response =
        ui.add(egui::Button::new((check, label)).shortcut_text(shortcut));
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    response
}

pub fn icon(
    ui: &mut egui::Ui,
    kind: Icon,
    selected: bool,
    label: &str,
) -> egui::Response {
    icon_button(ui, kind, selected, label, false)
}

pub(crate) fn icon_button(
    ui: &mut egui::Ui,
    kind: Icon,
    selected: bool,
    label: &str,
    dropdown: bool,
) -> egui::Response {
    let width = if dropdown { 38. } else { 25. };
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, 25.), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    let visuals = ui.style().interact_selectable(&response, selected);
    let hot = response.hovered()
        || response.has_focus()
        || response.is_pointer_button_down_on();
    if selected || hot || crate::theme::classic_defaults(ui) {
        ui.painter().rect(
            rect.shrink(1.),
            visuals.corner_radius,
            if selected {
                ui.visuals().selection.bg_fill
            } else {
                visuals.weak_bg_fill
            },
            if response.has_focus() {
                ui.visuals().selection.stroke
            } else {
                visuals.bg_stroke
            },
            egui::StrokeKind::Inside,
        );
    }
    let slot = Rect::from_min_size(rect.min, Vec2::splat(25.));
    paint_flat_icon(ui, slot, kind, selected, 24.);
    if dropdown {
        let center = rect.right_center() - egui::vec2(8., 0.);
        dropdown_mark(ui, center, visuals.fg_stroke.color);
    }
    response.on_hover_text(label)
}

pub(crate) fn dropdown_mark(
    ui: &egui::Ui,
    center: egui::Pos2,
    color: egui::Color32,
) {
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            center + egui::vec2(-4., -2.),
            center + egui::vec2(4., -2.),
            center + egui::vec2(0., 2.),
        ],
        color,
        egui::Stroke::NONE,
    ));
}

pub(crate) fn paint_flat_icon(
    ui: &egui::Ui,
    rect: Rect,
    kind: Icon,
    selected: bool,
    side: f32,
) {
    // egui already fades a disabled painter, so avoid dimming the icon twice.
    let color = if !ui.is_enabled() {
        crate::theme::tone(ui, 100, ui.visuals().weak_text_color())
    } else if selected {
        crate::theme::tone(ui, 239, ui.visuals().selection.stroke.color)
    } else {
        crate::theme::tone(ui, 196, ui.visuals().text_color())
    };
    // A hollow star is available to save. A filled star is already saved.
    if kind == Icon::Favorite && !selected {
        let points = (0..10)
            .map(|i| {
                let angle = (i as f32 * 0.2 - 0.5) * std::f32::consts::PI;
                let radius = if i % 2 == 0 { 0.32 } else { 0.165 };
                rect.center() + egui::Vec2::angled(angle) * (side * radius)
            })
            .collect();
        ui.painter()
            .add(egui::Shape::closed_line(points, Stroke::new(1.35, color)));
        return;
    }
    if tool_icons::paint(ui.painter(), rect, kind, color, side) {
        return;
    }
    if matches!(kind, Icon::NewLayer | Icon::LayerMask) {
        let center = rect.center();
        let stroke = Stroke::new(1.2, color);
        let outline = Rect::from_center_size(center, egui::vec2(16., 15.));
        if matches!(kind, Icon::LayerMask) {
            ui.painter().rect_filled(outline, 1., color);
            ui.painter().circle_filled(center, 5., ui.visuals().panel_fill);
        } else {
            ui.painter().rect_stroke(
                outline,
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            let badge = center + egui::vec2(6., 5.);
            ui.painter().circle_filled(badge, 4.5, ui.visuals().panel_fill);
            ui.painter().circle_stroke(badge, 4., stroke);
            ui.painter().line_segment(
                [badge - egui::vec2(2.5, 0.), badge + egui::vec2(2.5, 0.)],
                stroke,
            );
            ui.painter().line_segment(
                [badge - egui::vec2(0., 2.5), badge + egui::vec2(0., 2.5)],
                stroke,
            );
        }
        return;
    }
    if matches!(kind, Icon::Reference) {
        let center = rect.center();
        let stroke = Stroke::new(1.3, color);
        for (start, end) in [
            ((-4., 7.), (-2., -2.)),
            ((-2., -2.), (2., -2.)),
            ((2., -2.), (4., 7.)),
            ((-6., 7.), (6., 7.)),
            ((-8., -4.), (-5., -4.)),
            ((5., -4.), (8., -4.)),
            ((-7., -8.), (-4., -6.)),
            ((4., -6.), (7., -8.)),
        ] {
            ui.painter().line_segment(
                [
                    center + egui::vec2(start.0, start.1),
                    center + egui::vec2(end.0, end.1),
                ],
                stroke,
            );
        }
        ui.painter().circle_stroke(center - egui::vec2(0., 4.), 2., stroke);
        return;
    }
    if matches!(kind, Icon::Clipping) {
        let center = rect.center();
        let stroke = Stroke::new(1.4, color);
        ui.painter().rect_stroke(
            Rect::from_center_size(
                center + egui::vec2(2., -3.),
                egui::vec2(10., 8.),
            ),
            1.,
            stroke,
            egui::StrokeKind::Inside,
        );
        ui.painter().line_segment(
            [center + egui::vec2(-7., -1.), center + egui::vec2(-7., 6.)],
            stroke,
        );
        ui.painter().line_segment(
            [center + egui::vec2(-7., 6.), center + egui::vec2(6., 6.)],
            stroke,
        );
        ui.painter().line_segment(
            [center + egui::vec2(3., 3.), center + egui::vec2(6., 6.)],
            stroke,
        );
        return;
    }
    if matches!(kind, Icon::AlphaLock) {
        let origin = rect.center() - egui::vec2(8., 8.);
        for row in 0..4 {
            for column in 0..4 {
                if (row + column) % 2 == 0 {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            origin
                                + egui::vec2(
                                    column as f32 * 3.,
                                    row as f32 * 3.,
                                ),
                            Vec2::splat(3.),
                        ),
                        0.,
                        color.gamma_multiply(0.65),
                    );
                }
            }
        }
        let lock = Rect::from_min_size(
            rect.center() + egui::vec2(-1., -1.),
            egui::vec2(8., 8.),
        );
        ui.painter().rect_filled(lock, 1., color);
        ui.painter().rect_stroke(
            lock.translate(egui::vec2(0., -4.)).shrink2(egui::vec2(1., 0.)),
            3.,
            Stroke::new(1.3, color),
            egui::StrokeKind::Inside,
        );
        return;
    }
    if matches!(kind, Icon::Transfer | Icon::Merge) {
        let point = |column: f32, row: f32| {
            rect.min + egui::vec2(column, row) * (side / 22.)
        };
        let stroke = Stroke::new(1.2, color);
        for (left, top) in [(4., 3.), (2., 7.)] {
            ui.painter().rect_stroke(
                Rect::from_min_max(
                    point(left, top),
                    point(left + 9., top + 11.),
                ),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        ui.painter().line_segment([point(17., 4.), point(17., 17.)], stroke);
        ui.painter().line_segment([point(14., 14.), point(17., 17.)], stroke);
        ui.painter().line_segment([point(17., 17.), point(20., 14.)], stroke);
        if matches!(kind, Icon::Merge) {
            ui.painter()
                .line_segment([point(13., 20.), point(21., 20.)], stroke);
        }
        return;
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        kind.glyph(),
        egui::FontId::new(
            (side * 0.6).max(12.),
            egui::FontFamily::Name("icons".into()),
        ),
        color,
    );
}

pub fn flat_icon(
    ui: &mut egui::Ui,
    kind: Icon,
    selected: bool,
    label: &str,
    side: f32,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    #[cfg(test)]
    ui.data_mut(|data| {
        data.insert_temp(egui::Id::new(("flat_icon", label)), rect)
    });
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    let highlighted = response.hovered()
        || response.has_focus()
        || response.is_pointer_button_down_on();
    if selected || highlighted {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect_filled(
            rect.shrink(1.),
            visuals.corner_radius,
            if selected {
                ui.visuals().selection.bg_fill
            } else {
                visuals.weak_bg_fill
            },
        );
        ui.painter().rect_stroke(
            rect.shrink(1.),
            visuals.corner_radius,
            if response.has_focus() {
                ui.visuals().selection.stroke
            } else {
                visuals.bg_stroke
            },
            egui::StrokeKind::Inside,
        );
    }
    if selected && side >= 20. {
        ui.painter().vline(
            rect.left() + 2.,
            rect.shrink(6.).y_range(),
            Stroke::new(2., ui.visuals().selection.stroke.color),
        );
    }
    paint_flat_icon(ui, rect, kind, selected, side);
    response.on_hover_text(label)
}

// A fixed right-hand column keeps adjacent strokes aligned. Long names and
// narrow cells use the full available width on a second line.
fn brush_sample_layout(
    r: Rect,
    mark: Rect,
    text: Vec2,
    stroke: bool,
    classic: bool,
) -> (Pos2, Rect) {
    let left = mark.right() + 3.;
    let right = r.right() - 5.;
    let inline = egui::pos2(left, r.center().y - text.y * 0.5);
    if !stroke {
        return (inline, mark);
    }
    let sample_width = (r.width() * 0.47).min(118.);
    let start = right - sample_width;
    if !classic && sample_width >= 76. && left + text.x + 6. <= start {
        return (
            inline,
            Rect::from_min_max(
                egui::pos2(start, r.top() + 3.),
                egui::pos2(right, r.bottom() - 3.),
            ),
        );
    }
    let label = egui::pos2(
        if classic { right - text.x } else { left },
        r.bottom() - 2. - text.y,
    );
    let sample = Rect::from_min_max(
        egui::pos2(left, r.top() + 2.),
        egui::pos2(right, label.y - 1.),
    );
    (label, sample)
}

pub fn brush_row(
    ui: &mut egui::Ui,
    r: Rect,
    name: &str,
    selected: bool,
    kind: Icon,
    mode: crate::settings::BrushSamples,
    preview: Option<&egui::TextureHandle>,
) -> egui::Response {
    use crate::settings::BrushSamples;
    let response = ui.interact(r, ui.id().with("preset"), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    if !ui.is_rect_visible(r) {
        return response;
    }
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
    let classic = crate::theme::classic_defaults(ui);
    let v = ui.visuals();
    let radius = if classic { 0. } else { 5. };
    let tile = if classic { r } else { r.shrink2(egui::vec2(0., 0.5)) };
    let hot = response.hovered() || response.has_focus();
    let fill = if selected {
        v.selection.bg_fill
    } else if hot {
        if classic { Color32::from_gray(76) } else { v.widgets.hovered.bg_fill }
    } else if classic {
        Color32::from_gray(61)
    } else {
        v.faint_bg_color
    };
    painter.rect_filled(tile, radius, fill);
    let stroke = mode == BrushSamples::Stroke;
    let side = if mode == BrushSamples::Tip {
        (r.height() - 8.).min(40.).min(r.width() * 0.25)
    } else {
        22.
    };
    let mark = Rect::from_center_size(
        r.left_center() + egui::vec2(5. + side * 0.5, 0.),
        Vec2::splat(side),
    );
    let color = if selected {
        Color32::WHITE
    } else {
        crate::theme::tone(ui, 233, ui.visuals().text_color())
    };
    let text = crate::brushes::fit_brush_name(
        ui,
        name,
        (r.right() - mark.right() - 8.).max(1.),
        egui::TextStyle::Body.resolve(ui.style()),
        color,
    );
    let (label, frame) =
        brush_sample_layout(r, mark, text.size(), stroke, classic);
    if mode != BrushSamples::Tip {
        paint_flat_icon(ui, mark, kind, selected, side);
    }
    if let Some(texture) = preview {
        if frame.is_positive() {
            let size = texture.size_vec2();
            let fitted = size * (frame.size() / size).min_elem();
            painter.image(
                texture.id(),
                Rect::from_center_size(frame.center(), fitted),
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
    }
    painter.galley(label, text, color);
    if selected {
        let pad = if classic { 0. } else { 6. };
        painter.rect_filled(
            Rect::from_min_size(
                r.min + egui::vec2(0., pad),
                egui::vec2(3., r.height() - 2. * pad),
            ),
            if classic { 0. } else { 1.5 },
            v.selection.stroke.color,
        );
    }
    if classic {
        painter.line_segment(
            [r.left_bottom(), r.right_bottom()],
            Stroke::new(1., Color32::from_gray(46)),
        );
    }
    if response.has_focus() || selected && classic {
        painter.rect_stroke(
            tile,
            radius,
            if response.has_focus() {
                Stroke::new(2., Color32::WHITE)
            } else {
                v.selection.stroke
            },
            egui::StrokeKind::Inside,
        );
    }
    response.on_hover_text(name)
}

pub(crate) fn rgb_to_hsv(rgb: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(|v| f32::from(v) / 255.);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0. {
        0.
    } else if max == r {
        ((g - b) / d).rem_euclid(6.) / 6.
    } else if max == g {
        ((b - r) / d + 2.) / 6.
    } else {
        ((r - g) / d + 4.) / 6.
    };
    [h, if max == 0. { 0. } else { d / max }, max]
}
pub(crate) fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.) * 6.;
    let c = v * s;
    let x = c * (1. - (h.rem_euclid(2.) - 1.).abs());
    let rgb = match h as u32 {
        0 => [c, x, 0.],
        1 => [x, c, 0.],
        2 => [0., c, x],
        3 => [0., x, c],
        4 => [x, 0., c],
        _ => [c, 0., x],
    };
    rgb.map(|n| ((n + v - c) * 255.).round().clamp(0., 255.) as u8)
}

pub fn color_wheel_sized(
    ui: &mut egui::Ui,
    channels: &mut [f32; 3],
    max_side: f32,
    transparent: bool,
) -> bool {
    let side = ui.available_width().min(max_side).max(80.);
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
    let c = rect.center();
    let outer = side / 2. - 4.;
    let inner = outer * (84. / 98.);
    let sq = Rect::from_center_size(c, Vec2::splat(inner * 1.32));
    let before = *channels;
    let restore =
        wheel::input(ui, &response, channels, sq, inner, outer, transparent);
    if *channels != before {
        response.mark_changed();
    }
    let [h, s, v] = *channels;
    let hsv = egui::ecolor::Hsva::new(h, s, v, 1.);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Other,
            ui.is_enabled(),
            format!(
                "색상환 · Color wheel · H {:.0}° S {:.0}% V {:.0}%",
                h * 360.,
                s * 100.,
                v * 100.
            ),
        )
    });
    response.on_hover_text("← → 채도 · ↑ ↓ 명도 · Page Up / Down 색상\nShift ×10 · Esc로 드래그 취소\nSaturation / Value / Hue");
    if !ui.is_rect_visible(rect) {
        return restore;
    }
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new("live_wheel"), (rect, sq)));
    let mut mesh = egui::Mesh::default();
    for i in 0..=96 {
        let h = i as f32 / 96.;
        let d = Vec2::angled(h * std::f32::consts::TAU);
        let [r, g, b] = hsv_to_rgb(h, 1., 1.);
        let col = Color32::from_rgb(r, g, b);
        mesh.colored_vertex(c + d * inner, col);
        mesh.colored_vertex(c + d * outer, col);
        if i < 96 {
            let n = i * 2;
            mesh.add_triangle(n, n + 1, n + 2);
            mesh.add_triangle(n + 1, n + 3, n + 2);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    let mut square = egui::Mesh::default();
    for y in 0..=16 {
        for x in 0..=16 {
            let s = x as f32 / 16.;
            let v = 1. - y as f32 / 16.;
            square.colored_vertex(
                egui::pos2(
                    sq.left() + s * sq.width(),
                    sq.top() + (1. - v) * sq.height(),
                ),
                {
                    let rgb = hsv_to_rgb(hsv.h, s, v);
                    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
                },
            );
            if x < 16 && y < 16 {
                let n = y * 17 + x;
                square.add_triangle(n, n + 1, n + 17);
                square.add_triangle(n + 1, n + 18, n + 17);
            }
        }
    }
    ui.painter().add(egui::Shape::mesh(square));
    let direction = Vec2::angled(hsv.h * std::f32::consts::TAU);
    let classic = crate::theme::classic_defaults(ui);
    if !classic {
        ui.painter().rect_stroke(
            sq.expand(0.5),
            0.,
            Stroke::new(1., Color32::from_black_alpha(185)),
            egui::StrokeKind::Outside,
        );
        // An index outside the ring keeps hue visible against a dark swatch.
        let tip = c + direction * (outer - 1.);
        let shoulder = c + direction * (outer + 3.);
        let tangent = direction.rot90() * 4.;
        ui.painter().add(egui::Shape::convex_polygon(
            vec![tip, shoulder + tangent, shoulder - tangent],
            Color32::WHITE,
            Stroke::new(1., Color32::BLACK),
        ));
    }
    let radius = if classic { 4. } else { (outer * 0.072).clamp(3.5, 6.) };
    for point in [
        c + direction * ((inner + outer) / 2.),
        egui::pos2(
            sq.left() + hsv.s * sq.width(),
            sq.bottom() - hsv.v * sq.height(),
        ),
    ] {
        ui.painter().circle_stroke(
            point,
            radius,
            Stroke::new(2.8, Color32::BLACK),
        );
        ui.painter().circle_stroke(
            point,
            radius,
            Stroke::new(1.25, Color32::WHITE),
        );
    }
    restore
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brush_sample_layout_keeps_strokes_clear_of_labels_and_tool_icons() {
        for width in [120., 156., 180., 233., 240.] {
            for (height, font) in [(32., 15.), (40., 15.), (60., 29.)] {
                let row =
                    Rect::from_min_size(Pos2::ZERO, egui::vec2(width, height));
                let icon = Rect::from_center_size(
                    row.left_center() + egui::vec2(16., 0.),
                    Vec2::splat(22.),
                );
                for length in [42., width - 35.] {
                    let size = egui::vec2(length, font);
                    let (pos, frame) =
                        brush_sample_layout(row, icon, size, true, false);
                    let text = Rect::from_min_size(pos, size);
                    assert!(
                        row.contains_rect(frame) && row.contains_rect(text)
                    );
                    assert!(frame.is_positive() && !frame.intersects(text));
                    assert!(!icon.intersects(frame) && !icon.intersects(text));
                    if width >= 230. && length == 42. {
                        assert_eq!(text.center().y, frame.center().y);
                    }
                }
            }
        }
    }

    #[test]
    fn numeric_tracks_use_remaining_width_and_preserve_unedited_precision() {
        for width in [160., 280., 480., 900.] {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let original = 3. / 128.;
            let mut value = original;
            let mut targets = (Rect::NOTHING, Rect::NOTHING);
            for _ in 0..2 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            egui::vec2(1000., 300.),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(
                                Rect::from_min_size(
                                    egui::pos2(8., 8.),
                                    egui::vec2(width, 200.),
                                ),
                            ),
                            |ui| {
                                ui.set_width(width);
                                numeric_slider(
                                    ui,
                                    &mut value,
                                    -1. ..=1.,
                                    "긴 항목명도 숫자와 겹치지 않습니다",
                                    2,
                                    "",
                                );
                                targets = ui.data(|data| {
                                    data.get_temp(egui::Id::new((
                                        "numeric_slider",
                                        "긴 항목명도 숫자와 겹치지 않습니다",
                                    )))
                                    .unwrap()
                                });
                            },
                        );
                    },
                );
                output.textures_delta.clear();
            }
            assert_eq!(
                value, original,
                "Rendering a rounded display must not quantize canvas coordinates"
            );
            let (track, number) = targets;
            assert!(
                (track.width() - (width - 68.)).abs() < 1.,
                "{width}: {targets:?}"
            );
            assert!((number.width() - 64.).abs() < 1.);
            assert!(track.right() < number.left());
            assert!((number.right() - (8. + width)).abs() < 1.);
        }
    }
    #[test]
    fn action_rows_align_equal_height_buttons_to_the_right_without_wrapping() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut targets = Vec::new();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(380., 100.),
                        )),
                        |ui| {
                            ui.set_width(380.);
                            action_row(ui, |ui| {
                                for (name, width) in [
                                    ("Close", 56.),
                                    ("Save preset", 82.),
                                    ("Restore saved", 96.),
                                ] {
                                    targets.push(
                                        action_button(ui, name, width).rect,
                                    );
                                }
                            });
                        },
                    );
                });
            },
        );
        output.textures_delta.clear();
        assert_eq!(targets[0].right(), 388.);
        assert!(targets.iter().all(|rect| rect.height() == 24.
            && rect.center().y == targets[0].center().y));
        assert!(
            targets
                .windows(2)
                .all(|pair| pair[1].right() + 6. <= pair[0].left())
        );
        let style = ctx.style_of(egui::Theme::Dark);
        assert!(!style.spacing.scroll.floating);
        assert!(!style.spacing.scroll.foreground_color);
    }

    #[test]
    fn color_wheel_geometry_scales_together_and_follows_both_host_dimensions() {
        let ctx = egui::Context::default();
        let mut color = rgb_to_hsv([128, 64, 192]);
        for (width, height, side) in [
            (80., 400., 80.),
            (112., 400., 112.),
            (204., 400., 204.),
            (360., 400., 360.),
            (400., 112., 112.),
            (400., 360., 360.),
            (400., 60., 80.),
        ] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        Vec2::splat(600.),
                    )),
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(
                                Rect::from_min_size(
                                    ui.cursor().min,
                                    egui::vec2(width, 500.),
                                ),
                            ),
                            |ui| {
                                color_wheel_sized(ui, &mut color, height, false)
                            },
                        );
                    });
                },
            );
            output.textures_delta.clear();
            let meshes: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Mesh(mesh) => Some(mesh),
                    _ => None,
                })
                .collect();
            assert_eq!(meshes.len(), 2);
            let bounds = |mesh: &egui::Mesh| {
                mesh.vertices.iter().fold(Rect::NOTHING, |rect, vertex| {
                    rect.union(Rect::from_min_max(vertex.pos, vertex.pos))
                })
            };
            let ring = bounds(meshes[0]);
            let square = bounds(meshes[1]);
            let outer = ring.width() / 2.;
            let inner = meshes[0].vertices[0].pos.distance(ring.center());
            let close = |actual: f32, expected: f32| {
                assert!(
                    (actual - expected).abs() < 0.001,
                    "host {width} x {height}: {actual} != {expected}"
                );
            };
            close(ring.width(), side - 8.);
            close(ring.height(), ring.width());
            close(inner / outer, 84. / 98.);
            close(square.width() / ring.width(), 84. * 1.32 / 196.);
            close(square.height(), square.width());
            close(square.center().distance(ring.center()), 0.);
            assert!(square.left_top().distance(ring.center()) < inner);
            let markers: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Circle(circle) => Some(circle.center),
                    _ => None,
                })
                .collect();
            assert_eq!(markers.len(), 4);
            close(markers[0].distance(ring.center()), (inner + outer) / 2.);
            close(markers[1].distance(ring.center()), (inner + outer) / 2.);
            assert_eq!(color, rgb_to_hsv([128, 64, 192]));
        }
    }

    #[test]
    fn hue_selection_survives_black_until_value_is_raised_at_every_wheel_size()
    {
        for side in [80., 112., 204., 360.] {
            check_hue_selection_survives_black(side);
        }
    }

    fn check_hue_selection_survives_black(side: f32) {
        let ctx = egui::Context::default();
        let mut color = [0., 0., 0.];
        let mut origin = Pos2::ZERO;
        let mut frame = |color: &mut [f32; 3], events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        Vec2::splat(500.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(
                                Rect::from_min_size(
                                    ui.cursor().min,
                                    Vec2::splat(side),
                                ),
                            ),
                            |ui| {
                                origin = ui.cursor().min;
                                color_wheel_sized(ui, color, side, false);
                            },
                        );
                    });
                },
            );
            output.textures_delta.clear();
            origin
        };
        let origin = frame(&mut color, vec![]);
        let center = origin + Vec2::splat(side / 2.);
        let scale = (side / 2. - 4.) / 98.;
        let click = |p| {
            vec![
                egui::Event::PointerMoved(p),
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
            ]
        };
        // Select green on the hue ring while value is zero, then brighten the SV square.
        let ring =
            center + Vec2::angled(std::f32::consts::TAU / 3.) * (91. * scale);
        frame(&mut color, vec![egui::Event::PointerMoved(ring)]);
        frame(&mut color, click(ring));
        assert_eq!(hsv_to_rgb(color[0], color[1], color[2]), [0, 0, 0]);
        let square = center + egui::vec2(50., -50.) * scale;
        frame(&mut color, vec![egui::Event::PointerMoved(square)]);
        frame(&mut color, click(square));
        let color = hsv_to_rgb(color[0], color[1], color[2]);
        assert!(
            color[1] > 200
                && color[1] as u16 > 3 * color[0] as u16
                && color[1] as u16 > 3 * color[2] as u16,
            "{color:?}"
        );
    }
}
