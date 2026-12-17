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
    start_auto_fit: bool,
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
    fn own_navigator_control(&mut self, response: &egui::Response) {
        self.navigator.owns_pointer |= response.is_pointer_button_down_on()
            || response.drag_stopped()
            || response.clicked();
    }

    fn navigator_input_enabled(&self, ui: &egui::Ui) -> bool {
        ui.is_enabled()
            && !self.dialog_open()
            && !crate::file_dialog::input_blocked(ui.ctx())
            && self.documents.active_session.editing.stroke.is_none()
            && !self.documents.active_session.layer_ui.list.owns_pointer()
            && !self.documents.active_session.view.canvas_gesture_active()
            && (self.tools.drag.is_none() || self.has_polyline_selection())
    }

    pub(crate) fn navigator_ui(&mut self, ui: &mut egui::Ui, height: f32) {
        use crate::{
            shortcuts::Command,
            widgets::{self, Icon},
        };
        // Keep this frame's geometry stable when the popup changes its layout.
        let controls = self.display.navigator_controls;
        self.navigator_preview_ui(ui, height);
        if !controls {
            return;
        }
        let enabled =
            self.navigator_input_enabled(ui) && !self.navigator.owns_pointer;
        ui.add_enabled_ui(enabled, |ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            ui.spacing_mut().interact_size.y = 20.;
            ui.horizontal(|ui| {
                // Keep the four fixed actions in the narrowest palette; its menu
                // always exposes automatic fitting too.
                let auto_button = ui.available_width() >= 180.;
                ui.spacing_mut().slider_width =
                    (ui.available_width() - if auto_button {166.} else {144.}).max(12.);
                let mut percent =
                    self.documents.active_session.view.zoom * 100.;
                let slider = ui.add(
                    egui::Slider::new(&mut percent, crate::canvas::View::percent_range())
                        .logarithmic(true)
                        .show_value(false),
                );
                slider.widget_info(|| {
                    egui::WidgetInfo::slider(
                        ui.is_enabled(),
                        f64::from(percent),
                        "확대율 (%)",
                    )
                });
                let number = ui.add_sized(
                    [48., 20.],
                    egui::DragValue::new(&mut percent)
                        .range(crate::canvas::View::percent_range())
                        .suffix("%")
                        .speed(1.)
                        .max_decimals(1),
                );
                number.widget_info(|| {
                    let mut info = egui::WidgetInfo::drag_value(
                        ui.is_enabled(),
                        f64::from(percent),
                    );
                    info.label = Some("확대율 (%)".into());
                    info
                });
                let number =
                    number.on_hover_text("확대율 · 두 번 눌러 직접 입력");
                self.own_navigator_control(&slider);
                self.own_navigator_control(&number);
                if slider.changed() || number.changed() {
                    self.documents.active_session.view.request_zoom(
                        crate::canvas::ViewZoom::Scale(percent / 100.),
                    );
                }
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new("navigator_zoom_slider"),
                        slider.rect,
                    );
                    data.insert_temp(
                        egui::Id::new("navigator_zoom_number"),
                        number.rect,
                    );
                });
                for (icon, command, label) in [
                    (Icon::Minus, Command::ZoomOut, "내비게이터 축소"),
                    (Icon::Plus, Command::ZoomIn, "내비게이터 확대"),
                    (Icon::ActualSize, Command::ActualSize, "100% 표시"),
                    (Icon::Fit, Command::FitCanvas, "전체 그림에 맞추기"),
                ] {
                    let selected = command == Command::ActualSize
                        && (self.documents.active_session.view.zoom - 1.).abs()
                            < 0.0001;
                    let action =
                        widgets::flat_icon(ui, icon, selected, label, 20.);
                    self.own_navigator_control(&action);
                    if action.clicked() {
                        self.execute_command(command, ui.ctx());
                    }
                }
                if auto_button {
                    let action = widgets::flat_icon(ui,Icon::Maximize,
                        self.documents.active_session.view.auto_fit,
                        "피팅 · 창 크기 따라 맞추기",20.);
                    self.own_navigator_control(&action);
                    if action.clicked() {self.execute_command(Command::FitToNavigator,ui.ctx());}
                    action.on_hover_text("피팅 · 창 크기와 팔레트 너비를 따라 전체 그림 맞추기 · 수동 확대/이동 시 해제");
                }
            });
            ui.horizontal(|ui| {
                let side = if ui.available_width() < 180. { 18. } else { 20. };
                let mut degrees =
                    self.documents.active_session.view.angle_degrees();
                let angle = ui.add_sized(
                    [44., 20.],
                    egui::DragValue::new(&mut degrees)
                        .range(-180. ..=180.)
                        .suffix("°")
                        .speed(0.5)
                        .max_decimals(1),
                );
                angle.widget_info(|| {
                    let mut info = egui::WidgetInfo::drag_value(
                        ui.is_enabled(),
                        f64::from(degrees),
                    );
                    info.label = Some("표시 회전각 (도)".into());
                    info
                });
                if angle.changed() {
                    self.documents.active_session.view.angle =
                        degrees.to_radians();
                }
                self.own_navigator_control(&angle);
                angle.on_hover_text("표시 회전각 · 두 번 눌러 직접 입력");
                for (icon, command, label) in [
                    (Icon::Undo, Command::RotateLeft, "왼쪽으로 회전"),
                    (Icon::Redo, Command::RotateRight, "오른쪽으로 회전"),
                    (Icon::Rotate, Command::ResetRotation, "표시 회전 초기화"),
                    (
                        Icon::FlipHorizontal,
                        Command::FlipHorizontal,
                        "표시 좌우 반전",
                    ),
                    (
                        Icon::FlipVertical,
                        Command::FlipVertical,
                        "표시 상하 반전",
                    ),
                ] {
                    let view = &self.documents.active_session.view;
                    let selected = match command {
                        Command::FlipHorizontal => view.flip_horizontal,
                        Command::FlipVertical => view.flip_vertical,
                        _ => false,
                    };
                    let action =
                        widgets::flat_icon(ui, icon, selected, label, side);
                    self.own_navigator_control(&action);
                    if action.clicked() {
                        self.execute_command(command, ui.ctx());
                    }
                }
            });
        });
    }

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
        let footer = if self.display.navigator_controls { 48. } else { 0. };
        let size = egui::vec2(ui.available_width(), (height - footer).max(12.));
        let texture = self
            .local_canvas_texture()
            .or(self.transform_canvas_texture())
            .or(self.render_cache.texture.as_ref())
            .cloned();
        let enabled = texture.is_some() && self.navigator_input_enabled(ui);
        let menu_id = ui.make_persistent_id("navigator_settings_popup");
        let menu_open = egui::Popup::is_id_open(ui.ctx(), menu_id);
        self.navigator.owns_pointer |= menu_open;
        ui.vertical_centered(|ui| {
            let (rect, response) =
                ui.allocate_exact_size(size, egui::Sense::click_and_drag());
            let scale = (rect.width() / document_size.x)
                .min(rect.height() / document_size.y);
            let image = egui::Rect::from_center_size(
                rect.center(),
                document_size * scale,
            );
            let side = rect.height().min(20.);
            let menu_rect = egui::Rect::from_min_size(
                rect.right_top() - egui::vec2(side, 0.), egui::vec2(side,side),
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
                if !enabled || menu_open || escape || interrupted {
                    if let Some(drag) = view.navigator_drag.take() {
                        self.navigator.owns_pointer = true;
                        if escape {
                            view.pan = drag.start_pan;
                            view.auto_fit = drag.start_auto_fit;
                        }
                        ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                    }
                } else if let Some(position) = position {
                    let point = (position - image.min) / scale;
                    if pressed && (response.is_pointer_button_down_on()
                        || response.clicked_by(egui::PointerButton::Primary))
                        && image.contains(position)
                        && !menu_rect.contains(position)
                    {
                        let center = view.document(canvas.center(), canvas, document_size);
                        let grab = if canvas.contains(view.screen(point, canvas, document_size)) {
                            center - point
                        } else {
                            egui::Vec2::ZERO
                        };
                        view.navigator_drag = Some(Drag {
                            start_pan: view.pan, start_auto_fit:view.auto_fit, grab,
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
                if let Some((_, points)) = self.navigator.shown.filter(|_| self.display.navigator_frame) {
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
            self.navigator_menu_button(ui, menu_rect, menu_id);
            if enabled {
                let cursor = if self.documents.active_session.view.navigator_drag.is_some() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                };
                response.on_hover_cursor(cursor)
                    .on_hover_text("표시 영역을 끌어 이동 · 바깥을 눌러 중심 이동 · Esc로 이동 취소 · ⋯ 표시 설정");
            }
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new("navigator_preview"), rect);
                data.insert_temp(egui::Id::new("navigator_image"), image);
            });
        });
    }

    fn navigator_menu_button(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        id: egui::Id,
    ) {
        use crate::{shortcuts::Command, widgets::Icon};
        let enabled = self.navigator_input_enabled(ui);
        // An overlay child must not advance the host palette's cursor.
        let mut overlay =
            ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
            ));
        if !enabled {
            overlay.disable();
        }
        overlay.spacing_mut().button_padding = egui::vec2(1., 1.);
        overlay.spacing_mut().interact_size.y = rect.height();
        let response = overlay.add_sized(
            rect.size(),
            egui::Button::new(egui::RichText::new(Icon::More.glyph()).font(
                egui::FontId::new(
                    (rect.height() - 6.).max(6.),
                    egui::FontFamily::Name("icons".into()),
                ),
            ))
            .min_size(egui::Vec2::ZERO),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                enabled,
                "내비게이터 표시 설정",
            )
        });
        self.own_navigator_control(&response);
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("navigator_menu_button"),
                response.rect,
            )
        });
        let response = response.on_hover_text("내비게이터 표시 설정");
        let popup = egui::Popup::menu(&response)
            .id(id)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                for (value, label) in [
                    (&mut self.display.navigator_frame, "캔버스 표시 테두리"),
                    (&mut self.display.navigator_controls, "하단 조작 바 표시"),
                ] {
                    let response = ui.checkbox(value, label);
                    if response.changed() {
                        ui.ctx().request_repaint();
                    }
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new(("navigator_option", label)),
                            response.rect,
                        )
                    });
                }
                ui.separator();
                for command in [
                    Command::ZoomOut,
                    Command::ZoomIn,
                    Command::ActualSize,
                    Command::DoubleSize,
                    Command::FitCanvas,
                ] {
                    self.command_menu_item(ui, command);
                }
                self.command_toggle(
                    ui,
                    Command::FitToNavigator,
                    self.documents.active_session.view.auto_fit,
                );
                ui.menu_button("회전 / 반전", |ui| {
                    for command in [
                        Command::RotateLeft,
                        Command::RotateRight,
                        Command::ResetRotation,
                    ] {
                        self.command_menu_item(ui, command);
                    }
                    ui.separator();
                    self.command_toggle(
                        ui,
                        Command::FlipHorizontal,
                        self.documents.active_session.view.flip_horizontal,
                    );
                    self.command_toggle(
                        ui,
                        Command::FlipVertical,
                        self.documents.active_session.view.flip_vertical,
                    );
                });
                self.command_menu_item(ui, Command::ResetDisplay);
            });
        self.navigator.owns_pointer |= popup.is_some();
    }
}
