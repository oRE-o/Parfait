//! One transient, local reference, independent of document tabs and history.
use super::*;
use crate::widgets::{self, Icon};
use egui::{Color32, Pos2, Rect, Ui, Vec2, vec2};

#[cfg(test)]
mod tests;

pub(super) struct Reference {
    image: DecodedImage,
    texture: Option<egui::TextureHandle>,
    preview_bytes: u64,
    // Relative to fit, so resizing the palette keeps the same view.
    zoom: f32,
    center: Vec2,
    mirror: bool,
}

const HALF: Vec2 = Vec2::new(0.5, 0.5);

/// Bound uploads even for a 4096-square image. Prepare the preview on the
/// existing decoder worker. Color sampling always uses straight source RGBA.
pub(super) fn preview(image: &DecodedImage) -> egui::ColorImage {
    let (w, h) = (image.width as usize, image.height as usize);
    let scale = 2048. / w.max(h).max(2048) as f32;
    let axis = |n: usize| ((n as f32 * scale).round() as usize).max(1);
    let (pw, ph) = (axis(w), axis(h));
    if (pw, ph) == (w, h) {
        return egui::ColorImage::from_rgba_unmultiplied([w, h], &image.pixels);
    }
    let mut pixels = Vec::with_capacity(pw * ph);
    for y in 0..ph {
        let sy = (2 * y + 1) * h / (2 * ph);
        for x in 0..pw {
            let sx = (2 * x + 1) * w / (2 * pw);
            let i = (sy * w + sx) * 4;
            let p = &image.pixels[i..i + 4];
            pixels
                .push(Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]));
        }
    }
    egui::ColorImage::new([pw, ph], pixels)
}

impl ImageImport {
    pub(crate) fn reference_bytes(&self) -> u64 {
        self.reference.as_ref().map_or(0, |r| {
            // Allow both the staging buffer and the uploaded texture.
            r.image.pixels.capacity() as u64 + 2 * r.preview_bytes
        })
    }
}

impl Reference {
    pub(super) fn new(mut image: DecodedImage) -> anyhow::Result<Self> {
        let preview_bytes = image
            .reference_preview
            .as_ref()
            .context("참조 그림 미리보기가 없습니다.")?
            .pixels
            .capacity() as u64
            * 4;
        image.name = crate::ui_text::display_name(&image.name)
            .replace(char::is_control, " ");
        Ok(Self {
            image,
            preview_bytes,
            texture: None,
            zoom: 1.,
            center: HALF,
            mirror: false,
        })
    }

    fn size(&self, rect: Rect) -> Vec2 {
        let source = vec2(self.image.width as f32, self.image.height as f32);
        let scale = rect.size() / source;
        source * scale.x.min(scale.y) * self.zoom
    }

    fn constrain(&mut self, rect: Rect) {
        let margin = (rect.size() / self.size(rect) * 0.5).min(HALF);
        self.center = self.center.clamp(margin, Vec2::splat(1.) - margin);
    }

    fn zoom_at(&mut self, rect: Rect, pos: Pos2, factor: f32) {
        if !factor.is_finite() || factor <= 0. {
            return;
        }
        let offset = pos - rect.center();
        let focus = self.center + offset / self.size(rect);
        self.zoom = (self.zoom * factor).clamp(1., 64.);
        self.center = focus - offset / self.size(rect);
        self.constrain(rect);
    }

    fn bounds(&self, rect: Rect) -> Rect {
        let size = self.size(rect);
        Rect::from_min_size(rect.center() - self.center * size, size)
    }

