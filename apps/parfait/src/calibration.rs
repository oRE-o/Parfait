use crate::{
    app::Parfait,
    widgets,
    widgets::dialog_keys::{self, DialogKeys},
};

use eframe::egui::{self, Color32, Event, Pos2, Sense, Stroke, TouchPhase};
use parfait_core::PressureCalibration;

const LIMIT: usize = 4096;

pub struct CalibrationDialog {
    draft: PressureCalibration,
    #[cfg(test)]
    cancel_rect: Option<egui::Rect>,
    samples: Vec<f32>,
    marks: Vec<([f32; 2], f32, bool)>,
    active: bool,
    contact: Option<(egui::TouchDeviceId, egui::TouchId)>,
    keys: DialogKeys,
    compare: bool,
    error: Option<&'static str>,
    connected: bool,
    selected: Option<usize>,
    raw: f32,
    message: String,
}
impl CalibrationDialog {
    pub fn new(draft: PressureCalibration) -> Self {
        Self {
            #[cfg(test)]
            cancel_rect: None,
            draft,
            samples: Vec::new(),
            marks: Vec::new(),
            active: false,
            contact: None,
            keys: Default::default(),
            compare: false,
            error: None,
            connected: false,
            selected: None,
            raw: 0.,
            message: String::new(),
        }
    }
    fn record(
        &mut self,
        pos: Pos2,
        raw: f32,
        rect: egui::Rect,
        measured: bool,
    ) {
        if !rect.contains(pos) {
            self.connected = false;
            return;
        }
        self.raw = raw.clamp(0., 1.);
        if measured && raw.is_finite() && raw > 0. && self.samples.len() < LIMIT
        {
            self.samples.push(self.raw);
        }
        if self.marks.len() < LIMIT {
            self.marks.push((
                [
                    (pos.x - rect.left()) / rect.width(),
                    (pos.y - rect.top()) / rect.height(),
                ],
                self.raw,
                self.connected,
            ));
            self.connected = true;
        }
    }
    fn graph(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        crate::curve_editor::edit(
            ui,
            "device_pressure",
            &mut self.draft.points,
            &mut self.selected,
            crate::curve_editor::Options {
                input: "필압",
                side: 210.,
                marker: Some(self.raw),
                ..Default::default()
            },
        )
    }
    fn end_stroke(&mut self) {
        self.active = false;
        self.connected = false;
        self.contact = None;
    }

