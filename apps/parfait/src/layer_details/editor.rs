use super::{LayerDetails, hex, parse_hex};
use crate::{
    layer_controls::{self, LAYER_COLORS},
    settings::search,
    widgets,
};
use eframe::egui::{self, Color32, Sense, Stroke, Ui, vec2};

pub(super) struct Action {
    pub(super) confirm: bool,
    pub(super) cancel: bool,
}

impl LayerDetails {
    fn header(&self, ui: &mut Ui) -> bool {
        ui.horizontal(|ui| {
            ui.strong("레이어 기본 설정");
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    widgets::action_button(ui, "×", 26.)
                        .on_hover_text("취소 · Esc")
                        .clicked()
                },
            )
            .inner
        })
        .inner
    }

    fn identity_line(&self, ui: &mut Ui) {
        let (kind, icon, path) = &self.identity;
        ui.horizontal(|ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(22., 22.), Sense::hover());
            widgets::paint_flat_icon(ui, rect, *icon, true, 18.);
            ui.label(*kind);
            ui.separator();
            let path =
                if path.is_empty() { "최상위" } else { path.as_str() };
            ui.add(
                egui::Label::new(egui::RichText::new(path).weak()).truncate(),
            )
            .on_hover_text(path);
        });
    }

    fn fields(&mut self, ui: &mut Ui) {
        let height =
            ui.text_style_height(&egui::TextStyle::Button).max(18.) + 6.;
        let label = (height * 3.1).clamp(84., 122.);
        let width = (ui.available_width() - label - 14.).max(134.);
        let caption = |ui: &mut Ui, text: &str| {
            ui.add_sized([label, height], egui::Label::new(text).truncate());
        };
        ui.horizontal(|ui| {
            caption(ui, "이름");
            let field = ui.add_sized(
                [width, height],
                egui::TextEdit::singleline(&mut self.draft.name)
                    .char_limit(128),
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("layer_details_name"), field.rect)
            });
            if self.focus {
                search::select_all(&field, &self.draft.name);
                self.focus = false;
            }
            if field.changed() {
                self.needs_edit = false;
            }
        });
        ui.horizontal(|ui| {
            caption(ui, "합성 모드");
            let blend = layer_controls::blend_select(
                ui,
                &mut self.draft.blend_mode,
                self.draft.kind == parfait_core::LayerKind::Folder,
                self.draft.clipped,
                width,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("layer_details_blend"), blend.rect)
            });
            let _ = blend;
        });
        ui.horizontal(|ui| {
            caption(ui, "불투명도");
            ui.allocate_ui(vec2(width, height), |ui| {
                layer_controls::opacity(ui, &mut self.draft.opacity);
            });
        });
    }

    fn palette_colors(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.strong("구분 색상");
            ui.add(
                egui::Label::new(
                    egui::RichText::new("레이어 목록에만 표시").weak(),
                )
                .truncate(),
            );
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            let side =
                ((ui.available_width() + 4.) / LAYER_COLORS.len() as f32 - 4.)
                    .clamp(20., 34.)
                    .floor();
            let current = parse_hex(&self.color_text);
            for (name, color) in LAYER_COLORS {
                let selected = match color {
                    None => self.color_text.is_empty(),
                    Some(_) => color == current,
                };
                let (rect, r) =
                    ui.allocate_exact_size(vec2(side, 27.), Sense::click());
                r.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        selected,
                        name,
                    )
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("details_swatch", name)), rect)
                });
                let inner = rect.shrink(3.);
                let p = ui.painter();
                if let Some([red, g, b]) = color {
                    p.rect_filled(inner, 2., Color32::from_rgb(red, g, b));
                } else {
                    p.rect_stroke(
                        inner,
                        2.,
                        Stroke::new(1., Color32::GRAY),
                        egui::StrokeKind::Inside,
                    );
                    p.line_segment(
                        [inner.left_bottom(), inner.right_top()],
                        Stroke::new(1.5, Color32::LIGHT_GRAY),
                    );
                }
                if selected || r.has_focus() || r.hovered() {
                    let border = if r.has_focus() || r.hovered() {
                        Color32::WHITE
                    } else {
                        ui.visuals().selection.stroke.color
                    };
                    p.rect_stroke(
                        rect,
                        3.,
                        Stroke::new(2., border),
                        egui::StrokeKind::Inside,
                    );
                }
                if r.on_hover_text(color.map_or_else(
                    || "구분 색상 없음".into(),
                    |rgb| format!("{name} · {}", hex(rgb)),
                ))
                .clicked()
                {
                    self.color_text = color.map(hex).unwrap_or_default();
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut rgb = parse_hex(&self.color_text)
                .or(self.original_color)
                .unwrap_or([105, 152, 211]);
            let picker = ui
                .color_edit_button_srgb(&mut rgb)
                .on_hover_text("사용자 지정 색상 선택");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("details_picker"), picker.rect)
            });
            if picker.changed() {
                self.color_text = hex(rgb);
            }
            ui.label("HEX");
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut self.color_text)
                        .desired_width(145.)
                        .char_limit(16)
                        .hint_text("없음"),
                )
                .on_hover_text("RRGGBB 또는 #RRGGBB · 비우면 색상 해제");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("details_hex"), field.rect)
            });
            let _ = field;
        });
    }

    fn flags(&mut self, ui: &mut Ui, clipping_allowed: bool) {
        let layer = &mut self.draft;
        let mut checks = |ui: &mut Ui, left: bool| {
            if left {
                ui.checkbox(&mut layer.visible, "레이어 표시");
                ui.checkbox(&mut layer.locked, "레이어 잠금");
                ui.add_enabled(
                    layer.kind == parfait_core::LayerKind::Raster,
                    egui::Checkbox::new(
                        &mut layer.alpha_locked,
                        "투명 픽셀 잠금",
                    ),
                );
            } else {
                ui.add_enabled(
                    clipping_allowed || layer.clipped,
                    egui::Checkbox::new(
                        &mut layer.clipped,
                        "아래 레이어에 클리핑",
                    ),
                )
                .on_disabled_hover_text(
                    "클리핑 기준이 될 하위 레이어가 필요합니다.",
                );
                ui.checkbox(&mut layer.reference, "참조 레이어")
                    .on_hover_text("자동 선택과 참조 레이어 채우기의 참조 대상으로 사용합니다.");
                ui.checkbox(&mut layer.draft, "밑그림 레이어").on_hover_text(
                    "캔버스와 작업 파일에는 남고 PNG 출력에서 제외됩니다.",
                );
            }
        };
        if ui.available_width()
            >= ui.text_style_height(&egui::TextStyle::Body) * 17.
        {
            ui.columns(2, |cols| {
                checks(&mut cols[0], true);
                checks(&mut cols[1], false);
            });
        } else {
            checks(ui, true);
            checks(ui, false);
        }
    }

    pub(super) fn editor(
        &mut self,
        ui: &mut Ui,
        clipping_allowed: bool,
    ) -> Action {
        let size = ui.ctx().content_rect().size();
        ui.set_width((size.x - 48.).clamp(280., 452.));
        let mut cancel = self.header(ui);
        ui.separator();
        let height = (size.y - 178.).clamp(96., 388.);
        let mut area =
            egui::ScrollArea::vertical().id_salt(("details", self.draft.id));
        if self.focus {
            area = area.vertical_scroll_offset(0.);
        }
        area.max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.;
            ui.push_id(self.generation, |ui| {
                self.identity_line(ui);
                self.fields(ui);
                ui.separator();
                self.palette_colors(ui);
                ui.separator();
                self.flags(ui, clipping_allowed);
            });
        });
        ui.separator();
        let error = self.error();
        let hint = error.unwrap_or(if cfg!(target_os = "macos") {
            "활성 레이어 하나에 적용 · Cmd + Enter"
        } else {
            "활성 레이어 하나에 적용 · Ctrl + Enter"
        });
        let text =
            egui::RichText::new(hint).small().color(if error.is_some() {
                Color32::LIGHT_RED
            } else {
                ui.visuals().weak_text_color()
            });
        ui.add(egui::Label::new(text).truncate()).on_hover_text(hint);
        let confirm = widgets::action_row(ui, |ui| {
            let decline = widgets::action_button(ui, "취소", 76.);
            let accept = ui
                .add_enabled_ui(error.is_none() && !self.composing, |ui| {
                    widgets::primary_button(ui, "확인", 76.)
                })
                .inner;
            let restore = ui
                .add_enabled_ui(!self.composing, |ui| {
                    widgets::action_button(ui, "복원", 76.)
                })
                .inner
                .on_hover_text(
                    "이 창을 열었을 때의 이름, 구분 색상, 속성으로 복원",
                );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("layer_details_accept"),
                    accept.rect,
                );
                d.insert_temp(
                    egui::Id::new("layer_details_cancel"),
                    decline.rect,
                );
                d.insert_temp(
                    egui::Id::new("layer_details_restore"),
                    restore.rect,
                );
            });
            cancel |= decline.clicked();
            if restore.clicked() {
                self.restore();
            }
            accept.clicked()
        })
        .inner;
        Action { confirm, cancel }
    }
}