    fn sample(&self, bounds: Rect, pos: Pos2) -> Option<[u8; 3]> {
        let uv = (pos - bounds.min) / bounds.size();
        if !(0. ..1.).contains(&uv.x) || !(0. ..1.).contains(&uv.y) {
            return None;
        }
        let w = self.image.width;
        let x = (uv.x * w as f32) as u32;
        let x = if self.mirror { w - 1 - x } else { x };
        let y = (uv.y * self.image.height as f32) as u32;
        let i = ((y * w + x) * 4) as usize;
        let p = self.image.pixels.get(i..i + 4)?;
        (p[3] != 0).then_some([p[0], p[1], p[2]])
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        r: &egui::Response,
    ) -> Option<[u8; 3]> {
        if let Some(preview) = self.image.reference_preview.take() {
            self.texture = Some(ui.ctx().load_texture(
                "reference",
                preview,
                egui::TextureOptions::LINEAR,
            ));
        }
        if r.dragged_by(egui::PointerButton::Primary) {
            self.center -= r.drag_delta() / self.size(rect);
        }
        self.constrain(rect);
        if r.hovered()
            && let Some(pos) = r.hover_pos()
        {
            let factor = ui.input(|i| {
                (i.smooth_scroll_delta.y * 0.003).exp() * i.zoom_delta()
            });
            if factor != 1. {
                self.zoom_at(rect, pos, factor);
            }
        }
        let bounds = self.bounds(rect);
        let p = ui.painter_at(rect);
        let area = bounds.intersect(rect);
        p.rect_filled(area, 0., Color32::from_gray(100));
        let tile = (area.width().max(area.height()) / 50.).max(9.);
        let grid = p.with_clip_rect(area.intersect(p.clip_rect()));
        for y in 0..(area.height() / tile).ceil() as usize {
            for x in (y % 2..(area.width() / tile).ceil() as usize).step_by(2) {
                grid.rect_filled(
                    Rect::from_min_size(
                        area.min + vec2(x as f32, y as f32) * tile,
                        Vec2::splat(tile),
                    ),
                    0.,
                    Color32::from_gray(134),
                );
            }
        }
        let (a, b) = if self.mirror { (1., 0.) } else { (0., 1.) };
        if let Some(texture) = &self.texture {
            p.image(
                texture.id(),
                bounds,
                Rect::from_min_max(egui::pos2(a, 0.), egui::pos2(b, 1.)),
                Color32::WHITE,
            );
        }
        if r.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if r.hovered()
            && let Some(pos) = r.hover_pos()
            && bounds.contains(pos)
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            if rect.height() >= 50.
                && let Some([red, green, blue]) = self.sample(bounds, pos)
            {
                // Keep the swatch away from the sampled pixel.
                let edge = if pos.y < rect.center().y {
                    rect.bottom() - 24.
                } else {
                    rect.top() + 4.
                };
                let badge = Rect::from_min_size(
                    egui::pos2(rect.left() + 4., edge),
                    vec2(83., 20.),
                );
                p.rect_filled(badge, 3., Color32::from_black_alpha(205));
                p.rect_filled(
                    Rect::from_min_size(
                        badge.min + vec2(4., 4.),
                        Vec2::splat(12.),
                    ),
                    2.,
                    Color32::from_rgb(red, green, blue),
                );
                p.text(
                    badge.left_center() + vec2(20., 0.),
                    egui::Align2::LEFT_CENTER,
                    format!("#{red:02X}{green:02X}{blue:02X}"),
                    egui::FontId::proportional(11.),
                    Color32::WHITE,
                );
            }
        }
        if r.clicked()
            && let Some(pos) = r.interact_pointer_pos()
            && rect.contains(pos)
        {
            return self.sample(bounds, pos);
        }
        None
    }
}

impl Parfait {
    fn allow_reference(&self) -> bool {
        !self.dialog_open()
            && !self.documents.is_empty()
            && self.image_import.job.is_none()
            && self.psd_import.reserved_bytes() == 0
            && self.documents.active_session.editing.stroke.is_none()
            && !self.documents.active_session.layer_ui.list.owns_pointer()
            && !self.documents.active_session.view.canvas_gesture_active()
            && self.tools.drag.is_none()
    }

    pub(crate) fn queue_reference(
        &mut self,
        path: PathBuf,
    ) -> anyhow::Result<()> {
        ensure!(self.allow_reference(), "먼저 현재 작업을 마쳐 주세요.");
        self.start_image_decode(path, Target::Reference, false)
    }

    // A detached palette must not open a native picker in its own callback.
    pub(crate) fn process_reference_open(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.image_import.open_reference)
            || !self.allow_reference()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || !self.workspace.panels.iter().any(|p| {
                p.palette == crate::workspace::Palette::SubView
                    && p.visible
                    && !p.collapsed
            })
        {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .set_title("참조 그림 열기")
            .add_filter(FILTER, EXTENSIONS)
            .guarded(ctx)
            .pick_file()
            && let Err(error) = self.queue_reference(path)
        {
            self.error = Some(format!("참조 그림 열기 실패 · {error:#}"));
        }
    }

