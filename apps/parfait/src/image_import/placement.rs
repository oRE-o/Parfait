//! Keep the decoded source and its reservation until the user decides how to place it.
use super::*;
use crate::widgets::{
    self, Icon, action_button, action_row,
    dialog_keys::{APPLY, DialogKeys},
    primary_button,
};
use egui::{Color32, Rect, TextureHandle, vec2};
use parfait_core::PixelClipboard;
use std::sync::Arc;

mod controls;
mod preview;
use preview::{PreviewJob, PreviewKey, Scene};

struct PlacementDrag {
    press: egui::Pos2,
    origin: [u32; 2],
    moved: bool,
}

pub(super) struct Placement {
    pub(super) capture_only: bool,
    target: Target,
    path: Option<PathBuf>,
    name: String,
    source: Arc<PixelClipboard>,
    origin: [u32; 2],
    percent: f64,
    anchor: [Option<u32>; 2],
    drag_start: Option<PlacementDrag>,
    scene: Arc<Scene>,
    composite: bool,
    preview_job: Option<PreviewJob>,
    preview_failed: bool,
    pending: Option<Choice>,
    canvas: [u32; 2],
    fitted: [u32; 2],
    nearest: bool,
    thumbnail: Option<(PreviewKey, TextureHandle)>,
    keys: DialogKeys,
}

enum Choice {
    Fit,
    Open,
    Cancel,
}

fn fit([w, h]: [u32; 2], [cw, ch]: [u32; 2]) -> [u32; 2] {
    if w <= cw && h <= ch {
        return [w, h];
    }
    if w * ch >= h * cw {
        [cw, ((h * cw + w / 2) / w).max(1)]
    } else {
        [((w * ch + h / 2) / h).max(1), ch]
    }
}

impl Placement {
    pub(super) fn new(
        target: Target,
        path: Option<PathBuf>,
        image: DecodedImage,
        doc: &Document,
    ) -> Self {
        let canvas = [doc.width, doc.height];
        let fitted = fit([image.width, image.height], canvas);
        Self {
            capture_only: false,
            target,
            path,
            name: image.name,
            source: Arc::new(PixelClipboard {
                width: image.width,
                height: image.height,
                pixels: image.pixels,
                origin: [0; 2],
            }),
            origin: [(canvas[0] - fitted[0]) / 2, (canvas[1] - fitted[1]) / 2],
            percent: 100.
                * (canvas[0] as f64 / image.width as f64)
                    .min(canvas[1] as f64 / image.height as f64)
                    .min(1.),
            anchor: [Some(1); 2],
            drag_start: None,
            scene: Arc::new(Scene::new(doc.clone(), target)),
            composite: true,
            preview_job: None,
            preview_failed: false,
            pending: None,
            canvas,
            fitted,
            nearest: false,
            thumbnail: None,
            keys: DialogKeys::default(),
        }
    }

    fn center(&mut self) {
        self.align([1, 1]);
    }

    fn align(&mut self, anchor: [u32; 2]) {
        self.anchor = anchor.map(Some);
        self.origin = std::array::from_fn(|i| {
            (self.canvas[i] - self.fitted[i]) * anchor[i] / 2
        });
    }

    fn move_to(&mut self, point: [u32; 2]) {
        for (i, value) in point.iter().enumerate() {
            if *value != self.origin[i] {
                self.anchor[i] = None;
            }
        }
        self.origin = point;
    }

