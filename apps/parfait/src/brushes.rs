//! Portable brush presets and pressure controls; no platform-specific assets.
mod export;
mod preview;
mod tips;
pub(crate) const IMPORT_TIPS: &str = concat!(
    "브러시 끝·프리셋 가져오기 · Import brush tips and presets\n",
    "ABR · GBR · GIH · VBR · GIMP PAT · Krita BUNDLE · PBRUSH · ZIP\n",
    "PSD · ORA · KRA 통합 이미지\nPNG · APNG · JPEG · BMP · TIFF · TGA · WebP · Netpbm\n",
    "보조 도구에 이미지와 브러시를 함께 놓아도 됩니다. · Drop files here",
);
pub(crate) use tips::{TipImport, is_image as is_tip_image, is_tip_file};
mod finder;
pub(crate) fn display_name(name: &str) -> &str {
    finder::names(name).0
}
mod naming;
use crate::brush_details::PropertyLayout;
use crate::file_dialog::GuardedDialog;
use crate::settings::BrushSamples;
use crate::{app::Parfait, widgets};
use eframe::egui;
pub(crate) use finder::brush_label;
use parfait_core::{Brush, BrushOperation, BrushTip, Document, Point, Stroke};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub(crate) use crate::ui_text::fit_name as fit_brush_name;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub brush: Brush,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub properties: PropertyLayout,
}
#[derive(
    Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum BrushGroup {
    #[default]
    Ink,
    Sketch,
    Paint,
    Airbrush,
    Eraser,
    Blend,
    Materials,
}
impl BrushGroup {
    pub(crate) fn icon(self) -> widgets::Icon {
        match self {
            Self::Ink => widgets::Icon::Pen,
            Self::Sketch => widgets::Icon::Pencil,
            Self::Paint => widgets::Icon::Brush,
            Self::Airbrush => widgets::Icon::Airbrush,
            Self::Eraser => widgets::Icon::Eraser,
            Self::Blend => widgets::Icon::Blend,
            Self::Materials => widgets::Icon::Material,
        }
    }
    pub fn of(brush: &Brush) -> Self {
        if matches!(
            brush.operation(),
            BrushOperation::Blend
                | BrushOperation::Blur
                | BrushOperation::Smudge
        ) {
            return Self::Blend;
        }
        if brush.operation() == BrushOperation::Erase {
            return Self::Eraser;
        }
        match brush.tip {
            BrushTip::Round => Self::Ink,
            BrushTip::Pencil => Self::Sketch,
            BrushTip::Flat => Self::Paint,
            BrushTip::Soft => Self::Airbrush,
            BrushTip::Image { .. } => Self::Materials,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct BrushLibrary {
    pub group: Option<BrushGroup>,
    pub favorites_only: bool,
    #[serde(skip)]
    pub query: String,
    #[serde(skip)]
    finder: finder::Finder,
    // Session-only slots, never file paths or copies of image tips.
    #[serde(skip)]
    imported: Vec<usize>,
    #[serde(skip)]
    pub(crate) reveal: Option<usize>,
    #[serde(skip)]
    naming: Option<naming::Draft>,
    #[serde(skip)]
    export: Option<export::Draft>,
    #[serde(skip)]
    remembered: Vec<(BrushGroup, Brush, String, PropertyLayout)>,
    #[serde(skip)]
    preview_mode: BrushSamples,
    #[serde(skip)]
    pub(crate) sample_pending: bool,
    #[serde(skip)]
    previews: Vec<Option<(Brush, egui::TextureHandle)>>,
    #[cfg(test)]
    #[serde(skip)]
    targets: Vec<(String, egui::Rect)>,
}
impl Default for BrushLibrary {
    fn default() -> Self {
        Self {
            group: Some(BrushGroup::Ink),
            favorites_only: false,
            query: String::new(),
            finder: Default::default(),
            imported: Vec::new(),
            reveal: None,
            naming: None,
            export: None,
            remembered: Vec::new(),
            preview_mode: Default::default(),
            sample_pending: false,
            previews: Vec::new(),
            #[cfg(test)]
            targets: Vec::new(),
        }
    }
}
impl BrushLibrary {
    // Layout may ask for dozens of samples. Avoid stamping on the drawing path
    // and only refresh one visible texture per frame.
    fn sample(
        &mut self,
        ui: &egui::Ui,
        index: usize,
        brush: &Brush,
        can_render: &mut bool,
    ) -> Option<&egui::TextureHandle> {
        if self.preview_mode == BrushSamples::Name {
            return None;
        }
        // The management menu can restore missing presets between the
        // search popup and the dock list in this frame.
        if self.previews.len() <= index {
            self.previews.resize_with(index + 1, || None);
        }
        let slot = &mut self.previews[index];
        if slot.as_ref().is_none_or(|(cached, _)| cached != brush) {
            if !*can_render {
                self.sample_pending = true;
                return None;
            }
            let image = if self.preview_mode == BrushSamples::Tip {
                library_tip_image(brush)
            } else {
                library_preview_image(brush)
            };
            if let Some((cached, texture)) = slot {
                texture.set(image, egui::TextureOptions::LINEAR);
                *cached = brush.clone();
            } else {
                let texture = ui.ctx().load_texture(
                    format!("preset-{index}"),
                    image,
                    egui::TextureOptions::LINEAR,
                );
                *slot = Some((brush.clone(), texture));
            }
            *can_render = false;
            ui.ctx().request_repaint();
        }
        slot.as_ref().map(|(_, texture)| texture)
    }

    pub fn preferences(&self) -> Self {
        Self {
            group: self.group,
            favorites_only: self.favorites_only,
            ..Default::default()
        }
    }
    #[cfg(test)]
    fn matches(&self, preset: &Preset) -> bool {
        self.group.is_none_or(|group| group == BrushGroup::of(&preset.brush))
            && (!self.favorites_only || preset.favorite)
            && crate::ui_text::search_text(&brush_label(&preset.name))
                .contains(&crate::ui_text::search_text(&self.query))
    }
}
#[derive(Serialize, Deserialize)]
struct BrushFile {
    version: u32,
    preset: Preset,
}
pub fn defaults() -> Vec<Preset> {
    vec![
        Preset {
            name: "Round pen".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush::default(),
        },
        Preset {
            name: "Soft airbrush".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: BrushTip::Soft,
                size: 70.,
                flow: 0.25,
                spacing: 0.06,
                pressure_opacity: true,
                ..Default::default()
            },
        },
        Preset {
            name: "Dotted pen".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                size: 8.,
                spacing: 1.5,
                pressure: false,
                ..Default::default()
            },
        },
        Preset {
            name: "Continuous airbrush".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: BrushTip::Soft,
                size: 70.,
                flow: 0.06,
                spacing: 0.06,
                pressure: false,
                continuous_spray: true,
                ..Default::default()
            },
        },
        Preset {
            name: "Graphite pencil".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: BrushTip::Pencil,
                size: 8.,
                opacity: 0.7,
                ..Default::default()
            },
        },
        Preset {
            name: "Flat marker".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: BrushTip::Flat,
                size: 30.,
                aspect: 0.35,
                angle: -30.,
                pressure: false,
                opacity: 0.65,
                ..Default::default()
            },
        },
        Preset {
            name: "Calligraphy".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                size: 35.,
                aspect: 0.2,
                angle: -45.,
                minimum_size: 0.1,
                ..Default::default()
            },
        },
        Preset {
            name: "Dry pencil".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: BrushTip::Pencil,
                size: 24.,
                spacing: 0.1,
                flow: 0.35,
                pressure_opacity: true,
                ..Default::default()
            },
        },
        Preset {
            name: "Hard eraser".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush { size: 30., erase: true, ..Default::default() },
        },
        Preset {
            name: "Soft eraser".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                size: 60.,
                erase: true,
                tip: BrushTip::Soft,
                ..Default::default()
            },
        },
        Preset {
            name: "Color blend".into(),
            favorite: false,
            properties: PropertyLayout::blending(false),
            brush: Brush {
                operation: BrushOperation::Blend,
                size: 48.,
                flow: 0.35,
                pressure: false,
                hardness: 0.5,
                ..Default::default()
            },
        },
        Preset {
            name: "Local blur".into(),
            favorite: false,
            properties: PropertyLayout::blending(true),
            brush: Brush {
                operation: BrushOperation::Blur,
                size: 64.,
                flow: 0.5,
                pressure: false,
                hardness: 0.5,
                ..Default::default()
            },
        },
        Preset {
            name: "Smudge".into(),
            favorite: false,
            properties: PropertyLayout::blending(false),
            brush: Brush {
                operation: BrushOperation::Smudge,
                size: 30.,
                flow: 0.75,
                color_stretch: 0.7,
                spacing: 0.03,
                pressure: false,
                hardness: 0.6,
                ..Default::default()
            },
        },
        Preset {
            name: "Capped marker".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                opacity_mode: parfait_core::OpacityMode::PerStroke,
                tip: BrushTip::Flat,
                size: 30.,
                opacity: 0.4,
                flow: 0.35,
                pressure: false,
                ..Default::default()
            },
        },
        Preset {
            name: "별 장식".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: decoration_tip(true),
                size: 32.,
                spacing: 0.75,
                pressure: false,
                ..Default::default()
            },
        },
        Preset {
            name: "원 장식".into(),
            favorite: false,
            properties: Default::default(),
            brush: Brush {
                tip: decoration_tip(false),
                size: 24.,
                spacing: 0.8,
                pressure: false,
                ..Default::default()
            },
        },
    ]
}

