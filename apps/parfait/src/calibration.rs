use crate::{
    app::Parfait,
    widgets,
    widgets::dialog_keys::{self, DialogKeys},
};

use eframe::egui::{self, Color32, Event, Pos2, Sense, Stroke, TouchPhase};
use parfait_core::PressureCalibration;

mod feedback;
const LIMIT: usize = 4096;
const MIN_SAMPLES: usize = 20;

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
    recording: bool,
    selected: Option<usize>,
    raw: f32,
    probe: Option<u8>,
    measured: bool,
    test_tab: bool,
    strokes: Vec<(usize, usize, bool)>,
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
            recording: false,
            selected: None,
            raw: 0.,
            probe: Some(50),
            measured: false,
            test_tab: false,
            strokes: Vec::new(),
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
        if self.marks.len() == LIMIT && !self.recording {
            return;
        }
        if !self.recording {
            self.recording = true;
            self.strokes.push((
                self.marks.len(),
                self.samples.len(),
                self.measured,
            ));
        }
        self.probe = None;
        self.measured = measured && raw.is_finite();
        self.raw = if raw.is_finite() { raw.clamp(0., 1.) } else { 1. };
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
        let marker = self.input_value();
        let settings = crate::curve_editor::Options {
            input: "필압",
            side: 228.,
            marker: Some(marker),
            ..Default::default()
        };
        if !self.samples.is_empty() {
            let mut bins = [0; 256];
            for sample in &self.samples {
                bins[(*sample * 255.).round() as usize] += 1;
            }
            return crate::curve_editor::edit_tone(
                ui,
                "device_pressure",
                &mut self.draft.points,
                &mut self.selected,
                &bins,
                settings,
            );
        }
        crate::curve_editor::edit(
            ui,
            "device_pressure",
            &mut self.draft.points,
            &mut self.selected,
            settings,
        )
    }
    fn end_stroke(&mut self) {
        self.active = false;
        self.recording = false;
        self.connected = false;
        self.contact = None;
    }

    fn pad(&mut self, ui: &mut egui::Ui, original: &PressureCalibration) {
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(
                ui.available_width(),
                if ui.available_width() < 370. { 124. } else { 160. },
            ),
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
        let before = self.input_value();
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
                        self.end_stroke();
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
                    self.end_stroke();
                    self.active = pressed && inside(pos);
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
        if self.input_value() != before {
            ui.ctx().request_repaint();
        }
        self.feedback(ui, visible, r, original);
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
        ui.horizontal(|ui| {
            feedback::heading(ui, widgets::Icon::ToolSliders, "반응 곡선");
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let reset = widgets::labeled_action(
                        ui,
                        widgets::Icon::Undo,
                        "변경 전으로",
                        "창을 열기 전 곡선으로 되돌리기 · Restore saved curve",
                        false,
                        self.draft != *original,
                    );
                    if reset.clicked() {
                        self.set_curve(original.clone());
                    }
                },
            );
        });
        let before = self.draft.clone();
        self.graph(ui);
        if self.draft != before {
            self.compare = false;
            self.message.clear();
        }
        self.presets(ui);
        ui.label(
            egui::RichText::new("점을 추가하거나 끌어 조정하세요. 방향키로 1%씩, Shift와 함께 10%씩 바꿀 수 있습니다.")
                .size(crate::theme::title_size(ui, 14.))
                .weak(),
        );
    }

    fn test_controls(
        &mut self,
        ui: &mut egui::Ui,
        original: &PressureCalibration,
    ) {
        ui.horizontal_wrapped(|ui| {
            feedback::heading(ui, widgets::Icon::Pen, "시험 그리기");
            let compare = ui
                .add_enabled(
                    self.draft != *original,
                    egui::Checkbox::new(
                        &mut self.compare,
                        egui::RichText::new("변경 전과 비교")
                            .size(crate::theme::title_size(ui, 16.)),
                    ),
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
        let width = (screen.width() - 44.).clamp(240., 826.);
        let max_height =
            if egui::TextStyle::Body.resolve(&ctx.global_style()).size > 16. {
                523.
            } else {
                484.
            };
        let height = (screen.height() - 156.).clamp(135., max_height);
        egui::Window::new("장치 필압 설정")
            .id(egui::Id::new("device_calibration"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                screen.center() - egui::vec2(width * 0.5, (height + 94.) * 0.5),
            )
            .constrain_to(screen.shrink(6.))
            .default_width(width)
            .show(ctx, |ui| {
                ui.set_width(width);
                let wide = width >= 705.;
                let size = crate::theme::title_size(ui, 15.);
                if wide {
                    ui.label(
                        egui::RichText::new(
                            "장치 입력 → 공통 필압 보정 → 브러시별 필압 설정",
                        )
                        .size(size)
                        .weak(),
                    );
                } else {
                    ui.horizontal(|ui| {
                        for (test, label) in
                            [(false, "반응 곡선"), (true, "시험 그리기")]
                        {
                            let r = ui.selectable_label(
                                dialog.test_tab == test,
                                egui::RichText::new(label).size(size + 1.),
                            );
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("pressure_tab", test)),
                                    r.rect,
                                )
                            });
                            if r.clicked() {
                                dialog.test_tab = test;
                                dialog.end_stroke();
                            }
                        }
                    });
                }
                ui.separator();
                let body_height = (screen.bottom() - ui.cursor().top() - 72.)
                    .clamp(100., height - 24.);
                let body = egui::ScrollArea::vertical()
                    .id_salt(("pressure_page", wide, dialog.test_tab))
                    .max_height(body_height)
                    .min_scrolled_height(body_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 6.;
                        if wide {
                            ui.horizontal_top(|ui| {
                                let left =
                                    (ui.available_width() * 0.41).floor();
                                ui.vertical(|ui| {
                                    ui.set_width(left);
                                    dialog.curve_controls(ui, original);
                                });
                                ui.separator();
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width());
                                    dialog.test_controls(ui, original);
                                });
                            });
                        } else if dialog.test_tab {
                            dialog.test_controls(ui, original);
                        } else {
                            dialog.curve_controls(ui, original);
                        }
                    });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("pressure_width"),
                        (body.content_size.x, body.inner_rect.width()),
                    )
                });
                #[cfg(not(test))]
                let _ = body;
                ui.separator();
                widgets::action_row(ui, |ui| {
                    let close = widgets::action_button(ui, "취소", 80.)
                        .on_hover_text("변경 취소 · Esc");
                    #[cfg(test)]
                    {
                        dialog.cancel_rect = Some(close.rect);
                    }
                    cancel = close.clicked();
                    ui.add_enabled_ui(dialog.draft.validate(), |ui| {
                        apply |= widgets::primary_button(ui, "확인", 80.)
                            .on_hover_text(format!(
                                "설정 저장 · {}",
                                dialog_keys::APPLY
                            ))
                            .clicked();
                    });
                    if let Some(message) = dialog.error {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "저장 실패",
                        )
                        .on_hover_text(message);
                    } else if ui.available_width() > 104. {
                        let hint = if wide {
                            format!("{} 적용     Esc 취소", dialog_keys::APPLY)
                        } else {
                            dialog_keys::APPLY.to_owned()
                        };
                        ui.label(egui::RichText::new(hint).size(size).weak());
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
        crate::theme::apply(&ctx);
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