    fn nudge(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() || egui::Popup::is_any_open(ctx) {
            return;
        }
        let mut next = self.origin;
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key { key, pressed: true, modifiers, .. } =
                    event
                else {
                    return true;
                };
                if !modifiers.is_none() && !modifiers.shift_only() {
                    return true;
                }
                let (axis, delta) = match key {
                    egui::Key::ArrowLeft => (0, -1),
                    egui::Key::ArrowRight => (0, 1),
                    egui::Key::ArrowUp => (1, -1),
                    egui::Key::ArrowDown => (1, 1),
                    _ => return true,
                };
                let step = if modifiers.shift { 10 } else { 1 };
                next[axis] = next[axis]
                    .saturating_add_signed(delta * step)
                    .min(self.canvas[axis] - self.fitted[axis]);
                false
            });
        });
        self.move_to(next);
    }

    fn max_scale(&self) -> f64 {
        100. * (self.canvas[0] as f64 / self.source.width as f64)
            .min(self.canvas[1] as f64 / self.source.height as f64)
            .min(1.)
    }

    pub(super) fn resize(&mut self, percent: f64) {
        self.percent = percent.clamp(0.001, self.max_scale());
        let dimensions = [self.source.width, self.source.height];
        self.fitted = if self.percent == self.max_scale() {
            fit(dimensions, self.canvas)
        } else {
            std::array::from_fn(|i| {
                let size =
                    (dimensions[i] as f64 * self.percent / 100.).round() as u32;
                size.clamp(1, self.canvas[i])
            })
        };
        for i in 0..2 {
            let space = self.canvas[i] - self.fitted[i];
            // An explicit anchor survives even when an axis temporarily fills
            // the canvas. A manual move releases just the changed axis.
            self.origin[i] = match self.anchor[i] {
                Some(side) => space * side / 2,
                None => self.origin[i].min(space),
            };
        }
    }

    fn position_input(
        &mut self,
        ui: &egui::Ui,
        hit_rect: Rect,
        canvas: Rect,
        layer_size: egui::Vec2,
        scale: f32,
        limits: [u32; 2],
    ) {
        // Keep the offset under the pen and the actual release point, even
        // when the whole gesture arrives between two frames.
        let transform = ui.ctx().layer_transform_from_global(ui.layer_id());
        let local = |p| transform.map_or(p, |t| t * p);
        if !ui.is_enabled()
            || crate::file_dialog::input_blocked(ui.ctx())
            || egui::Popup::is_any_open(ui.ctx())
            || !ui.ctx().memory(|m| m.top_modal_layer() == Some(ui.layer_id()))
            || !ui.input(|i| i.focused)
        {
            self.drag_start = None;
            return;
        }
        let press = ui.input(|i| {
            i.events.iter().rev().find_map(|event| match event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } => Some(*pos),
                _ => None,
            })
        });
        let on_layer = press
            .and_then(|pos| ui.ctx().layer_id_at(pos))
            .is_none_or(|layer| layer == ui.layer_id());
        ui.input(|i| {
            for event in &i.events {
                let (pos, released) = match *event {
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    } => {
                        let point = local(pos);
                        self.drag_start = (hit_rect.contains(point)
                            && on_layer)
                            .then_some(PlacementDrag {
                                press: point,
                                origin: self.origin,
                                moved: false,
                            });
                        continue;
                    }
                    egui::Event::PointerMoved(pos) => (local(pos), false),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    } => (local(pos), true),
                    egui::Event::PointerGone
                    | egui::Event::WindowFocused(false) => {
                        self.drag_start = None;
                        continue;
                    }
                    _ => continue,
                };
                let Some(drag) = self.drag_start.as_mut() else {
                    continue;
                };
                let delta = pos - drag.press;
                drag.moved |= delta.length_sq() >= 9.;
                let offset = if drag.moved {
                    let [x, y] = drag.origin;
                    vec2(x as f32, y as f32) + delta / scale
                } else if released && canvas.contains(pos) {
                    (pos - canvas.min - layer_size * 0.5) / scale
                } else {
                    if released {
                        self.drag_start = None;
                    }
                    continue;
                };
                self.move_to(std::array::from_fn(|i| {
                    offset[i].round().clamp(0., limits[i] as f32) as u32
                }));
                if released {
                    self.drag_start = None;
                }
            }
        });
    }

    fn preview(&mut self, ui: &mut egui::Ui, wide: bool) {
        let [cw, ch] = self.canvas;
        let [w, h] = self.fitted;
        let screen = ui.ctx().content_rect();
        let height = if wide {
            (screen.height() * 0.43).clamp(186., 320.)
        } else {
            (screen.height() * 0.24).clamp(104., 212.)
        };
        let (rect, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), height),
            egui::Sense::click_and_drag(),
        );
        let scale = ((rect.width() - 12.).max(1.) / cw as f32)
            .min((height - 12.) / ch as f32);
        let canvas = Rect::from_center_size(
            rect.center(),
            vec2(cw as f32, ch as f32) * scale,
        );
        let layer_size = vec2(w as f32, h as f32) * scale;
        let bounds = |[x, y]: [u32; 2]| {
            Rect::from_min_size(
                canvas.min + vec2(x as f32, y as f32) * scale,
                layer_size,
            )
        };
        let limits = [cw - w, ch - h];
        self.position_input(
            ui,
            response.interact_rect.intersect(canvas),
            canvas,
            layer_size,
            scale,
            limits,
        );
        let layer = bounds(self.origin);
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("placement_canvas"), canvas)
        });
        let cursor = if self.drag_start.is_some() {
            egui::CursorIcon::Grabbing
        } else if response.hover_pos().is_some_and(|pos| canvas.contains(pos)) {
            egui::CursorIcon::Grab
        } else {
            egui::CursorIcon::Default
        };
        response
            .on_hover_and_drag_cursor(cursor)
            .on_hover_text("드래그하여 이동 · 클릭한 곳에 중심 배치");
        self.request_preview(ui.ctx());
        let p = ui.painter_at(rect);
        p.rect_filled(
            rect,
            ui.visuals().window_corner_radius,
            ui.visuals().extreme_bg_color,
        );
        p.rect_filled(canvas, 0., Color32::from_gray(94));
        let grid = p.with_clip_rect(canvas.intersect(p.clip_rect()));
        for y in 0..(canvas.height() / 9.).ceil() as u32 {
            for x in (y % 2..(canvas.width() / 9.).ceil() as u32).step_by(2) {
                grid.rect_filled(
                    Rect::from_min_size(
                        canvas.min + vec2(x as f32, y as f32) * 9.,
                        vec2(9., 9.),
                    ),
                    0.,
                    Color32::from_gray(124),
                );
            }
        }
        if let Some(texture) = self.texture() {
            p.image(
                texture.id(),
                if self.composite { canvas } else { layer },
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                if self.preview_failed {
                    Color32::from_white_alpha(128)
                } else {
                    Color32::WHITE
                },
            );
        }
        if self.preview_failed || self.texture().is_none() {
            let notice = Rect::from_center_size(
                rect.center(),
                vec2(rect.width().min(172.), 24.),
            );
            p.rect_filled(notice, 4., Color32::from_black_alpha(190));
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                if self.preview_failed {
                    "미리보기를 만들지 못했습니다"
                } else {
                    "미리보기 준비 중"
                },
                egui::FontId::proportional(12.),
                Color32::WHITE,
            );
        }
        p.rect_stroke(
            layer.expand(1.),
            0.,
            (1., Color32::from_black_alpha(145)),
            egui::StrokeKind::Outside,
        );
        p.rect_stroke(
            layer,
            0.,
            (1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Outside,
        );
    }

    fn source_row(&self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let name = crate::ui_text::display_name(&self.name);
        let size = egui::TextStyle::Body.resolve(ui.style()).size.min(16.);
        ui.horizontal(|ui| {
            let label = egui::RichText::new("원본을 새 탭으로").size(size);
            let open = ui
                .add_enabled(can_open, egui::Button::new(label))
                .on_hover_text(
                    "배치를 중단하고 원본 크기로 열기 · Open in new tab",
                )
                .on_disabled_hover_text("다른 그림을 닫아 탭을 확보해 주세요.");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("fit_open"), open.rect)
            });
            let source =
                format!("{} × {} px", self.source.width, self.source.height);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("{source}   ·   {name}"))
                        .size(size),
                )
                .truncate(),
            )
            .on_hover_text(format!("{name}\n원본 {source}"));
            open.clicked()
        })
        .inner
    }

    fn scene_view(&mut self, ui: &mut egui::Ui, wide: bool) {
        ui.horizontal(|ui| {
            let before = self.composite;
            for (value, label, hint) in [
                (
                    true,
                    "합성 결과",
                    "현재 레이어 순서와 마스크를 적용한 결과를 봅니다.",
                ),
                (
                    false,
                    "이미지만",
                    "가져올 그림을 투명 배경 위에서 확인합니다.",
                ),
            ] {
                let response = ui.selectable_value(
                    &mut self.composite,
                    value,
                    egui::RichText::new(label).size(
                        egui::TextStyle::Body.resolve(ui.style()).size.min(17.),
                    ),
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("placement_mode", value)),
                        response.rect,
                    )
                });
                response.on_hover_text(hint);
            }
            if before != self.composite {
                self.preview_failed = false;
            }
            let destination = self.scene.destination();
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&destination)
                        .size(
                            egui::TextStyle::Body
                                .resolve(ui.style())
                                .size
                                .min(17.),
                        )
                        .weak(),
                )
                .truncate(),
            )
            .on_hover_text(destination);
        });
        self.preview(ui, wide);
        if wide {
            let [cw, ch] = self.canvas;
            ui.horizontal_wrapped(|ui| {
                let size =
                    egui::TextStyle::Body.resolve(ui.style()).size.min(15.);
                ui.label(
                    egui::RichText::new(format!("캔버스 {cw} × {ch} px"))
                        .size(size),
                );
                ui.label(
                    egui::RichText::new("클릭으로 중심 지정 · 드래그로 이동")
                        .size(size)
                        .weak(),
                );
            });
        }
    }

    fn body(&mut self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let before = (self.fitted, self.origin, self.nearest);
        let open = self.source_row(ui, can_open);
        let font = egui::TextStyle::Button.resolve(ui.style()).size;
        let controls = (font * 18.).clamp(288., 432.);
        let wide = ui.available_width() >= controls + 340.;
        if wide {
            ui.add_space(4.);
            ui.horizontal_top(|ui| {
                let left = ui.available_width() - controls - 18.;
                ui.vertical(|ui| {
                    ui.set_width(left);
                    self.scene_view(ui, true);
                });
                // A vertical egui separator fills the whole scroll budget.
                // Draw it only between the visible preview and the controls.
                let x = ui.cursor().left() + 5.;
                ui.add_space(10.);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 7.;
                    self.controls(ui, true);
                });
                ui.painter().vline(
                    x,
                    ui.min_rect().y_range(),
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
            });
        } else {
            self.scene_view(ui, false);
            self.controls(ui, false);
        }
        if before != (self.fitted, self.origin, self.nearest) {
            ui.ctx().request_repaint();
        }
        open
    }

    fn dialog(
        &mut self,
        ctx: &egui::Context,
        can_open: bool,
    ) -> Option<Choice> {
        let mut accept = false;
        let mut cancel = false;
        let mut open = false;
        let modal = egui::Modal::new(egui::Id::new("fit_image_layer"));
        let output = modal.show(ctx, |ui| {
            if ctx.memory(|m| m.top_modal_layer() == Some(ui.layer_id()))
                && !crate::file_dialog::input_blocked(ctx)
            {
                self.nudge(ctx);
                accept = self.keys.apply_shortcut(ctx);
            }
            let screen = ctx.content_rect();
            let width = (screen.width() - 52.).clamp(180., 848.);
            ui.set_width(width);
            ui.horizontal(|ui| {
                let (slot, _) = ui
                    .allocate_exact_size(vec2(26., 26.), egui::Sense::hover());
                widgets::paint_flat_icon(ui, slot, Icon::Import, false, 24.);
                ui.heading("이미지 레이어 배치");
            });
            ui.separator();
            let line = ui.text_style_height(&egui::TextStyle::Button);
            let body = egui::ScrollArea::vertical()
                .max_height((screen.height() - line * 3. - 90.).max(70.))
                .min_scrolled_height(60.)
                .auto_shrink([false, true])
                .show(ui, |ui| self.body(ui, can_open));
            open = body.inner;
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("placement_width"),
                    (body.content_size.x, body.inner_rect.width()),
                )
            });
            ui.separator();
            action_row(ui, |ui| {
                cancel = action_button(ui, "취소", 76.)
                    .on_hover_text("Esc")
                    .clicked();
                let label =
                    if self.fitted == [self.source.width, self.source.height] {
                        "레이어 배치"
                    } else {
                        "축소 배치"
                    };
                accept |= primary_button(ui, label, 132.)
                    .on_hover_text(format!("레이어로 추가 · Place · {APPLY}"))
                    .clicked();
                if width >= 460. {
                    let [w, h] = self.fitted;
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "{w} × {h} px    ·    {APPLY} 적용"
                            ))
                            .size(line.min(14.))
                            .weak(),
                        )
                        .truncate(),
                    );
                }
            });
        });
        #[cfg(test)]
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("fit_modal"), output.response.rect)
        });
        if !output.is_top_modal
            || output.any_popup_open
            || egui::Popup::is_any_open(ctx)
        {
            return None;
        }
        if cancel
            || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            Some(Choice::Cancel)
        } else if open {
            Some(Choice::Open)
        } else if accept {
            Some(Choice::Fit)
        } else {
            None
        }
    }

    fn queue(self) -> anyhow::Result<ImportJob> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let [width, height] = self.fitted;
        let mut target = self.target;
        if let Target::Layer { origin, .. } = &mut target {
            *origin = Some(self.origin);
        }
        let source = self.source;
        std::thread::Builder::new().name("parfait-fit-layer".into()).spawn(
            move || {
                let result = source
                    .shrink_to(width, height, self.nearest)
                    .map(|pixels| DecodedImage {
                        reference_preview: None,
                        name: self.name,
                        width,
                        height,
                        pixels,
                    })
                    .ok_or_else(|| "이미지를 축소할 수 없습니다.".to_string());
                drop(source);
                let _ = sender.send(result);
            },
        )?;
        Ok(ImportJob {
            target,
            path: self.path,
            receiver,
            cancelled: false,
            request_placement: false,
        })
    }
}

