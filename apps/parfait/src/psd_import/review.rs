//! Compare the two cached PSD renderings. The reader owns compatibility decisions.
use super::*;
use crate::widgets::{self, Icon, dialog_keys::APPLY};
use egui::{Event, Key, RichText, Ui, vec2};

/// Selection layers store their area in a mask. Do not count it twice.
#[derive(Default, PartialEq, Debug)]
pub(super) struct Contents {
    pub layers: usize,
    pub folders: usize,
    pub masks: usize,
    pub selections: usize,
}

pub(super) fn contents(doc: &Document) -> Contents {
    let mut result = Contents::default();
    for layer in &doc.layers {
        if layer.kind.is_selection() {
            result.selections += 1;
            continue;
        }
        if layer.kind == LayerKind::Folder {
            result.folders += 1;
        } else {
            result.layers += 1;
        }
        result.masks += usize::from(layer.mask.is_some());
    }
    result
}

impl Review {
    fn choose(&mut self, layered: bool) {
        let available = if layered {
            self.imported.layered.is_some()
        } else {
            self.imported.merged.is_some()
        };
        if available && self.layered != layered {
            self.layered = layered;
            self.error = None;
        }
    }

    fn keyboard(&mut self, ui: &Ui) -> bool {
        let ctx = ui.ctx();
        if !ctx.memory(|m| m.top_modal_layer() == Some(ui.layer_id()))
            || egui::Popup::is_any_open(ctx)
            || crate::file_dialog::input_blocked(ctx)
        {
            return false;
        }
        let focus = ctx.memory(|m| m.focused());
        let mut accept = false;
        let mut selected = false;
        ctx.input_mut(|i| {
            let mut ime = self.composing;
            for event in &i.events {
                if let Event::Ime(event) = event {
                    ime = true;
                    self.composing = matches!(
                        event,
                        egui::ImeEvent::Preedit { text, .. } if !text.is_empty()
                    );
                }
            }
            i.events.retain(|event| {
                let Event::Key {
                    key, modifiers, repeat, pressed: true, ..
                } = event
                else {
                    return true;
                };
                if ime
                    && matches!(
                        key,
                        Key::Enter
                            | Key::Escape
                            | Key::Num1
                            | Key::Num2
                            | Key::F9
                    )
                {
                    return false;
                }
                if *key == Key::Enter
                    && (modifiers.command_only()
                        || modifiers.is_none() && focus.is_none())
                {
                    accept |= !repeat;
                    return false;
                }
                if !modifiers.is_none() {
                    return true;
                }
                match key {
                    Key::Num1 | Key::Num2 => {
                        if !repeat {
                            self.choose(*key == Key::Num1);
                            selected = true;
                        }
                    }
                    Key::F9 => {
                        if !repeat {
                            self.large = !self.large;
                        }
                    }
                    Key::Enter | Key::Escape if *repeat => {}
                    _ => return true,
                }
                false
            });
        });
        if selected && let Some(id) = focus {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        accept
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        queue: &crate::file_opens::FileOpens,
    ) -> (bool, bool) {
        let mut accept = self.keyboard(ui);
        let screen = ui.ctx().content_rect();
        let both =
            self.imported.layered.is_some() && self.imported.merged.is_some();
        let compare = both && !self.large && screen.width() >= 676.;
        let max_width = if compare {
            800.
        } else if self.large {
            758.
        } else {
            500.
        };
        let width = (screen.width() - 48.).clamp(1., max_width);
        ui.set_width(width);
        let size =
            egui::TextStyle::Body.resolve(ui.style()).size.clamp(11., 16.);
        let [w, h] = self.imported.original_size;
        ui.horizontal(|ui| {
            let (slot, _) = ui.allocate_exact_size(
                egui::Vec2::splat(26.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(ui, slot, Icon::PsdFile, false, 24.);
            ui.heading("PSD 열기");
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let (icon, hint) = if self.large {
                        (Icon::ZoomOut, "미리보기 축소 · Reduce preview")
                    } else {
                        (Icon::ZoomIn, "미리보기 확대 · Enlarge preview")
                    };
                    if widgets::flat_icon(ui, icon, self.large, hint, 26.)
                        .clicked()
                    {
                        self.large = !self.large;
                        ui.ctx().request_repaint();
                    }
                    if ui.available_width() > 156. {
                        ui.label(
                            RichText::new(format!("원본  {w} × {h} px"))
                                .size(size)
                                .weak(),
                        );
                    }
                },
            );
        });
        let name = crate::ui_text::display_name(
            &self.path.file_name().unwrap_or_default().to_string_lossy(),
        )
        .replace(char::is_control, " ");
        let font = egui::FontId::proportional(size);
        let galley = crate::ui_text::fit_name(
            ui,
            &name,
            width,
            font,
            ui.visuals().text_color(),
        );
        ui.add(egui::Label::new(galley))
            .on_hover_text(self.path.display().to_string());
        queue.hint_ui(ui);
        ui.separator();
        let budget = (screen.height()
            - 244.
            - if self.error.is_some() { 36. } else { 0. })
        .clamp(72., if self.large { 620. } else { 510. });
        egui::ScrollArea::vertical()
            .id_salt(("psd_review_info", &self.path, compare, self.large))
            .max_height(budget)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                if compare {
                    let height = (budget * 0.46).clamp(88., 232.);
                    ui.columns(2, |columns| {
                        for (ui, layered) in
                            columns.iter_mut().zip([true, false])
                        {
                            self.card(ui, layered, height, size);
                        }
                    });
                } else {
                    if widgets::psd_mode(
                        ui,
                        &mut self.layered,
                        self.imported.layered.is_some(),
                        self.imported.merged.is_some(),
                    ) {
                        self.error = None;
                    }
                    let height = (budget
                        * if self.large { 0.69 } else { 0.44 })
                    .clamp(72., 395.);
                    let (area, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), height),
                        egui::Sense::hover(),
                    );
                    self.preview(ui, self.layered, area);
                }
                self.details(ui, compare);
            });
        if let Some(error) = &self.error {
            ui.add(
                egui::Label::new(
                    RichText::new(error).color(ui.visuals().error_fg_color),
                )
                .truncate(),
            )
            .on_hover_text(error);
        }
        ui.separator();
        self.status(ui, size);
        let mut cancel = false;
        widgets::action_row(ui, |ui| {
            cancel = widgets::action_button(
                ui,
                "취소",
                (width * 0.23).clamp(54., 86.),
            )
            .on_hover_text("이 파일과 대기 중인 파일 열기 취소 · Cancel · Esc")
            .clicked();
            accept |= widgets::primary_button(
                ui,
                "열기",
                (width * 0.27).clamp(68., 112.),
            )
            .on_hover_text(format!("선택한 방식으로 열기 · Open · {APPLY}"))
            .clicked();
            let hint = if !both {
                "F9 확대/축소   ·   Esc 취소".to_owned()
            } else if width >= 616. {
                format!(
                    "1 레이어   2 통합   ·   F9 확대/축소   ·   {APPLY} 열기   ·   Esc 취소"
                )
            } else if width >= 340. {
                "1 레이어   2 통합   F9 확대/축소".to_owned()
            } else {
                "F9 확대".to_owned()
            };
            ui.add(
                egui::Label::new(
                    RichText::new(hint).size(size.min(13.)).weak(),
                )
                .truncate(),
            );
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("psd_review_bounds"), ui.min_rect())
        });
        (accept, cancel)
    }

    fn status(&self, ui: &mut Ui, size: f32) {
        let imported = &self.imported;
        let warning = imported.appearance_matches == Some(false)
            || !imported.warnings.is_empty();
        let status = if imported.layered.is_none() {
            "통합 이미지만 열 수 있습니다."
        } else if imported.merged.is_none() {
            "레이어로만 열 수 있습니다."
        } else if imported.appearance_matches == Some(false) {
            if self.layered {
                "레이어 유지 선택 · 저장된 모양과 다릅니다."
            } else {
                "통합 이미지 선택 · 저장된 모양을 유지합니다."
            }
        } else if warning {
            "위의 가져오기 주의 사항을 확인하세요."
        } else {
            "원본 PSD를 유지하고 새 그림으로 엽니다."
        };
        let text = RichText::new(status).size(size);
        ui.label(if warning {
            text.color(ui.visuals().warn_fg_color)
        } else {
            text.weak()
        });
    }

    fn card(&mut self, ui: &mut Ui, layered: bool, height: f32, size: f32) {
        let doc = if layered {
            self.imported.layered.as_ref()
        } else {
            self.imported.merged.as_ref()
        };
        let Some(doc) = doc else {
            return;
        };
        let layers = contents(doc).layers;
        let (icon, label, tip) = if layered {
            (Icon::Layers, "레이어 유지", "레이어별로 편집 · Keep layers · 1")
        } else {
            (
                Icon::Material,
                "통합 이미지",
                "저장된 모양으로 열기 · Merged image · 2",
            )
        };
        let subtitle = format!(
            "{} × {} px   ·   레이어 {layers}개",
            doc.width, doc.height
        );
        let (rect, r) = ui.allocate_exact_size(
            vec2(ui.available_width(), height + 68.),
            egui::Sense::click(),
        );
        if r.clicked() {
            self.choose(layered);
        }
        let selected = self.layered == layered;
        r.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                selected,
                label,
            )
        });
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("psd_mode", layered)), rect)
        });
        let v = ui.visuals();
        let style = ui.style().interact_selectable(&r, selected);
        let p = ui.painter_at(rect);
        let stroke = if r.has_focus() {
            egui::Stroke::new(2., v.strong_text_color())
        } else if selected || r.hovered() {
            egui::Stroke::new(
                if selected { 2. } else { 1. },
                v.selection.stroke.color,
            )
        } else {
            v.widgets.noninteractive.bg_stroke
        };
        p.rect(
            rect,
            v.menu_corner_radius,
            style.weak_bg_fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let slot = egui::Rect::from_center_size(
            rect.min + vec2(20., 18.),
            vec2(22., 22.),
        );
        widgets::paint_flat_icon(ui, slot, icon, selected, 20.);
        p.text(
            rect.min + vec2(37., 18.),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(size + 2.),
            v.strong_text_color(),
        );
        if selected {
            widgets::paint_flat_icon(
                ui,
                slot.translate(vec2(rect.width() - 40., 0.)),
                Icon::Check,
                true,
                20.,
            );
        }
        let sub = crate::ui_text::fit_name(
            ui,
            &subtitle,
            rect.width() - 24.,
            egui::FontId::proportional(size),
            v.text_color(),
        );
        p.galley(
            rect.left_bottom() + vec2(12., -17. - sub.size().y * 0.5),
            sub,
            v.text_color(),
        );
        let area = egui::Rect::from_min_size(
            rect.min + vec2(8., 35.),
            vec2(rect.width() - 16., height),
        );
        self.preview(ui, layered, area);
        r.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    fn preview(&mut self, ui: &mut Ui, layered: bool, area: egui::Rect) {
        if !ui.is_rect_visible(area) {
            return;
        }
        let (preview, doc) = if layered {
            (&mut self.layered_preview, &self.imported.layered)
        } else {
            (&mut self.merged_preview, &self.imported.merged)
        };
        let (Some(preview), Some(doc)) = (preview, doc) else {
            return;
        };
        let texture = preview.texture.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "psd_import_preview",
                preview.image.clone(),
                egui::TextureOptions::LINEAR,
            )
        });
        let original = (layered
            && [doc.width, doc.height] != self.imported.original_size)
            .then(|| {
                let [x, y] = self.imported.origin;
                let [w, h] = self.imported.original_size;
                egui::Rect::from_min_max(
                    egui::pos2(
                        x as f32 / doc.width as f32,
                        y as f32 / doc.height as f32,
                    ),
                    egui::pos2(
                        (x + w) as f32 / doc.width as f32,
                        (y + h) as f32 / doc.height as f32,
                    ),
                )
            });
        ui.painter().rect_filled(
            area,
            ui.visuals().menu_corner_radius,
            ui.visuals().extreme_bg_color,
        );
        let size = vec2(doc.width as f32, doc.height as f32);
        let scale = ((area.width() - 10.) / size.x)
            .min((area.height() - 10.) / size.y)
            .max(0.);
        let rect = egui::Rect::from_center_size(area.center(), size * scale);
        #[cfg(test)]
        if layered == self.layered {
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("psd_preview_rect"), rect)
            });
        }
        preview_ui(ui, texture, original, None, rect);
    }

    fn details(&self, ui: &mut Ui, compare: bool) {
        let doc = if self.layered {
            &self.imported.layered
        } else {
            &self.imported.merged
        };
        if let Some(doc) = doc {
            let Contents { layers, folders, masks, selections } = contents(doc);
            if self.layered {
                ui.strong(format!(
                    "레이어 {layers}개 · 폴더 {folders}개 · 마스크 {masks}개"
                ));
                if [doc.width, doc.height] != self.imported.original_size {
                    ui.label(format!(
                        "캔버스 밖 픽셀을 보존하도록 {} × {} px로 넓힙니다. 테두리는 원래 캔버스입니다.",
                        doc.width, doc.height
                    ));
                }
            } else {
                ui.strong(
                    "한 장으로 엽니다. 원본 레이어를 따로 편집할 수 없습니다.",
                );
            }
            if selections > 0 {
                ui.label(format!("저장 선택 {selections}개 · 레이어 메뉴에서 선택 영역으로 복원할 수 있습니다."));
            }
        }
        if !self.imported.warnings.is_empty() {
            egui::Frame::group(ui.style())
                .fill(ui.visuals().faint_bg_color)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!(
                            "가져오기 주의 사항 · {}건",
                            self.imported.warnings.len()
                        ),
                    );
                    for warning in &self.imported.warnings {
                        ui.label(format!("• {warning}"));
                    }
                });
        } else if compare && self.imported.appearance_matches == Some(true) {
            ui.weak("원본 캔버스 안에서 두 결과가 허용 오차 내로 일치합니다.");
        }
    }
}
