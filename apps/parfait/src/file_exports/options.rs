use super::*;
use crate::shortcuts::Command;
use crate::widgets::dialog_keys::APPLY;

impl Parfait {
    pub(crate) fn output_dialog(&mut self, command: Command) {
        let Some(owner) = self.documents.active_key() else {
            return;
        };
        let format = match command {
            Command::ExportBmp | Command::SaveCopyBmp => {
                Format::Flat(Flat::new(Codec::Bmp))
            }
            Command::ExportTiff | Command::SaveCopyTiff => {
                Format::Flat(Flat::new(Codec::Tiff))
            }
            Command::ExportTarga | Command::SaveCopyTarga => {
                Format::Flat(Flat::new(Codec::Targa))
            }
            Command::ExportWebP | Command::SaveCopyWebP => {
                Format::Flat(Flat::new(Codec::WebP))
            }
            Command::SaveCopyProject => Format::Project,
            Command::SaveCopyPng => Format::Png,
            Command::SaveCopyJpeg | Command::ExportJpeg => {
                Format::Jpeg(JpegOptions::default())
            }
            _ => return,
        };
        self.exports.dialog = Some(ExportDialog {
            preview: Default::default(),
            keys: Default::default(),
            owner,
            initial_layered: false,
            format,
            copy: matches!(
                command,
                Command::SaveCopyProject
                    | Command::SaveCopyPng
                    | Command::SaveCopyJpeg
                    | Command::SaveCopyBmp
                    | Command::SaveCopyTiff
                    | Command::SaveCopyTarga
                    | Command::SaveCopyWebP
            ),
            options: psd::Options {
                layered: format == Format::Project,
                include_drafts: format == Format::Project,
            },
        });
    }
}

