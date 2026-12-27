//! A throwaway raster surface, deliberately independent of DocumentSession.
use eframe::egui::{self, Event, Pos2, TouchPhase};
use parfait_core::{
    Brush, BrushOperation, Document, Point, PressureCalibration, Stroke,
};
use std::sync::Arc;

const W: usize = 400;
const H: usize = 76;

type Contact = (egui::TouchDeviceId, egui::TouchId);
struct Drag {
    stroke: Stroke,
    contact: Option<Contact>,
    last: Point,
    time: f64,
}

pub(super) struct Pad {
    paper: Document,
    texture: Option<(u64, egui::TextureHandle)>,
    drag: Option<Drag>,
}

impl Pad {
    pub(super) fn new() -> Self {
        let mut paper = Document::new(W as u32, H as u32);
        let base = Arc::make_mut(&mut paper.layers[0].pixels);
        for (i, pixel) in base.chunks_exact_mut(4).enumerate() {
            let gray = if (i % W / 8 + i / W / 8) % 2 == 0 { 232 } else { 216 };
            pixel.copy_from_slice(&[gray, gray, gray, 255]);
        }
        let mut pad = Self { paper, texture: None, drag: None };
        pad.reset(true);
        pad
    }

    fn finish(&mut self) {
        if let Some(drag) = self.drag.take() {
            drag.stroke.finish(&mut self.paper);
        }
    }

