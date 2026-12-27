//! Keep the decoded source and its reservation until the user decides how to place it.
use super::*;
use crate::widgets::{
    action_button, action_row,
    dialog_keys::{APPLY, DialogKeys},
    primary_button,
};
use egui::{Color32, Rect, TextureHandle, vec2};
use parfait_core::PixelClipboard;
use std::sync::Arc;

type PreviewKey = ([u32; 2], bool);
struct PreviewJob {
    key: PreviewKey,
    result: mpsc::Receiver<egui::ColorImage>,
}

fn render_preview(
    source: &PixelClipboard,
    (size, nearest): PreviewKey,
) -> egui::ColorImage {
    let [w, h] = fit(size, [512, 320]);
    let pixels = source
        .shrink_samples(size, [w, h], nearest)
        .expect("valid placement size");
    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels)
}

pub(super) struct Placement {
    pub(super) capture_only: bool,
    target: Target,
    path: Option<PathBuf>,
    name: String,
    source: Arc<PixelClipboard>,
    origin: [u32; 2],
    percent: f64,
    drag_start: Option<[u32; 2]>,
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
        canvas: [u32; 2],
    ) -> Self {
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
            drag_start: None,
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

    pub(super) fn waiting(&self) -> bool {
        !self.preview_failed
            && !self
                .thumbnail
                .as_ref()
                .is_some_and(|(key, _)| *key == (self.fitted, self.nearest))
    }

    fn center(&mut self) {
        self.align([1, 1]);
    }

    fn align(&mut self, anchor: [u32; 2]) {
        self.origin = std::array::from_fn(|i| {
            (self.canvas[i] - self.fitted[i]) * anchor[i] / 2
        });
    }

    fn nudge(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() || egui::Popup::is_any_open(ctx) {
            return;
        }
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
                self.origin[axis] = self.origin[axis]
                    .saturating_add_signed(delta * step)
                    .min(self.canvas[axis] - self.fitted[axis]);
                false
            });
        });
    }

    fn max_scale(&self) -> f64 {
        100. * (self.canvas[0] as f64 / self.source.width as f64)
            .min(self.canvas[1] as f64 / self.source.height as f64)
            .min(1.)
    }

    pub(super) fn resize(&mut self, percent: f64) {
        let previous = self.fitted;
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
            let old_space = self.canvas[i] - previous[i];
            let space = self.canvas[i] - self.fitted[i];
            // Preserve a centered axis, otherwise keep the user's top-left coordinate.
            self.origin[i] = if self.origin[i] == old_space / 2 {
                space / 2
            } else {
                self.origin[i].min(space)
            };
        }
    }

    fn poll_preview(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.preview_job else { return };
        match job.result.try_recv() {
            Ok(image) => {
                if job.key == (self.fitted, self.nearest)
                    && self.pending.is_none()
                {
                    self.thumbnail = Some((
                        job.key,
                        ctx.load_texture(
                            "placed_image",
                            image,
                            egui::TextureOptions::NEAREST,
                        ),
                    ));
                }
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => self.preview_failed = true,
        }
        self.preview_job = None;
    }

    fn request_preview(&mut self, ctx: &egui::Context) {
        let key = (self.fitted, self.nearest);
        if self.thumbnail.as_ref().is_some_and(|(k, _)| *k == key)
            || self.preview_job.is_some()
            || self.pending.is_some()
            || self.preview_failed
        {
            return;
        }
        if self.source.width * self.source.height <= 16_384 {
            let image = render_preview(&self.source, key);
            self.thumbnail = Some((
                key,
                ctx.load_texture(
                    "placed_image",
                    image,
                    egui::TextureOptions::NEAREST,
                ),
            ));
            return;
        }
        // Keep at most one source reader alive, including during fast slider motion.
        let source = Arc::clone(&self.source);
        let (send, result) = mpsc::sync_channel(1);
        if std::thread::Builder::new()
            .name("parfait-placement-preview".into())
            .spawn(move || {
                let pixels = render_preview(&source, key);
                drop(source);
                let _ = send.send(pixels);
            })
            .is_ok()
        {
            self.preview_job = Some(PreviewJob { key, result });
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else {
            self.preview_failed = true;
        }
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        let [cw, ch] = self.canvas;
        let [w, h] = self.fitted;
        let height =
            (ui.ctx().content_rect().height() * 0.24).clamp(104., 212.);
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
        if response.drag_started() {
            self.drag_start = Some(self.origin);
        }
        if response.dragged()
            && let Some(start) = self.drag_start
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(press) = ui.input(|i| i.pointer.press_origin())
        {
            let delta = (pos - press) / scale;
            self.origin = std::array::from_fn(|i| {
                (start[i] as f32 + delta[i]).round().clamp(0., limits[i] as f32)
                    as u32
            });
        }
        if response.drag_stopped() {
            self.drag_start = None;
        }
        if response.clicked()
            && let Some(pos) =
                response.interact_pointer_pos().filter(|p| canvas.contains(*p))
        {
            let offset = (pos - canvas.min - layer_size * 0.5) / scale;
            self.origin = std::array::from_fn(|i| {
                offset[i].round().clamp(0., limits[i] as f32) as u32
            });
        }
        let layer = bounds(self.origin);
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("placement_canvas"), canvas)
        });
        response
            .on_hover_cursor(egui::CursorIcon::Grab)
            .on_hover_text("드래그하여 이동 · 클릭한 곳에 중심 배치");
        self.request_preview(ui.ctx());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0., ui.visuals().extreme_bg_color);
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
        if let Some((_, texture)) = &self.thumbnail {
            p.image(
                texture.id(),
                layer,
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                if self.waiting() || self.preview_failed {
                    Color32::from_white_alpha(128)
                } else {
                    Color32::WHITE
                },
            );
        }
        if self.waiting() || self.preview_failed {
            p.text(
                canvas.center(),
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
            layer,
            0.,
            (1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Outside,
        );
    }

    fn details(&mut self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let name = crate::ui_text::display_name(&self.name);
        ui.horizontal(|ui| {
            let open = ui
                .add_enabled(
                    can_open,
                    egui::Button::new("원본 크기로 새 탭 열기"),
                )
                .on_disabled_hover_text("다른 그림을 닫아 탭을 확보해 주세요.");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("fit_open"), open.rect)
            });
            ui.add(egui::Label::new(name.as_str()).truncate())
                .on_hover_text(name);
            open.clicked()
        })
        .inner
    }

    fn alignment_menu(&mut self, ui: &mut egui::Ui) {
        let space =
            [self.canvas[0] - self.fitted[0], self.canvas[1] - self.fitted[1]];
        for y in 0..3 {
            ui.horizontal(|ui| {
                for x in 0..3 {
                    let anchor = [x, y];
                    let active = (0..2).all(|i| {
                        let at = self.origin[i];
                        let side = if space[i] == 0 {
                            Some(1)
                        } else if at == 0 {
                            Some(0)
                        } else if at == space[i] {
                            Some(2)
                        } else if at == space[i] / 2 {
                            Some(1)
                        } else {
                            None
                        };
                        side == Some(anchor[i])
                    });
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
                        ui.close();
                    }
                    r.on_hover_text(label);
                }
            });
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let max = self.max_scale();
        let mut percent = self.percent;
        ui.horizontal_wrapped(|ui| {
            ui.label("배율");
            let slider = egui::Slider::new(&mut percent, 0.001..=max)
                .max_decimals(3)
                .suffix(" %")
                .clamping(egui::SliderClamping::Always);
            if ui.add(slider).changed() {
                self.resize(percent);
            }
            if ui
                .button(if max < 100. {
                    "캔버스에 맞춤"
                } else {
                    "원본 크기"
                })
                .clicked()
            {
                self.resize(max);
                self.center();
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, axis) in ["X", "Y"].into_iter().enumerate() {
                ui.label(axis);
                let limit = self.canvas[i] - self.fitted[i];
                ui.add(
                    egui::DragValue::new(&mut self.origin[i])
                        .range(0..=limit)
                        .suffix(" px"),
                )
                .on_hover_text("캔버스 왼쪽 위를 기준으로 지정합니다.");
            }
            let align = ui
                .menu_button("정렬", |ui| {
                    self.alignment_menu(ui);
                })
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
        ui.weak("방향키로 1 px 이동 · Shift와 함께 10 px 이동");
    }

    fn body(&mut self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let open = self.details(ui, can_open);
        self.preview(ui);
        let [cw, ch] = self.canvas;
        let [w, h] = self.fitted;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "{} × {} → {w} × {h} px",
                self.source.width, self.source.height
            ));
            ui.weak(format!("캔버스 {cw} × {ch}"));
        });
        let before = (self.fitted, self.origin, self.nearest);
        self.controls(ui);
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
            ui.set_width((screen.width() - 52.).clamp(180., 460.));
            ui.heading("이미지 레이어 배치");
            ui.separator();
            let line = ui.text_style_height(&egui::TextStyle::Button);
            open = egui::ScrollArea::vertical()
                .max_height((screen.height() - line * 3. - 90.).max(70.))
                .min_scrolled_height(60.)
                .auto_shrink([false, true])
                .show(ui, |ui| self.body(ui, can_open))
                .inner;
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
                    .on_hover_text(APPLY)
                    .clicked();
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
