//! Portable brush settings and raw, unrotated mask interchange.
use super::{
    BrushFile, BrushTip, Parfait, Preset, brush_label, library_preview_image,
    widgets,
};
use crate::{file_dialog::GuardedDialog, project_paths, widgets::dialog_keys};
use anyhow::{Context, Result, ensure};
use eframe::egui::{self, Color32};
use image::ImageEncoder;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Preset,
    Png,
    Gbr,
}

impl Format {
    fn ext(self) -> &'static str {
        match self {
            Self::Preset => "pbrush",
            Self::Png => "png",
            Self::Gbr => "gbr",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Preset => "Parfait · PBRUSH",
            Self::Png => "PNG",
            Self::Gbr => "GIMP · GBR",
        }
    }
}

pub(super) struct Draft {
    file: BrushFile,
    format: Format,
    white_paper: bool,
    saved: bool,
    stroke: Option<egui::TextureHandle>,
    tip: Option<egui::TextureHandle>,
    error: Option<String>,
    reveal_error: bool,
    keys: dialog_keys::DialogKeys,
}

impl Draft {
    fn new(mut preset: Preset, saved: bool) -> Self {
        preset.favorite = false;
        Self {
            file: BrushFile { version: 9, preset },
            format: Format::Preset,
            white_paper: false,
            saved,
            stroke: None,
            tip: None,
            error: None,
            reveal_error: false,
            keys: Default::default(),
        }
    }

