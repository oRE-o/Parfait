//! Navigate a north-up preview without editing artwork or copying its pixels.
use crate::app::Parfait;
use eframe::egui;

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) shown:
        Option<(crate::document_session::SessionKey, [egui::Pos2; 4])>,
    pub(crate) owns_pointer: bool,
}

pub(crate) struct Drag {
    start_pan: egui::Vec2,
    grab: egui::Vec2,
}

fn corners(
    view: &crate::canvas::View,
    canvas: egui::Rect,
    size: egui::Vec2,
) -> [egui::Pos2; 4] {
    [
        canvas.left_top(),
        canvas.right_top(),
        canvas.right_bottom(),
        canvas.left_bottom(),
    ]
    .map(|p| view.document(p, canvas, size).to_pos2())
}

// Clip a rotated viewport to the drawing, so its outline never covers controls
// or letterboxing. This operates on at most eight vertices, not document pixels.
fn clipped_frame(
    points: [egui::Pos2; 4],
    image: egui::Rect,
) -> Vec<egui::Pos2> {
    if !points.iter().all(|p| p.is_finite()) {
        return Vec::new();
    }
    let mut polygon = points.to_vec();
    for (axis, edge, lower) in [
        (0, image.left(), true),
        (0, image.right(), false),
        (1, image.top(), true),
        (1, image.bottom(), false),
    ] {
        let input = std::mem::take(&mut polygon);
        let Some(mut previous) = input.last().copied() else {
            break;
        };
        let inside = |p: egui::Pos2| {
            if lower { p[axis] >= edge } else { p[axis] <= edge }
        };
        for current in input {
            if inside(current) != inside(previous) {
                let t =
                    (edge - previous[axis]) / (current[axis] - previous[axis]);
                polygon.push(previous + (current - previous) * t);
            }
            if inside(current) {
                polygon.push(current);
            }
            previous = current;
        }
    }
    polygon.dedup_by(|a, b| a.distance_sq(*b) < 0.0001);
    if polygon.len() > 1
        && polygon[0].distance_sq(*polygon.last().unwrap()) < 0.0001
    {
        polygon.pop();
    }
    polygon
}