impl Parfait {
    pub(super) fn placement_ui(&mut self, ctx: &egui::Context) {
        let can_open = self.documents.tab_order.len() + self.tabs.pending.len()
            < self.documents.max_tabs;
        let placement = self.image_import.placement.as_mut().unwrap();
        placement.poll_preview(ctx);
        if placement.pending.is_none() {
            let choice = placement.dialog(ctx, can_open);
            if !placement.capture_only {
                placement.pending = choice;
            }
        }
        // Keep the reservation and source until the preview worker has released them.
        if placement.preview_job.is_some() {
            return;
        }
        let Some(choice) = placement.pending.take() else {
            return;
        };
        let pending = self.image_import.placement.take().unwrap();
        match choice {
            Choice::Cancel => {}
            Choice::Open => self.complete_image_import(
                Target::New,
                pending.path,
                Ok(DecodedImage {
                    reference_preview: None,
                    name: pending.name,
                    width: pending.source.width,
                    height: pending.source.height,
                    pixels: Arc::try_unwrap(pending.source)
                        .expect("preview finished")
                        .pixels,
                }),
            ),
            Choice::Fit
                if pending.fitted
                    == [pending.source.width, pending.source.height] =>
            {
                // Preserve RGB even under fully transparent pixels at 100%.
                // All preview readers have released the decoded buffer.
                let mut target = pending.target;
                if let Target::Layer { origin, .. } = &mut target {
                    *origin = Some(pending.origin);
                }
                let image =
                    Arc::try_unwrap(pending.source).expect("preview finished");
                self.complete_image_import(
                    target,
                    pending.path,
                    Ok(DecodedImage {
                        reference_preview: None,
                        name: pending.name,
                        width: image.width,
                        height: image.height,
                        pixels: image.pixels,
                    }),
                );
            }
            Choice::Fit => match pending.queue() {
                Ok(job) => self.image_import.job = Some(job),
                Err(error) => {
                    self.error =
                        Some(format!("축소 작업을 시작할 수 없습니다. {error}"))
                }
            },
        }
        self.tabs.input_barrier = true;
        ctx.request_repaint();
    }
}