    fn filename(&self) -> String {
        let stem = self.file.preset.name.replace(
            |c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c),
            "_",
        );
        let stem =
            stem.trim_matches([' ', '.']).chars().take(48).collect::<String>();
        format!("{}-brush.{}", stem, self.format.ext())
    }

    fn spacing(&self) -> u32 {
        // Read the base interval before the half-pixel drawing floor.
        let mut brush = self.file.preset.brush.clone();
        brush.size = 100.;
        brush.spacing_pixels().round().clamp(1., 1000.) as u32
    }

    fn encode(&self) -> Result<Vec<u8>> {
        let Preset { brush, name, .. } = &self.file.preset;
        ensure!(
            brush.validate()
                && !name.trim().is_empty()
                && name.len() <= 128
                && !name.chars().any(char::is_control),
            "브러시 이름과 설정을 확인하세요."
        );
        if self.format == Format::Preset {
            return Ok(serde_json::to_vec(&self.file)?);
        }
        let BrushTip::Image { width, height, mask } = &brush.tip else {
            anyhow::bail!("이미지 브러시 끝을 선택하세요.");
        };
        ensure!(mask.iter().any(|v| *v != 0), "완전히 투명한 브러시 끝입니다.");
        let mut bytes = Vec::new();
        if self.format == Format::Gbr {
            // GIMP v2, single-channel coverage. https://developer.gimp.org/core/standards/gbr/
            let spacing = (self.spacing() as f32 * (*width).max(*height) as f32
                / *width as f32)
                .round() as u32;
            for value in [
                29 + name.len() as u32,
                2,
                *width,
                *height,
                1,
                u32::from_be_bytes(*b"GIMP"),
                spacing,
            ] {
                bytes.extend(value.to_be_bytes());
            }
            bytes.extend(name.as_bytes());
            bytes.push(0);
            bytes.extend(mask.iter().copied());
        } else {
            let encoder = image::codecs::png::PngEncoder::new(&mut bytes);
            if self.white_paper {
                let gray = mask.iter().map(|&v| 255 - v).collect::<Vec<_>>();
                encoder.write_image(
                    &gray,
                    *width,
                    *height,
                    image::ExtendedColorType::L8,
                )?;
            } else {
                let pixels =
                    mask.iter().flat_map(|&a| [0, 0, 0, a]).collect::<Vec<_>>();
                encoder.write_image(
                    &pixels,
                    *width,
                    *height,
                    image::ExtendedColorType::Rgba8,
                )?;
            }
        }
        Ok(bytes)
    }

    fn save(&self, app: &Parfait, picked: &Path) -> Result<PathBuf> {
        let ext = self.format.ext();
        let exact = picked.extension().is_some();
        let path = if exact {
            ensure!(
                picked.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext)),
                "확장자를 .{ext}로 지정하세요."
            );
            picked.to_owned()
        } else {
            picked.with_extension(ext)
        };
        ensure!(!path.is_symlink(), "링크 대신 일반 파일 이름을 선택하세요.");
        ensure!(
            exact || !path.try_exists()?,
            "확장자를 붙인 파일이 이미 있습니다. 다른 이름을 선택하세요."
        );
        app.project_path_allowed(&path)?;
        let path = project_paths::resolved(&path)?;
        ensure!(
            !app.documents.sessions().any(|s| s
                .project
                .as_ref()
                .is_some_and(|p| project_paths::same_source(p, &path))),
            "열린 작업 파일 대신 다른 이름을 선택하세요."
        );
        crate::file_exports::write_small_export(&path, &self.encode()?, exact)
            .context(
                "브러시를 저장하지 못했습니다. 파일 이름과 위치를 확인하세요.",
            )?;
        Ok(path)
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        let brush = &self.file.preset.brush;
        let stroke = self.stroke.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "export-stroke",
                library_preview_image(brush),
                egui::TextureOptions::LINEAR,
            )
        });
        let (area, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 76.),
            egui::Sense::hover(),
        );
        let p = ui.painter_at(area);
        p.rect_filled(area, 4., ui.visuals().extreme_bg_color);
        let mut sample = area.shrink(6.);
        if let BrushTip::Image { width, height, mask } = &brush.tip {
            let tip = self.tip.get_or_insert_with(|| {
                let size = [*width as usize, *height as usize];
                let pixels = mask
                    .iter()
                    .map(|&a| Color32::from_black_alpha(a))
                    .collect();
                ui.ctx().load_texture(
                    "export-tip",
                    egui::ColorImage::new(size, pixels),
                    egui::TextureOptions::NEAREST,
                )
            });
            let frame =
                egui::Rect::from_min_size(sample.min, egui::Vec2::splat(64.));
            sample.min.x += 72.;
            p.rect_filled(frame, 0., Color32::WHITE);
            if self.format != Format::Png || !self.white_paper {
                for y in 0..8 {
                    for x in (y % 2..8).step_by(2) {
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                frame.min + egui::vec2(x as f32, y as f32) * 8.,
                                egui::Vec2::splat(8.),
                            ),
                            0.,
                            Color32::from_gray(202),
                        );
                    }
                }
            }
            let size = tip.size_vec2();
            let rect = egui::Rect::from_center_size(
                frame.center(),
                size * (64. / size.max_elem()),
            );
            egui::Image::new(&*tip).paint_at(ui, rect);
        }
        let size = stroke.size_vec2();
        let rect = egui::Rect::from_center_size(
            sample.center(),
            size * (sample.size() / size).min_elem(),
        );
        egui::Image::new(&*stroke).paint_at(ui, rect);
    }

    fn options(&mut self, ui: &mut egui::Ui, dims: Option<(u32, u32)>) {
        self.preview(ui);
        ui.horizontal_wrapped(|ui| {
            for format in [Format::Preset, Format::Png, Format::Gbr] {
                let enabled = format == Format::Preset || dims.is_some();
                let r = ui
                    .add_enabled(
                        enabled,
                        egui::Button::selectable(
                            self.format == format,
                            format.title(),
                        ),
                    )
                    .on_disabled_hover_text(
                        "이미지 브러시 끝이 필요합니다. · Image tip only",
                    );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("export_brush", format.title())),
                        r.rect,
                    )
                });
                if r.clicked() {
                    self.format = format;
                    self.error = None;
                }
            }
        });
        if let Some((w, h)) = dims {
            ui.strong(format!("브러시 끝   {w} × {h} px"));
        }
        match self.format {
            Format::Preset => {
                ui.label("Parfait에서 다시 쓸 브러시 이름, 모양, 필압과 간격 설정을 저장합니다.");
                if dims.is_none() {
                    ui.weak("PNG와 GBR은 이미지 브러시 끝이 있을 때 사용할 수 있습니다.");
                }
            }
            Format::Png => {
                ui.horizontal_wrapped(|ui| {
                    ui.radio_value(&mut self.white_paper, false, "투명 배경")
                        .on_hover_text("Black on transparent");
                    let _paper = ui
                        .radio_value(&mut self.white_paper, true, "흰 배경")
                        .on_hover_text("Grayscale on white");
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("export_paper", "흰 배경")),
                            _paper.rect,
                        )
                    });
                });
                ui.label("브러시 끝 모양만 저장합니다. 오른쪽 획과 필압·간격 설정은 포함되지 않습니다.");
            }
            Format::Gbr => {
                ui.label(format!(
                    "GIMP 회색조 팁과 이름, 기본 간격 {}%를 저장합니다. 필압과 획 설정은 제외됩니다.",
                    self.spacing()
                ));
            }
        }
        if self.format != Format::Preset && dims.is_some_and(|(w, h)| w != h) {
            ui.weak("원본 비율을 유지합니다. 다시 가져오면 정사각형 여백이 생깁니다.");
        }
        if let Some(error) = &self.error {
            let warning = ui.colored_label(ui.visuals().warn_fg_color, error);
            if std::mem::take(&mut self.reveal_error) {
                warning.scroll_to_me(None);
            }
        }
    }

    fn contents(&mut self, ui: &mut egui::Ui) -> (bool, bool) {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 44.).clamp(238., 394.));
        ui.spacing_mut().item_spacing.y = 7.;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(
                egui::Vec2::splat(24.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(
                ui,
                r,
                widgets::Icon::ExportBrush,
                false,
                23.,
            );
            ui.heading("브러시 내보내기");
        });
        let preset = &self.file.preset;
        let source =
            if self.saved { "저장된 설정" } else { "현재 설정" };
        let name = format!("{source}   ·   {}", brush_label(&preset.name));
        ui.add(egui::Label::new(&name).truncate()).on_hover_text(name);
        let dims = match preset.brush.tip {
            BrushTip::Image { width, height, .. } => Some((width, height)),
            _ => None,
        };
        let header = ui.min_rect().height();
        let reserve =
            ui.text_style_height(&egui::TextStyle::Button).max(24.) + 86.;
        egui::ScrollArea::vertical()
            .max_height((screen.y - header - reserve).max(62.))
            .show(ui, |ui| self.options(ui, dims));
        ui.separator();
        widgets::action_row(ui, |ui| {
            let cancel = widgets::action_button(ui, "취소", 76.)
                .on_hover_text("Esc")
                .clicked();
            let ok = widgets::primary_button(ui, "저장 위치…", 128.)
                .on_hover_text(dialog_keys::APPLY)
                .clicked();
            (ok, cancel)
        })
        .inner
    }
}