impl Parfait {
    pub(crate) fn repaint_changed_navigator(
        &self,
        ctx: &egui::Context,
        canvas: egui::Rect,
        size: egui::Vec2,
    ) {
        if let Some((owner, shown)) = self.navigator.shown
            && (owner != self.documents.active_session.key
                || shown
                    != corners(
                        &self.documents.active_session.view,
                        canvas,
                        size,
                    ))
        {
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(crate) fn navigator_preview_ui(
        &mut self,
        ui: &mut egui::Ui,
        height: f32,
    ) {
        let doc = &self.documents.active_session.document;
        let document_size = egui::vec2(doc.width as f32, doc.height as f32);
        // Palette geometry belongs to its host, not the drawing's aspect ratio
        // or whether a background texture has arrived yet.
        let size = egui::vec2(ui.available_width(), (height - 66.).max(30.));
        let texture = self
            .local_canvas_texture()
            .or(self.transform_canvas_texture())
            .or(self.render_cache.texture.as_ref())
            .cloned();
        let enabled = ui.is_enabled()
            && texture.is_some()
            && !self.dialog_open()
            && !crate::file_dialog::input_blocked(ui.ctx())
            && self.documents.active_session.editing.stroke.is_none()
            && !self.documents.active_session.layer_ui.list.owns_pointer()
            && !self.documents.active_session.view.canvas_gesture_active()
            && (self.tools.drag.is_none() || self.has_polyline_selection());
        ui.vertical_centered(|ui| {
            let (rect, response) =
                ui.allocate_exact_size(size, egui::Sense::click_and_drag());
            let scale = (rect.width() / document_size.x)
                .min(rect.height() / document_size.y);
            let image = egui::Rect::from_center_size(
                rect.center(),
                document_size * scale,
            );
            if let Some(canvas) = self.image_edit.canvas_rect {
                let owner = self.documents.active_session.key;
                let view = &mut self.documents.active_session.view;
                let (position, pressed, down, escape, interrupted) = ui.input(|i| {
                    (
                        i.pointer.interact_pos(),
                        i.pointer.primary_pressed(),
                        i.pointer.primary_down(),
                        i.key_pressed(egui::Key::Escape),
                        i.events.iter().any(|e| matches!(e,
                            egui::Event::PointerGone | egui::Event::WindowFocused(false)
                        )),
                    )
                });
                if !enabled || escape || interrupted {
                    if let Some(drag) = view.navigator_drag.take() {
                        self.navigator.owns_pointer = true;
                        if escape {
                            view.pan = drag.start_pan;
                        }
                        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                    }
                } else if let Some(position) = position {
                    let point = (position - image.min) / scale;
                    if pressed && (response.is_pointer_button_down_on()
                        || response.clicked_by(egui::PointerButton::Primary))
                        && image.contains(position)
                    {
                        let center = view.document(canvas.center(), canvas, document_size);
                        let grab = if canvas.contains(view.screen(point, canvas, document_size)) {
                            center - point
                        } else {
                            egui::Vec2::ZERO
                        };
                        view.navigator_drag = Some(Drag {
                            start_pan: view.pan, grab,
                        });
                    }
                    if let Some(drag) = &view.navigator_drag {
                        self.navigator.owns_pointer = true;
                        view.center_on(point + drag.grab, document_size);
                        if !down {
                            view.navigator_drag = None;
                        }
                        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                    }
                } else if view.navigator_drag.take().is_some() {
                    self.navigator.owns_pointer = true;
                }
                self.navigator.shown =
                    Some((owner, corners(view, canvas, document_size)));
            }
            let painter = if self.dialog_open() {
                egui::Painter::new(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    ui.clip_rect(),
                )
            } else {
                ui.painter().clone()
            };
            painter.rect_filled(rect, 0., egui::Color32::from_gray(42));
            if let Some(texture) = &texture {
                painter.image(
                    texture.id(),
                    image,
                    egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1., 1.),
                    ),
                    egui::Color32::WHITE,
                );
                if let Some((_, points)) = self.navigator.shown {
                    let points = points.map(|p| image.min + p.to_vec2() * scale);
                    let frame = clipped_frame(points, image);
                    if frame.len() >= 3 {
                        let painter = painter
                            .with_clip_rect(image.intersect(ui.clip_rect()));
                        painter.add(egui::Shape::closed_line(
                            frame.clone(),
                            egui::Stroke::new(2.5, egui::Color32::from_black_alpha(180)),
                        ));
                        painter.add(egui::Shape::closed_line(
                            frame,
                            egui::Stroke::new(1.25, egui::Color32::from_rgb(235, 73, 73)),
                        ));
                    }
                }
            } else {
                let painter =
                    painter.with_clip_rect(rect.intersect(ui.clip_rect()));
                if rect.width() >= 90. && rect.height() >= 24. {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "미리보기 준비 중",
                        egui::FontId::proportional(11.),
                        egui::Color32::from_gray(168),
                    );
                }
            }
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Image,
                    ui.is_enabled(),
                    if texture.is_some() {
                        "내비게이터 미리보기"
                    } else {
                        "내비게이터 미리보기 준비 중"
                    },
                )
            });
            if enabled {
                let cursor = if self.documents.active_session.view.navigator_drag.is_some() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                };
                response.on_hover_cursor(cursor)
                    .on_hover_text("표시 영역을 끌어 이동 · 바깥을 눌러 중심 이동 · Esc로 이동 취소");
            }
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new("navigator_preview"), rect);
                data.insert_temp(egui::Id::new("navigator_image"), image);
            });
        });
    }
}