    fn reset(&mut self, sample: bool) {
        self.finish();
        let pixels = Arc::make_mut(&mut self.paper.layers[1].pixels);
        pixels.fill(0);
        if sample {
            // Editable swatches leave the rest free for painting. Their shared
            // edges give blenders, erasers and smudge tips a useful starting point.
            let colors = [
                [41, 55, 85, 255],
                [49, 153, 162, 255],
                [247, 195, 122, 255],
                [203, 84, 99, 255],
            ];
            for y in 10..H - 10 {
                for x in 12..108 {
                    let i = 4 * (y * W + x);
                    pixels[i..i + 4].copy_from_slice(&colors[(x - 12) / 24]);
                }
            }
        }
        self.paper.touch();
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        if ui
            .button("예제")
            .on_hover_text("시험 그림을 지우고 혼색·지우기용 색 띠를 놓습니다.")
            .clicked()
        {
            self.reset(true);
        }
        let clear = ui.button("비우기").on_hover_text("시험 영역만 비웁니다.");
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("test_clear"), clear.rect));
        if clear.clicked() {
            self.reset(false);
        }
        let note = "저장 안 됨 · 최대 48 px · 흐리기 24 px";
        ui.add(egui::Label::new(egui::RichText::new(note).weak().small()).truncate())
            .on_hover_text("시험 그림은 닫으면 사라집니다. 흐리기 반경은 최대 3 px입니다. 마우스 필압은 100%이며 한 번에 한 획만 입력합니다.");
    }

    fn tip(brush: &Brush, transparent: bool) -> Brush {
        let mut tip = brush.clone();
        tip.erase |= transparent;
        let blur = tip.operation() == BrushOperation::Blur;
        tip.size = tip.size.min(if blur { 24. } else { 48. });
        tip.blur_radius = tip.blur_radius.min(3.);
        tip
    }

    pub(super) fn ui(
        &mut self,
        ui: &mut egui::Ui,
        height: f32,
        brush: &Brush,
        transparent: bool,
        calibration: &PressureCalibration,
    ) {
        let (bounds, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::drag(),
        );
        let scale = (bounds.width() / W as f32)
            .min(bounds.height() / H as f32)
            .max(0.001);
        let rect = egui::Rect::from_center_size(
            bounds.center(),
            egui::vec2(W as f32, H as f32) * scale,
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("test_pad"), rect));
        response.on_hover_cursor(egui::CursorIcon::Crosshair);
        let visible = rect.intersect(ui.clip_rect());
        if ui.is_enabled()
            && !egui::Popup::is_any_open(ui.ctx())
            && ui.input(|i| i.focused)
        {
            let (now, events) = ui.input(|i| {
                // Do not copy unrelated text/paste payloads into a drawing frame.
                (
                    i.time,
                    i.events
                        .iter()
                        .filter(|event| {
                            matches!(
                                event,
                                Event::Touch { .. }
                                    | Event::PointerButton { .. }
                                    | Event::PointerMoved(_)
                                    | Event::WindowFocused(false)
                                    | Event::PointerGone
                            )
                        })
                        .take(1025)
                        .cloned()
                        .collect::<Vec<_>>(),
                )
            });
            let touch = events.iter().any(|e| matches!(e, Event::Touch { .. }));
            let overflow = events.len() > 1024;
            if touch && self.drag.as_ref().is_some_and(|d| d.contact.is_none())
            {
                self.finish();
            }
            // Cap work even if the OS delivers a long queue after a stall.
            let mut budget = 512.;
            let mut starts = 4;
            for event in events {
                let (contact, phase, pos, force) = match event {
                    Event::Touch { device_id, id, phase, pos, force } => {
                        (Some((device_id, id)), phase, pos, force.unwrap_or(1.))
                    }
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        ..
                    } if !touch => (
                        None,
                        if pressed {
                            TouchPhase::Start
                        } else {
                            TouchPhase::End
                        },
                        pos,
                        1.,
                    ),
                    Event::PointerMoved(pos) if !touch => {
                        (None, TouchPhase::Move, pos, 1.)
                    }
                    Event::WindowFocused(false) | Event::PointerGone => {
                        self.finish();
                        continue;
                    }
                    _ => continue,
                };
                if self.drag.as_ref().is_some_and(|d| d.contact != contact) {
                    continue;
                }
                if matches!(phase, TouchPhase::Cancel | TouchPhase::End)
                    || !visible.contains(pos)
                    || ui
                        .ctx()
                        .layer_id_at(pos)
                        .is_some_and(|l| l != ui.layer_id())
                {
                    self.finish();
                    continue;
                }
                let p = (pos - rect.center()) / scale
                    + egui::vec2(W as f32, H as f32) * 0.5;
                let point =
                    Point { x: p.x, y: p.y, pressure: calibration.map(force) };
                if phase == TouchPhase::Start && starts > 0 {
                    starts -= 1;
                    self.finish();
                    self.drag = Some(Drag {
                        stroke: Stroke::begin(
                            &mut self.paper,
                            Self::tip(brush, transparent),
                            point,
                        ),
                        contact,
                        last: point,
                        time: now,
                    });
                } else if let Some(drag) = &mut self.drag {
                    budget -= (p - egui::vec2(drag.last.x, drag.last.y))
                        .length()
                        .max(1.);
                    if budget >= 0. {
                        drag.stroke.extend(&mut self.paper, point);
                        drag.last = point;
                    }
                }
            }
            if overflow {
                self.finish();
            }
            if let Some(drag) = &mut self.drag
                && let Some(interval) = drag.stroke.spray_interval()
            {
                drag.stroke.spray(
                    &mut self.paper,
                    (now - drag.time) as f32,
                    drag.last.pressure,
                );
                drag.time = now;
                ui.ctx().request_repaint_after(
                    std::time::Duration::from_secs_f32(interval),
                );
            }
        } else {
            self.finish();
        }

        if self
            .texture
            .as_ref()
            .is_none_or(|(rev, _)| *rev != self.paper.revision)
        {
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [W, H],
                &self.paper.composite(),
            );
            if let Some((rev, texture)) = &mut self.texture {
                texture.set(image, egui::TextureOptions::LINEAR);
                *rev = self.paper.revision;
            } else {
                self.texture = Some((
                    self.paper.revision,
                    ui.ctx().load_texture(
                        "scratch",
                        image,
                        egui::TextureOptions::LINEAR,
                    ),
                ));
            }
        }
        if let Some((_, texture)) = &self.texture {
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                egui::Color32::WHITE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Parfait;

    #[test]
    fn scratch_uses_calibrated_pixels_clears_and_drops_without_editing_artwork()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        app.brush =
            Brush { size: 20., color: [14, 62, 180], ..Default::default() };
        app.calibration.points = vec![[0., 0.], [0.5, 0.8], [1., 1.]];
        let brush = app.brush.clone();
        let document = app.documents.active_session.document.clone();
        let state = app.documents.active_session.history.state_id();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.brush_details_ui(ui.ctx()),
            );
            output.textures_delta.clear();
        };
        let area = |id| {
            ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id))).unwrap()
        };
        let click = |app: &mut Parfait, pos| {
            let button = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            };
            frame(
                app,
                vec![Event::PointerMoved(pos), button(true), button(false)],
            );
            frame(app, vec![]);
        };
        app.brush_details.open = true;
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        click(&mut app, area("test_toggle").center());
        let rect = area("test_pad");
        assert!(screen.contains_rect(rect));
        assert!(screen.contains_rect(area("detail_close")));
        let pad = app.brush_details.scratch.as_ref().unwrap();
        let texture = pad.texture.as_ref().unwrap().1.id();
        let mut expected = pad.paper.clone();
        let pos = rect.center();
        let touch = |id, phase, force| Event::Touch {
            device_id: egui::TouchDeviceId(2),
            id: egui::TouchId(id),
            phase,
            pos,
            force: Some(force),
        };
        frame(
            &mut app,
            vec![
                touch(1, TouchPhase::Start, 0.5),
                touch(2, TouchPhase::Start, 1.),
                touch(2, TouchPhase::End, 1.),
                touch(1, TouchPhase::End, 0.),
            ],
        );
        Stroke::begin(
            &mut expected,
            brush.clone(),
            Point { x: 200., y: 38., pressure: 0.8 },
        )
        .finish(&mut expected);
        let pad = app.brush_details.scratch.as_ref().unwrap();
        assert!(pad.drag.is_none());
        assert!(pad.paper.layers[1].pixels == expected.layers[1].pixels);
        assert_eq!(pad.texture.as_ref().unwrap().1.id(), texture);
        click(&mut app, area("test_clear").center());
        let blank = app.brush_details.scratch.as_ref().unwrap().paper.layers[1]
            .pixels
            .clone();
        assert!(blank.iter().all(|v| *v == 0));
        click(&mut app, pos);
        assert!(
            app.brush_details.scratch.as_ref().unwrap().paper.layers[1].pixels
                != blank
        );
        frame(
            &mut app,
            vec![touch(1, TouchPhase::Start, 0.9), Event::WindowFocused(false)],
        );
        assert!(app.brush_details.scratch.as_ref().unwrap().drag.is_none());
        click(&mut app, area("detail_close").center());
        assert!(app.brush_details.scratch.is_none());
        assert!(app.brush == brush);
        assert_eq!(app.documents.active_session.document, document);
        assert_eq!(app.documents.active_session.history.state_id(), state);
        assert!(!app.documents.active_session.history.can_undo());
    }

    #[test]
    fn scratch_limits_large_tips_and_erases_sample_without_changing_ink() {
        let mut pad = Pad::new();
        let original = Brush {
            size: 200.,
            blur_radius: 29.,
            operation: BrushOperation::Blur,
            ..Default::default()
        };
        let blur = Pad::tip(&original, false);
        assert_eq!((blur.size, blur.blur_radius), (24., 3.));
        let erase = Pad::tip(&original, true);
        assert_eq!(erase.size, 48.);
        assert!(erase.operation() == BrushOperation::Erase);
        assert!(!original.erase);
        let sample = pad.paper.layers[1].pixels.clone();
        Stroke::begin(
            &mut pad.paper,
            erase,
            Point { x: 34., y: 30., pressure: 1. },
        )
        .finish(&mut pad.paper);
        assert_ne!(pad.paper.layers[1].pixels[(30 * W + 34) * 4 + 3], 255);
        pad.reset(true);
        assert!(pad.paper.layers[1].pixels == sample);
    }
}