    fn pad(&mut self, ui: &mut egui::Ui, original: &PressureCalibration) {
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 156.),
            Sense::drag(),
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("pressure_pad"), r));
        let visible = r.intersect(ui.clip_rect());
        let inside = |pos| {
            ui.is_enabled()
                && visible.contains(pos)
                && ui
                    .ctx()
                    .layer_id_at(pos)
                    .is_none_or(|layer| layer == ui.layer_id())
        };
        let events = ui.input(|i| i.events.clone());
        let has_touch = events.iter().any(|e| matches!(e, Event::Touch { .. }));
        for event in events {
            match event {
                Event::Touch { device_id, id, phase, pos, force } => {
                    let contact = (device_id, id);
                    if phase == TouchPhase::Start
                        && self.contact.is_none()
                        && inside(pos)
                    {
                        self.contact = Some(contact);
                        self.active = true;
                        self.connected = false;
                    }
                    if self.contact != Some(contact) {
                        continue;
                    }
                    if matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
                        self.end_stroke();
                    } else {
                        let force = force.filter(|v| v.is_finite());
                        self.record(
                            pos,
                            force.unwrap_or(1.),
                            r,
                            force.is_some(),
                        );
                    }
                }
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } if !has_touch && self.contact.is_none() => {
                    self.active = pressed && inside(pos);
                    self.connected = false;
                    if self.active {
                        self.record(pos, 1., r, false);
                    }
                }
                Event::PointerMoved(pos)
                    if !has_touch && self.contact.is_none() && self.active =>
                {
                    self.record(pos, 1., r, false);
                }
                Event::WindowFocused(false) | Event::PointerGone => {
                    self.end_stroke();
                }
                _ => {}
            }
        }
        let p = ui.painter().with_clip_rect(visible);
        p.rect_filled(r, 4., Color32::from_gray(237));
        if self.marks.is_empty() {
            p.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                "여기에 가볍게, 또 강하게 그려 보세요",
                egui::FontId::proportional(13.),
                Color32::from_gray(90),
            );
        }
        let preview = if self.compare { original } else { &self.draft };
        let mut previous = None;
        for (v, raw, connected) in &self.marks {
            let at = egui::pos2(
                r.left() + v[0] * r.width(),
                r.top() + v[1] * r.height(),
            );
            let width = 1. + preview.map(*raw) * 22.;
            if *connected && let Some(last) = previous {
                p.line_segment(
                    [last, at],
                    Stroke::new(width, Color32::from_gray(35)),
                );
            }
            p.circle_filled(at, width / 2., Color32::from_gray(35));
            previous = Some(at);
        }
        let accent = ui.visuals().selection.stroke.color;
        for (title, value, color) in [
            ("입력", self.raw, ui.visuals().text_color()),
            (
                if self.compare { "원래" } else { "보정" },
                preview.map(self.raw),
                accent,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(title);
                let width = (ui.available_width()
                    - ui.text_style_height(&egui::TextStyle::Body) * 3.5)
                    .max(32.);
                let (bar, _) = ui
                    .allocate_exact_size(egui::vec2(width, 6.), Sense::hover());
                ui.painter().rect_filled(
                    bar,
                    3.,
                    ui.visuals().extreme_bg_color,
                );
                if value > 0. {
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            bar.min,
                            egui::vec2(width * value, 6.),
                        ),
                        3.,
                        color,
                    );
                }
                ui.colored_label(color, format!("{:.0}%", value * 100.));
            });
        }
        ui.horizontal_wrapped(|ui| {
            let suggest = ui.add_enabled(self.samples.len()>=20,egui::Button::new("필압 자동 보정")).on_disabled_hover_text("서로 다른 세기로 필압을 20개 이상 입력하세요. 마우스는 미리보기만 가능합니다.");
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new("pressure_suggest"),suggest.rect));
            if suggest.clicked() {
                if let Some(curve)=PressureCalibration::suggest(&self.samples) {
                    self.set_curve(curve);
                    self.message = "측정값의 95백분위수를 최대 출력으로 정했습니다.".into();
                } else {
                    self.message = "필압 차이가 작습니다. 약한 선과 강한 선을 더 그려 보세요.".into();
                }
            }
            if ui.add_enabled(!self.marks.is_empty(), egui::Button::new("선 지우기")).on_hover_text("곡선을 유지하고 시험 선과 측정값만 지웁니다.").clicked() {
                self.end_stroke();
                self.samples.clear();
                self.marks.clear();
                self.raw=0.;
                self.message.clear();
            }
            ui.weak(format!("필압 {}개",self.samples.len()));
        });
        if self.marks.len() == LIMIT {
            ui.weak("미리보기가 가득 찼습니다. 선을 지우고 다시 측정하세요.");
        } else if !self.message.is_empty() {
            ui.label(&self.message);
        } else {
            ui.weak("마우스는 100%로 표시하며 측정에서 제외합니다.");
        }
    }

    fn set_curve(&mut self, curve: PressureCalibration) {
        self.draft = curve;
        self.selected = None;
        self.message.clear();
        self.compare = false;
    }

    fn curve_controls(
        &mut self,
        ui: &mut egui::Ui,
        original: &PressureCalibration,
    ) {
        ui.strong("반응 곡선");
        let before = self.draft.clone();
        self.graph(ui);
        if self.draft != before {
            self.compare = false;
            self.message.clear();
        }
        ui.horizontal_wrapped(|ui| {
            for (label, output) in
                [("가볍게", 0.7), ("표준", 0.5), ("묵직하게", 0.3)]
            {
                let mut curve = PressureCalibration::default();
                if output != 0.5 {
                    curve.points.insert(1, [0.5, output]);
                }
                let choice = ui
                    .selectable_label(self.draft == curve, label)
                    .on_hover_text(format!(
                        "입력 50% → 출력 {:.0}%",
                        output * 100.
                    ));
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("pressure_choice", label)),
                        choice.rect,
                    )
                });
                if choice.clicked() {
                    self.set_curve(curve);
                }
            }
            if ui
                .add_enabled(
                    self.draft != *original,
                    egui::Button::new("변경 전으로"),
                )
                .clicked()
            {
                self.set_curve(original.clone());
            }
        });
    }

    fn test_controls(
        &mut self,
        ui: &mut egui::Ui,
        original: &PressureCalibration,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.strong("시험 그리기");
            let compare = ui
                .add_enabled(
                    self.draft != *original,
                    egui::Checkbox::new(&mut self.compare, "변경 전과 비교"),
                )
                .on_hover_text(
                    "같은 선을 설정 창을 열기 전의 곡선으로 표시합니다.",
                );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("pressure_compare"), compare.rect)
            });
            if compare.changed() {
                ui.ctx().request_repaint();
            }
        });
        self.pad(ui, original);
    }
}

