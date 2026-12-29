//! Shared command artwork and spacing for registration, popup and palette rows.
use super::{Command, egui};
use crate::{
    shortcuts::Keymap,
    widgets::{self, Icon},
};
use egui::{Rect, Ui, vec2};

pub(crate) fn command_icon(command: Command) -> Option<Icon> {
    use Command::*;
    if let Some(palette) = command.palette() {
        return Some(palette.icon());
    }
    Some(match command {
        SwitchInk => Icon::SwitchInk,
        ToggleTransparentInk => Icon::TransparentInk,
        ColorSettings => Icon::ColorValue,
        ToolPicker => Icon::Picker,
        SaveAs => Icon::SaveAs,
        ExportPng => Icon::Export("PNG"),
        ExportJpeg => Icon::Export("JPG"),
        ExportBmp => Icon::Export("BMP"),
        ExportTiff => Icon::Export("TIF"),
        ExportTarga => Icon::Export("TGA"),
        ExportWebP => Icon::Export("WebP"),
        ExportPsd => Icon::Export("PSD"),
        ImportImage => Icon::Import,
        FormatHub => Icon::Guide,
        ImportBrushes => Icon::ImportBrushes,
        DefineBrush => Icon::DefineBrush,
        ExportBrushSet => Icon::ExportBrushSet,
        ExportBrush => Icon::ExportBrush,
        PreferencePresets => Icon::PreferencePresets,
        ShortcutPresets => Icon::ShortcutPresets,
        ToolKeyPresets => Icon::ToolKeyPresets,
        NewLayerFolder => Icon::FolderPlus,
        DuplicateLayer => Icon::Copy,
        RenameLayer => Icon::Rename,
        MoveLayerUp => Icon::Up,
        MoveLayerDown => Icon::Down,
        SearchLayers => Icon::Search,
        SelectAll => Icon::SelectAll,
        Deselect => Icon::Deselect,
        InvertSelection => Icon::InvertSelection,
        ExpandSelection => Icon::GrowSelection,
        ShrinkSelection => Icon::ShrinkSelection,
        ClearEditingTarget => Icon::ClearTarget,
        EditClearOutside => Icon::ClearOutside,
        EditTransformScaleRotate => Icon::ScaleRotate,
        FeatherSelection => Icon::Feather,
        EditBorder => Icon::InsideBorder,
        SaveSelectionLayer => Icon::SaveSelection,
        LayerSelectionAdd => Icon::SelectionAdd,
        LayerSelectionSubtract => Icon::SelectionSubtract,
        LayerSelectionIntersect => Icon::SelectionIntersect,
        DrawingGrid => Icon::Grid,
        RulerBar => Icon::Ruler,
        DisplaySettings => Icon::Display,
        EditPreferences => Icon::Preferences,
        EditControllerSettings => Icon::Controller,
        EditPrivacySettings => Icon::Shield,
        EditCommandBarSettings => Icon::Settings,
        ShowCommandBar => Icon::Bar,
        ShortcutSettings => Icon::Keyboard,
        ShortcutGuide => Icon::Guide,
        ManageWorkspaces => Icon::Windows,
        WorkspaceFiles => Icon::WorkspaceFiles,
        RegisterWorkspace => Icon::RegisterWorkspace,
        PreviousWorkspace => Icon::PreviousWorkspace,
        WorkspacePresets => Icon::WorkspacePresets,
        IllustrationWorkspace => Icon::IllustrationWorkspace,
        ComicWorkspace => Icon::ComicWorkspace,
        About => Icon::About,
        ColorHistory => Icon::Clock,
        ColorMixing => Icon::Mix,
        ShowQuickMenu => Icon::QuickMenu,
        EditTransformApply => Icon::Check,
        EditTransformCancel => Icon::Close,
        CloseCanvas => Icon::Close,
        NextCanvas => Icon::NextCanvas,
        PreviousCanvas => Icon::PreviousCanvas,
        AlwaysShowTabs => Icon::CanvasTabs,
        CanvasScrollbars => Icon::Scrollbars,
        NewDrawing => Icon::Plus,
        NewFromClipboard | EditPaste => Icon::Clipboard,
        OpenProject => Icon::Folder,
        SaveProject => Icon::Save,
        Undo => Icon::Undo,
        Redo => Icon::Redo,
        FitCanvas => Icon::Fit,
        FitToNavigator => Icon::AutoFit,
        ZoomIn => Icon::ZoomIn,
        ZoomOut => Icon::ZoomOut,
        ActualSize => Icon::ActualSize,
        DoubleSize => Icon::DoubleSize,
        RotateLeft => Icon::ViewLeft,
        RotateRight => Icon::ViewRight,
        View90 => Icon::ViewAngle("90°"),
        View180 => Icon::ViewAngle("180°"),
        View270 => Icon::ViewAngle("270°"),
        EditCanvasRotateLeft => Icon::CanvasLeft,
        EditCanvasRotateRight => Icon::CanvasRight,
        EditCanvasRotateHalf => Icon::CanvasHalf,
        EditCanvasFlipX => Icon::CanvasFlipX,
        EditCanvasFlipY => Icon::CanvasFlipY,
        BrushSmaller => Icon::BrushSmaller,
        BrushLarger => Icon::BrushLarger,
        FlipHorizontal => Icon::FlipHorizontal,
        FlipVertical => Icon::FlipVertical,
        ResetRotation => Icon::Rotate,
        ToolInk => Icon::Pen,
        ToolSketch => Icon::Pencil,
        ToolPaint => Icon::Brush,
        ToolAirbrush => Icon::Airbrush,
        ToolBlend => Icon::Blend,
        ToolEraser => Icon::Eraser,
        ToolHand => Icon::Hand,
        NewLayer => Icon::NewLayer,
        NewTextLayer => Icon::Text,
        NewVectorLayer => Icon::Vector,
        DeleteLayer => Icon::Trash,
        LayerVisibility => Icon::Eye,
        LayerDetails => Icon::LayerDetails,
        LayerMaskEnabled => Icon::MaskEnabled,
        ShowMaskArea => Icon::MaskOverlay,
        LayerDraft => Icon::LayerDraft,
        LayerMaskRevealAll => Icon::LayerMask,
        LayerMaskHideAll => Icon::MaskHideAll,
        LayerMaskSelection => Icon::MaskInside,
        LayerMaskOutsideSelection => Icon::MaskOutside,
        LayerSelectionCreate => Icon::SelectionNew,
        LayerLock => Icon::Lock,
        LayerClipping => Icon::Clipping,
        LayerAlphaLock => Icon::AlphaLock,
        LayerReference => Icon::Reference,
        MergeLayerDown => Icon::Merge,
        TransferLayerDown => Icon::Transfer,
        EditCut => Icon::Cut,
        EditCopy => Icon::Copy,
        EditCrop => Icon::Crop,
        EditFill => Icon::Fill,
        _ => command.native_kind()?.icon(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Purpose {
    Run,
    Add,
    Registered,
}

pub(crate) struct CommandRow<'a> {
    map: &'a Keymap,
    command: Command,
    selected: bool,
    pub(super) purpose: Purpose,
}

impl<'a> CommandRow<'a> {
    pub fn new(map: &'a Keymap, command: Command, selected: bool) -> Self {
        Self { map, command, selected, purpose: Purpose::Run }
    }

    pub fn button(&self, ui: &mut Ui, size: egui::Vec2) -> egui::Response {
        let r =
            ui.add_sized(size, egui::Button::new("").selected(self.selected));
        r.widget_info(|| {
            let label = self.map.label(self.command);
            if self.purpose == Purpose::Add {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    self.selected,
                    format!("{label} 추가"),
                )
            } else {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    self.selected,
                    label,
                )
            }
        });
        if ui.is_rect_visible(r.rect) {
            self.paint(ui, r.rect);
            if self.selected {
                ui.painter_at(r.rect).vline(
                    r.rect.left() + 2.,
                    r.rect.shrink(4.).y_range(),
                    egui::Stroke::new(2., ui.visuals().selection.stroke.color),
                );
            }
        }
        r
    }

    pub fn paint(&self, ui: &Ui, rect: Rect) {
        let v = ui.visuals();
        let color = if self.selected {
            v.selection.stroke.color
        } else {
            v.text_color()
        };
        let p = ui.painter_at(rect);
        let cmd = self.command;
        let icon = match cmd {
            Command::BrushPreset(_) => Some(Icon::Brush),
            _ => command_icon(cmd),
        };
        let font = egui::TextStyle::Button.resolve(ui.style());
        let mut left = rect.left() + 4.;
        let mut right = rect.right() - 6.;
        if self.purpose == Purpose::Add && right - left > font.size * 3. + 42. {
            let center = egui::pos2(right - 5., rect.center().y);
            let stroke = egui::Stroke::new(
                1.4,
                if self.selected { color } else { v.weak_text_color() },
            );
            p.hline(center.x - 4.5..=center.x + 4.5, center.y, stroke);
            p.vline(center.x, center.y - 4.5..=center.y + 4.5, stroke);
            right -= 23.;
        }
        // Preserve the name on narrow panes and keep all labels in the
        // registration lists aligned, including commands without artwork.
        if right - left >= font.size * 2.5 + 25.
            && (icon.is_some() || self.purpose != Purpose::Run)
        {
            if let Some(icon) = icon {
                let slot = Rect::from_center_size(
                    egui::pos2(left + 11., rect.center().y),
                    vec2(22., 22.),
                );
                widgets::paint_flat_icon(ui, slot, icon, self.selected, 22.);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("command_row_icon", self.purpose, cmd)),
                        (icon, slot),
                    )
                });
            }
            left += 25.;
        }
        let label = if self.purpose == Purpose::Add {
            self.map.label(cmd)
        } else {
            self.map.button_label(cmd)
        };
        let shortcut = self.map.summary(cmd);
        let mut job =
            egui::text::LayoutJob::simple_singleline(label.into(), font, color);
        job.wrap =
            egui::text::TextWrapping::truncate_at_width((right - left).max(1.));
        let text = p.layout_job(job);
        let label_end = left + text.size().x;
        p.galley(
            egui::pos2(left, rect.center().y - text.size().y * 0.5),
            text,
            color,
        );
        if !shortcut.is_empty() && right - label_end > 16. {
            let key = p.layout_no_wrap(
                shortcut.to_owned(),
                egui::TextStyle::Small.resolve(ui.style()),
                v.weak_text_color(),
            );
            let start = right - key.size().x;
            if start >= label_end + 10. {
                p.galley(
                    egui::pos2(start, rect.center().y - key.size().y * 0.5),
                    key,
                    color,
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("command_row_key", self.purpose, cmd)),
                        (label_end, start),
                    )
                });
            }
        }
    }
}