/// Upgrade only unchanged built-in settings; user edits and imported tips survive.
pub(crate) fn upgrade_default_spacing(
    presets: &mut [Preset],
    brush: &mut Brush,
    name: &str,
) {
    let defaults = defaults();
    let update = |brush: &mut Brush, name: &str| {
        if let Some(preset) = defaults.iter().find(|p| {
            p.name == name && !matches!(p.brush.tip, BrushTip::Image { .. })
        }) {
            let mut old = preset.brush.clone();
            old.spacing = if name == "Dotted pen" {
                1.5
            } else if name == "Dry pencil" {
                0.22
            } else {
                0.12
            };
            old.color = brush.color;
            if *brush == old {
                brush.spacing = preset.brush.spacing;
            }
        }
    };
    for p in presets {
        update(&mut p.brush, &p.name);
    }
    update(brush, name);
}

fn decoration_tip(star: bool) -> BrushTip {
    let mask = (0..32 * 32)
        .map(|i| {
            let x = (i % 32) as f32 - 15.5;
            let y = (i / 32) as f32 - 15.5;
            let r = x.hypot(y);
            let edge = if star {
                let a = (y.atan2(x) + std::f32::consts::FRAC_PI_2)
                    .rem_euclid(std::f32::consts::TAU / 5.);
                let t = (a / (std::f32::consts::PI / 5.) - 1.).abs();
                7. + 8. * t
            } else {
                14.
            };
            let coverage = if star { edge - r } else { (r - 10.).min(14. - r) };
            ((coverage + 0.5).clamp(0., 1.) * 255.).round() as u8
        })
        .collect();
    BrushTip::Image { width: 32, height: 32, mask: Arc::new(mask) }
}

pub(crate) fn preview_image(brush: &Brush) -> egui::ColorImage {
    stroke_preview(brush, [188, 188, 188, 255], [35, 35, 38])
}

fn library_preview_image(brush: &Brush) -> egui::ColorImage {
    stroke_preview(brush, [0, 0, 0, 0], [235, 235, 235])
}

pub(crate) fn library_tip_image(brush: &Brush) -> egui::ColorImage {
    // Imported tips are raw coverage, independent of the current ink and dynamics.
    if let BrushTip::Image { width, height, mask } = &brush.tip {
        return egui::ColorImage::new(
            [*width as usize, *height as usize],
            mask.iter().map(|&a| egui::Color32::from_white_alpha(a)).collect(),
        );
    }
    // Show one full-strength mark even for tools that normally erase or blend.
    let mut doc = Document::new(64, 64);
    let dab = Brush {
        size: 58.,
        color: [255; 3],
        pressure: false,
        tip: brush.tip.clone(),
        hardness: brush.hardness,
        angle: brush.angle,
        aspect: brush.aspect,
        ..Brush::default()
    };
    Stroke::begin(&mut doc, dab, Point { x: 32., y: 32., pressure: 1. });
    egui::ColorImage::from_rgba_unmultiplied(
        [64, 64],
        &doc.layers[doc.active].pixels,
    )
}

const PREVIEW_SIZE: f32 = 38.;

