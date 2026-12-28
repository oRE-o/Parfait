use super::{BrushTip, Item, Review, Source, ToolCategory, egui, widgets};

impl Item {
    fn tile(&mut self, ui: &mut egui::Ui, cell: egui::Vec2, available: bool) {
        let (rect, response) =
            ui.allocate_exact_size(cell, egui::Sense::click());
        let name = &self.preset.name;
        let [w, h] = self.original;
        let label = format!("{name} · {w} × {h} px");
        let active = self.selected || available;
        if active && response.clicked() {
            self.selected = !self.selected;
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                active,
                self.selected,
                label.clone(),
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("brush-tip", name)), rect)
        });
        if !ui.is_rect_visible(rect) {
            return;
        }
        let hovered = response.hovered() || response.has_focus();
        response.on_hover_text(if active {
            label
        } else {
            format!("{label}\n다른 항목을 해제하세요. · Deselect another tip.")
        });
        let style = ui.visuals();
        let bg = style.extreme_bg_color;
        let accent = style.selection.stroke.color;
        let edge = if self.selected || hovered {
            egui::Stroke::new(if self.selected { 2. } else { 1. }, accent)
        } else {
            style.widgets.noninteractive.bg_stroke
        };
        ui.painter().rect(rect, 5., bg, edge, egui::StrokeKind::Inside);
        let BrushTip::Image { width, mask, .. } = &self.preset.brush.tip else {
            return;
        };
        let texture = self.texture.get_or_insert_with(|| {
            let side = *width as usize;
            let mut image = egui::ColorImage::filled(
                [side, side],
                egui::Color32::TRANSPARENT,
            );
            for (pixel, &alpha) in image.pixels.iter_mut().zip(mask.iter()) {
                *pixel = egui::Color32::from_white_alpha(alpha);
            }
            ui.ctx().load_texture(
                name.as_str(),
                image,
                egui::TextureOptions::LINEAR,
            )
        });
        let color =
            if active { style.text_color() } else { style.weak_text_color() };
        let font = egui::TextStyle::Body.resolve(ui.style());
        let caption = font.size + 13.;
        let area = rect.with_max_y(rect.bottom() - caption);
        let size =
            egui::Vec2::splat((area.height() - 16.).min(area.width() - 12.));
        ui.painter().image(
            texture.id(),
            egui::Rect::from_center_size(area.center(), size),
            egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
            color,
        );
        let mark = egui::Rect::from_min_size(
            rect.min + egui::vec2(6., 6.),
            egui::Vec2::splat(14.),
        );
        ui.painter().rect(
            mark,
            3.,
            if self.selected { accent } else { bg },
            egui::Stroke::new(1., if self.selected { accent } else { color }),
            egui::StrokeKind::Inside,
        );
        if self.selected {
            ui.painter().add(egui::Shape::line(
                vec![
                    mark.min + egui::vec2(3., 7.),
                    mark.min + egui::vec2(6., 10.),
                    mark.min + egui::vec2(11., 4.),
                ],
                egui::Stroke::new(1.8, bg),
            ));
        }
        let footer = rect.with_min_y(area.bottom()).shrink(2.);
        if self.selected {
            ui.painter().rect_filled(footer, 3., style.selection.bg_fill);
        }
        let text = ui.fonts_mut(|f| {
            f.layout_job(egui::text::LayoutJob {
                wrap: egui::text::TextWrapping {
                    max_width: footer.width() - 6.,
                    max_rows: 1,
                    ..Default::default()
                },
                ..egui::text::LayoutJob::simple_singleline(
                    name.clone(),
                    font,
                    color,
                )
            })
        });
        ui.painter().galley(footer.center() - text.size() / 2., text, color);
    }
}

