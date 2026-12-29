//! Placement controls share the same nine anchors at both window sizes.
use super::*;

impl Placement {
    fn alignment(&mut self, ui: &mut egui::Ui, popup: bool) {
        let space =
            [self.canvas[0] - self.fitted[0], self.canvas[1] - self.fitted[1]];
        for y in 0..3 {
            ui.horizontal(|ui| {
                for x in 0..3 {
                    let anchor = [x, y];
                    let active = (0..2).all(|i| {
                        self.anchor[i] == Some(anchor[i])
                    });
                    let point = [space[0] * x / 2, space[1] * y / 2];
                    let label = format!(
                        "{} {}",
                        ["위", "가운데", "아래"][y as usize],
                        ["왼쪽", "중앙", "오른쪽"][x as usize]
                    );
                    let r = ui.add_sized(
                        [29., 29.],
                        egui::Button::new("").selected(active),
                    );
                    let center = r.rect.center();
                    let color = ui
                        .style()
                        .interact_selectable(&r, active)
                        .fg_stroke
                        .color;
                    ui.painter().rect_stroke(
                        Rect::from_center_size(center, vec2(18., 16.)),
                        2.,
                        (1., color.gamma_multiply(0.6)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().rect_filled(
                        Rect::from_center_size(
                            center
                                + vec2(
                                    (x as f32 - 1.) * 5.,
                                    (y as f32 - 1.) * 4.,
                                ),
                            vec2(6., 6.),
                        ),
                        1.,
                        color,
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            r.enabled(),
                            active,
                            &label,
                        )
                    });
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("placement_align", anchor)),
                            r.rect,
                        )
                    });
                    if r.clicked() {
                        self.align(anchor);
                        if popup {
                            ui.close();
                        }
                    }
                    if r.gained_focus() {
                        r.scroll_to_me(None);
                    }
                    r.on_hover_text(format!(
                        "{label} · X {}  Y {} px\n크기를 바꿔도 이 위치에 맞춥니다.",
                        point[0], point[1]
                    ));
                }
            });
        }
    }

    fn coordinate(&mut self, ui: &mut egui::Ui, axis: usize) {
        let mut next = self.origin;
        ui.label(["X", "Y"][axis]);
        ui.add(
            egui::DragValue::new(&mut next[axis])
                .range(0..=self.canvas[axis] - self.fitted[axis])
                .suffix(" px"),
        )
        .on_hover_text("캔버스 왼쪽 위를 기준으로 지정합니다.");
        self.move_to(next);
    }

    fn coordinates(&mut self, ui: &mut egui::Ui, wide: bool) {
        if wide {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(96.);
                    ui.spacing_mut().item_spacing = vec2(4., 4.);
                    self.alignment(ui, false);
                });
                ui.add_space(8.);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| self.coordinate(ui, 0));
                    ui.horizontal(|ui| self.coordinate(ui, 1));
                    ui.label(
                        egui::RichText::new("방향키 1 px · Shift 10 px")
                            .size(
                                egui::TextStyle::Body
                                    .resolve(ui.style())
                                    .size
                                    .min(15.),
                            )
                            .weak(),
                    );
                });
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                self.coordinate(ui, 0);
                self.coordinate(ui, 1);
                let align = ui
                    .menu_button("정렬", |ui| self.alignment(ui, true))
                    .response
                    .on_hover_text("캔버스 안의 아홉 위치에 맞춥니다.");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("align_menu"), align.rect)
                });
                let _ = align;
                if ui.button("가운데").clicked() {
                    self.center();
                }
            });
        }
    }

    fn dimensions(&mut self, ui: &mut egui::Ui, wide: bool) {
        let source = [self.source.width, self.source.height];
        let largest = fit(source, self.canvas);
        ui.horizontal_wrapped(|ui| {
            for axis in 0..2 {
                let label = ["폭", "높이"][axis];
                ui.label(label);
                let mut pixels = self.fitted[axis];
                let field = ui.add(
                    egui::DragValue::new(&mut pixels)
                        .range(1..=largest[axis])
                        .suffix(" px"),
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("placement_size", axis)),
                        field.rect,
                    )
                });
                if field
                    .on_hover_text(format!(
                        "원본 비율 유지 · {label} 최대 {} px",
                        largest[axis]
                    ))
                    .changed()
                    && pixels != self.fitted[axis]
                {
                    self.resize(100. * pixels as f64 / source[axis] as f64);
                }
            }
            if !wide {
                let [cw, ch] = self.canvas;
                ui.label(
                    egui::RichText::new(format!("캔버스 {cw} × {ch}"))
                        .size(
                            egui::TextStyle::Body
                                .resolve(ui.style())
                                .size
                                .min(15.),
                        )
                        .weak(),
                );
            }
        });
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui, wide: bool) {
        let max = self.max_scale();
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        if wide {
            ui.horizontal(|ui| {
                ui.strong("배치 크기");
                ui.label(
                    egui::RichText::new("원본 비율 유지")
                        .size(size.min(15.))
                        .weak(),
                );
            });
        }
        self.dimensions(ui, wide);
        ui.horizontal_wrapped(|ui| {
            ui.label("배율");
            let mut percent = self.percent;
            if wide {
                ui.spacing_mut().slider_width =
                    (ui.available_width() - size * 6.5).clamp(72., 204.);
            }
            let slider = egui::Slider::new(&mut percent, 0.001..=max)
                .max_decimals(3)
                .suffix(" %")
                .clamping(egui::SliderClamping::Always);
            if ui.add(slider).changed() {
                self.resize(percent);
            }
            if !wide {
                self.reset_scale(ui, max);
            }
        });
        if wide {
            ui.horizontal_wrapped(|ui| {
                for scale in [25., 50., 75.] {
                    let r = ui.add_enabled(
                        scale <= max,
                        egui::Button::selectable(
                            self.percent == scale,
                            egui::RichText::new(format!("{scale}%"))
                                .size(size.min(17.)),
                        ),
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("placement_scale", scale as u32)),
                            r.rect,
                        )
                    });
                    if r.on_disabled_hover_text(
                        "캔버스 안에 들어오는 배율만 사용할 수 있습니다.",
                    )
                    .clicked()
                    {
                        self.resize(scale);
                    }
                }
                self.reset_scale(ui, max);
            });
            ui.separator();
            ui.strong("위치와 기준점");
        }
        self.coordinates(ui, wide);
        if wide {
            ui.separator();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("축소 방식");
            ui.selectable_value(&mut self.nearest, false, "부드럽게")
                .on_hover_text("투명도를 고려해 영역 평균을 냅니다.");
            let pixel = ui
                .selectable_value(&mut self.nearest, true, "픽셀 아트")
                .on_hover_text("가장 가까운 픽셀의 색을 유지합니다.");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("placement_pixel"), pixel.rect)
            });
            let _ = pixel;
        });
        let hint = if !wide {
            "방향키로 1 px 이동 · Shift와 함께 10 px 이동"
        } else if self.fitted == [self.source.width, self.source.height] {
            "원본 크기에서는 픽셀을 그대로 유지합니다."
        } else if self.nearest {
            "가장 가까운 픽셀의 색을 유지합니다."
        } else {
            "투명도를 반영해 경계를 부드럽게 줄입니다."
        };
        ui.label(egui::RichText::new(hint).size(size.min(16.)).weak());
    }

    fn reset_scale(&mut self, ui: &mut egui::Ui, max: f64) {
        if ui
            .button(if max < 100. {
                "캔버스에 맞춤"
            } else {
                "원본 크기"
            })
            .on_hover_text("최대 크기로 되돌리고 가운데에 맞춥니다.")
            .clicked()
        {
            self.resize(max);
            self.center();
        }
    }
}
