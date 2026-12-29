//! Navigate a north-up preview without editing artwork or copying its pixels.
use crate::{app::Parfait, shortcuts::Command, widgets};
use eframe::egui;

mod overview;
mod rotation;
pub(crate) use rotation::{angle_input, rotation_slider};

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

pub(crate) fn zoom_slider(
    ui: &mut egui::Ui,
    percent: &mut f32,
) -> egui::Response {
    let slider = ui.add(
        egui::Slider::new(percent, crate::canvas::View::percent_range())
            .logarithmic(true)
            .trailing_fill(!crate::theme::classic_defaults(ui))
            .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: 0.25 })
            .show_value(false),
    );
    slider.widget_info(|| {
        egui::WidgetInfo::slider(
            ui.is_enabled(),
            f64::from(*percent),
            "확대율 (%)",
        )
    });
    slider.on_hover_text("확대율 · Zoom")
}

pub(crate) fn zoom_number(
    ui: &mut egui::Ui,
    field: &widgets::NumericField,
    percent: &mut f32,
) -> egui::Response {
    let number = field.add(
        ui,
        egui::DragValue::new(percent)
            .range(crate::canvas::View::percent_range())
            .suffix("%")
            .speed(1.)
            .max_decimals(1),
    );
    number.widget_info(|| {
        let mut info =
            egui::WidgetInfo::drag_value(ui.is_enabled(), f64::from(*percent));
        info.label = Some("확대율 (%)".into());
        info
    });
    number.on_hover_text("확대율 · Zoom · 클릭하여 직접 입력")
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

    pub(crate) fn view_button(
        &mut self,
        ui: &mut egui::Ui,
        command: Command,
        side: f32,
        navigator: bool,
    ) {
        let icon = crate::settings::command_icon(command)
            .expect("view control has an icon");
        let response = widgets::flat_icon(
            ui,
            icon,
            self.command_selected(command),
            self.keymap.tooltip(command),
            side,
        );
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new(("view_button", navigator, command)),
                response.rect,
            )
        });
        if navigator {
            self.own_navigator_control(&response);
        }
        if command == Command::ResetRotation {
            self.rotation_presets(&response);
        } else if command == Command::ActualSize
            && response
                .clone()
                .on_hover_text(
                    "우클릭으로 배율 선택 · Right-click for zoom presets",
                )
                .context_menu(|ui| {
                    ui.strong("배율 단계");
                    ui.separator();
                    self.zoom_choices(ui);
                })
                .is_some()
        {
            self.navigator.owns_pointer = true;
        }
        if response.clicked() {
            self.execute_command(command, ui.ctx());
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(crate) fn navigator_ui(&mut self, ui: &mut egui::Ui, height: f32) {
        // Keep this frame's geometry stable when the popup changes its layout.
        if !self.display.navigator_controls {
            self.navigator_preview_ui(ui, height);
            return;
        }
        let width = ui.available_width();
        let auto_button = width >= 180.;
        // Four 20 pt zoom actions and five 16 pt rotation actions both
        // require 80 pt in a narrow dock. Reserve six two-point gaps.
        let side = if auto_button { 20. } else { 16. };
        let remaining = width - 5. * side - 12.;
        let gap = 4.;
        ui.spacing_mut().item_spacing.y = gap;
        let field = widgets::NumericField::fit(
            ui,
            "8888.8%",
            48.,
            egui::vec2(remaining - 34., (height - 12.) * 0.5 - gap),
        );
        let rail = (remaining - field.size.x - 2.).max(10.);
        self.navigator_preview_ui(ui, height - 2. * (field.size.y + gap));
        let enabled =
            self.navigator_input_enabled(ui) && !self.navigator.owns_pointer;
        ui.add_enabled_ui(enabled, |ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            ui.spacing_mut().interact_size.y = field.size.y;
            field.fit_slider(ui);
            ui.horizontal(|ui| {
                ui.spacing_mut().slider_width = rail;
                let mut percent =
                    self.documents.active_session.view.zoom * 100.;
                let slider = zoom_slider(ui, &mut percent);
                let number = zoom_number(ui, &field, &mut percent);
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
                for command in [
                    Command::ZoomOut,
                    Command::ZoomIn,
                    Command::ActualSize,
                    Command::FitCanvas,
                ] {
                    self.view_button(ui, command, 20., true);
                }
                if auto_button {
                    self.view_button(ui, Command::FitToNavigator, 20., true);
                }
            });
            ui.horizontal(|ui| {
                self.navigator_rotation(ui, rail, &field);
                for command in [
                    Command::RotateLeft,
                    Command::RotateRight,
                    Command::ResetRotation,
                    Command::FlipHorizontal,
                    Command::FlipVertical,
                ] {
                    self.view_button(ui, command, side, true);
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
        let size = egui::vec2(ui.available_width(), height.max(12.));
        let texture = self
            .local_canvas_texture()
            .or(self.transform_canvas_texture())
            .or(self.render_cache.texture.as_ref())
            .cloned();
        let enabled = texture.is_some() && self.navigator_input_enabled(ui);
        let menu_id = ui.make_persistent_id("navigator_settings_popup");
        let scale_menu = menu_id.with("scale");
        let menu_open = egui::Popup::is_id_open(ui.ctx(), menu_id)
            || egui::Popup::is_id_open(ui.ctx(), scale_menu);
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
                // Pointer position may already be past release, especially for
                // a pen flick batched into one frame. Keep the grab offset at
                // the down event and stop at the actual up position.
                let (press, position, down, escape, interrupted) = ui.input(|i| {
                    let primary = |state| i.events.iter().rev().find_map(|event| match event {
                        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, .. }
                            if *pressed == state => Some(*pos),
                        _ => None,
                    });
                    let down = i.pointer.primary_down();
                    let release = if down { None } else { primary(false) };
                    (
                        primary(true),
                        release.or(i.pointer.interact_pos()),
                        down,
                        i.key_pressed(egui::Key::Escape),
                        i.events.iter().any(|e| matches!(e,
                            egui::Event::WindowFocused(false)
                        ) || (release.is_none() && matches!(e, egui::Event::PointerGone))),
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
                    let transform = ui.ctx().layer_transform_from_global(ui.layer_id());
                    let local = |p| transform.map_or(p, |t| t * p);
                    if let Some(origin) = press
                        && ui.ctx().layer_id_at(origin).is_none_or(|layer| layer == ui.layer_id())
                        && response.interact_rect.contains(local(origin))
                        && image.contains(local(origin))
                        && !menu_rect.contains(local(origin))
                    {
                        let point = (local(origin) - image.min) / scale;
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
                        let point = (local(position) - image.min) / scale;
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
            painter.rect_filled(rect, 0., crate::theme::tone(ui, 42, ui.visuals().extreme_bg_color));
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
                    overview::locator(ui, &painter, image, points);
                }
                self.overview_scale(ui, rect, image, menu_rect, scale_menu);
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
                let view = &self.documents.active_session.view;
                if view.navigator_drag.is_some() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                } else if let Some(pos) = response.hover_pos()
                    && image.contains(pos) && !menu_rect.contains(pos)
                    && let Some(canvas) = self.image_edit.canvas_rect {
                    let point = (pos - image.min) / scale;
                    let cursor = if canvas.contains(view.screen(point, canvas, document_size)) {
                        egui::CursorIcon::Grab
                    } else {
                        egui::CursorIcon::Crosshair
                    };
                    response.on_hover_cursor(cursor)
                        .on_hover_text("영역을 끌어 이동 · 바깥을 눌러 중심 이동 · Esc로 취소\nDrag to pan · Click outside the frame to recenter");
                }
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
        use crate::widgets::Icon;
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
        let response =
            response.on_hover_text("내비게이터 표시 설정 · Navigator options");
        let popup = egui::Popup::menu(&response)
            .id(id)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                for (value, label, hint) in [
                    (
                        &mut self.display.navigator_frame,
                        "캔버스 표시 테두리",
                        "현재 보이는 영역 표시 · Show viewport",
                    ),
                    (
                        &mut self.display.navigator_controls,
                        "하단 조작 바 표시",
                        "배율과 회전 조작 · Zoom and rotation controls",
                    ),
                ] {
                    let response =
                        ui.checkbox(value, label).on_hover_text(hint);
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
                self.view_controls_menu(ui);
            });
        self.navigator.owns_pointer |= popup.is_some();
    }

    fn zoom_choices(&mut self, ui: &mut egui::Ui) {
        let enabled = self.navigator_input_enabled(ui)
            && self.command_disabled_reason(Command::ActualSize).is_none();
        let current = self.documents.active_session.view.zoom * 100.;
        let height = (ui.ctx().content_rect().height() - 110.).clamp(60., 320.);
        // Use the user's actual list to size the buttons. Even at 24 pt
        // the sixteen default stops fit on a desktop without scrolling.
        let font = egui::TextStyle::Button.resolve(ui.style());
        let labels: Vec<_> = self
            .display
            .zoom_levels
            .percentages()
            .map(|value| (value, format!("{value}%")))
            .collect();
        let cell = labels
            .iter()
            .map(|(_, label)| {
                ui.painter()
                    .layout_no_wrap(
                        label.clone(),
                        font.clone(),
                        ui.visuals().text_color(),
                    )
                    .size()
                    .x
                    + ui.spacing().button_padding.x * 2.
                    + 4.
            })
            .fold(74_f32, f32::max);
        let width = (ui.ctx().content_rect().width() - 32.).clamp(60., 300.);
        let columns =
            ((width + 2.) / (cell + 2.)).floor().clamp(1., 3.) as usize;
        let cell = cell.min(width);
        let size = egui::vec2(
            cell,
            (ui.text_style_height(&egui::TextStyle::Button) + 7.).max(24.),
        );
        let overflow =
            (size.y + 2.) * labels.len().div_ceil(columns) as f32 - 2. > height;
        ui.spacing_mut().item_spacing = egui::vec2(2., 2.);
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        let rail =
            if overflow { ui.spacing().scroll.allocated_width() } else { 0. };
        ui.set_width((cell + 2.) * columns as f32 - 2. + rail);
        egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(36.)
            .show(ui, |ui| {
                egui::Grid::new("scale_grid").spacing(egui::vec2(2., 2.)).show(
                    ui,
                    |ui| {
                        for (i, (percent, label)) in
                            labels.into_iter().enumerate()
                        {
                            let selected = (current - percent).abs() < 0.005;
                            let choice = ui.add_enabled(
                                enabled,
                                egui::Button::selectable(selected, label)
                                    .min_size(size),
                            );
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new((
                                        "scale_choice",
                                        percent.to_bits(),
                                    )),
                                    choice.rect,
                                )
                            });
                            if choice.clicked() {
                                self.documents
                                    .active_session
                                    .view
                                    .request_zoom(
                                        crate::canvas::ViewZoom::Scale(
                                            percent / 100.,
                                        ),
                                    );
                                ui.ctx()
                                    .request_repaint_of(egui::ViewportId::ROOT);
                                ui.close();
                            }
                            if (i + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    },
                );
            });
    }

    pub(crate) fn view_controls_menu(&mut self, ui: &mut egui::Ui) {
        use crate::shortcuts::Command;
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
        ui.menu_button("배율 단계", |ui| self.zoom_choices(ui))
            .response
            .on_hover_text("표시 설정의 배율 단계 · Zoom presets");
        ui.menu_button("회전 / 반전", |ui| {
            for command in [
                Command::RotateLeft,
                Command::RotateRight,
                Command::ResetRotation,
                Command::View90,
                Command::View180,
                Command::View270,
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
    }
}
