//! Device calibration feedback is transient. The probe and sample stroke never
//! contribute to the measured pressure distribution or the artwork.
use super::*;
use crate::widgets::Icon;
use egui::{Align2, FontId, Rect, RichText, Ui, vec2};

pub(super) fn heading(ui: &mut Ui, icon: Icon, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(21., 24.), Sense::hover());
    widgets::paint_flat_icon(ui, r, icon, true, 20.);
    ui.label(
        RichText::new(label).size(crate::theme::title_size(ui, 17.)).strong(),
    );
}

fn preset(output: f32) -> PressureCalibration {
    let mut curve = PressureCalibration::default();
    if output != 0.5 {
        curve.points.insert(1, [0.5, output]);
    }
    curve
}

impl CalibrationDialog {
    pub(super) fn input_value(&self) -> f32 {
        self.probe.map_or(self.raw, |n| f32::from(n) / 100.)
    }

    pub(super) fn presets(&mut self, ui: &mut Ui) {
        let size = crate::theme::title_size(ui, 15.);
        ui.horizontal(|ui| {
            let width = ((ui.available_width()
                - 2. * ui.spacing().item_spacing.x)
                / 3.)
                .floor();
            for (name, output) in
                [("가볍게", 0.7), ("표준", 0.5), ("묵직하게", 0.3)]
            {
                let curve = preset(output);
                let (r, response) =
                    ui.allocate_exact_size(vec2(width, 57.), Sense::click());
                if response.clicked() {
                    self.set_curve(curve.clone());
                }
                let chosen = self.draft == curve;
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        true,
                        chosen,
                        name,
                    )
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("pressure_choice", name)), r)
                });
                let style = ui.style().interact_selectable(&response, chosen);
                let stroke = if response.has_focus() || chosen {
                    ui.visuals().selection.stroke
                } else {
                    style.bg_stroke
                };
                let painter = ui.painter_at(r);
                painter.rect(
                    r,
                    style.corner_radius,
                    style.weak_bg_fill,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                let text = ui.visuals().text_color();
                let plot = Rect::from_center_size(
                    r.center_top() + vec2(0., 17.),
                    vec2(width.min(64.) * 0.75, 20.),
                );
                let points = (0..=24)
                    .map(|n| {
                        let t = n as f32 / 24.;
                        plot.left_bottom()
                            + vec2(
                                t * plot.width(),
                                -curve.map(t) * plot.height(),
                            )
                    })
                    .collect();
                painter.add(egui::Shape::line(
                    points,
                    Stroke::new(
                        1.8,
                        if chosen {
                            ui.visuals().selection.stroke.color
                        } else {
                            text
                        },
                    ),
                ));
                painter.text(
                    r.center_bottom() - vec2(0., 15.),
                    Align2::CENTER_CENTER,
                    name,
                    FontId::proportional(size.min(width / 4.6)),
                    text,
                );
                response
                    .on_hover_text(format!(
                        "입력 50% → 출력 {:.0}%",
                        output * 100.
                    ))
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        });
    }

    fn paint_strokes(
        &self,
        ui: &Ui,
        visible: Rect,
        r: Rect,
        curve: &PressureCalibration,
    ) {
        if !visible.is_positive() {
            return;
        }
        let p = ui.painter().with_clip_rect(visible);
        p.rect_filled(r, 4., Color32::from_gray(237));
        if self.marks.is_empty() {
            let at = |t: f32| {
                r.min
                    + vec2(
                        r.width() * (0.14 + t * 0.72),
                        r.height()
                            * (0.43 - 0.15 * (std::f32::consts::TAU * t).sin()),
                    )
            };
            let mut prev = at(0.);
            let peak = self.input_value();
            for i in 1..=80 {
                let t = i as f32 / 80.;
                let next = at(t);
                let raw = peak * (std::f32::consts::PI * t).sin().max(0.);
                p.line_segment(
                    [prev, next],
                    Stroke::new(
                        1. + curve.map(raw) * 22.,
                        Color32::from_gray(71),
                    ),
                );
                prev = next;
            }
            p.text(
                r.center_bottom() - vec2(0., 20.),
                Align2::CENTER_CENTER,
                "예시 선  ·  이곳에 직접 그려 보세요",
                FontId::proportional(crate::theme::title_size(ui, 15.)),
                Color32::from_gray(86),
            );
            return;
        }
        let mut previous = None;
        for (v, raw, connected) in &self.marks {
            let at = r.min + vec2(v[0] * r.width(), v[1] * r.height());
            let width = 1. + curve.map(*raw) * 22.;
            let ink = Color32::from_gray(35);
            if *connected && let Some(last) = previous {
                p.line_segment([last, at], Stroke::new(width, ink));
            }
            p.circle_filled(at, width / 2., ink);
            previous = Some(at);
        }
    }

    pub(super) fn undo_stroke(&mut self) {
        if let Some((mark, sample, measured)) = self.strokes.pop() {
            self.end_stroke();
            self.marks.truncate(mark);
            self.samples.truncate(sample);
            self.raw = self.marks.last().map_or(0., |m| m.1);
            self.measured = measured;
            self.probe = self.marks.is_empty().then_some(50);
            self.message.clear();
        }
    }

    fn clear_pad(&mut self) {
        self.end_stroke();
        self.samples.clear();
        self.marks.clear();
        self.strokes.clear();
        self.raw = 0.;
        self.probe = Some(50);
        self.measured = false;
        self.message.clear();
    }

    fn meter(&mut self, ui: &mut Ui, original: &PressureCalibration) {
        let size = crate::theme::title_size(ui, 15.);
        let raw = self.input_value();
        let input = if self.probe.is_some() {
            "모의 입력"
        } else if self.measured {
            "장치 입력"
        } else {
            "고정 입력"
        };
        let (r, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), 57.),
            Sense::hover(),
        );
        let p = ui.painter_at(r);
        let w = (r.width() / 3.).floor();
        for (index, (title, value, hot)) in [
            (input, raw, false),
            ("변경 전", original.map(raw), self.compare),
            ("보정 후", self.draft.map(raw), !self.compare),
        ]
        .into_iter()
        .enumerate()
        {
            let left = r.left_top() + vec2(w * index as f32, 0.);
            let fg = if hot {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().text_color()
            };
            let column = Rect::from_min_size(left, vec2(w - 4., r.height()));
            if index > 0 && self.draft != *original {
                let choice = ui.interact(
                    column,
                    ui.id().with(("pressure_view", index)),
                    Sense::click(),
                );
                choice.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        true,
                        hot,
                        title,
                    )
                });
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(("pressure_view", title)),
                        column,
                    )
                });
                if choice.clicked() {
                    self.compare = index == 1;
                    ui.ctx().request_repaint();
                }
                if choice.has_focus() || choice.hovered() {
                    p.rect_stroke(
                        column.expand(1.),
                        4.,
                        ui.visuals().selection.stroke,
                        egui::StrokeKind::Inside,
                    );
                }
                choice
                    .on_hover_text(format!("{title} 곡선으로 시험 선 표시"))
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            p.rect_filled(
                column,
                4.,
                if hot {
                    ui.visuals().selection.bg_fill
                } else {
                    ui.visuals().faint_bg_color
                },
            );
            p.text(
                column.center_top() + vec2(0., 13.),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(size.min(w / 5.6)),
                ui.visuals().text_color(),
            );
            p.text(
                column.center_top() + vec2(0., 33.),
                Align2::CENTER_CENTER,
                format!("{:.0}%", value * 100.),
                FontId::proportional(size + 3.),
                fg,
            );
            let bar = Rect::from_min_size(
                column.left_bottom() + vec2(7., -9.),
                vec2((column.width() - 14.).max(0.), 4.),
            );
            p.rect_filled(bar, 2., ui.visuals().extreme_bg_color);
            if value > 0. {
                p.rect_filled(
                    Rect::from_min_size(bar.min, vec2(bar.width() * value, 4.)),
                    2.,
                    fg,
                );
            }
        }
    }

    pub(super) fn feedback(
        &mut self,
        ui: &mut Ui,
        visible: Rect,
        r: Rect,
        original: &PressureCalibration,
    ) {
        let size = crate::theme::title_size(ui, 14.);
        let curve = if self.compare { original } else { &self.draft };
        self.paint_strokes(ui, visible, r, curve);
        self.meter(ui, original);
        ui.horizontal(|ui| {
            ui.label(RichText::new("모의 입력").size(size));
            // The widget may round its input without a gesture. Never replace
            // a measured pressure with that rounded value on an idle frame.
            let mut probe = (self.input_value() * 100.).round() as u8;
            ui.spacing_mut().slider_width = (ui.available_width() - 8.).max(30.);
            let response = ui.add(
                egui::Slider::new(&mut probe, 0..=100).show_value(false),
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("pressure_probe"), response.rect)
            });
            let tracked = widgets::track_pointer(ui, response.id, response.rect);
            if response.changed() || tracked.is_some() {
                let next = tracked.map_or(probe, |v| (v * 100.).round() as u8);
                if self.probe != Some(next) {
                    self.probe = Some(next);
                    ui.ctx().request_repaint();
                }
            }
            response.on_hover_text(
                "측정값을 바꾸지 않고 입력별 출력을 확인합니다 · Simulated pressure",
            );
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let suggest = widgets::labeled_action(
                ui,
                Icon::ToolSliders,
                "필압 자동 보정",
                "세기를 바꿔 가며 장치 필압을 20개 이상 입력하세요.",
                false,
                self.samples.len() >= MIN_SAMPLES,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("pressure_suggest"), suggest.rect)
            });
            if suggest.clicked() {
                if let Some(curve) = PressureCalibration::suggest(&self.samples)
                {
                    self.set_curve(curve);
                    self.message =
                        "측정값의 95백분위수를 최대 출력으로 정했습니다."
                            .into();
                } else {
                    self.message = "약한 선과 강한 선을 더 그려 보세요.".into();
                }
            }
            if widgets::labeled_action(
                ui,
                Icon::Undo,
                "한 획 취소",
                "마지막 시험 획과 해당 측정값만 취소합니다 · Undo stroke",
                false,
                !self.strokes.is_empty(),
            )
            .clicked()
            {
                self.undo_stroke();
            }
            if widgets::labeled_action(
                ui,
                Icon::Eraser,
                "선 지우기",
                "곡선을 유지하고 시험 선과 측정값을 지웁니다 · Clear strokes",
                false,
                !self.marks.is_empty(),
            )
            .clicked()
            {
                self.clear_pad();
            }
        });
        let n = self.samples.len();
        let hint = if self.marks.len() == LIMIT {
            "시험판이 가득 찼습니다. 선을 지우고 다시 측정하세요.".to_owned()
        } else if !self.message.is_empty() {
            self.message.clone()
        } else if n < MIN_SAMPLES {
            format!(
                "필압 {n} / {MIN_SAMPLES}개  ·  펜으로 세기를 바꿔 가며 그리세요."
            )
        } else {
            format!("필압 {n}개 측정  ·  자동 보정을 시도할 수 있습니다.")
        };
        let (bar, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), 4.),
            Sense::hover(),
        );
        let progress = n.min(MIN_SAMPLES) as f32 / MIN_SAMPLES as f32;
        ui.painter().rect_filled(bar, 2., ui.visuals().extreme_bg_color);
        if progress > 0. {
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, vec2(bar.width() * progress, 4.)),
                2.,
                ui.visuals().selection.stroke.color,
            );
        }
        ui.label(RichText::new(hint).size(size));
        ui.label(
            RichText::new("마우스와 모의 입력은 자동 보정에 쓰지 않습니다.")
                .size(size)
                .weak(),
        );
    }
}