impl Format {
    pub(super) fn extensions(self) -> &'static [&'static str] {
        match self {
            Format::Flat(flat) => flat.codec.extensions(),
            Format::Jpeg(_) => &["jpg", "jpeg"],
            Format::Project => &["parfait"],
            Format::Png => &["png"],
            Format::Psd(_) => &["psd"],
        }
    }
}
impl ExportDialog {
    pub(super) fn extensions(&self) -> &'static [&'static str] {
        self.format.extensions()
    }
    pub(super) fn filename(&self, name: &str) -> String {
        let extension = self.format.extension();
        // Document titles can be imported and need not be valid local paths.
        let clean = name.replace(
            |c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c),
            "_",
        );
        let title = clean.trim().trim_matches('.');
        let stem = title
            .rsplit_once('.')
            .filter(|(_, suffix)| {
                [
                    "png", "jpg", "jpeg", "psd", "parfait", "tif", "tiff",
                    "bmp", "webp", "tga",
                ]
                .iter()
                .any(|s| suffix.eq_ignore_ascii_case(s))
            })
            .map_or(title, |(stem, _)| stem);
        let base = if stem.is_empty() { "그림" } else { stem };
        let suffix = if self.copy { " 복사본" } else { "" };
        format!(
            "{}{suffix}.{extension}",
            base.chars().take(58).collect::<String>()
        )
    }

    fn details(&mut self, ui: &mut egui::Ui, document: &Document, wide: bool) {
        ui.spacing_mut().item_spacing.y = 7.;
        if !wide {
            ui.weak(format!(
                "{} × {} px · RGB / 8비트",
                document.width, document.height
            ));
        }
        if matches!(self.format, Format::Psd(_)) {
            crate::widgets::psd_mode(ui, &mut self.options.layered, true, true);
            self.copy = self.options.layered;
        }
        if !wide {
            let suggested = self.filename(&document.name);
            ui.add(egui::Label::new(suggested.as_str()).truncate())
                .on_hover_text(suggested);
        }
        if self.format != Format::Project {
            ui.checkbox(&mut self.options.include_drafts, "밑그림 포함");
        }
        ui.separator();
        match &mut self.format {
            Format::Project => {
                ui.label("밑그림과 숨긴 레이어를 포함해 현재 그림을 편집 가능한 작업 파일로 저장합니다.");
                if document.quick_mask.is_some() {
                    ui.label("사본에는 퀵 마스크가 선택 범위로 저장됩니다.");
                }
                ui.label("기존 파일과 다른 새 이름을 선택하세요.");
                if !wide {
                    ui.collapsing("미리보기", |ui| {
                        self.preview_ui(ui, document, 158.)
                    });
                }
                ui.weak("저장한 뒤에도 원본에서 계속 작업합니다. 원본의 미저장 상태와 실행 취소 기록은 그대로입니다.");
                return;
            }
            Format::Png => {
                ui.label(
                    "보이는 레이어를 한 장으로 합칩니다. 투명도는 유지됩니다.",
                );
            }
            Format::Jpeg(jpeg) => jpeg.controls(ui),
            Format::Flat(flat) => flat.controls(ui),
            Format::Psd(channels) => {
                psd_summary(ui, document, self.options, channels);
            }
        }
        if !matches!(self.format, Format::Psd(_))
            && document.has_selection_layers()
        {
            ui.weak("선택 레이어는 그림 출력에 포함되지 않습니다. 영역을 보존하려면 Parfait 작업 파일을 저장해 주세요.");
        }
        if !wide {
            ui.collapsing("미리보기", |ui| {
                self.preview_ui(ui, document, 158.)
            });
        }
        ui.separator();
        ui.weak("원본은 그대로 유지됩니다. 편집 내용은 Parfait 작업 파일에 따로 저장하세요.");
    }

    pub(super) fn controls(
        &mut self,
        ctx: &egui::Context,
        document: &Document,
    ) -> (bool, bool) {
        let mut accept = false;
        let mut cancel = false;
        let mut submit = false;
        let id = egui::Id::new("image_export_options");
        let output = egui::Modal::new(id).show(ctx, |ui| {
            if ctx.memory(|m| m.top_modal_layer() == Some(ui.layer_id()))
                && !crate::file_dialog::input_blocked(ctx)
            {
                submit = self.keys.apply_shortcut(ctx);
            }
            let wide = ctx.content_rect().width() >= 760.
                && ctx.content_rect().height() >= 500.;
            let width = (ctx.content_rect().width() - 52.)
                .clamp(180., if wide { 780. } else { 486. });
            ui.set_width(width);
            let action =
                if self.copy { "복제 저장" } else { "통합 내보내기" };
            ui.horizontal(|ui| {
                use crate::widgets::{Icon, paint_flat_icon};
                let (slot, _) = ui.allocate_exact_size(
                    egui::Vec2::splat(26.),
                    egui::Sense::hover(),
                );
                let (icon, title) = match self.format {
                    Format::Psd(_) => {
                        (Icon::PsdFile, "PSD 저장 방식".to_owned())
                    }
                    Format::Project => {
                        (Icon::Layers, format!("Parfait {action}"))
                    }
                    _ => (
                        Icon::Material,
                        format!("{} {action}", self.format.label()),
                    ),
                };
                paint_flat_icon(ui, slot, icon, false, 24.);
                ui.heading(title);
                if wide {
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(
                                egui::RichText::new("채널당 8비트")
                                    .size(13.)
                                    .weak(),
                            );
                        },
                    );
                }
            });
            ui.separator();
            let line = ui.text_style_height(&egui::TextStyle::Button);
            let start = ui.cursor().top();
            let body = egui::ScrollArea::vertical()
                .id_salt((
                    "output_options",
                    self.format.extension(),
                    self.copy && !matches!(self.format, Format::Psd(_)),
                ))
                .max_height(
                    (ctx.content_rect().height() - 3. * line - 85.).max(60.),
                )
                .min_scrolled_height(60.)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if wide {
                        ui.spacing_mut().item_spacing.x = 16.;
                        ui.horizontal_top(|ui| {
                            let preview_width =
                                (ui.available_width() * 0.39).floor();
                            ui.vertical(|ui| {
                                ui.set_width(preview_width);
                                ui.spacing_mut().item_spacing =
                                    egui::vec2(6., 7.);
                                let h = (ctx.content_rect().height() * 0.34)
                                    .clamp(158., 220.);
                                self.preview_ui(ui, document, h);
                                let name = self.filename(&document.name);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&name).strong(),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(name);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.spacing_mut().item_spacing.x = 6.;
                                self.details(ui, document, true);
                            });
                        });
                    } else {
                        self.details(ui, document, false);
                    }
                });
            #[cfg(test)]
            {
                let rect = egui::Rect::from_min_max(
                    egui::pos2(body.inner_rect.left(), start),
                    egui::pos2(body.inner_rect.right(), ui.min_rect().bottom()),
                );
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("output_body"),
                        (rect, body.content_size),
                    )
                });
            }
            let _ = (body, start);
            ui.separator();
            crate::widgets::action_row(ui, |ui| {
                let reset = self.format != Format::Project;
                let cancel_width = (width * 0.23).clamp(54., 82.);
                let reset_width = (width * 0.26).clamp(64., 92.);
                let reserved = if reset { reset_width + 6. } else { 0. };
                cancel =
                    crate::widgets::action_button(ui, "취소", cancel_width)
                        .on_hover_text("Esc")
                        .clicked();
                accept = crate::widgets::primary_button(
                    ui,
                    "저장 위치…",
                    (line * 5.)
                        .clamp(108., 160.)
                        .min(ui.available_width() - reserved),
                )
                .on_hover_text(format!("저장 위치 선택 · {APPLY}"))
                .clicked();
                if reset
                    && crate::widgets::action_button(ui, "초기화", reset_width)
                        .on_hover_text(
                            "이 창의 출력 옵션을 기본값으로 되돌립니다.",
                        )
                        .clicked()
                {
                    self.options.include_drafts = false;
                    if matches!(self.format, Format::Psd(_)) {
                        self.format =
                            Format::Psd(psd::SelectionChannels::Preserve);
                        self.copy = self.initial_layered;
                        self.options.layered = self.initial_layered;
                    }
                    if let Format::Flat(flat) = &mut self.format {
                        *flat = Flat::new(flat.codec);
                    }
                    if let Format::Jpeg(options) = &mut self.format {
                        *options = JpegOptions::default();
                    }
                }
                if wide {
                    ui.label(
                        egui::RichText::new(format!(
                            "{APPLY} 저장 위치 선택     Esc 취소"
                        ))
                        .size(13.)
                        .weak(),
                    );
                } else if ui.available_width() > line * 5.8 {
                    ui.weak(APPLY);
                }
            });
        });
        #[cfg(test)]
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("output_modal"), output.response.rect)
        });
        if output.is_top_modal
            && !output.any_popup_open
            && !egui::Popup::is_any_open(ctx)
        {
            accept |= submit;
            cancel |= ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
        }
        (accept, cancel)
    }
}