    pub(crate) fn reference_panel(&mut self, ui: &mut Ui, height: f32) {
        let enabled = self.allow_reference()
            && !crate::file_dialog::input_blocked(ui.ctx());
        ui.add_enabled_ui(enabled, |ui| self.reference_contents(ui, height));
    }

    fn reference_contents(&mut self, ui: &mut Ui, height: f32) {
        ui.spacing_mut().item_spacing = vec2(2., 2.);
        let has_image = self.image_import.reference.is_some();
        let label_h =
            (ui.text_style_height(&egui::TextStyle::Body) + 3.).max(18.);
        let size = vec2(
            ui.available_width().max(1.),
            (height - 28. - label_h).max(12.),
        );
        let (rect, r) =
            ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("reference_rect"), rect));
        self.navigator.owns_pointer |=
            r.is_pointer_button_down_on() || r.drag_stopped() || r.clicked();
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 2., ui.visuals().extreme_bg_color);
        let mut open = false;
        let mut close = false;
        if let Some(reference) = &mut self.image_import.reference {
            r.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    "참조 그림 색 추출",
                )
            });
            if let Some(ink) = reference.show(ui, rect, &r) {
                self.set_sampled_ink(ink);
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        } else {
            r.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    "참조 그림 열기",
                )
            });
            let color = if r.hovered() {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().text_color()
            };
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "＋ 참조 그림 열기…",
                egui::FontId::proportional(13.),
                color,
            );
            open = r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        }
        if let Some(reference) = &self.image_import.reference {
            let label = format!(
                "{}  ·  {:.0}%",
                reference.image.name,
                reference.zoom * 100.
            );
            let help = format!(
                "{} · {} × {} px\n맞춤 기준 배율 · 휠로 확대 · 드래그로 이동 · 클릭으로 색 추출",
                reference.image.name,
                reference.image.width,
                reference.image.height
            );
            ui.add_sized([size.x, label_h], egui::Label::new(label).truncate())
                .on_hover_text(help);
        } else {
            ui.add_sized(
                [size.x, label_h],
                egui::Label::new(
                    egui::RichText::new("클릭으로 색 추출 · 드래그로 이동")
                        .small()
                        .weak(),
                )
                .truncate(),
            );
        }
        ui.horizontal(|ui| {
            let mut button = |ui: &mut Ui, icon, selected, title| {
                let r = widgets::flat_icon(ui, icon, selected, title, 23.);
                self.navigator.owns_pointer |=
                    r.clicked() || r.is_pointer_button_down_on();
                r.clicked()
            };
            open |= button(ui, Icon::Folder, false, "참조 그림 열기");
            ui.add_enabled_ui(has_image, |ui| {
                let mirror = self
                    .image_import
                    .reference
                    .as_ref()
                    .is_some_and(|r| r.mirror);
                let out = button(ui, Icon::ZoomOut, false, "참조 그림 축소");
                let zoom = button(ui, Icon::ZoomIn, false, "참조 그림 확대");
                let fit = button(ui, Icon::Fit, false, "참조 그림 맞추기");
                let flip = button(
                    ui,
                    Icon::FlipHorizontal,
                    mirror,
                    "참조 그림 좌우 반전",
                );
                close = button(ui, Icon::Close, false, "참조 그림 닫기");
                if let Some(reference) = &mut self.image_import.reference {
                    if out || zoom {
                        reference.zoom_at(
                            rect,
                            rect.center(),
                            if zoom { 1.25 } else { 0.8 },
                        );
                    }
                    if fit {
                        reference.zoom = 1.;
                        reference.center = HALF;
                    }
                    if flip {
                        reference.mirror = !reference.mirror;
                        reference.center.x = 1. - reference.center.x;
                    }
                }
                if out || zoom || fit || flip {
                    ui.ctx().request_repaint();
                }
            });
        });
        if open {
            self.image_import.open_reference = true;
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
        if close {
            self.image_import.reference = None;
            ui.ctx().request_repaint();
        }
    }
}
