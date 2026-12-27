//! Compare bounded previews without compositing document pixels on the UI thread.
use super::*;
use crate::widgets::{self, Icon};

impl Review {
    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        queue: &crate::file_opens::FileOpens,
    ) -> (bool, bool) {
        let screen = ui.ctx().content_rect();
        ui.set_width(
            (screen.width() - 48.)
                .clamp(1., if self.large { 760. } else { 500. }),
        );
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
                    }
                },
            );
        });
        let name = crate::ui_text::display_name(
            &self.path.file_name().unwrap_or_default().to_string_lossy(),
        )
        .replace(char::is_control, " ");
        ui.add(egui::Label::new(name).truncate())
            .on_hover_text(self.path.display().to_string());
        queue.hint_ui(ui);
        ui.separator();
        let budget = (screen.height() - 244.)
            .clamp(92., if self.large { 620. } else { 510. });
        egui::ScrollArea::vertical().id_salt(("psd_review_info",&self.path))
            .max_height(budget).auto_shrink([false,true]).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    for (layers,icon,label,tip) in [
                        (true,Icon::Layers,"레이어 유지","개별 레이어로 편집합니다 · Keep layers"),
                        (false,Icon::Material,"통합 이미지","PSD에 저장된 합성 결과로 엽니다 · Merged image"),
                    ]{
                        let available=if layers{self.imported.layered.is_some()}else{self.imported.merged.is_some()};
                        let glyph=egui::RichText::new(icon.glyph()).family(egui::FontFamily::Name("icons".into()));
                        let response=ui.add_enabled(available,egui::Button::new((glyph,label))
                            .selected(self.layered==layers).min_size(egui::vec2(0.,28.)))
                            .on_hover_text(tip).on_disabled_hover_text("이 파일에서 사용할 수 없는 방식입니다 · Unavailable");
                        response.widget_info(||egui::WidgetInfo::selected(egui::WidgetType::RadioButton,response.enabled(),
                            self.layered==layers,format!("{label} · {tip}")));
                        #[cfg(test)]
                        ui.data_mut(|d|d.insert_temp(egui::Id::new(("psd_mode",layers)),response.rect));
                        if response.clicked(){
                            self.layered=layers;
                            self.error=None;
                        }
                    }
                });
                let height=(budget*if self.large{0.69}else{0.44}).clamp(72.,395.);
                self.preview(ui,height);
                self.details(ui);
            });
        if let Some(error) = &self.error {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(error)
                        .color(ui.visuals().error_fg_color),
                )
                .truncate(),
            )
            .on_hover_text(error);
        }
        ui.separator();
        if self.imported.appearance_matches == Some(false) {
            ui.strong("레이어 합성과 통합 이미지가 다릅니다.");
        } else if !self.imported.warnings.is_empty() {
            ui.strong(format!(
                "가져오기 주의 사항 {}건 · 위 목록을 확인하세요",
                self.imported.warnings.len()
            ));
        } else {
            ui.weak("원본 PSD는 그대로 두고 새 그림으로 엽니다.");
        }
        let mut accept = false;
        let mut cancel = false;
        ui.horizontal_wrapped(|ui| {
            accept = widgets::labeled_action(
                ui,
                Icon::Folder,
                "열기",
                "선택한 방식으로 열기 · Open · Enter",
                true,
                true,
            )
            .clicked();
            cancel = widgets::labeled_action(
                ui,
                Icon::Undo,
                "취소",
                "이 파일과 대기 중인 파일 열기 취소 · Cancel · Esc",
                false,
                true,
            )
            .clicked();
        });
        (accept, cancel)
    }

    fn preview(&mut self, ui: &mut egui::Ui, height: f32) {
        let preview = if self.layered {
            &mut self.layered_preview
        } else {
            &mut self.merged_preview
        };
        let Some(preview) = preview else {
            return;
        };
        let texture = preview.texture.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "psd_import_preview",
                preview.image.clone(),
                egui::TextureOptions::LINEAR,
            )
        });
        let original = self
            .imported
            .layered
            .as_ref()
            .filter(|doc| {
                self.layered
                    && [doc.width, doc.height] != self.imported.original_size
            })
            .map(|doc| {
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
        let (area, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        if !ui.is_rect_visible(area) {
            return;
        }
        ui.painter().rect_filled(
            area,
            ui.visuals().menu_corner_radius,
            ui.visuals().extreme_bg_color,
        );
        let size = texture.size_vec2();
        let scale = ((area.width() - 10.) / size.x)
            .min((area.height() - 10.) / size.y)
            .max(0.);
        let rect = egui::Rect::from_center_size(area.center(), size * scale);
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("psd_preview_rect"), rect));
        preview_ui(ui, texture, original, rect);
    }

    fn details(&self, ui: &mut egui::Ui) {
        let [w, h] = self.imported.original_size;
        ui.label(format!("원본  {w} × {h} px"));
        let doc = if self.layered {
            &self.imported.layered
        } else {
            &self.imported.merged
        };
        if let Some(doc) = doc {
            let saved = saved_count(doc);
            if self.layered {
                ui.strong(format!(
                    "레이어 {}개 · {} × {} px",
                    doc.layers.len() - saved,
                    doc.width,
                    doc.height
                ));
                if [doc.width, doc.height] != self.imported.original_size {
                    ui.label("테두리는 원래 캔버스입니다. 바깥 픽셀을 보존하도록 작업 크기를 넓힙니다.");
                }
            } else {
                ui.strong("한 개의 이미지로 엽니다. 원본 레이어는 따로 편집할 수 없습니다.");
            }
            if saved > 0 {
                ui.label(format!("저장 선택 {saved}개 · 숨겨진 선택 레이어로 보관합니다. 레이어 메뉴에서 선택 영역으로 복원할 수 있습니다."));
            }
        }
        if !self.imported.warnings.is_empty() {
            ui.separator();
            ui.strong(format!(
                "가져오기 주의 사항 · {}건",
                self.imported.warnings.len()
            ));
            for warning in &self.imported.warnings {
                ui.label(format!("• {warning}"));
            }
        }
    }
}
