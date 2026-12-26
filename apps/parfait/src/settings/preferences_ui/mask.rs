use super::{Command, Options, Parfait, SettingsDialog};
use crate::{
    canvas_render::Overlay,
    color_settings::hex,
    mask_area::{TINT, Tint},
};
use eframe::egui::{self, Color32};

impl super::super::SettingsState {
    pub(crate) fn previewing_mask(&self) -> bool {
        self.dialog.as_ref().is_some_and(|d| {
            d.command == Command::EditPreferences
                && d.page == super::Page::Layers
        })
    }
}

impl Options {
    fn tint(&self) -> Tint {
        Tint {
            rgb: self.mask_color,
            alpha: ((u16::from(self.mask_opacity) * 255 + 50) / 100) as u8,
        }
    }
}

impl Parfait {
    // Use the draft while preferences are open, including in worker snapshots.
    // The actual session toggle remains untouched when preview is checked.
    pub(crate) fn mask_display_overlay(&self) -> Option<Overlay> {
        let doc = &self.documents.active_session.document;
        let layer = doc.layers.get(doc.active)?;
        layer.mask.as_ref()?;
        if layer.kind.is_selection() {
            return self
                .active_mask_overlay()
                .map(|id| Overlay { id, tint: Tint::default() });
        }
        let draft = self
            .settings
            .dialog
            .as_ref()
            .filter(|d| d.command == Command::EditPreferences);
        let (visible, tint) = match draft {
            Some(d) => (d.mask_preview, d.candidate.tint()),
            None => (self.active_mask_overlay().is_some(), self.options.tint()),
        };
        (visible && tint.alpha != 0).then_some(Overlay { id: layer.id, tint })
    }

    pub(super) fn mask_controls(
        &self,
        ui: &mut egui::Ui,
        dialog: &mut SettingsDialog,
    ) {
        let draft = &mut dialog.candidate;
        let before = (draft.tint(), dialog.mask_preview);
        let compact = ui.available_width()
            < ui.text_style_height(&egui::TextStyle::Button) * 15.;
        ui.horizontal_wrapped(|ui| {
            ui.label("영역 표시 색");
            ui.color_edit_button_srgb(&mut draft.mask_color)
                .on_hover_text("색 선택기 열기");
            if compact {
                ui.label(hex(draft.mask_color));
                ui.end_row();
            }
            for (name, color) in [
                ("보라", TINT),
                ("빨강", [255, 0, 0]),
                ("파랑", [0, 0, 255]),
                ("초록", [0, 200, 96]),
                ("검정", [0; 3]),
                ("흰색", [255; 3]),
            ] {
                let [r, g, b] = color;
                let mut button = egui::Button::new("")
                    .fill(Color32::from_rgb(r, g, b))
                    .min_size(egui::vec2(22., 22.));
                if draft.mask_color == color {
                    button = button.stroke(egui::Stroke::new(
                        2.,
                        if color == [255; 3] {
                            Color32::BLACK
                        } else {
                            Color32::WHITE
                        },
                    ));
                }
                let response = ui
                    .add(button)
                    .on_hover_text(format!("{name} · {}", hex(color)));
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        draft.mask_color == color,
                        name,
                    )
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("mask_swatch", name)),
                        response.rect,
                    )
                });
                if response.clicked() {
                    draft.mask_color = color;
                }
            }
            if !compact {
                ui.label(hex(draft.mask_color));
            }
        });
        if compact {
            ui.label("영역 표시 불투명도");
        }
        ui.horizontal_wrapped(|ui| {
            if !compact {
                ui.label("영역 표시 불투명도");
            }
            ui.spacing_mut().slider_width =
                (ui.available_width() - 100.).clamp(80., 172.);
            ui.add(
                egui::Slider::new(&mut draft.mask_opacity, 0..=100)
                    .show_value(false),
            );
            let number = ui
                .add(
                    egui::DragValue::new(&mut draft.mask_opacity)
                        .range(0..=100)
                        .suffix("%")
                        .speed(1.),
                )
                .on_hover_text("클릭해 0~100 입력");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("mask_opacity"), number.rect)
            });
            let _ = number;
        });
        ui.horizontal_wrapped(|ui| {
            let can_preview = !self.documents.is_empty() && {
                let doc = &self.documents.active_session.document;
                let layer = &doc.layers[doc.active];
                layer.mask.is_some() && !layer.kind.is_selection()
            };
            let mut preview = can_preview && dialog.mask_preview;
            let response = ui.add_enabled(
                can_preview,
                egui::Checkbox::new(&mut preview, "캔버스 미리 보기"),
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("mask_preview"), response.rect)
            });
            if response.changed() {
                dialog.mask_preview = preview;
            }
            response
                .on_disabled_hover_text("레이어 마스크를 선택해 주세요.")
                .on_hover_text("창을 닫으면 이전 표시 상태로 돌아갑니다.");
            swatch(ui, draft.tint());
        });
        let create = ui.checkbox(
            &mut draft.show_new_masks,
            if compact {
                "새 마스크 영역 자동 표시"
            } else {
                "마스크 작성 시 마스크 영역 표시"
            },
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("mask_on_create"), create.rect)
        });
        create.on_hover_text(
            "선택 범위에서 만드는 레이어 마스크에도 적용합니다.",
        );
        if draft.mask_opacity == 0 {
            ui.colored_label(
                Color32::LIGHT_YELLOW,
                "0%에서는 마스크 표시를 켜도 색이 보이지 않습니다.",
            );
        }
        ui.weak("표시 색은 그림과 저장 결과에 영향을 주지 않습니다. 선택 레이어와 퀵 마스크는 별도입니다.");
        ui.horizontal_wrapped(|ui| {
            let undo = ui.add_enabled(
                draft.tint() != self.options.tint()
                    || draft.show_new_masks != self.options.show_new_masks,
                egui::Button::new(if compact {
                    "되돌리기"
                } else {
                    "마스크 설정 되돌리기"
                }),
            );
            if undo.clicked() {
                draft.mask_color = self.options.mask_color;
                draft.mask_opacity = self.options.mask_opacity;
                draft.show_new_masks = self.options.show_new_masks;
            }
            let reset = ui.button("기본값으로 복원");
            if reset.clicked() {
                draft.mask_color = TINT;
                draft.mask_opacity = 50;
                draft.show_new_masks = false;
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("mask_undo"), undo.rect);
                d.insert_temp(egui::Id::new("mask_reset"), reset.rect);
            });
        });
        if before != (draft.tint(), dialog.mask_preview) {
            ui.ctx().request_repaint();
        }
    }
}

fn swatch(ui: &mut egui::Ui, tint: Tint) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(112., 22.), egui::Sense::hover());
    let [r, g, b] = tint.rgb;
    for i in 0..4 {
        let cell = egui::Rect::from_min_size(
            rect.min + egui::vec2(i as f32 * 28., 0.),
            egui::vec2(28., 22.),
        );
        ui.painter().rect_filled(
            cell,
            0.,
            Color32::from_gray(if i < 2 { 54 } else { 220 }),
        );
        if i % 2 != 0 {
            ui.painter().rect_filled(
                cell,
                0.,
                Color32::from_rgba_unmultiplied(r, g, b, tint.alpha),
            );
        }
    }
    response.on_hover_text("어두운 배경과 밝은 배경에서 각각 왼쪽은 원본, 오른쪽은 마스크 표시입니다.");
}