impl Review {
    pub(super) fn ui(
        &mut self,
        ui: &mut egui::Ui,
        slots: usize,
    ) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(240., 548.));
        ui.spacing_mut().item_spacing = egui::vec2(6., 6.);
        ui.horizontal(|ui| {
            ui.heading("브러시 끝 가져오기");
            ui.weak(self.source.label());
        });
        ui.add(
            egui::Label::new(format!(
                "{}   ·   {}개",
                self.name,
                self.items.len()
            ))
            .truncate(),
        )
        .on_hover_text(&self.name);
        let mut info = match self.source {
            Source::Abr => concat!("끝 모양만 가져옵니다. 필압·간격은 기본값을 쓰며 ", "질감은 제외됩니다.").to_owned(),
            Source::Gbr => format!("적용 간격 {:.1}% · 모양은 현재 그리기 색으로 칠합니다.",self.items[0].preset.brush.spacing*100.),
            Source::Image => "투명한 이미지에서는 불투명도를, 배경이 불투명하면 어두운 부분을 사용합니다.".to_owned(),
        };
        if self
            .items
            .iter()
            .any(|i| i.original.into_iter().max().unwrap() > 256)
        {
            info.push_str(" 큰 팁은 256px로 줄입니다.");
        }
        if self.skipped != 0 {
            info.push_str(&format!(
                " 빈 팁·미지원 팁 {}개 제외.",
                self.skipped
            ));
        }
        let large = ui.text_style_height(&egui::TextStyle::Body) > 20.;
        let compact = screen.y < 520. || (large && screen.y < 640.);
        if compact {
            ui.add(
                egui::Label::new(format!(
                    "최대 256px · {}개 제외",
                    self.skipped
                ))
                .truncate(),
            )
            .on_hover_text(info);
        } else {
            ui.add(egui::Label::new(info).wrap());
        }
        ui.separator();
        let mut count = self.items.iter().filter(|i| i.selected).count();
        let hint = concat!(
            "목록 순서대로 선택하거나 모두 해제합니다.",
            " · Select available / Clear"
        );
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("abr-target")
                .width(if large { 126. } else { 108. })
                .selected_text(self.category.label())
                .show_ui(ui, |ui| {
                    for category in ToolCategory::ALL {
                        ui.selectable_value(
                            &mut self.category,
                            category,
                            category.label(),
                        );
                    }
                })
                .response
                .on_hover_text("보조 도구 분류 · Sub tool group");
            let all = count == self.items.len().min(slots);
            let label = if all {
                "선택 해제"
            } else if slots < self.items.len() {
                "빈자리만큼"
            } else {
                "전체 선택"
            };
            if ui.button(label).on_hover_text(hint).clicked() {
                count = if all { 0 } else { self.items.len().min(slots) };
                for (n, item) in self.items.iter_mut().enumerate() {
                    item.selected = n < count;
                }
            }
            ui.label(format!("{count} / {slots}"))
                .on_hover_text("선택한 수 / 남은 자리 · Selected / Available");
        });
        let width =
            ui.available_width() - ui.spacing().scroll.allocated_width() - 4.;
        let columns = ((width + 6.) / if large { 148. } else { 126. })
            .floor()
            .max(1.) as usize;
        let tile = egui::vec2(
            (width + 6.) / columns as f32 - 6.,
            if compact { 99. } else { 130. },
        );
        let rows = self.items.len().div_ceil(columns);
        let room = screen.y
            - (ui.cursor().top() - ui.min_rect().top())
            - if large { 117. } else { 95. };
        let height =
            room.clamp(tile.y, 402.).min(rows as f32 * (tile.y + 6.) - 6.);
        egui::ScrollArea::vertical()
            .id_salt("brush-tips")
            .auto_shrink([false, false])
            .max_height(height)
            .min_scrolled_height(height)
            .show_rows(ui, tile.y, rows, |ui, range| {
                for row in range {
                    ui.horizontal(|ui| {
                        let end = ((row + 1) * columns).min(self.items.len());
                        for (col, item) in self.items[row * columns..end]
                            .iter_mut()
                            .enumerate()
                        {
                            let old = item.selected;
                            ui.push_id((row, col), |ui| {
                                item.tile(ui, tile, count < slots)
                            });
                            if item.selected != old {
                                if old {
                                    count -= 1;
                                } else {
                                    count += 1;
                                }
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                }
            });
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "취소", 76.)
                .on_hover_text("취소 · Cancel · Esc")
                .clicked()
            {
                return Some(false);
            }
            let label = if count == 0 {
                "가져오기".to_owned()
            } else {
                format!("{count}개 추가")
            };
            if ui
                .add_enabled_ui(count > 0, |ui| {
                    widgets::primary_button(
                        ui,
                        &label,
                        if large { 142. } else { 112. },
                    )
                })
                .inner
                .on_hover_text(
                    "선택한 모양을 새 브러시로 저장 · Import selected tips",
                )
                .clicked()
            {
                return Some(true);
            }
            None
        })
        .inner
    }
}