impl Parfait {
    pub fn calibration_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.calibration_dialog else {
            return;
        };
        let original = &self.calibration;
        let mut open = true;
        let mut apply = dialog.keys.apply_shortcut(ctx);
        let mut cancel = false;
        let screen = ctx.content_rect();
        let width = (screen.width() - 44.).clamp(240., 680.);
        let height = (screen.height() - 166.).clamp(135., 444.);
        egui::Window::new("장치 필압 설정")
            .id(egui::Id::new("device_calibration"))
            .open(&mut open).collapsible(false).resizable(false)
            .default_pos(screen.center()-egui::vec2(width*0.5,(height+94.)*0.5))
            .constrain_to(screen.shrink(6.)).default_width(width).show(ctx,|ui| {
            ui.set_width(width);
            let body_height = (screen.bottom()-ui.cursor().top()-72.).clamp(100.,height);
            let body=egui::ScrollArea::vertical().max_height(body_height)
                .min_scrolled_height(body_height).auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.weak("모든 브러시에 공통으로 적용됩니다. 브러시별 필압은 이 곡선 다음에 적용됩니다.");
                    ui.separator();
                    if ui.available_width() >= 610. && ui.text_style_height(&egui::TextStyle::Body)<22. {
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(276.);
                                dialog.curve_controls(ui,original);
                            });
                            ui.separator();
                            ui.vertical(|ui| dialog.test_controls(ui,original));
                        });
                    } else {
                        dialog.curve_controls(ui,original);
                        ui.separator();
                        dialog.test_controls(ui,original);
                    }
                });
            #[cfg(test)]
            ui.data_mut(|d|d.insert_temp(egui::Id::new("pressure_width"),(body.content_size.x,body.inner_rect.width())));
            #[cfg(not(test))]
            let _=body;
            ui.separator();
            widgets::action_row(ui, |ui| {
                let close=widgets::action_button(ui,"취소",80.).on_hover_text("변경 취소 · Esc");
                #[cfg(test)] {dialog.cancel_rect=Some(close.rect);}
                cancel=close.clicked();
                ui.add_enabled_ui(dialog.draft.validate(), |ui| {
                    apply |= widgets::primary_button(ui,"확인",80.).on_hover_text(format!("설정 저장 · {}",dialog_keys::APPLY)).clicked();
                });
                if let Some(message)=dialog.error {
                    ui.colored_label(Color32::LIGHT_RED,"저장 실패").on_hover_text(message);
                } else if ui.available_width()>110. {
                    ui.weak(dialog_keys::APPLY);
                }
            });
        });
        if cancel
            || !open
            || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            self.finish_calibration(false);
        } else if apply && dialog.draft.validate() {
            self.finish_calibration(true);
        }
    }
    fn finish_calibration(&mut self, apply: bool) {
        let Some(mut dialog) = self.calibration_dialog.take() else {
            return;
        };
        if !apply {
            return;
        }
        if self.preferences_read_failed || !dialog.draft.validate() {
            dialog.error = Some(
                "기존 설정을 보호하고 있습니다. 변경 사항을 적용하지 않았습니다.",
            );
        } else {
            let original =
                std::mem::replace(&mut self.calibration, dialog.draft.clone());
            self.persist_preferences(true);
            if self
                .preferences_saved
                .as_ref()
                .is_some_and(|saved| saved.calibration == self.calibration)
            {
                return;
            }
            self.calibration = original;
            dialog.error = Some(
                "기존 곡선을 유지했습니다. 저장 위치를 확인하고 다시 시도하세요.",
            );
        }
        self.calibration_dialog = Some(dialog);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_button_is_visible_on_small_window_and_escape_cancels() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let ctx = egui::Context::default();
        let screen =
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    app.calibration_ui(ui.ctx());
                },
            );
            out.textures_delta.clear();
        };
        app.calibration_dialog =
            Some(CalibrationDialog::new(Default::default()));
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let rect =
            app.calibration_dialog.as_ref().unwrap().cancel_rect.unwrap();
        assert!(screen.contains_rect(rect));
        let p = rect.center();
        let button = |pressed| Event::PointerButton {
            pos: p,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![Event::PointerMoved(p), button(true)]);
        assert!(
            app.calibration_dialog.as_ref().unwrap().marks.is_empty(),
            "Footer input reached the clipped test pad"
        );
        assert_eq!(
            app.calibration_dialog.as_ref().unwrap().cancel_rect.unwrap(),
            rect,
            "Footer moved during pointer-down"
        );
        frame(&mut app, vec![button(false)]);
        assert!(app.calibration_dialog.is_none());
        app.calibration_dialog =
            Some(CalibrationDialog::new(PressureCalibration {
                points: vec![[0., 0.], [0.5, 1.], [1., 1.]],
            }));
        frame(
            &mut app,
            vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert!(app.calibration_dialog.is_none());
        assert_eq!(app.calibration, PressureCalibration::default());
    }
    #[test]
    fn graph_click_adds_and_fast_drag_moves_control_point() {
        let ctx = egui::Context::default();
        let mut d = CalibrationDialog::new(Default::default());
        let mut frame = |events| {
            let mut rect = egui::Rect::NOTHING;
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(500., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        rect = d.graph(ui);
                    });
                },
            );
            out.textures_delta.clear();
            (rect, d.draft.clone())
        };
        let (r, _) = frame(vec![]);
        let start = egui::pos2(
            r.left() + 0.4 * r.width(),
            r.bottom() - 0.6 * r.height(),
        );
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(vec![Event::PointerMoved(start), button(start, true)]);
        let (_, added) = frame(vec![button(start, false)]);
        assert_eq!(added.points.len(), 3);
        frame(vec![button(start, true)]);
        let end = start + egui::vec2(50., -20.);
        let (_, moved) = frame(vec![Event::PointerMoved(end)]);
        assert!(moved.points[1][0] > added.points[1][0] + 0.05);
        assert!(moved.validate());
    }
    #[test]
    fn cancel_preserves_settings_and_apply_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        let original = app.documents.active_session.document.clone();
        let curve =
            PressureCalibration { points: vec![[0., 0.], [0.6, 1.], [1., 1.]] };
        app.calibration_dialog = Some(CalibrationDialog::new(curve.clone()));
        app.finish_calibration(false);
        assert_eq!(app.calibration, PressureCalibration::default());
        app.calibration_dialog = Some(CalibrationDialog::new(curve.clone()));
        app.finish_calibration(true);
        assert_eq!(app.documents.active_session.document, original);
        drop(app);
        let restored = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        assert_eq!(restored.calibration, curve);
        // Old preference JSON without the field still opens with identity calibration.
        let mut json: serde_json::Value =
            serde_json::from_str(&restored.saved_preferences_json()).unwrap();
        json.as_object_mut().unwrap().remove("calibration");
        let old: crate::preferences::Preferences =
            serde_json::from_value(json).unwrap();
        assert!(old.validate());
        assert_eq!(old.calibration, PressureCalibration::default());
    }
    #[test]
    fn only_measured_pad_samples_calibrate_and_collection_is_bounded() {
        let mut d = CalibrationDialog::new(Default::default());
        let rect =
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(100., 100.));
        d.record(egui::pos2(50., 50.), 1., rect, false);
        d.record(egui::pos2(150., 50.), 0.5, rect, true);
        assert!(d.samples.is_empty());
        for i in 0..5000 {
            d.record(egui::pos2(50., 50.), (i % 100) as f32 / 100., rect, true);
        }
        assert_eq!(d.samples.len(), 4096);
        assert_eq!(d.marks.len(), 4096);
        assert!(PressureCalibration::suggest(&d.samples).is_some());
    }
}

#[cfg(test)]
mod preview_tests;