impl Parfait {
    pub(crate) fn brush_export_reason(&self) -> Option<&'static str> {
        if self.documents.is_empty() || self.navigation_tool != 0 {
            return Some("내보낼 브러시를 선택하세요.");
        }
        self.brush_exchange_reason()
    }
    pub(crate) fn begin_brush_export(
        &mut self,
        index: Option<usize>,
        ctx: &egui::Context,
    ) {
        if (index.is_some() && self.brush_exchange_reason().is_some())
            || crate::file_dialog::input_blocked(ctx)
        {
            return;
        }
        let preset = if let Some(slot) = index {
            let Some(p) = self.presets.get(slot) else {
                return;
            };
            p.clone()
        } else {
            if self.brush_export_reason().is_some() {
                return;
            }
            Preset {
                name: self.tip_name.clone(),
                brush: self.brush.clone(),
                favorite: false,
                properties: self.brush_details.properties,
            }
        };
        self.brush_library.export = Some(Draft::new(preset, index.is_some()));
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    pub(crate) fn brush_export_open(&self) -> bool {
        self.brush_library.export.is_some()
    }
    pub(crate) fn dismiss_brush_export(&mut self) {
        self.brush_library.export = None;
    }
    pub(crate) fn brush_export_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.brush_library.export.take() else {
            return;
        };
        let shortcut = draft.keys.apply_shortcut(ctx);
        let modal = egui::Modal::new(egui::Id::new("export-brush"))
            .show(ctx, |ui| draft.contents(ui));
        let (accept, cancel) = modal.inner;
        if modal.is_top_modal && !crate::file_dialog::input_blocked(ctx) {
            if cancel || modal.should_close() {
                return;
            }
            if (accept || shortcut)
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter(draft.format.title(), &[draft.format.ext()])
                    .set_file_name(draft.filename())
                    .guarded(ctx)
                    .save_file()
            {
                match draft.save(self, &path) {
                    Ok(path) => {
                        self.notice = Some(format!(
                            "브러시 저장 완료 · {}",
                            path.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                        ));
                        return;
                    }
                    Err(error) => {
                        draft.error = Some(format!("{error:#}"));
                        draft.reveal_error = true;
                    }
                }
            }
        }
        self.brush_library.export = Some(draft);
    }
}

#[cfg(test)]
pub(super) mod tests;