fn stroke_preview(
    brush: &Brush,
    background: [u8; 4],
    ink: [u8; 3],
) -> egui::ColorImage {
    let mut doc = Document::new(240, 56);
    for pixel in std::sync::Arc::make_mut(&mut doc.layers[0].pixels)
        .as_chunks_mut::<4>()
        .0
    {
        pixel.copy_from_slice(&background);
    }
    let mut preview = brush.clone();
    preview.size = preview.size.min(PREVIEW_SIZE);
    preview.color = ink;
    preview.erase = false;
    if matches!(
        preview.operation(),
        BrushOperation::Blend | BrushOperation::Blur | BrushOperation::Smudge
    ) {
        let pixels = Arc::make_mut(&mut doc.layers[1].pixels);
        for row in 18..38 {
            for column in 16..224 {
                let index = ((row * 240 + column) * 4) as usize;
                let color = if column < 120 {
                    if preview.operation() == BrushOperation::Smudge
                        && (row / 3) % 2 == 0
                    {
                        ink.map(|component| 255 - component)
                    } else {
                        ink
                    }
                } else {
                    ink.map(|component| component / 2)
                };
                pixels[index..index + 4]
                    .copy_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
    } else {
        preview.operation = BrushOperation::Paint;
    }
    let point = |step: usize| {
        let t = step as f32 / 64.;
        Point {
            x: 16. + t * 208.,
            y: 28. - (t * std::f32::consts::TAU).sin() * 9.,
            pressure: (t * std::f32::consts::PI).sin().max(0.03),
        }
    };
    let mut stroke = Stroke::begin(&mut doc, preview, point(0));
    for step in 1..=64 {
        stroke.extend(&mut doc, point(step));
    }
    egui::ColorImage::from_rgba_unmultiplied([240, 56], &doc.composite())
}

impl Parfait {
    pub(crate) fn remember_brush(&mut self) {
        let group = BrushGroup::of(&self.brush);
        if let Some(saved) = self
            .brush_library
            .remembered
            .iter_mut()
            .find(|entry| entry.0 == group)
        {
            *saved = (
                group,
                self.brush.clone(),
                self.tip_name.clone(),
                self.brush_details.properties,
            );
        } else {
            self.brush_library.remembered.push((
                group,
                self.brush.clone(),
                self.tip_name.clone(),
                self.brush_details.properties,
            ));
        }
    }
    pub fn select_brush_group(&mut self, group: BrushGroup) {
        self.spring_tool = None;
        self.remember_native_options();
        self.tools.category = crate::tools::ToolCategory::from_brush(group);
        self.tools.active_id = None;
        self.tools.drag = None;
        if group == BrushGroup::Blend {
            let old_len = self.presets.len();
            for preset in defaults().into_iter().filter(|preset| {
                BrushGroup::of(&preset.brush) == BrushGroup::Blend
            }) {
                if self.presets.len() < 64
                    && !self
                        .presets
                        .iter()
                        .any(|existing| existing.name == preset.name)
                {
                    self.presets.push(preset);
                }
            }
            if self.presets.len() != old_len {
                self.keymap.set_presets(&self.presets);
            }
        }
        self.navigation_tool = 0;
        self.brush_library.group = Some(group);
        self.brush_library.query.clear();
        self.brush_library.favorites_only = false;
        if BrushGroup::of(&self.brush) == group {
            return;
        }
        self.brush_details.clear_help();
        self.remember_brush();
        let color = self.brush.color;
        if let Some((_, brush, name, properties)) =
            self.brush_library.remembered.iter().find(|entry| entry.0 == group)
        {
            self.brush = brush.clone();
            self.tip_name = name.clone();
            self.brush_details.properties = *properties;
        } else if let Some(preset) = self
            .presets
            .iter()
            .chain(defaults().iter())
            .find(|preset| BrushGroup::of(&preset.brush) == group)
            .cloned()
        {
            self.brush = preset.brush.clone();
            self.tip_name = preset.name.clone();
            self.brush_details.properties = preset.properties;
            if self.presets.len() < 64
                && !self
                    .presets
                    .iter()
                    .any(|existing| existing.name == preset.name)
            {
                self.presets.push(preset);
                self.keymap.set_presets(&self.presets);
            }
        }
        self.brush.color = color;
    }
    pub(crate) fn select_preset(&mut self, index: usize) {
        self.spring_tool = None;
        self.tools.drag = None;
        self.remember_native_options();
        self.brush_details.clear_help();
        self.remember_brush();
        let color = self.brush.color;
        self.brush = self.presets[index].brush.clone();
        self.brush.color = color;
        self.tip_name = self.presets[index].name.clone();
        self.brush_details.properties = self.presets[index].properties;
        self.navigation_tool = 0;
        self.tools.active_id = None;
        self.remember_tool(self.tip_name.clone());
    }
    pub(crate) fn preset_modified(&self) -> bool {
        self.presets
            .iter()
            .find(|preset| preset.name == self.tip_name)
            .is_none_or(|preset| {
                let mut saved = preset.brush.clone();
                saved.color = self.brush.color;
                saved != self.brush
                    || preset.properties != self.brush_details.properties
            })
    }
    pub(crate) fn restore_current_preset(&mut self) {
        if let Some(index) =
            self.presets.iter().position(|preset| preset.name == self.tip_name)
        {
            self.select_preset(index);
        }
    }
    pub fn brush_library_ui(&mut self, ui: &mut egui::Ui, body_height: f32) {
        #[cfg(test)]
        self.brush_library.targets.clear();
        ui.spacing_mut().item_spacing = egui::vec2(2., 1.);
        // Finder and dock share one texture cache and one render budget.
        let mode = self.preview_options().brush_samples;
        if self.brush_library.preview_mode != mode {
            self.brush_library.previews.clear();
            self.brush_library.preview_mode = mode;
        }
        self.brush_library.previews.resize_with(self.presets.len(), || None);
        let mut can_render = !ui.input(|i| i.pointer.any_down())
            && self.documents.active_session.editing.stroke.is_none();
        self.brush_library.sample_pending = false;
        let start = ui.cursor().top();
        ui.horizontal(|ui| {
            let recent = !self.brush_library.imported.is_empty();
            let reserved = if recent { 81. } else { 54. };
            ui.add_sized(
                [(ui.available_width() - reserved).max(1.), 25.],
                egui::Button::new(self.tools.category.label())
                    .selected(true)
                    .truncate(),
            );
            if recent {
                self.brush_finder(ui, true, &mut can_render);
            }
            self.brush_finder(ui, false, &mut can_render);
            self.brush_library_menu(ui);
        });
        ui.separator();
        self.remember_native_options();
        let footer_height = ui.text_style_height(&egui::TextStyle::Button)
            + ui.spacing().button_padding.y * 2.;
        let height = (body_height
            - (ui.cursor().top() - start)
            - footer_height.max(25.)
            - 4.)
            .max(24.);
        egui::ScrollArea::vertical()
            .id_salt("subtool_list")
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.nonbrush_rows(ui);
                let reveal = self.brush_library.reveal.take();
                let mut remove = None;
                let indices: Vec<_> = (0..self.presets.len())
                    .filter(|&index| {
                        self.tools.preset_category(&self.presets[index])
                            == self.tools.category
                    })
                    .collect();
                let width = ui.available_width();
                // Add a column as soon as the sample would exceed its native width.
                let columns = ((width + 2.) / 242.).ceil().max(1.) as usize;
                let cell_width =
                    (width - 2. * (columns - 1) as f32) / columns as f32;
                let rows = indices.len().div_ceil(columns);
                let height =
                    self.preview_options().subtool_density.subtool_height(ui, true);
                let (grid, _) = ui.allocate_exact_size(
                    egui::vec2(width, rows as f32 * (height + 1.)),
                    egui::Sense::hover(),
                );
                for (cell, index) in indices.into_iter().enumerate() {
                    ui.push_id(index, |ui| {
                        let rect = egui::Rect::from_min_size(
                            grid.min
                                + egui::vec2(
                                    (cell % columns) as f32 * (cell_width + 2.),
                                    (cell / columns) as f32 * (height + 1.),
                                ),
                            egui::vec2(cell_width, height),
                        );
                        let preset = &self.presets[index];
                        let preview = if ui.is_rect_visible(rect) {
                            self.brush_library.sample(ui, index, &preset.brush, &mut can_render)
                        } else {
                            None
                        };
                        let selected = self.navigation_tool == 0
                            && self.tip_name == preset.name;
                        let row = widgets::brush_row(
                            ui,
                            rect,
                            finder::names(&preset.name).0,
                            selected,
                            BrushGroup::of(&preset.brush).icon(),
                            mode,
                            preview,
                        );
                        #[cfg(test)]
                        self.brush_library
                            .targets
                            .push((self.presets[index].name.clone(), row.rect));
                        if reveal == Some(index)
                            && self.tip_name == self.presets[index].name
                        {
                            row.scroll_to_me_animation(
                                None,
                                egui::style::ScrollAnimation::none(),
                            );
                        }
                        if row.clicked() {
                            if selected {
                                self.spring_tool = None;
                            } else {
                                self.select_preset(index);
                            }
                        }
                        let shortcut =
                            crate::shortcuts::Command::BrushPreset(index as u8);
                        let row = row.on_hover_text(
                            self.command_tooltip(shortcut).into_owned(),
                        );
                        row.context_menu(|ui| {
                            if ui
                                .button("시험 그리기…")
                                .on_hover_text("Test brush on scratchpad")
                                .clicked()
                            {
                                self.try_brush(index, ui.ctx());
                                ui.close();
                            }
                            if ui.button("저장된 브러시 내보내기…").on_hover_text("선택을 바꾸지 않고 저장된 설정을 내보냅니다. · Export saved brush").clicked() {
                                self.begin_brush_export(Some(index),ui.ctx());
                                ui.close();
                            }
                            ui.checkbox(
                                &mut self.presets[index].favorite,
                                "즐겨찾기",
                            )
                            .on_hover_text("Favorite");
                            ui.separator();
                            let keys = self.keymap.summary(shortcut);
                            if ui
                                .add(
                                    egui::Button::new("단축키 설정…")
                                        .shortcut_text(keys),
                                )
                                .clicked()
                            {
                                self.open_tool_shortcut(shortcut);
                                ui.close();
                            }
                            for (quick, registered, label) in [
                                (
                                    true,
                                    self.options.quick.contains(&shortcut),
                                    "퀵 메뉴",
                                ),
                                (
                                    false,
                                    self.options.toolbar.contains(&shortcut),
                                    "커맨드 바",
                                ),
                            ] {
                                let verb = if registered {
                                    "등록 위치 보기"
                                } else {
                                    "등록"
                                };
                                if ui
                                    .button(format!("{label} {verb}…"))
                                    .clicked()
                                {
                                    self.edit_brush_registration(
                                        shortcut,
                                        quick,
                                        ui.ctx(),
                                    );
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("브러시 이름 변경…").clicked()
                            {
                                self.begin_brush_name(Some(index), ui.ctx());
                                ui.close();
                            }
                            ui.menu_button("다른 분류로 이동", |ui| {
                                for category in crate::tools::ToolCategory::ALL
                                {
                                    if ui.button(category.label()).clicked() {
                                        self.tools.assign(
                                            self.presets[index].name.clone(),
                                            category,
                                        );
                                        ui.close();
                                    }
                                }
                            });
                            if ui.button("보조 도구 복제").clicked()
                                && self.presets.len() < 64
                            {
                                let mut p = self.presets[index].clone();
                                p.name = self.brush_copy_name(&p.name);
                                self.tools.assign(
                                    p.name.clone(),
                                    self.tools.category,
                                );
                                self.presets.push(p);
                                self.keymap.set_presets(&self.presets);
                                ui.close();
                            }
                            if ui.button("보조 도구 삭제").clicked() {
                                remove = Some(index);
                                ui.close();
                            }
                        });
                    });
                }
                if let Some(index) = remove {
                    self.delete_brush_preset(index);
                }
            });
        ui.horizontal(|ui| {
            let width = ui.available_width();
            let font = egui::TextStyle::Button.resolve(ui.style()).size;
            let labeled = width >= font * 4. + 68.;
            let add = if width >= font * 11. + 72. {
                "보조 도구 추가"
            } else if width >= font * 6. + 68.
                || (!labeled && width >= font * 2. + 60.)
            {
                "추가"
            } else {
                ""
            };
            let _menu = self.subtool_add_menu(ui, add);
            let reason = self.tip_import_reason();
            let hint =
                self.command_tooltip(crate::shortcuts::Command::ImportBrushes);
            let import = ui
                .add_enabled_ui(reason.is_none(), |ui| {
                    let label = labeled.then(|| {
                        ui.painter().layout_no_wrap(
                            "가져오기".into(),
                            egui::TextStyle::Button.resolve(ui.style()),
                            ui.visuals().text_color(),
                        )
                    });
                    let width =
                        label.as_ref().map_or(25., |l| l.size().x + 30.);
                    let button = ui.add(
                        egui::Button::new("")
                            .min_size(egui::vec2(width, _menu.rect.height())),
                    );
                    let center = button.rect.left_center();
                    let slot = egui::Rect::from_center_size(
                        center + egui::vec2(12.5, 0.),
                        egui::Vec2::splat(23.),
                    );
                    widgets::paint_flat_icon(
                        ui,
                        slot,
                        widgets::Icon::ImportBrushes,
                        false,
                        20.,
                    );
                    if let Some(label) = label {
                        ui.painter().galley(
                            center + egui::vec2(25., -label.size().y / 2.),
                            label,
                            ui.visuals().text_color(),
                        );
                    }
                    button.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            button.enabled(),
                            "브러시 가져오기 · Import brushes",
                        )
                    });
                    button
                })
                .inner
                .on_hover_text(hint.as_ref());
            let import = if let Some(reason) = reason {
                import.on_disabled_hover_text(reason)
            } else {
                import
            };
            #[cfg(test)]
            {
                self.brush_library
                    .targets
                    .push(("Add tool".into(), _menu.rect));
                self.brush_library
                    .targets
                    .push(("Import tips".into(), import.rect));
            }
            if import.clicked() {
                self.import_brushes(ui.ctx());
            }
        });
    }
    pub(crate) fn delete_brush_preset(&mut self, index: usize) {
        // Other windows can still have a draft or a pending command by slot.
        if self.dialog_open()
            || self.settings.reordering_bar()
            || index >= self.presets.len()
        {
            return;
        }
        let name = self.presets.remove(index).name;
        self.brush_library.imported.retain_mut(|slot| {
            if *slot == index {
                return false;
            }
            if *slot > index {
                *slot -= 1;
            }
            true
        });
        self.brush_library.reveal = None;
        if index < self.brush_library.previews.len() {
            self.brush_library.previews.remove(index);
        }
        self.palette_shortcuts.forget_pending_presets();
        self.keymap.remove_preset(index, &self.presets);
        for commands in [
            &mut self.options.toolbar,
            &mut self.options.toolbar_dividers,
            &mut self.options.quick,
        ] {
            commands.retain_mut(|c| c.after_preset_removal(index));
        }
        self.options.toolbar_groups.retain_mut(|group| {
            group.retain_mut(|c| c.after_preset_removal(index));
            group.len() >= 2
        });
        self.tools.assignments.retain(|(n, _)| *n != name);
    }

    fn brush_library_menu(&mut self, ui: &mut egui::Ui) {
        let menu = ui
            .scope(|ui| {
                ui.visuals_mut().button_frame = false;
                ui.menu_button(
                    egui::RichText::new(widgets::Icon::More.glyph()).font(
                        egui::FontId::new(
                            14.,
                            egui::FontFamily::Name("icons".into()),
                        ),
                    ),
                    |ui| {
                        ui.strong("보조 도구 관리");
                        if ui.button("보조 도구 목록 크기…").on_hover_text("행 높이와 브러시 견본 · Row height and brush samples").clicked()
                        {
                            self.open_subtool_density(ui.ctx());
                            ui.close();
                        }
                        if let Some(preset) = self
                            .presets
                            .iter_mut()
                            .find(|p| p.name == self.tip_name)
                        {
                            ui.checkbox(
                                &mut preset.favorite,
                                "현재 브러시 즐겨찾기",
                            );
                        }
                        self.command_menu_item(
                            ui,
                            crate::shortcuts::Command::ImportBrushes,
                        );
                        let guide = ui
                            .add_enabled(
                                self.brush_exchange_reason().is_none(),
                                egui::Button::new("파일 형식·가져오기 도구…"),
                            )
                            .on_hover_text("브러시·색상표·설정·배치 · File formats");
                        #[cfg(test)]
                        self.brush_library
                            .targets
                            .push(("Brush formats".into(), guide.rect));
                        if guide.clicked() {
                            self.open_brush_formats(ui.ctx());
                            ui.close();
                        }
                        self.command_menu_item(
                            ui,
                            crate::shortcuts::Command::DefineBrush,
                        );
                        self.command_menu_item(
                            ui,
                            crate::shortcuts::Command::ExportBrush,
                        );
                        self.command_menu_item(
                            ui,
                            crate::shortcuts::Command::ExportBrushSet,
                        );
                        ui.separator();
                        let active = self
                            .presets
                            .iter()
                            .position(|p| p.name == self.tip_name);
                        if ui
                            .add_enabled(
                                self.navigation_tool == 0,
                                egui::Button::new("프리셋 저장"),
                            )
                            .on_hover_text(
                                "현재 이름에 브러시 설정을 저장합니다.",
                            )
                            .clicked()
                        {
                            self.save_current_preset();
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                self.navigation_tool == 0,
                                egui::Button::new("다른 이름으로 저장…"),
                            )
                            .clicked()
                        {
                            self.begin_brush_name(None, ui.ctx());
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                active.is_some() && self.navigation_tool == 0,
                                egui::Button::new("브러시 이름 변경…"),
                            )
                            .clicked()
                        {
                            self.begin_brush_name(active, ui.ctx());
                            ui.close();
                        }
                        if ui.button("삭제한 기본 브러시 복원").clicked()
                        {
                            let old_len = self.presets.len();
                            for preset in defaults() {
                                if self.presets.len() < 64
                                    && !self.presets.iter().any(|existing| {
                                        existing.name == preset.name
                                    })
                                {
                                    self.presets.push(preset);
                                }
                            }
                            if self.presets.len() != old_len {
                                self.keymap.set_presets(&self.presets);
                            }
                            ui.close();
                        }
                    },
                )
            })
            .inner
            .response;
        menu.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                "브러시 관리",
            )
        });
        #[cfg(test)]
        self.brush_library.targets.push(("Manage brushes".into(), menu.rect));
        menu.on_hover_text("브러시 관리 · 가져오기, 내보내기, 프리셋 설정");
    }
    pub(crate) fn save_current_preset(&mut self) {
        self.tip_name = self.tip_name.trim().to_owned();
        let p = Preset {
            name: self.tip_name.trim().to_owned(),
            brush: self.brush.clone(),
            properties: self.brush_details.properties,
            favorite: self
                .presets
                .iter()
                .find(|preset| preset.name == self.tip_name.trim())
                .is_some_and(|preset| preset.favorite),
        };
        if p.name.is_empty() {
            self.error = Some("브러시 이름을 입력하세요.".into());
        } else if let Some(old) =
            self.presets.iter_mut().find(|v| v.name == p.name)
        {
            self.tools.assign(p.name.clone(), self.tools.category);
            *old = p;
        } else if self.presets.len() < 64 {
            self.tools.assign(p.name.clone(), self.tools.category);
            self.presets.push(p);
            self.keymap.set_presets(&self.presets);
        } else {
            self.error =
                Some("브러시는 최대 64개까지 저장할 수 있습니다.".into());
        }
    }
    pub(crate) fn import_brushes(&mut self, ctx: &egui::Context) {
        if let Some(reason) = self.tip_import_reason() {
            self.notice = Some(reason.into());
            return;
        }
        if let Some(paths) = Self::pick_brush_files(ctx) {
            self.start_tip_import(&paths, ctx);
        }
    }

    fn pick_brush_files(
        ctx: &egui::Context,
    ) -> Option<Vec<std::path::PathBuf>> {
        let mut formats = crate::image_import::EXTENSIONS.to_vec();
        formats.extend([
            "abr", "psd", "gbr", "gih", "vbr", "pat", "bundle", "pbrush",
            "zip", "apng",
        ]);
        formats.extend_from_slice(tips::NETPBM);
        rfd::FileDialog::new()
            .add_filter("Brush presets / image tips", &formats)
            .add_filter("APNG 프레임 · Animated PNG", &["apng", "png"])
            .add_filter("Netpbm · PBM, PGM, PPM, PAM, PNM", tips::NETPBM)
            .add_filter("GIMP 패턴 한 칸 · Single tile", &["pat"])
            .add_filter("브러시 묶음 · Brush ZIP", &["zip"])
            .add_filter(
                "통합 이미지 · PSD RGB/8 · ORA · KRA",
                &["psd", "ora", "kra"],
            )
            .add_filter(
                "Photoshop · GIMP · Krita",
                &["abr", "psd", "gbr", "gih", "vbr", "pat", "bundle", "kra"],
            )
            .add_filter(
                crate::image_import::FILTER,
                crate::image_import::EXTENSIONS,
            )
            .guarded(ctx)
            .pick_files()
    }
}