/// Inspect layer metadata only. Pixel conversion and size validation stay in the writer.
fn psd_summary(
    ui: &mut egui::Ui,
    document: &Document,
    options: psd::Options,
    channels: &mut psd::SelectionChannels,
) {
    let mut layers = 0;
    let mut drafts = 0;
    let mut saved = 0;
    let mut rasterized = 0;
    for (index, layer) in document.layers.iter().enumerate() {
        if document.is_quick_mask_layer(index) {
            continue;
        }
        if layer.kind.is_selection() {
            saved += 1;
            continue;
        }
        layers += 1;
        drafts += usize::from(layer.draft);
        rasterized += usize::from(
            layer.kind.solid_color().is_some()
                || document.contents.iter().any(|node| node.layer == layer.id),
        );
    }
    if saved > 0 {
        let mut include = *channels == psd::SelectionChannels::Preserve;
        let toggle=ui.checkbox(&mut include,format!("저장 선택 {saved}개 포함"))
            .on_hover_text("저장 선택을 알파 채널로 전달합니다 · Export saved selection channels");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("psd_channels"), toggle.rect)
        });
        if toggle.changed() {
            *channels = if include {
                psd::SelectionChannels::Preserve
            } else {
                psd::SelectionChannels::Omit
            };
        }
    }
    if layers == 0 {
        ui.label("그림 레이어가 없어 투명한 이미지로 저장합니다.");
    } else if options.layered {
        ui.strong(format!("레이어와 폴더 {layers}개 · 숨긴 레이어 포함"));
        ui.label("이름·표시·불투명도·합성 모드·마스크를 보존합니다.");
        if rasterized > 0 {
            ui.label(format!("텍스트·벡터·용지·채우기 중 {rasterized}개는 픽셀 레이어로 바뀝니다."));
        }
        if drafts > 0 && !options.include_drafts {
            egui::Frame::group(ui.style())
                .fill(ui.visuals().faint_bg_color)
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let (slot, _) = ui.allocate_exact_size(
                            egui::Vec2::splat(18.),
                            egui::Sense::hover(),
                        );
                        crate::widgets::paint_flat_icon(
                            ui,
                            slot,
                            crate::widgets::Icon::EyeSlash,
                            false,
                            17.,
                        );
                        ui.vertical(|ui| {
                            ui.strong(format!(
                                "밑그림 {drafts}개는 숨긴 채 저장합니다."
                            ));
                            ui.label(
                                "픽셀까지 제외하려면 통합 이미지를 선택하세요.",
                            );
                        });
                    });
                });
        }
    } else {
        ui.strong("보이는 결과만 한 장으로 저장합니다.");
        ui.label(
            "숨긴 레이어는 빠지고 레이어와 마스크를 따로 편집할 수 없습니다.",
        );
        if drafts > 0 && !options.include_drafts {
            ui.label(format!("밑그림 {drafts}개는 제외합니다."));
        }
    }
    if saved > 0 {
        if *channels == psd::SelectionChannels::Preserve {
            ui.label(
                "숨겨진 저장 선택의 이름과 영역도 알파 채널로 전달합니다.",
            );
        } else {
            ui.label(
                "저장 선택은 PSD에서만 제외합니다. 그림 투명도는 유지됩니다.",
            );
        }
    }
    if document.quick_mask.is_some() || document.selection.is_some() {
        ui.weak("현재 선택을 채널로 전달하려면 먼저 선택 레이어로 저장하세요.");
    }
}
