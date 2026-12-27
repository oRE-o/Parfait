//! Keep the decoded source and its reservation until the user decides how to place it.
use super::*;
use crate::widgets::{
    action_button, action_row,
    dialog_keys::{APPLY, DialogKeys},
};
use egui::{Color32, Rect, TextureHandle, vec2};
use parfait_core::PixelClipboard;

pub(super) struct Placement {
    target: Target,
    path: Option<PathBuf>,
    image: DecodedImage,
    canvas: [u32; 2],
    fitted: [u32; 2],
    nearest: bool,
    thumbnail: Option<TextureHandle>,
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
            target,
            path,
            image,
            canvas,
            fitted,
            nearest: false,
            thumbnail: None,
            keys: DialogKeys::default(),
        }
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        let [cw, ch] = self.canvas;
        let [w, h] = self.fitted;
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), 126.),
            egui::Sense::hover(),
        );
        let scale =
            ((rect.width() - 8.).max(1.) / cw as f32).min(118. / ch as f32);
        let canvas = Rect::from_center_size(
            rect.center(),
            vec2(cw as f32, ch as f32) * scale,
        );
        let pos = canvas.min
            + vec2(((cw - w) / 2) as f32, ((ch - h) / 2) as f32) * scale;
        let layer = Rect::from_min_size(pos, vec2(w as f32, h as f32) * scale);
        let texture = self.thumbnail.get_or_insert_with(|| {
            let source = &self.image;
            let [tw, th] = fit([source.width, source.height], [360, 180]);
            let mut rgba = Vec::with_capacity((tw * th * 4) as usize);
            for y in 0..th {
                let sy = (2 * y + 1) * source.height / (2 * th);
                for x in 0..tw {
                    let sx = (2 * x + 1) * source.width / (2 * tw);
                    let i = ((sy * source.width + sx) * 4) as usize;
                    rgba.extend_from_slice(&source.pixels[i..i + 4]);
                }
            }
            ui.ctx().load_texture(
                "layer_fit",
                egui::ColorImage::from_rgba_unmultiplied(
                    [tw as usize, th as usize],
                    &rgba,
                ),
                egui::TextureOptions::NEAREST,
            )
        });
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
        p.image(
            texture.id(),
            layer,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        p.rect_stroke(
            layer,
            0.,
            (1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Outside,
        );
    }

    fn details(&mut self, ui: &mut egui::Ui, can_open: bool) -> bool {
        let name = crate::ui_text::display_name(&self.image.name);
        ui.add(egui::Label::new(name.as_str()).truncate()).on_hover_text(name);
        self.preview(ui);
        let [cw, ch] = self.canvas;
        let [w, h] = self.fitted;
        ui.label(format!("캔버스 {cw} × {ch} px · 가운데 배치"));
        ui.strong(format!(
            "{} × {} → {w} × {h} px",
            self.image.width, self.image.height
        ));
        ui.horizontal_wrapped(|ui| {
            ui.label("축소 방식");
            ui.selectable_value(&mut self.nearest, false, "부드럽게")
                .on_hover_text("투명도를 고려해 영역 평균을 냅니다.");
            ui.selectable_value(&mut self.nearest, true, "픽셀 아트")
                .on_hover_text("가장 가까운 픽셀의 색을 유지합니다.");
        });
        ui.weak("원본 파일은 그대로 두고 새 픽셀 레이어를 만듭니다.");
        let button = egui::Button::new("원본 크기로 새 탭 열기");
        let open = ui
            .add_enabled(can_open, button)
            .on_disabled_hover_text("다른 그림을 닫아 탭을 확보해 주세요.");
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("fit_open"), open.rect));
        open.clicked()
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
                accept = self.keys.apply_shortcut(ctx);
            }
            let screen = ctx.content_rect();
            ui.set_width((screen.width() - 52.).clamp(180., 396.));
            ui.heading("캔버스에 맞춰 가져오기");
            ui.separator();
            let line = ui.text_style_height(&egui::TextStyle::Button);
            open = egui::ScrollArea::vertical()
                .max_height((screen.height() - line * 3. - 90.).max(70.))
                .min_scrolled_height(60.)
                .auto_shrink([false, true])
                .show(ui, |ui| self.details(ui, can_open))
                .inner;
            ui.separator();
            action_row(ui, |ui| {
                cancel = action_button(ui, "취소", 76.)
                    .on_hover_text("Esc")
                    .clicked();
                accept |= action_button(ui, "축소 배치", 132.)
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
        let image = self.image;
        std::thread::Builder::new().name("parfait-fit-layer".into()).spawn(
            move || {
                let source = PixelClipboard {
                    width: image.width,
                    height: image.height,
                    origin: [0; 2],
                    pixels: image.pixels,
                };
                let result = source
                    .shrink_to(width, height, self.nearest)
                    .map(|pixels| DecodedImage {
                        name: image.name,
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
            target: self.target,
            path: self.path,
            receiver,
            cancelled: false,
        })
    }
}

impl Parfait {
    pub(super) fn placement_ui(&mut self, ctx: &egui::Context) {
        let can_open = self.documents.tab_order.len() + self.tabs.pending.len()
            < self.documents.max_tabs;
        let Some(choice) =
            self.image_import.placement.as_mut().unwrap().dialog(ctx, can_open)
        else {
            return;
        };
        let pending = self.image_import.placement.take().unwrap();
        match choice {
            Choice::Cancel => {}
            Choice::Open => self.complete_image_import(
                Target::New,
                pending.path,
                Ok(pending.image),
            ),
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