pub(crate) fn pressure_graph(
    ui: &mut egui::Ui,
    curve: &mut parfait_core::ResponseCurve,
    pressure: f32,
) -> egui::Rect {
    let id = ui.id().with("brush_pressure_selection");
    let mut selected =
        ui.data(|d| d.get_temp::<Option<usize>>(id)).unwrap_or(Some(0));
    let plot = ui
        .vertical_centered(|ui| {
            crate::curve_editor::edit_brush(
                ui,
                "brush_pressure",
                curve,
                &mut selected,
                crate::curve_editor::Options {
                    input: "필압",
                    side: 200.,
                    fixed_x: false,
                    fixed_endpoints: false,
                    increasing: false,
                    max_points: parfait_core::MAX_CURVE_POINTS,
                    delete_on_drag_out: true,
                    marker: Some(pressure),
                    ..Default::default()
                },
            )
        })
        .inner;
    ui.data_mut(|d| d.insert_temp(id, selected));
    ui.weak(format!(
        "기준점 {}/{} · 선택하여 핸들 조절",
        curve.points.len(),
        parfait_core::MAX_CURVE_POINTS
    ));
    plot
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smudge_preset_drafts_portable_v6_and_restart_keep_spatial_operation() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.select_brush_group(BrushGroup::Blend);
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Smudge");
        assert_eq!(app.brush.operation(), BrushOperation::Smudge);
        app.brush.color_stretch = 0.91;
        let color = app.brush.color;
        app.select_brush_group(BrushGroup::Ink);
        app.select_brush_group(BrushGroup::Blend);
        assert_eq!(app.brush.operation(), BrushOperation::Smudge);
        assert_eq!(app.brush.color_stretch, 0.91);
        assert_eq!(app.brush.color, color);
        app.save_current_preset();
        let preset = app
            .presets
            .iter()
            .find(|preset| preset.name == "Smudge")
            .unwrap()
            .clone();
        let file: BrushFile = serde_json::from_str(
            &serde_json::to_string(&BrushFile { version: 6, preset }).unwrap(),
        )
        .unwrap();
        assert_eq!(file.version, 6);
        assert!(file.preset.brush == app.brush);
        assert_eq!(file.preset.properties, app.brush_details.properties);
        let mut changed = app.brush.clone();
        changed.operation = BrushOperation::Blend;
        assert_ne!(
            preview_image(&app.brush).pixels,
            preview_image(&changed).pixels
        );
        changed = app.brush.clone();
        changed.color = [220, 10, 200];
        assert_eq!(
            preview_image(&app.brush).pixels,
            preview_image(&changed).pixels
        );
        assert_eq!(app.documents.active_session.document, artwork);
        app.persist_preferences(true);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(
                &app.saved_preferences_json()
            )
            .unwrap()["version"],
            crate::preferences::VERSION
        );
        drop(app);
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(app.brush.operation(), BrushOperation::Smudge);
        assert_eq!(app.brush.color_stretch, 0.91);
        for version in 1..=5 {
            let encoded = serde_json::json!({"version":version,"preset":{"name":"old","brush":{}}});
            let old: BrushFile = serde_json::from_value(encoded).unwrap();
            assert_eq!(old.preset.brush.operation(), BrushOperation::Paint);
        }
    }

    #[test]
    fn blend_group_restores_drafts_and_exchange_preserves_operations() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.presets.retain(|preset| {
            BrushGroup::of(&preset.brush) != BrushGroup::Blend
        });
        let color = [15, 210, 98];
        app.brush.color = color;
        app.select_brush_group(BrushGroup::Blend);
        assert_eq!(app.brush.operation(), BrushOperation::Blend);
        assert_eq!(app.brush.color, color);
        assert_eq!(
            app.presets
                .iter()
                .filter(
                    |preset| BrushGroup::of(&preset.brush) == BrushGroup::Blend
                )
                .count(),
            3
        );
        app.brush.color_stretch = 0.19;
        app.select_brush_group(BrushGroup::Ink);
        app.select_brush_group(BrushGroup::Blend);
        assert_eq!(app.brush.color_stretch, 0.19);
        app.brush.operation = BrushOperation::Blur;
        app.brush.blur_automatic = false;
        app.brush.blur_radius = 13.;
        app.save_current_preset();
        let preset = app
            .presets
            .iter()
            .find(|preset| preset.name == app.tip_name)
            .unwrap()
            .clone();
        let encoded =
            serde_json::to_value(BrushFile { version: 5, preset }).unwrap();
        let decoded: BrushFile =
            serde_json::from_value(encoded.clone()).unwrap();
        assert_eq!(decoded.version, 5);
        assert!(decoded.preset.brush == app.brush);
        let sample = preview_image(&app.brush);
        let mut recolored = app.brush.clone();
        recolored.color = [250, 0, 20];
        assert_eq!(sample.pixels, preview_image(&recolored).pixels);
        recolored.operation = BrushOperation::Blend;
        assert_ne!(sample.pixels, preview_image(&recolored).pixels);
        app.persist_preferences(true);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(restored.brush.operation(), BrushOperation::Blur);
        assert!(!restored.brush.blur_automatic);
        assert_eq!(restored.brush.blur_radius, 13.);
        for version in 1..=4 {
            let mut legacy = encoded.clone();
            legacy["version"] = version.into();
            for name in
                ["operation", "color_stretch", "blur_automatic", "blur_radius"]
            {
                legacy["preset"]["brush"].as_object_mut().unwrap().remove(name);
            }
            let decoded: BrushFile =
                serde_json::from_value(legacy.clone()).unwrap();
            assert_eq!(decoded.preset.brush.operation(), BrushOperation::Paint);
            assert!(decoded.preset.brush.validate());
            legacy["preset"]["brush"]["erase"] = true.into();
            let decoded: BrushFile = serde_json::from_value(legacy).unwrap();
            assert_eq!(decoded.preset.brush.operation(), BrushOperation::Erase);
        }
        let mut invalid = encoded;
        invalid["preset"]["brush"]["operation"] = "FutureOperation".into();
        assert!(serde_json::from_value::<BrushFile>(invalid).is_err());
    }

    fn library_frame(
        app: &mut Parfait,
        ctx: &egui::Context,
        width: f32,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(
                            egui::Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(width, 600.),
                            ),
                        ),
                        |ui| {
                            ui.set_width(width);
                            app.brush_library_ui(ui, 300.);
                        },
                    );
                });
            },
        );
        output.textures_delta.clear();
        output
    }

    fn library_target(app: &Parfait, name: &str) -> egui::Rect {
        app.brush_library
            .targets
            .iter()
            .find(|(label, _)| label == name)
            .unwrap_or_else(|| panic!("Missing target: {name}"))
            .1
    }

    fn library_click(app: &mut Parfait, ctx: &egui::Context, name: &str) {
        let position = library_target(app, name).center();
        let events = vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ];
        library_frame(app, ctx, 210., events);
        library_frame(app, ctx, 210., vec![]);
    }

    #[test]
    fn list_density_resizes_brush_targets_without_stretching_columns() {
        use crate::settings::Density;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        for (density, height) in [
            (Density::Compact, 32.),
            (Density::Standard, 40.),
            (Density::Large, 56.),
        ] {
            app.options.subtool_density = density;
            for width in [190., 320.] {
                library_frame(&mut app, &ctx, width, vec![]);
                let first = library_target(&app, "Round pen");
                let next = library_target(&app, "Dotted pen");
                assert_eq!(first.height(), height);
                assert!(first.width() <= 240.);
                assert!(!first.intersects(next));
                if width > 240. {
                    assert_eq!(first.top(), next.top());
                } else {
                    assert_eq!(next.top() - first.top(), height + 1.);
                }
            }
        }
    }

    #[test]
    fn compact_library_category_and_rows_fit_narrow_palettes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let artwork = app.documents.active_session.document.clone();
        for width in [190., 210., 240., 246., 320., 360., 560.] {
            library_frame(&mut app, &ctx, width, vec![]);
            let manage = library_target(&app, "Manage brushes");
            let row = library_target(&app, "Round pen");
            assert_eq!(row.height(), 40.);
            assert!(row.top() > manage.bottom());
            assert!(row.width() <= width.min(240.) + 0.1);
            assert!(manage.right() <= row.left() + width + 0.1);
            if width >= 246. {
                let dotted = library_target(&app, "Dotted pen");
                assert_eq!(row.top(), dotted.top());
                assert!(dotted.left() > row.right());
                if width <= 360. {
                    assert!((dotted.right() - row.left() - width).abs() < 1.);
                }
            }
            assert!(
                !app.brush_library
                    .targets
                    .iter()
                    .any(|(name, _)| name == "Family filter"
                        || name == "Search input"
                        || name == "Search brushes")
            );
        }
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Dotted pen");
        assert_eq!(app.tip_name, "Dotted pen");
        let size = app.brush.size;
        app.brush.size += 7.;
        library_click(&mut app, &ctx, "Dotted pen");
        assert_eq!(app.brush.size, size + 7.);
        app.restore_current_preset();
        assert_eq!(app.brush.size, size);
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn large_sample_labels_fit_and_keep_distinct_suffixes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        app.options.subtool_density = crate::settings::Density::Compact;
        let names =
            ["아주 긴 가져온 브러시 이름 01", "아주 긴 가져온 브러시 이름 02"];
        for (old, new) in ["Round pen", "Dotted pen"].into_iter().zip(names) {
            app.presets.iter_mut().find(|p| p.name == old).unwrap().name =
                new.into();
        }
        app.tip_name = names[0].into();
        app.keymap.set_presets(&app.presets);
        for mode in
            [BrushSamples::Tip, BrushSamples::Name, BrushSamples::Stroke]
        {
            app.options.brush_samples = mode;
            for width in [156., 246., 320., 560.] {
                let out = library_frame(&mut app, &ctx, width, vec![]);
                let first = library_target(&app, names[0]);
                let second = library_target(&app, names[1]);
                assert!(first.height() > 40. && !first.intersects(second));
                assert_eq!(first.top() == second.top(), width > 240.);
                for (suffix, rect) in [("01", first), ("02", second)] {
                    let label = out
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(t)
                                if t.galley.job.text.ends_with(suffix) =>
                            {
                                Some(t)
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| {
                            panic!("missing {mode:?} {width} {suffix}")
                        });
                    let bounds = egui::Rect::from_min_size(
                        label.pos,
                        label.galley.size(),
                    );
                    assert!(
                        rect.contains_rect(bounds),
                        "{mode:?} {width} {bounds:?} {rect:?}"
                    );
                    assert!(label.galley.job.text.contains('…'));
                    assert_eq!(
                        label.galley.job.sections[0].format.font_id.size,
                        24.
                    );
                }
                assert_eq!(
                    app.brush_library.previews.iter().all(Option::is_none),
                    mode == BrushSamples::Name
                );
            }
        }
    }

    #[test]
    fn tip_samples_use_raw_alpha_or_a_single_procedural_dab() {
        let mut brush = Brush {
            operation: BrushOperation::Erase,
            opacity: 0.1,
            tip: BrushTip::Image {
                width: 3,
                height: 1,
                mask: Arc::new(vec![0, 100, 255]),
            },
            ..Default::default()
        };
        let image = library_tip_image(&brush);
        assert_eq!(image.size, [3, 1]);
        assert_eq!(
            image.pixels.iter().map(|p| p.a()).collect::<Vec<_>>(),
            [0, 100, 255]
        );
        for tip in
            [BrushTip::Round, BrushTip::Soft, BrushTip::Flat, BrushTip::Pencil]
        {
            brush.tip = tip;
            let image = library_tip_image(&brush);
            assert_eq!(image.size, [64, 64]);
            assert_eq!(image.pixels[0].a(), 0);
            assert!(image.pixels.iter().any(|p| p.a() > 100));
        }
    }

    #[test]
    fn import_footer_and_add_tool_stay_visible_at_large_sizes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        for size in [13., 18., 24.] {
            app.options.font_size = size;
            app.apply_font_options(&ctx).unwrap();
            for width in [156., 190., 210., 246., 320., 560.] {
                library_frame(&mut app, &ctx, width, vec![]);
                let add = library_target(&app, "Add tool");
                let import = library_target(&app, "Import tips");
                let row = library_target(&app, "Round pen");
                assert!(
                    (add.height() - import.height()).abs() <= 1.,
                    "{size}, {width}: {add:?} {import:?}"
                );
                assert!(
                    add.right() < import.left()
                        && import.right() <= row.left() + width + 0.5,
                    "size {size} width {width} · {add:?} {import:?} {row:?}"
                );
                assert!(
                    import.bottom()
                        <= library_target(&app, "Finder").top() + 301.,
                    "size {size} width {width} · {import:?}"
                );
            }
        }
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Add tool");
        assert!(egui::Popup::is_any_open(&ctx));
    }

    #[test]
    fn imported_batch_finder_tests_brush_and_edits_without_touching_canvas() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let art = app.documents.active_session.document.clone();
        app.brush_library.imported = vec![1, 2];
        app.brush_library.favorites_only = true;
        app.presets[1].favorite = false;
        let reopen = |app: &mut Parfait| {
            for _ in 0..3 {
                library_frame(app, &ctx, 210., vec![]);
            }
            library_click(app, &ctx, "Recent");
            library_frame(app, &ctx, 210., vec![]);
        };
        reopen(&mut app);
        assert!(
            !app.brush_library.targets.iter().any(|(name, _)| name == "Find 0")
        );
        assert!(
            library_target(&app, "Find 1").right()
                < library_target(&app, "Brush 1").left()
        );
        library_click(&mut app, &ctx, "Favorite 1");
        assert!(app.presets[1].favorite && egui::Popup::is_any_open(&ctx));
        library_click(&mut app, &ctx, "Keyboard 2");
        assert_eq!(
            app.shortcut_editor.take().unwrap().selected,
            crate::shortcuts::Command::BrushPreset(2)
        );
        reopen(&mut app);
        library_click(&mut app, &ctx, "Rename 1");
        assert!(app.brush_library.naming.take().is_some());
        reopen(&mut app);
        library_click(&mut app, &ctx, "Find 1");
        assert_eq!(app.tip_name, app.presets[1].name);
        app.brush.size = 47.;
        app.brush.color = [29, 77, 110];
        let brush = app.brush.clone();
        reopen(&mut app);
        library_click(&mut app, &ctx, "Brush 1");
        assert!(app.brush_details.open);
        assert!(app.brush == brush);
        assert_eq!(app.documents.active_session.document, art);
        app.persist_preferences(true);
        drop(app);
        let app = Parfait::open_legacy(dir.path().into()).unwrap();
        assert!(
            app.presets[1].favorite && app.brush_library.imported.is_empty()
        );
    }

    #[test]
    fn imported_batch_reveals_first_tip_at_end_of_long_category() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        for n in 0..30 {
            let mut copy = app.presets[0].clone();
            copy.name = format!("가져온 펜 {n:02}");
            app.presets.push(copy);
        }
        app.keymap.set_presets(&app.presets);
        let slot = app.presets.len() - 2;
        app.brush_library.imported = vec![slot, slot + 1];
        app.brush_library.reveal = Some(slot);
        app.select_preset(slot);
        for _ in 0..4 {
            library_frame(&mut app, &ctx, 190., vec![]);
        }
        let pen = library_target(&app, "가져온 펜 28");
        let manage = library_target(&app, "Manage brushes");
        assert!(
            pen.top() > manage.bottom()
                && pen.bottom() <= manage.bottom() + 250.,
            "{pen:?}"
        );
        assert!(manage.right() <= pen.left() + 190.1);
    }

    #[test]
    fn imported_batch_tracks_deletions_and_uses_current_name() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        app.brush_library.imported = vec![1, 2, 3];
        app.delete_brush_preset(2);
        app.delete_brush_preset(0);
        assert_eq!(app.brush_library.imported, [0, 1]);
        app.presets[1].name = "나의 브러시 02".into();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Recent");
        library_frame(
            &mut app,
            &ctx,
            210.,
            vec![egui::Event::Text("나의브러시".into())],
        );
        library_click(&mut app, &ctx, "Find 1");
        assert_eq!(app.tip_name, "나의 브러시 02");
        app.delete_brush_preset(1);
        app.delete_brush_preset(0);
        library_frame(&mut app, &ctx, 210., vec![]);
        assert!(
            !app.brush_library.targets.iter().any(|(name, _)| name == "Recent")
        );
    }

    #[test]
    fn finder_searches_assigned_categories_and_keeps_focus_after_starring() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let original = app.tip_name.clone();
        let index = 1;
        app.tools.assign(
            app.presets[index].name.clone(),
            crate::tools::ToolCategory::Move,
        );
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Finder");
        for term in ["이 동", "NaVIgation"] {
            library_frame(
                &mut app,
                &ctx,
                210.,
                vec![egui::Event::Text(term.into())],
            );
            assert_eq!(app.brush_library.query, term);
            let row = library_target(&app, "Find 1");
            assert!(
                !app.brush_library
                    .targets
                    .iter()
                    .any(|(label, _)| label == "Find 0")
            );
            assert!(row.right() < library_target(&app, "Brush 1").left());
            if term == "이 동" {
                library_click(&mut app, &ctx, "Favorite 1");
                assert!(app.presets[index].favorite);
                assert!(ctx.text_edit_focused());
                library_click(&mut app, &ctx, "Clear search");
            }
        }
        assert_eq!(app.tip_name, original);
        library_click(&mut app, &ctx, "Brush 1");
        assert!(app.brush_details.open);
        assert_eq!(app.tip_name, app.presets[index].name);
    }

    #[test]
    fn finder_shares_one_preview_per_frame_with_dock_and_respects_name_mode() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.brush_samples = BrushSamples::Name;
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Finder");
        assert!(app.brush_library.previews.iter().all(Option::is_none));
        for mode in [BrushSamples::Stroke, BrushSamples::Tip] {
            app.options.brush_samples = mode;
            let mut count = 0;
            for _ in 0..app.presets.len() {
                library_frame(&mut app, &ctx, 210., vec![]);
                let next = app.brush_library.previews.iter().flatten().count();
                assert!(next <= count + 1);
                count = next;
                if !app.brush_library.sample_pending {
                    break;
                }
            }
            assert!(!app.brush_library.sample_pending);
            assert!(count >= 3 && count < app.presets.len());
            let texture = &app.brush_library.previews[1].as_ref().unwrap().1;
            assert_eq!(
                texture.size(),
                if mode == BrushSamples::Tip { [64, 64] } else { [240, 56] }
            );
        }
    }

    #[test]
    fn finder_in_small_window_keeps_actions_and_name_in_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(216., 318.));
        for recent in [false, true] {
            if recent {
                app.preview_recent_brushes(&ctx);
            } else {
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::new("capture_brush_finder"), true)
                });
            }
            for _ in 0..4 {
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| {
                        egui::CentralPanel::default()
                            .show(ui, |ui| app.brush_library_ui(ui, 280.));
                    },
                )
                .textures_delta
                .clear();
            }
            let row = library_target(&app, "Find 0");
            let list = library_target(&app, "Results");
            assert!(
                screen.contains_rect(list) && list.contains_rect(row),
                "{list:?} {row:?}"
            );
            let mut prev = row;
            for label in ["Brush 0", "Favorite 0", "Rename 0", "Keyboard 0"]
                .into_iter()
                .take(if recent { 4 } else { 2 })
            {
                let action = library_target(&app, label);
                assert!(
                    list.contains_rect(action) && !action.intersects(prev),
                    "{prev:?} {action:?} {list:?}"
                );
                prev = action;
            }
            egui::Popup::close_all(&ctx);
        }
    }

    #[test]
    fn finder_empty_favorites_can_search_all_without_losing_query() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.brush_library.favorites_only = true;
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Finder");
        library_frame(
            &mut app,
            &ctx,
            210.,
            vec![egui::Event::Text("연필".into())],
        );
        library_click(&mut app, &ctx, "Search all");
        assert!(!app.brush_library.favorites_only);
        assert_eq!(app.brush_library.query, "연필");
        assert!(ctx.text_edit_focused());
        library_target(&app, "Find 4");
    }

    #[test]
    fn finder_searches_across_categories_and_preserves_names_and_ink() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let artwork = app.documents.active_session.document.clone();
        let ink = [44, 85, 123];
        app.brush.color = ink;
        for p in defaults() {
            let (ko, en) = finder::names(&p.name);
            assert!(!en.is_empty() && ko != en);
            assert!(brush_label(&p.name).contains(&p.name));
        }
        assert_eq!(brush_label("Round pen 2"), "Round pen 2");
        let index =
            app.presets.iter().position(|p| p.name == "Soft eraser").unwrap();
        app.presets[index].favorite = true;
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Finder");
        library_frame(
            &mut app,
            &ctx,
            210.,
            vec![egui::Event::Text("부드러 운".into())],
        );
        assert_eq!(app.brush_library.query, "부드러 운");
        library_target(&app, "Find 1");
        library_click(&mut app, &ctx, "Favorites");
        assert!(app.brush_library.favorites_only);
        assert!(
            !app.brush_library
                .targets
                .iter()
                .any(|(label, _)| label == "Find 1")
        );
        library_click(&mut app, &ctx, &format!("Find {index}"));
        assert_eq!(app.tip_name, "Soft eraser");
        assert_eq!(
            app.tools.category,
            app.tools.preset_category(&app.presets[index])
        );
        assert!(!egui::Popup::is_any_open(&ctx));
        library_click(&mut app, &ctx, "Finder");
        library_frame(
            &mut app,
            &ctx,
            210.,
            vec![egui::Event::Text("RoUndPeN".into())],
        );
        library_click(&mut app, &ctx, "Find 0");
        assert_eq!(app.tip_name, "Round pen");
        assert_eq!(app.brush.color, ink);
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn finder_keeps_import_numbers_in_search_and_recent_rows() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        for n in 0..2 {
            app.presets[n].name =
                format!("손으로 그린 아주 긴 브러시 이름 ({n:02})");
        }
        app.keymap.set_presets(&app.presets);
        app.brush_library.imported = vec![0, 1];
        for finder in ["Finder", "Recent"] {
            library_frame(&mut app, &ctx, 210., vec![]);
            library_click(&mut app, &ctx, finder);
            library_frame(&mut app, &ctx, 210., vec![]);
            let out = library_frame(&mut app, &ctx, 210., vec![]);
            for n in 0..2 {
                let row = library_target(&app, &format!("Find {n}"));
                let suffix = format!("({n:02})");
                assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
                    if t.galley.text().ends_with(&suffix) && row.contains(t.pos)
                    && t.pos.x + t.galley.size().x <= row.right() + 0.5 && !t.galley.elided)),
                    "{finder} {suffix}");
            }
            egui::Popup::close_all(&ctx);
            for _ in 0..3 {
                library_frame(&mut app, &ctx, 210., vec![]);
            }
        }
    }

    #[test]
    fn finder_navigation_reveals_candidate_handles_ime_and_cancels() {
        use egui::{Event, ImeEvent, Key};
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let ink = app.brush.color;
        let original = app.tip_name.clone();
        let document = app.documents.active_session.document.clone();
        let frame = |app: &mut Parfait, events| {
            library_frame(app, &ctx, 210., events);
        };
        let key = |key, pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        let press = |app: &mut Parfait, k| {
            frame(app, vec![key(k, true), key(k, false)])
        };
        frame(&mut app, vec![]);
        library_click(&mut app, &ctx, "Finder");
        frame(&mut app, vec![Event::Text("zzzzzz".into())]);
        press(&mut app, Key::Enter);
        assert!(egui::Popup::is_any_open(&ctx));
        library_click(&mut app, &ctx, "Clear search");
        assert!(app.brush_library.query.is_empty());
        let last = app.presets.len() - 1;
        for _ in 0..last + 2 {
            press(&mut app, Key::ArrowDown);
        }
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        assert_eq!(app.tip_name, original);
        let results = library_target(&app, "Results");
        assert!(
            results.contains(
                library_target(&app, &format!("Find {last}")).center()
            )
        );
        press(&mut app, Key::Escape);
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(app.tip_name, original);
        // Let the closed popup lose its hit-test layer before the next click.
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        library_click(&mut app, &ctx, "Finder");
        assert!(egui::Popup::is_any_open(&ctx), "reopened");
        frame(
            &mut app,
            vec![Event::Ime(ImeEvent::Preedit {
                text: "지".into(),
                active_range_chars: None,
            })],
        );
        assert!(egui::Popup::is_any_open(&ctx), "preedit");
        press(&mut app, Key::ArrowDown);
        assert!(egui::Popup::is_any_open(&ctx), "IME candidate movement");
        frame(
            &mut app,
            vec![
                Event::Ime(ImeEvent::Commit("지우개".into())),
                key(Key::Enter, true),
                key(Key::Enter, false),
            ],
        );
        assert!(egui::Popup::is_any_open(&ctx));
        assert_eq!(app.tip_name, original);
        assert_eq!(app.brush_library.query, "지우개");
        press(&mut app, Key::ArrowDown);
        press(&mut app, Key::ArrowUp);
        press(&mut app, Key::ArrowDown);
        press(&mut app, Key::Enter);
        assert_eq!(app.tip_name, "Soft eraser");
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(app.brush.color, ink);
        assert_eq!(app.documents.active_session.document, document);
    }

    #[test]
    fn manage_menu_keeps_its_import_export_and_preset_actions() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let artwork = app.documents.active_session.document.clone();
        library_frame(&mut app, &ctx, 210., vec![]);
        library_click(&mut app, &ctx, "Manage brushes");
        let output = library_frame(&mut app, &ctx, 210., vec![]);
        fn contains_text(shape: &egui::Shape, label: &str) -> bool {
            match shape {
                egui::Shape::Text(text) => text.galley.job.text == label,
                egui::Shape::Vec(shapes) => {
                    shapes.iter().any(|shape| contains_text(shape, label))
                }
                _ => false,
            }
        }
        for label in [
            "브러시 끝·프리셋 가져오기…",
            "파일 형식·가져오기 도구…",
            "현재 프리셋 내보내기…",
            "브러시 묶음 내보내기…",
            "프리셋 저장",
            "다른 이름으로 저장…",
            "브러시 이름 변경…",
            "삭제한 기본 브러시 복원",
        ] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|shape| contains_text(&shape.shape, label)),
                "{label}"
            );
        }
        library_click(&mut app, &ctx, "Brush formats");
        assert!(app.tip_import.browsing_formats());
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn library_samples_use_transparent_light_ink_without_changing_property_samples()
     {
        let brush = Brush::default();
        let library = library_preview_image(&brush);
        let property = preview_image(&brush);
        assert_eq!(library.size, [240, 56]);
        assert_eq!(library.pixels[0], egui::Color32::TRANSPARENT);
        assert_eq!(property.pixels[0], egui::Color32::from_gray(188));
        assert!(
            library
                .pixels
                .iter()
                .any(|pixel| pixel.a() == 255 && pixel.r() == 235)
        );
        assert!(property.pixels.iter().any(|pixel| pixel.r() == 35
            && pixel.g() == 35
            && pixel.b() == 38));
        for pixel in library.pixels.iter().filter(|pixel| pixel.a() > 0) {
            assert_eq!(pixel.r(), pixel.g());
            assert_eq!(pixel.g(), pixel.b());
        }
        let mut recolored = brush;
        recolored.color = [255, 0, 120];
        assert_eq!(library.pixels, library_preview_image(&recolored).pixels);
    }

    #[test]
    fn library_preview_updates_remain_bounded_and_pause_during_drawing() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        library_frame(&mut app, &ctx, 210., vec![]);
        assert_eq!(app.brush_library.previews.iter().flatten().count(), 1);
        assert!(app.brush_library.sample_pending);
        let original_texture =
            app.brush_library.previews[0].as_ref().unwrap().1.id();
        app.presets[0].brush.opacity = 0.3;
        library_frame(&mut app, &ctx, 210., vec![]);
        assert_eq!(app.brush_library.previews.iter().flatten().count(), 1);
        assert_eq!(
            app.brush_library.previews[0].as_ref().unwrap().1.id(),
            original_texture
        );
        app.documents.active_session.editing.stroke = Some(Stroke::begin(
            &mut app.documents.active_session.document,
            app.brush.clone(),
            Point { x: 20., y: 20., pressure: 1. },
        ));
        for _ in 0..3 {
            library_frame(&mut app, &ctx, 210., vec![]);
            assert_eq!(app.brush_library.previews.iter().flatten().count(), 1);
        }
        app.documents.active_session.editing.stroke = None;
        library_frame(&mut app, &ctx, 210., vec![]);
        assert_eq!(app.brush_library.previews.iter().flatten().count(), 2);
        for _ in 0..app.presets.len() {
            library_frame(&mut app, &ctx, 210., vec![]);
            if !app.brush_library.sample_pending {
                break;
            }
        }
        assert!(!app.brush_library.sample_pending);
    }

    #[test]
    fn legacy_samples_migrate_and_arbitrary_curve_coordinates_survive_every_preset_path()
     {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.persist_preferences(true);
        let mut legacy: serde_json::Value =
            serde_json::from_str(&app.saved_preferences_json()).unwrap();
        legacy["version"] = serde_json::json!(1);
        legacy["brush"]["pressure_curve"] =
            serde_json::json!([0., 0.1, 0.4, 0.8, 1.]);
        legacy["presets"][0]["brush"]["pressure_curve"] =
            legacy["brush"]["pressure_curve"].clone();
        drop(app);
        parfait_storage::save_preferences(
            &dir.path().join("preferences.sqlite"),
            &legacy.to_string(),
        )
        .unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!app.preferences_read_failed);
        assert_eq!(
            app.brush.pressure_curve.points,
            vec![[0., 0.], [0.25, 0.1], [0.5, 0.4], [0.75, 0.8], [1., 1.]]
        );
        assert!(app.brush.opacity_curve.is_none());
        assert_eq!(app.brush.minimum_opacity, 0.);
        let original = app.documents.active_session.document.clone();
        let curve = parfait_core::ResponseCurve {
            points: vec![
                [0., 0.15],
                [0.17, 0.9],
                [0.62, 0.2],
                [0.81, 0.7],
                [1., 0.95],
            ],
            controls: Some(vec![
                [[0.04, 0.4], [0.13, 0.8]],
                [[0.25, 0.8], [0.5, 0.3]],
                [[0.7, 0.3], [0.75, 0.6]],
                [[0.85, 0.7], [0.95, 0.9]],
            ]),
        };
        app.brush.pressure_curve = curve.clone();
        let opacity_curve =
            parfait_core::ResponseCurve::from([0., 0.5, 0.71, 0.87, 1.]);
        app.brush.set_opacity_curve(opacity_curve.clone());
        app.brush.minimum_opacity = 0.2;
        app.brush.gap_mode = parfait_core::GapMode::Narrow;
        app.brush.spacing = 2.5;
        app.brush.continuous_spray = true;
        app.brush.spray_rate = 48.;
        app.save_current_preset();
        app.select_brush_group(BrushGroup::Eraser);
        app.select_brush_group(BrushGroup::Ink);
        assert_eq!(app.brush.pressure_curve, curve);
        app.brush.pressure_curve = Default::default();
        app.brush.gap_mode = parfait_core::GapMode::Fixed;
        app.brush.continuous_spray = false;
        app.restore_current_preset();
        assert_eq!(app.brush.pressure_curve, curve);
        assert_eq!(app.documents.active_session.document, original);
        assert_eq!(app.brush.opacity_curve.as_ref(), Some(&opacity_curve));
        assert_eq!(app.brush.minimum_opacity, 0.2);
        let portable = BrushFile { version: 9, preset: app.presets[0].clone() };
        let encoded = serde_json::to_vec(&portable).unwrap();
        let decoded: BrushFile = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.version, 9);
        assert_eq!(decoded.preset.brush.pressure_curve, curve);
        assert_eq!(
            decoded.preset.brush.opacity_curve.as_ref(),
            Some(&opacity_curve)
        );
        assert_eq!(decoded.preset.brush.minimum_opacity, 0.2);
        assert_eq!(
            decoded.preset.brush.gap_mode,
            parfait_core::GapMode::Narrow
        );
        assert_eq!(decoded.preset.brush.spacing, 2.5);
        assert!(decoded.preset.brush.continuous_spray);
        assert_eq!(decoded.preset.brush.spray_rate, 48.);
        let old_file = serde_json::json!({"version":1,"preset":{"name":"Legacy","brush":{"pressure_curve":[0.,0.1,0.4,0.8,1.]}}});
        let decoded: BrushFile = serde_json::from_value(old_file).unwrap();
        assert_eq!(decoded.preset.brush.pressure_curve.points[1], [0.25, 0.1]);
        let version_two = serde_json::json!({"version":2,"preset":{"name":"Coordinates","brush":{"pressure_curve":{"points":[[0.,0.],[0.37,0.7],[1.,1.]]}}}});
        let decoded: BrushFile = serde_json::from_value(version_two).unwrap();
        assert_eq!(decoded.preset.brush.pressure_curve.points[1], [0.37, 0.7]);
        assert!(decoded.preset.brush.pressure_curve.controls.is_none());
        for malformed in [
            serde_json::json!({"points":[[0.,0.],[0.,1.]]}),
            serde_json::json!({"points":[[0.,0.],[1.,2.]]}),
            serde_json::json!({"points":vec![[0.,0.];17]}),
            serde_json::json!({"points":[[0.,0.],[1.,1.]],"controls":[[[0.8,0.2],[0.2,0.8]]]}),
            serde_json::json!({"points":[[0.,0.],[1.,1.]],"controls":[]}),
        ] {
            assert!(
                serde_json::from_value::<parfait_core::ResponseCurve>(
                    malformed
                )
                .is_err()
            );
        }
        app.persist_preferences(true);
        assert!(app.error.is_none());
        let saved: serde_json::Value =
            serde_json::from_str(&app.saved_preferences_json()).unwrap();
        assert_eq!(saved["version"], crate::preferences::VERSION);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(restored.brush.pressure_curve, curve);
        assert_eq!(restored.brush.opacity_curve.as_ref(), Some(&opacity_curve));
        assert_eq!(restored.brush.minimum_opacity, 0.2);
        assert_eq!(restored.presets[0].brush.pressure_curve, curve);
        assert_eq!(restored.brush.gap_mode, parfait_core::GapMode::Narrow);
        assert!(restored.brush.continuous_spray);
        assert_eq!(restored.brush.spray_rate, 48.);
    }

    #[test]
    fn previous_preference_versions_default_to_fixed_gap_and_no_stationary_spray()
     {
        for version in 1..=3 {
            let dir = tempfile::tempdir().unwrap();
            let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
            app.brush.spacing = 0.67;
            app.persist_preferences(true);
            let mut encoded: serde_json::Value =
                serde_json::from_str(&app.saved_preferences_json()).unwrap();
            encoded["version"] = serde_json::json!(version);
            for key in ["gap_mode", "continuous_spray", "spray_rate"] {
                encoded["brush"].as_object_mut().unwrap().remove(key);
                for preset in encoded["presets"].as_array_mut().unwrap() {
                    preset["brush"].as_object_mut().unwrap().remove(key);
                }
            }
            drop(app);
            parfait_storage::save_preferences(
                &dir.path().join("preferences.sqlite"),
                &encoded.to_string(),
            )
            .unwrap();
            let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
            assert!(!restored.preferences_read_failed);
            assert_eq!(restored.brush.gap_mode, parfait_core::GapMode::Fixed);
            assert_eq!(restored.brush.spacing, 0.67);
            assert!(!restored.brush.continuous_spray);
            assert_eq!(restored.brush.spray_rate, 30.);
        }
    }

    #[test]
    fn tool_switch_restores_unsaved_settings_and_preserves_color_and_artwork() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        app.brush.size = 23.;
        app.brush.color = [12, 80, 165];
        app.select_brush_group(BrushGroup::Eraser);
        assert!(app.brush.erase);
        app.brush.size = 64.;
        app.select_brush_group(BrushGroup::Ink);
        assert!(!app.brush.erase);
        assert_eq!(app.brush.size, 23.);
        assert!(app.preset_modified());
        app.restore_current_preset();
        assert!(!app.preset_modified());
        assert_eq!(app.brush.size, 12.);
        app.select_brush_group(BrushGroup::Eraser);
        assert_eq!(app.brush.size, 64.);
        assert_eq!(app.brush.color, [12, 80, 165]);
        let pencil = app
            .presets
            .iter()
            .position(|preset| preset.name == "Graphite pencil")
            .unwrap();
        app.select_preset(pencil);
        assert!(!app.brush.erase);
        assert_eq!(BrushGroup::of(&app.brush), BrushGroup::Sketch);
        assert_eq!(app.documents.active_session.document, artwork);
    }

    #[test]
    fn favorites_filters_and_old_preferences_survive_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.presets[0].favorite = true;
        app.brush_library.group = None;
        app.brush_library.favorites_only = true;
        app.brush_library.query = "ROUND".into();
        assert_eq!(
            app.presets
                .iter()
                .filter(|preset| app.brush_library.matches(preset))
                .count(),
            1
        );
        app.brush_library.group = Some(BrushGroup::Eraser);
        assert!(
            !app.presets.iter().any(|preset| app.brush_library.matches(preset))
        );
        app.brush_library.group = None;
        app.brush.size = 41.;
        app.save_current_preset();
        assert!(app.presets[0].favorite);
        app.persist_preferences(true);
        assert!(app.error.is_none());
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(restored.presets[0].favorite);
        assert!(restored.brush_library.favorites_only);
        assert_eq!(restored.brush.size, 41.);
        assert!(restored.brush_library.query.is_empty());
        let mut old: serde_json::Value =
            serde_json::from_str(&restored.saved_preferences_json()).unwrap();
        old.as_object_mut().unwrap().remove("brush_library");
        for preset in old["presets"].as_array_mut().unwrap() {
            preset.as_object_mut().unwrap().remove("favorite");
        }
        drop(restored);
        parfait_storage::save_preferences(
            &dir.path().join("preferences.sqlite"),
            &serde_json::to_string(&old).unwrap(),
        )
        .unwrap();
        let legacy = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(!legacy.preferences_read_failed);
        assert_eq!(legacy.brush.size, 41.);
        assert!(legacy.presets.iter().all(|preset| !preset.favorite));
        assert_eq!(legacy.brush_library.group, Some(BrushGroup::Ink));
    }

    #[test]
    fn old_brush_files_and_missing_erasers_remain_usable() {
        let json = serde_json::json!({ "version": 1, "preset": { "name": "Old pencil", "brush": Brush { tip: BrushTip::Pencil, ..Default::default() } } });
        let file: BrushFile = serde_json::from_value(json).unwrap();
        assert!(!file.preset.favorite);
        assert_eq!(BrushGroup::of(&file.preset.brush), BrushGroup::Sketch);
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.presets.retain(|preset| !preset.brush.erase);
        app.select_brush_group(BrushGroup::Eraser);
        assert!(app.brush.erase);
        assert!(app.presets.iter().any(|preset| preset.name == app.tip_name));
        assert_ne!(
            preview_image(&Brush::default()).pixels,
            preview_image(&file.preset.brush).pixels
        );
    }
}
#[cfg(test)]
mod pressure_spacing_tests {
    use super::*;
    #[test]
    fn opacity_mode_portable_restart_and_legacy_preferences_keep_explicit_semantics()
     {
        use parfait_core::OpacityMode;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let marker = app
            .presets
            .iter()
            .find(|preset| preset.name == "Capped marker")
            .unwrap()
            .clone();
        assert_eq!(marker.brush.opacity_mode, OpacityMode::PerStroke);
        let encoded = serde_json::to_value(BrushFile {
            version: 8,
            preset: marker.clone(),
        })
        .unwrap();
        let decoded: BrushFile =
            serde_json::from_value(encoded.clone()).unwrap();
        assert!(decoded.preset == marker);
        for version in 1..=7 {
            let mut legacy = encoded.clone();
            legacy["version"] = version.into();
            legacy["preset"]["brush"]
                .as_object_mut()
                .unwrap()
                .remove("opacity_mode");
            let decoded: BrushFile = serde_json::from_value(legacy).unwrap();
            assert_eq!(decoded.preset.brush.opacity_mode, OpacityMode::PerDab);
        }
        app.brush = marker.brush;
        app.tip_name = marker.name;
        app.persist_preferences(true);
        let json = app.saved_preferences_json();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&json).unwrap()["version"],
            crate::preferences::VERSION
        );
        drop(app);
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(app.brush.opacity_mode, OpacityMode::PerStroke);
        let path = dir.path().join("preferences.sqlite");
        for version in 1..=8 {
            let mut legacy: serde_json::Value =
                serde_json::from_str(&json).unwrap();
            legacy["version"] = version.into();
            legacy["brush"].as_object_mut().unwrap().remove("opacity_mode");
            for preset in legacy["presets"].as_array_mut().unwrap() {
                preset["brush"].as_object_mut().unwrap().remove("opacity_mode");
            }
            parfait_storage::save_preferences(&path, &legacy.to_string())
                .unwrap();
            app.restore_preferences();
            assert!(!app.preferences_read_failed);
            assert_eq!(app.brush.opacity_mode, OpacityMode::PerDab);
        }
        let mut invalid: serde_json::Value =
            serde_json::from_str(&json).unwrap();
        invalid["brush"]["opacity_mode"] = "Unknown mode".into();
        let invalid = invalid.to_string();
        parfait_storage::save_preferences(&path, &invalid).unwrap();
        app.restore_preferences();
        assert!(app.preferences_read_failed);
        app.persist_preferences(true);
        assert_eq!(app.saved_preferences_json(), invalid);
    }
    #[test]
    fn pressure_spacing_exchange_restart_and_old_file_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.brush.pressure_spacing = true;
        app.brush.minimum_spacing = 0.32;
        app.brush.spacing_curve = [1., 0.9, 0.3, 0.1, 0.].into();
        app.save_current_preset();
        let expected = app.brush.clone();
        let file = BrushFile {
            version: 7,
            preset: app
                .presets
                .iter()
                .find(|preset| preset.name == app.tip_name)
                .unwrap()
                .clone(),
        };
        let encoded = serde_json::to_value(file).unwrap();
        let decoded: BrushFile =
            serde_json::from_value(encoded.clone()).unwrap();
        assert!(decoded.preset.brush == expected);
        app.persist_preferences(true);
        drop(app);
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert!(app.brush == expected);
        for version in 1..=6 {
            let mut legacy = encoded.clone();
            legacy["version"] = version.into();
            for field in
                ["pressure_spacing", "minimum_spacing", "spacing_curve"]
            {
                legacy["preset"]["brush"]
                    .as_object_mut()
                    .unwrap()
                    .remove(field);
            }
            let restored: BrushFile = serde_json::from_value(legacy).unwrap();
            assert!(!restored.preset.brush.pressure_spacing);
            assert_eq!(restored.preset.brush.minimum_spacing, 0.1);
            assert_eq!(restored.preset.brush.spacing_curve, Default::default());
        }
        for invalid in [serde_json::json!(-0.1), serde_json::json!(1.1)] {
            let mut file = encoded.clone();
            file["preset"]["brush"]["minimum_spacing"] = invalid;
            let restored: BrushFile = serde_json::from_value(file).unwrap();
            assert!(!restored.preset.brush.validate());
        }
    }
}
