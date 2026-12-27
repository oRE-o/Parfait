use crate::app::Parfait;
use crate::settings::Gesture as Modifier;
use crate::tools::eyedropper::Pick;
use eframe::egui::{
    self, Color32, Event, Key, PointerButton, Pos2, Rect, Vec2,
};
use parfait_core::{PixelRect, Point, Stroke};

#[cfg(test)]
mod polyline_tests;
mod scrollbars;
#[cfg(test)]
mod selection_brush_tests;

#[derive(Clone, Copy)]
enum Gesture {
    Pan,
    Rotate,
    Zoom,
    LayerPick,
    Sample(Pick),
}
pub struct View {
    pub zoom: f32,
    pub angle: f32,
    pub pan: Vec2,
    pub flip_horizontal: bool,
    pub(crate) hide_selection_edges: bool,
    pub flip_vertical: bool,
    pub(crate) auto_fit: bool,
    requested_zoom: Option<ViewZoom>,
    zoom_steps: i32,
    initialized: bool,
    gesture: Option<Gesture>,
    pub(crate) navigator_drag: Option<crate::navigator::Drag>,
    last: Pos2,
}
impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.,
            angle: 0.,
            pan: Vec2::ZERO,
            flip_horizontal: false,
            hide_selection_edges: false,
            flip_vertical: false,
            auto_fit: false,
            requested_zoom: None,
            zoom_steps: 0,
            initialized: false,
            gesture: None,
            navigator_drag: None,
            last: Pos2::ZERO,
        }
    }
}

pub enum ViewZoom {
    Fit,
    Scale(f32),
}

impl View {
    pub(crate) const MIN_ZOOM: f32 = 0.0078;
    pub(crate) const MAX_ZOOM: f32 = 32.;
    pub(crate) fn percent_range() -> std::ops::RangeInclusive<f32> {
        Self::MIN_ZOOM * 100. ..=Self::MAX_ZOOM * 100.
    }
    pub(crate) fn set_auto_fit(&mut self, enabled: bool) {
        self.auto_fit = enabled;
        self.requested_zoom = enabled.then_some(ViewZoom::Fit);
        self.zoom_steps = 0;
        self.cancel_gesture();
    }
    fn stop_auto_fit(&mut self) {
        if self.auto_fit {
            self.auto_fit = false;
            self.requested_zoom = None;
            self.zoom_steps = 0;
        }
    }
    pub(crate) fn pan_by(&mut self, delta: Vec2) {
        if delta.is_finite() && delta != Vec2::ZERO {
            self.stop_auto_fit();
            self.pan += delta;
        }
    }
    /// Display an equivalent signed angle without clamping accumulated turns.
    pub(crate) fn angle_degrees(&self) -> f32 {
        let degrees = self.angle.to_degrees() % 360.;
        if degrees > 180. {
            degrees - 360.
        } else if degrees < -180. {
            degrees + 360.
        } else {
            degrees
        }
    }

    /// Pan is a screen-space offset. Turn it with the canvas so the point
    /// under the center of the viewport stays put, including reflected views.
    pub(crate) fn rotate_to(&mut self, radians: f32) {
        if radians.is_finite() && radians != self.angle {
            if self.angle.is_finite() {
                self.pan = rotate(self.pan, radians - self.angle);
            }
            self.angle = radians;
        }
    }

    pub(crate) fn cancel_gesture(&mut self) {
        self.gesture = None;
        self.navigator_drag = None;
    }
    pub(crate) fn canvas_gesture_active(&self) -> bool {
        self.gesture.is_some()
    }
    pub(crate) fn center_on(&mut self, point: Vec2, size: Vec2) {
        if point.is_finite()
            && size.is_finite()
            && size.min_elem() > 0.
            && self.zoom.is_finite()
            && self.zoom > 0.
            && self.angle.is_finite()
        {
            self.stop_auto_fit();
            self.pan = -rotate(
                (point.clamp(Vec2::ZERO, size) - size / 2.)
                    * self.flip_sign()
                    * self.zoom,
                self.angle,
            );
        }
    }
    /// At a quarter turn the top ruler tracks document Y and the left
    /// ruler tracks X. Follow the dominant component on oblique views too.
    fn ruler_axes(&self, rect: Rect, size: Vec2) -> (Vec2, Vec2) {
        let start = self.document(rect.left_top(), rect, size);
        let (sin, cos) = self.angle.sin_cos();
        let signs = self.flip_sign();
        if sin.abs() > cos.abs() {
            (
                egui::vec2(start.y, start.x),
                egui::vec2(-signs.y, signs.x) * (sin / self.zoom),
            )
        } else {
            (start, signs * (cos / self.zoom))
        }
    }

    fn flip_sign(&self) -> Vec2 {
        egui::vec2(
            if self.flip_horizontal { -1. } else { 1. },
            if self.flip_vertical { -1. } else { 1. },
        )
    }

    pub(crate) fn screen(&self, p: Vec2, rect: Rect, size: Vec2) -> Pos2 {
        let p = (p - size / 2.) * self.flip_sign() * self.zoom;
        rect.center() + self.pan + rotate(p, self.angle)
    }
    pub(crate) fn document(&self, p: Pos2, rect: Rect, size: Vec2) -> Vec2 {
        rotate(p - rect.center() - self.pan, -self.angle) * self.flip_sign()
            / self.zoom
            + size / 2.
    }
    fn zoom_at(&mut self, factor: f32, anchor: Pos2, rect: Rect, _size: Vec2) {
        if factor.is_nan()
            || factor <= 0.
            || !anchor.is_finite()
            || !self.zoom.is_finite()
            || self.zoom <= 0.
        {
            return;
        }
        self.stop_auto_fit();
        let next = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        // Work relative to the canvas center. Subtracting two absolute screen
        // positions loses the small pan needed at very low zoom. This scale
        // ratio also works with either reflection and any rotation.
        let offset = anchor - rect.center();
        self.pan = offset - (offset - self.pan) * (next / self.zoom);
        self.zoom = next;
    }

    pub fn request_zoom(&mut self, zoom: ViewZoom) {
        if let ViewZoom::Scale(scale) = zoom
            && (!scale.is_finite() || scale <= 0.)
        {
            return;
        }
        self.stop_auto_fit();
        self.requested_zoom = Some(zoom);
        self.zoom_steps = 0;
    }

    pub fn step_zoom(&mut self, step: i32) {
        if step != 0 {
            self.stop_auto_fit();
        }
        self.zoom_steps = self.zoom_steps.saturating_add(step);
    }

    fn update_zoom(
        &mut self,
        rect: Rect,
        size: Vec2,
        levels: &crate::zoom_levels::ZoomLevels,
    ) {
        let requested = self.requested_zoom.take();
        let initial_fit =
            !self.initialized && requested.is_none() && !self.auto_fit;
        let requested = requested.or_else(|| {
            (initial_fit || self.auto_fit).then_some(ViewZoom::Fit)
        });
        match requested {
            Some(ViewZoom::Fit) => {
                let (sin, cos) = self.angle.sin_cos();
                let extent = egui::vec2(
                    size.x * cos.abs() + size.y * sin.abs(),
                    size.x * sin.abs() + size.y * cos.abs(),
                );
                self.zoom = ((rect.width() - 80.) / extent.x)
                    .min((rect.height() - 80.) / extent.y)
                    .clamp(
                        Self::MIN_ZOOM,
                        if initial_fit { 1. } else { Self::MAX_ZOOM },
                    );
                self.pan = Vec2::ZERO;
            }
            Some(ViewZoom::Scale(scale)) if scale.is_finite() && scale > 0. => {
                self.zoom_at(scale / self.zoom, rect.center(), rect, size);
            }
            _ => {}
        }
        let steps = std::mem::take(&mut self.zoom_steps);
        if steps != 0
            && let Some(target) = levels.step(self.zoom, steps)
        {
            self.zoom_at(target / self.zoom, rect.center(), rect, size);
        }
        self.initialized = true;
    }
}
fn rotate(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    egui::vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}
impl Parfait {
    pub fn canvas(&mut self, ui: &mut egui::Ui) {
        let key = self.documents.active_session.key;
        self.render_cache.ensure_session(key);
        if self
            .tools
            .drag
            .as_ref()
            .is_some_and(|d| d.kind == crate::tools::ToolKind::PolylineSelect)
            && !self.has_polyline_selection()
        {
            self.cancel_polyline_selection();
        }
        if self
            .documents
            .active_session
            .editing
            .stroke_owner
            .is_some_and(|owner| owner != key)
        {
            self.documents.active_session.editing.stroke = None;
            self.documents.active_session.editing.stroke_owner = None;
        }
        ui.push_id(("document_canvas", key), |ui| self.canvas_contents(ui));
    }

    fn canvas_contents(&mut self, ui: &mut egui::Ui) {
        let display = self.canvas_display();
        let (id, area) = ui.allocate_space(ui.available_size());
        let mut outer = area;
        let bars = display.scrollbars && area.size().min_elem() >= 100.;
        if bars {
            outer.max -= Vec2::splat(scrollbars::THICKNESS);
        }
        let response = ui.interact(outer, id, egui::Sense::click_and_drag());
        let inset = if display.rulers { 18. } else { 0. };
        let rect =
            Rect::from_min_max(outer.min + Vec2::splat(inset), outer.max);
        self.image_edit.canvas_rect = Some(rect);
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(egui::Id::new("canvas_rect"), rect)
        });
        let size = egui::vec2(
            self.documents.active_session.document.width as f32,
            self.documents.active_session.document.height as f32,
        );
        self.documents.active_session.view.update_zoom(
            rect,
            size,
            &self.display.zoom_levels,
        );
        let ctx = ui.ctx().clone();
        // A palette or command bar drag may end over the canvas. Keep
        // ownership through release without cancelling a suspended draft.
        let scrolling = bars && self.canvas_scrollbars(ui, area, rect, size);
        let outside_drag = scrolling
            || self.navigator.owns_pointer
            || self.settings.bar_owns_pointer();
        let events = if outside_drag {
            Vec::new()
        } else {
            ctx.input(|i| i.events.clone())
        };
        let modifiers = ctx.input(|i| i.modifiers);
        let space = ctx.input(|i| i.key_down(Key::Space))
            && (if modifiers.shift {
                self.gesture_enabled(Modifier::Rotate)
            } else if modifiers.command || modifiers.ctrl {
                self.gesture_enabled(Modifier::Zoom)
            } else {
                self.gesture_enabled(Modifier::Pan)
            })
            || self.navigation_tool == 1;
        let launcher_owns = self.selection_launcher_ui(ui, rect, size, &events);
        let picker_return = crate::file_dialog::input_blocked(&ctx);
        if picker_return {
            self.tabs.input_barrier = true;
            self.documents.active_session.view.cancel_gesture();
            self.pressure = 1.;
        }
        let blocked = launcher_owns
            || picker_return
            || self.dialog_open()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || self.documents.active_session.layer_ui.list.owns_pointer();
        let cancel_pick = blocked
            || outside_drag
            || space
            || ctx.input(|i| i.key_pressed(Key::Escape) || !i.focused);
        if let Some(Gesture::Sample(pick)) =
            self.documents.active_session.view.gesture
            && (cancel_pick || !pick.valid(self))
        {
            self.documents.active_session.view.gesture = None;
        }
        // Space takes ownership until pointer-up; painting never resumes mid-gesture.
        if blocked || ctx.input(|i| i.key_pressed(Key::Escape) || !i.focused) {
            self.tools.drag = None;
        }
        let interrupted = (space || blocked) && self.finish_stroke();
        if interrupted
            && space
            && !blocked
            && ctx.input(|i| i.pointer.primary_down())
        {
            self.documents.active_session.view.gesture = Some(Gesture::Pan);
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                self.documents.active_session.view.last = pos;
            }
        }
        if !blocked
            && self.documents.active_session.editing.stroke.is_some()
            && ctx.input(|input| input.key_pressed(Key::Escape))
        {
            self.cancel_edit();
            self.documents.active_session.view.gesture = None;
        }
        if !blocked
            && !outside_drag
            && self.documents.active_session.editing.stroke.is_none()
            && response.hovered()
        {
            // Ctrl/Cmd-wheel and pinch arrive through zoom_delta, not scroll_delta.
            let factor = ctx.input(|i| {
                (i.smooth_scroll_delta.y * 0.003).exp() * i.zoom_delta()
            });
            if factor != 1.
                && let Some(pos) = ctx.input(|i| i.pointer.hover_pos())
            {
                self.documents
                    .active_session
                    .view
                    .zoom_at(factor, pos, rect, size);
            }
        }
        self.poll_composite(&ctx);
        let overlay_before = self
            .render_cache
            .selection_overlay
            .baseline(&self.documents.active_session.document);
        let mut selection_damage: Option<PixelRect> = None;
        // Changes made outside this input batch (undo, layer edits, open) invalidate all pixels.
        let full_refresh = self.render_cache.rendered
            != self.documents.active_session.document.revision
            || self.render_cache.texture.is_none();
        let mut damage: Option<PixelRect> = None;
        let snapping = if display.grid.snap_enabled()
            && !blocked
            && !space
            && !outside_drag
        {
            display.grid.snapping(
                self.active_tool(),
                self.documents.active_session.view.zoom,
                rect,
                size,
            )
        } else {
            None
        };
        let snap = |p: Vec2, mods: egui::Modifiers| {
            snapping.and_then(|grid| grid.target(p, mods)).unwrap_or(p)
        };
        let mut stroke_started = false;
        for event in events {
            if self.tabs.input_barrier {
                if matches!(
                    event,
                    Event::PointerButton { pressed: true, .. }
                        | Event::Touch { phase: egui::TouchPhase::Start, .. }
                ) {
                    self.tabs.input_barrier = false;
                } else {
                    continue;
                }
            }
            match event {
                Event::Touch { phase: egui::TouchPhase::Cancel, .. }
                | Event::PointerGone
                | Event::WindowFocused(false) => {
                    self.tools.drag = None;
                    self.finish_stroke();
                    self.documents.active_session.view.gesture = None;
                    self.pressure = 1.;
                }
                Event::Touch { force: Some(force), .. } => {
                    if force.is_finite() {
                        self.pressure = force.clamp(0., 1.);
                        self.pressure_seen = true;
                    }
                }
                Event::PointerButton { pos, button, pressed, modifiers } => {
                    if pressed
                        && rect.contains(pos)
                        && response.hovered()
                        && !blocked
                    {
                        if (button == PointerButton::Middle
                            && self.gesture_enabled(Modifier::Middle))
                            || (button == PointerButton::Primary && space)
                        {
                            self.documents.active_session.view.gesture =
                                Some(if button == PointerButton::Middle {
                                    Gesture::Pan
                                } else if modifiers.shift
                                    && self.gesture_enabled(Modifier::Rotate)
                                {
                                    Gesture::Rotate
                                } else if (modifiers.command || modifiers.ctrl)
                                    && self.gesture_enabled(Modifier::Zoom)
                                {
                                    Gesture::Zoom
                                } else {
                                    Gesture::Pan
                                });
                            self.documents.active_session.view.last = pos;
                        } else if button == PointerButton::Primary
                            && matches!(self.navigation_tool, 3..=5)
                        {
                            let mode = self.navigation_tool;
                            let view = &mut self.documents.active_session.view;
                            view.last = pos;
                            if mode == 3 {
                                view.gesture = Some(Gesture::Rotate);
                            } else {
                                view.stop_auto_fit();
                                if let Some(target) =
                                    self.display.zoom_levels.step(
                                        view.zoom,
                                        if mode == 4 { 1 } else { -1 },
                                    )
                                {
                                    view.zoom_at(
                                        target / view.zoom,
                                        pos,
                                        rect,
                                        size,
                                    );
                                }
                                if self.tools.zoom_drag {
                                    view.gesture = Some(Gesture::Zoom);
                                }
                            }
                        } else if button == PointerButton::Primary {
                            let p = self
                                .documents
                                .active_session
                                .view
                                .document(pos, rect, size);
                            let layer_pick = self
                                .gesture_enabled(Modifier::Layer)
                                && (modifiers.command || modifiers.ctrl)
                                && modifiers.shift
                                && !modifiers.alt;
                            let inside = p.x >= 0.
                                && p.y >= 0.
                                && p.x < size.x
                                && p.y < size.y;
                            // Marquee drags may start on the surrounding board.
                            // Painting and layer picking still require artwork.
                            let geometric = self.active_tool().is_some_and(
                                crate::tools::ToolKind::is_geometric_selection,
                            );
                            if inside || (geometric && !layer_pick) {
                                if layer_pick {
                                    self.cancel_polyline_selection();
                                    self.documents
                                        .active_session
                                        .view
                                        .gesture = Some(Gesture::LayerPick);
                                    self.documents.active_session.view.last =
                                        pos;
                                    if let Some(layer) = self
                                        .documents
                                        .active_session
                                        .document
                                        .layer_at(p.x as u32, p.y as u32)
                                    {
                                        self.select_layer(layer);
                                    }
                                } else if let Some(pick) =
                                    Pick::start(self, modifiers)
                                {
                                    if !cancel_pick {
                                        let view = &mut self
                                            .documents
                                            .active_session
                                            .view;
                                        view.gesture =
                                            Some(Gesture::Sample(pick));
                                        view.last = pos;
                                    }
                                } else if self.active_tool()
                                    == Some(
                                        crate::tools::ToolKind::PolylineSelect,
                                    )
                                {
                                    self.polyline_selection_click(
                                        snap(p, modifiers),
                                        modifiers,
                                        ui.ctx(),
                                    );
                                } else if self.active_tool().is_some_and(
                                    crate::tools::ToolKind::is_selection_brush,
                                ) {
                                    stroke_started = self
                                        .begin_selection_stroke(
                                            Point {
                                                x: p.x,
                                                y: p.y,
                                                pressure: self
                                                    .calibration
                                                    .map(self.pressure),
                                            },
                                            modifiers,
                                        );
                                } else if self.tool_pointer_down(
                                    snap(p, modifiers),
                                    modifiers,
                                ) {
                                    // The sub tool owns this gesture through pointer-up.
                                } else if self.navigation_tool == 0
                                    && !self
                                        .documents
                                        .active_session
                                        .document
                                        .layers[self
                                        .documents
                                        .active_session
                                        .document
                                        .active]
                                        .locked
                                    && self
                                        .documents
                                        .active_session
                                        .document
                                        .layers[self
                                        .documents
                                        .active_session
                                        .document
                                        .active]
                                        .visible
                                {
                                    stroke_started =
                                        self.begin_canvas_stroke(Point {
                                            x: p.x,
                                            y: p.y,
                                            pressure: self
                                                .calibration
                                                .map(self.pressure),
                                        });
                                }
                            }
                        }
                    }
                    if !pressed
                        && (button == PointerButton::Primary
                            || button == PointerButton::Middle)
                    {
                        let p = self
                            .documents
                            .active_session
                            .view
                            .document(pos, rect, size);
                        if let Some(Gesture::Sample(pick)) =
                            self.documents.active_session.view.gesture
                        {
                            if button == PointerButton::Primary
                                && !cancel_pick
                                && rect.contains(pos)
                                && pick.valid(self)
                                && let Some(color) = pick.color(self, p)
                            {
                                self.set_sampled_ink(color);
                            }
                        } else if !blocked {
                            self.tool_pointer_up(
                                snap(p, modifiers),
                                modifiers.shift,
                                ui.ctx(),
                            );
                        } else {
                            self.tools.drag = None;
                        }
                        self.finish_stroke();
                        self.documents.active_session.view.gesture = None;
                        self.pressure = 1.;
                    }
                }
                Event::PointerMoved(pos) => {
                    if let Some(gesture) =
                        self.documents.active_session.view.gesture
                    {
                        let delta =
                            pos - self.documents.active_session.view.last;
                        match gesture {
                            Gesture::Pan => {
                                self.documents.active_session.view.pan_by(delta)
                            }
                            Gesture::Rotate => {
                                let view =
                                    &mut self.documents.active_session.view;
                                view.rotate_to(view.angle + delta.x * 0.008);
                            }
                            Gesture::Zoom => {
                                let view =
                                    &mut self.documents.active_session.view;
                                view.zoom_at(
                                    (delta.x * 0.01).exp(),
                                    view.last,
                                    rect,
                                    size,
                                )
                            }
                            Gesture::LayerPick | Gesture::Sample(_) => {}
                        }
                        self.documents.active_session.view.last = pos;
                    } else if !space && !blocked {
                        let p = self
                            .documents
                            .active_session
                            .view
                            .document(pos, rect, size);
                        // A polyline waits for the next click. Moving to a
                        // palette must not pull its preview across the canvas.
                        // Other tools still track drags beyond the viewport.
                        if !self.has_polyline_selection()
                            || (rect.contains(pos) && response.hovered())
                        {
                            self.tool_pointer_move(
                                snap(p, modifiers),
                                modifiers.shift,
                            );
                        }
                        let previous =
                            self.documents.active_session.document.revision;
                        let session = &mut *self.documents.active_session;
                        let p = session.view.document(pos, rect, size);
                        if let Some(stroke) = &mut session.editing.stroke {
                            stroke.extend(
                                &mut session.document,
                                Point {
                                    x: p.x,
                                    y: p.y,
                                    pressure: self
                                        .calibration
                                        .map(self.pressure),
                                },
                            );
                        }
                        if session
                            .editing
                            .stroke
                            .as_ref()
                            .is_some_and(Stroke::edits_selection)
                        {
                            self.retain_selection_render(previous);
                        }
                    }
                }
                _ => {}
            }
            if let Some(stroke) =
                &mut self.documents.active_session.editing.stroke
                && let Some(r) = stroke.take_damage()
            {
                if stroke.edits_selection() {
                    selection_damage =
                        Some(selection_damage.map_or(r, |old| old.union(r)));
                } else {
                    damage = Some(damage.map_or(r, |old| old.union(r)));
                }
            }
        }
        if !blocked
            && !space
            && (response.double_clicked() || response.triple_clicked())
            && self.has_polyline_selection()
        {
            self.finish_polyline_selection(&ctx);
        }
        if !ctx.input(|i| i.pointer.primary_down()) {
            if matches!(
                self.documents.active_session.view.gesture,
                Some(Gesture::Sample(_))
            ) {
                self.documents.active_session.view.gesture = None;
            }
            if !self.has_polyline_selection() {
                self.tools.drag = None;
            }
            self.finish_stroke();
        }
        let session = &mut *self.documents.active_session;
        if !stroke_started
            && !blocked
            && !space
            && let Some(stroke) = &mut session.editing.stroke
            && let Some(interval) = stroke.spray_interval()
        {
            stroke.spray(
                &mut session.document,
                ctx.input(|input| input.unstable_dt),
                self.calibration.map(self.pressure),
            );
            if let Some(region) = stroke.take_damage() {
                damage = Some(damage.map_or(region, |old| old.union(region)));
            }
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(
                interval,
            ));
        } else if stroke_started
            && let Some(interval) = self
                .documents
                .active_session
                .editing
                .stroke
                .as_ref()
                .and_then(Stroke::spray_interval)
        {
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(
                interval,
            ));
        }
        let overlay = self.mask_display_overlay();
        let overlay_changed = self.render_cache.rendered_overlay != overlay;
        if self.render_cache.rendered
            != self.documents.active_session.document.revision
            || self.render_cache.texture.is_none()
            || overlay_changed
        {
            let asynchronous = (full_refresh || overlay_changed)
                && damage.is_none()
                && !stroke_started
                && self.documents.active_session.editing.stroke.is_none()
                && u64::from(self.documents.active_session.document.width)
                    * u64::from(self.documents.active_session.document.height)
                    > 262144
                && (self.render_cache.composite_job.is_some()
                    || self.can_reserve_pixel_headroom(
                        u64::from(self.documents.active_session.document.width)
                            * u64::from(
                                self.documents.active_session.document.height,
                            )
                            * 8
                            + 1024 * 1024,
                    ));
            if !(asynchronous && self.request_composite(&ctx)) {
                let region = if let Some(r) =
                    damage.filter(|_| !full_refresh && !overlay_changed)
                {
                    r
                } else {
                    PixelRect {
                        x0: 0,
                        y0: 0,
                        x1: self.documents.active_session.document.width,
                        y1: self.documents.active_session.document.height,
                    }
                };
                let width = (region.x1 - region.x0) as usize;
                let height = (region.y1 - region.y0) as usize;
                let mut pixels = self
                    .documents
                    .active_session
                    .document
                    .composite_region(region);
                for (y, row) in pixels.chunks_exact_mut(width * 4).enumerate() {
                    for (x, p) in
                        row.as_chunks_mut::<4>().0.iter_mut().enumerate()
                    {
                        if p[3] == 255 {
                            continue;
                        }
                        let bg = if ((x + region.x0 as usize) / 16
                            + (y + region.y0 as usize) / 16)
                            .is_multiple_of(2)
                        {
                            235.
                        } else {
                            218.
                        };
                        let a = p[3] as f32 / 255.;
                        for c in &mut p[..3] {
                            *c = (*c as f32 * a + bg * (1. - a)).round() as u8;
                        }
                        p[3] = 255;
                    }
                }
                if let Some(overlay) = overlay {
                    let doc = &self.documents.active_session.document;
                    crate::mask_area::tint_layer_area(
                        &mut pixels,
                        doc,
                        doc.active,
                        region,
                        overlay.tint,
                    );
                }
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [width, height],
                    &pixels,
                );
                if let Some(tex) = &mut self.render_cache.texture {
                    if full_refresh || overlay_changed || damage.is_none() {
                        tex.set(image, egui::TextureOptions::LINEAR);
                    } else {
                        tex.set_partial(
                            [region.x0 as usize, region.y0 as usize],
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                    }
                } else {
                    self.render_cache.texture = Some(ctx.load_texture(
                        "drawing",
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                    // The navigator was drawn before this first synchronous
                    // image existed. Give it one frame without waiting for input.
                    ctx.request_repaint();
                }
                self.render_cache.rendered =
                    self.documents.active_session.document.revision;
                self.render_cache.rendered_overlay = overlay;
            }
        }
        if let Some(texture) = self
            .local_canvas_texture()
            .or(self.transform_canvas_texture())
            .or(self.render_cache.texture.as_ref())
        {
            let corners = [
                Vec2::ZERO,
                egui::vec2(size.x, 0.),
                size,
                egui::vec2(0., size.y),
            ]
            .map(|p| self.documents.active_session.view.screen(p, rect, size));
            let uvs = [
                egui::pos2(0., 0.),
                egui::pos2(1., 0.),
                egui::pos2(1., 1.),
                egui::pos2(0., 1.),
            ];
            let mut mesh = egui::Mesh::with_texture(texture.id());
            for i in 0..4 {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: corners[i],
                    uv: uvs[i],
                    color: Color32::WHITE,
                });
            }
            mesh.indices = vec![0, 1, 2, 0, 2, 3];
            // Keep color previews accurate while the editor blocks input.
            let painter = if self.image_edit.dialog.is_some()
                || self.settings.previewing_mask()
            {
                egui::Painter::new(ctx.clone(), ui.layer_id(), rect)
            } else {
                ui.painter().with_clip_rect(rect)
            };
            painter.add(egui::Shape::mesh(mesh));
            if self.image_edit.dialog.is_none() {
                self.paint_canvas_label(&painter, corners);
            }
        }
        self.paint_selection_overlay(
            ui,
            rect,
            overlay_before,
            selection_damage,
        );
        display.grid.paint(ui, &self.documents.active_session.view, rect, size);
        if display.pixel_grid {
            self.documents.active_session.view.paint_pixel_grid(ui, rect, size);
        }
        // Reevaluate even when only the modifier keys changed. Constraints
        // (Shift) can move the actual endpoint away from the intersection.
        let view = &self.documents.active_session.view;
        let pointer = snapping
            .filter(|_| {
                !cancel_pick && view.gesture.is_none() && response.hovered()
            })
            .and_then(|_| ctx.pointer_hover_pos())
            .filter(|pos| rect.contains(*pos))
            .map(|pos| view.document(pos, rect, size));
        if let Some(p) = pointer
            && self.tools.drag.is_some()
        {
            self.tool_pointer_move(snap(p, modifiers), modifiers.shift);
        }
        self.paint_tool_gesture(ui, rect, size);
        if display.grid.show_guides
            && let (Some(p), Some(snap)) = (pointer, snapping)
            && let Some(hit) = snap.target(p, modifiers)
            && self
                .tools
                .drag
                .as_ref()
                .is_none_or(|d| (d.end - hit).length_sq() < 1e-6)
        {
            snap.paint(ui, &self.documents.active_session.view, rect, hit);
        }
        if response.double_clicked() && !blocked && !outside_drag {
            if self.navigation_tool == 3 {
                self.documents.active_session.view.rotate_to(0.);
            }
            if self.navigation_tool == 6
                && self
                    .documents
                    .active_session
                    .document
                    .native_content(
                        self.documents.active_session.document.active,
                    )
                    .is_some()
            {
                self.execute_native_command(
                    crate::shortcuts::Command::EditNativeLayer,
                );
            }
        }
        self.repaint_changed_navigator(&ctx, rect, size);
        self.alignment_guides(ui, rect);
        self.render_cache.selection_boundary.paint(
            ui,
            self.image_edit
                .selection_preview(
                    self.documents.active_session.key,
                    self.documents.active_session.document.revision,
                )
                .unwrap_or(&self.documents.active_session.document),
            &self.documents.active_session.view,
            rect,
        );
        if display.rulers {
            let (start, slope) =
                self.documents.active_session.view.ruler_axes(rect, size);
            crate::rulers::paint(ui, outer, rect, start, slope);
        }
        let view = &self.documents.active_session.view;
        if let Some(Gesture::Sample(pick)) = view.gesture {
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            if rect.contains(view.last) {
                pick.paint(
                    self,
                    ui,
                    rect,
                    view.last,
                    view.document(view.last, rect, size),
                );
            }
        } else if response.hovered() {
            if space {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            } else if (modifiers.alt
                && self.gesture_enabled(Modifier::Pick)
                && self.navigation_tool == 0)
                || self.navigation_tool == 2
            {
                ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            } else if self.navigation_tool != 0
                && !self
                    .active_tool()
                    .is_some_and(crate::tools::ToolKind::is_selection_brush)
            {
                ctx.set_cursor_icon(if self.navigation_tool == 1 {
                    egui::CursorIcon::Grab
                } else {
                    egui::CursorIcon::Crosshair
                });
            } else if self.display.brush_cursor
                && let Some(pos) = ctx.input(|i| i.pointer.hover_pos())
            {
                ctx.set_cursor_icon(egui::CursorIcon::None);
                let brush_size = self.active_brush_size();
                let radius =
                    (brush_size * self.documents.active_session.view.zoom / 2.)
                        .max(2.);
                ui.painter().circle_stroke(
                    pos,
                    radius,
                    egui::Stroke::new(2., Color32::from_black_alpha(150)),
                );
                ui.painter().circle_stroke(
                    pos,
                    radius,
                    egui::Stroke::new(1., Color32::WHITE),
                );
            }
        }
        self.update_work_info(
            &ctx,
            rect,
            !blocked && !outside_drag && response.contains_pointer(),
        );
    }
}

impl View {
    fn grid_bounds(
        &self,
        rect: Rect,
        size: Vec2,
    ) -> Option<([i32; 2], [i32; 2])> {
        if self.zoom < 8. || !self.zoom.is_finite() {
            return None;
        }
        let corners = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ]
        .map(|point| self.document(point, rect, size));
        if corners.iter().any(|point| !point.is_finite()) {
            return None;
        }
        let min = corners
            .into_iter()
            .fold(Vec2::splat(f32::INFINITY), Vec2::min)
            .max(Vec2::ZERO);
        let max = corners
            .into_iter()
            .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max)
            .min(size);
        let horizontal = [min.x.ceil() as i32, max.x.floor() as i32];
        let vertical = [min.y.ceil() as i32, max.y.floor() as i32];
        let count = i64::from(horizontal[1]) - i64::from(horizontal[0])
            + 1
            + i64::from(vertical[1])
            - i64::from(vertical[0])
            + 1;
        (horizontal[0] <= horizontal[1]
            && vertical[0] <= vertical[1]
            && count <= 4096)
            .then_some((horizontal, vertical))
    }

    fn paint_pixel_grid(&self, ui: &egui::Ui, rect: Rect, size: Vec2) {
        let Some((horizontal, vertical)) = self.grid_bounds(rect, size) else {
            return;
        };
        let painter = ui.painter().with_clip_rect(rect);
        let stroke = egui::Stroke::new(1., Color32::from_black_alpha(55));
        for column in horizontal[0]..=horizontal[1] {
            painter.line_segment(
                [
                    self.screen(egui::vec2(column as f32, 0.), rect, size),
                    self.screen(egui::vec2(column as f32, size.y), rect, size),
                ],
                stroke,
            );
        }
        for row in vertical[0]..=vertical[1] {
            painter.line_segment(
                [
                    self.screen(egui::vec2(0., row as f32), rect, size),
                    self.screen(egui::vec2(size.x, row as f32), rect, size),
                ],
                stroke,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    fn pointer_frame(
        app: &mut crate::app::Parfait,
        ctx: &eframe::egui::Context,
        events: Vec<eframe::egui::Event>,
    ) {
        let mut output = ctx.run_ui(
            eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    eframe::egui::Pos2::ZERO,
                    eframe::egui::vec2(400., 400.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.canvas(ui),
        );
        output.textures_delta.clear();
    }

    #[test]
    fn board_drag_starts_only_geometric_selection_and_keeps_other_tools_inside_artwork()
     {
        use super::*;
        use crate::tools::ToolKind;
        for kind in [
            Some(ToolKind::RectangleSelect),
            Some(ToolKind::EllipseSelect),
            Some(ToolKind::AutoLayer),
            None,
        ] {
            for layer_pick in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let mut app =
                    crate::app::Parfait::open_legacy(dir.path().to_owned())
                        .unwrap();
                app.documents.active_session.document =
                    parfait_core::Document::new(32, 32);
                app.documents.active_session.view =
                    View { zoom: 3., initialized: true, ..Default::default() };
                if let Some(kind) = kind {
                    let id = app
                        .tools
                        .subtools
                        .iter()
                        .find(|tool| tool.kind == kind)
                        .unwrap()
                        .id;
                    app.choose_subtool(id);
                }
                let ctx = egui::Context::default();
                pointer_frame(&mut app, &ctx, vec![]);
                let rect = ctx
                    .data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect")))
                    .unwrap();
                let size = egui::vec2(32., 32.);
                let start = app.documents.active_session.view.screen(
                    egui::vec2(-4.2, -3.1),
                    rect,
                    size,
                );
                let end = app.documents.active_session.view.screen(
                    egui::vec2(12.2, 14.1),
                    rect,
                    size,
                );
                assert!(rect.contains(start));
                let modifiers = egui::Modifiers {
                    command: layer_pick,
                    shift: layer_pick,
                    ..Default::default()
                };
                let before = app.documents.active_session.document.clone();
                let accepted = kind
                    .is_some_and(ToolKind::is_geometric_selection)
                    && !layer_pick;
                pointer_frame(
                    &mut app,
                    &ctx,
                    vec![
                        Event::PointerMoved(start),
                        Event::PointerButton {
                            pos: start,
                            button: PointerButton::Primary,
                            pressed: true,
                            modifiers,
                        },
                    ],
                );
                assert_eq!(
                    app.tools.drag.is_some(),
                    accepted,
                    "{kind:?} {layer_pick}"
                );
                pointer_frame(&mut app, &ctx, vec![Event::PointerMoved(end)]);
                let gesture = app.tools.drag.clone();
                pointer_frame(
                    &mut app,
                    &ctx,
                    vec![Event::PointerButton {
                        pos: end,
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers,
                    }],
                );
                assert!(
                    app.documents
                        .active_session
                        .document
                        .same_edit_state(&before)
                );
                if let Some(gesture) = gesture {
                    let start = [gesture.start.x, gesture.start.y];
                    let end = [gesture.end.x, gesture.end.y];
                    let shape = if kind == Some(ToolKind::RectangleSelect) {
                        parfait_core::GeometricSelection::Rectangle {
                            start,
                            end,
                        }
                    } else {
                        parfait_core::GeometricSelection::Ellipse { start, end }
                    };
                    let mask = parfait_core::geometric_selection_cancellable(
                        [32, 32],
                        shape,
                        || false,
                    )
                    .unwrap();
                    let mut expected = before.clone();
                    assert!(expected.combine_selection(
                        mask,
                        parfait_core::SelectionMode::Replace
                    ));
                    let deadline = std::time::Instant::now()
                        + std::time::Duration::from_secs(10);
                    while app.region_tools_busy() {
                        let mut out = ctx.run_ui(Default::default(), |ui| {
                            app.poll_region_tools(ui.ctx())
                        });
                        out.textures_delta.clear();
                        assert!(std::time::Instant::now() < deadline);
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    assert_eq!(
                        app.documents.active_session.document.selection,
                        expected.selection
                    );
                    assert_eq!(
                        app.documents.active_session.document.layers,
                        before.layers
                    );
                    app.undo();
                    assert!(
                        app.documents
                            .active_session
                            .document
                            .same_edit_state(&before)
                    );
                } else {
                    assert!(!app.region_tools_busy());
                    assert!(!app.documents.active_session.history.can_undo());
                    assert_eq!(app.documents.active_session.document, before);
                }
            }
        }
    }

    #[test]
    fn layer_pick_owns_click_and_drag_under_every_view_transform_without_painting()
     {
        use super::*;
        use std::sync::Arc;
        for angle in [0., 0.7] {
            for horizontal in [false, true] {
                for vertical in [false, true] {
                    let dir = tempfile::tempdir().unwrap();
                    let mut app =
                        Parfait::open_legacy(dir.path().to_owned()).unwrap();
                    app.documents.active_session.document =
                        parfait_core::Document::new(32, 32);
                    for row in 0..32 {
                        for column in 0..16 {
                            Arc::make_mut(
                                &mut app
                                    .documents
                                    .active_session
                                    .document
                                    .layers[1]
                                    .pixels,
                            )[(row * 32 + column) * 4 + 3] = 255;
                        }
                    }
                    app.documents.active_session.document.add_layer();
                    for row in 0..32 {
                        for column in 8..24 {
                            Arc::make_mut(
                                &mut app
                                    .documents
                                    .active_session
                                    .document
                                    .layers[2]
                                    .pixels,
                            )[(row * 32 + column) * 4 + 3] = 255;
                        }
                    }
                    app.documents.active_session.document.layers[2].locked =
                        true;
                    app.documents.active_session.document.add_layer();
                    app.documents.active_session.document.layers[3].visible =
                        false;
                    Arc::make_mut(
                        &mut app.documents.active_session.document.layers[3]
                            .pixels,
                    )
                    .fill(255);
                    app.edit_named("Fixture opacity", |document| {
                        document.layers[1].opacity = 0.75
                    });
                    let original =
                        app.documents.active_session.document.layers.clone();
                    let history: Vec<_> = app
                        .documents
                        .active_session
                        .history
                        .rows()
                        .map(|row| row.id)
                        .collect();
                    app.documents.active_session.view = View {
                        zoom: 3.,
                        angle,
                        pan: egui::vec2(12., -8.),
                        flip_horizontal: horizontal,
                        flip_vertical: vertical,
                        initialized: true,
                        ..Default::default()
                    };
                    let ctx = egui::Context::default();
                    pointer_frame(&mut app, &ctx, vec![]);
                    let rect = ctx
                        .data(|data| {
                            data.get_temp::<Rect>(egui::Id::new("canvas_rect"))
                        })
                        .unwrap();
                    for (column, expected) in [(4.5, 1), (12.5, 2), (28.5, 0)] {
                        let pos = app.documents.active_session.view.screen(
                            egui::vec2(column, 8.5),
                            rect,
                            egui::vec2(32., 32.),
                        );
                        let modifiers = egui::Modifiers {
                            command: true,
                            shift: true,
                            ..Default::default()
                        };
                        let button = |pressed| Event::PointerButton {
                            pos,
                            pressed,
                            button: PointerButton::Primary,
                            modifiers,
                        };
                        pointer_frame(
                            &mut app,
                            &ctx,
                            vec![Event::PointerMoved(pos), button(true)],
                        );
                        assert_eq!(
                            app.documents.active_session.document.active,
                            expected
                        );
                        assert!(
                            app.documents
                                .active_session
                                .editing
                                .stroke
                                .is_none()
                        );
                        pointer_frame(
                            &mut app,
                            &ctx,
                            vec![
                                Event::ModifiersChanged(Default::default()),
                                Event::PointerMoved(pos + egui::vec2(12., 4.)),
                                button(false),
                            ],
                        );
                        assert_eq!(
                            app.documents.active_session.document.layers,
                            original
                        );
                        assert_eq!(
                            app.documents
                                .active_session
                                .history
                                .rows()
                                .map(|row| row.id)
                                .collect::<Vec<_>>(),
                            history
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn escape_cancels_a_whole_stroke_and_retains_the_redo_branch() {
        use super::*;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(32, 32);
        app.new_layer();
        app.undo();
        let original = app.documents.active_session.document.layers.clone();
        let ctx = egui::Context::default();
        pointer_frame(&mut app, &ctx, vec![]);
        let pos = egui::pos2(210., 210.);
        pointer_frame(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed: true,
                    button: PointerButton::Primary,
                    modifiers: Default::default(),
                },
            ],
        );
        assert!(app.documents.active_session.editing.stroke.is_some());
        assert_ne!(app.documents.active_session.document.layers, original);
        pointer_frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert!(app.documents.active_session.editing.stroke.is_none());
        assert_eq!(app.documents.active_session.document.layers, original);
        app.redo();
        assert_eq!(app.documents.active_session.document.layers.len(), 3);
    }

    #[test]
    fn zero_opacity_pointer_stroke_does_not_discard_redo() {
        use super::*;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(32, 32);
        app.edit(|document| document.add_layer());
        app.undo();
        let original = app.documents.active_session.document.clone();
        app.brush.opacity = 0.;
        let ctx = egui::Context::default();
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(400., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.canvas(ui),
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        let pos = egui::pos2(210., 210.);
        let button = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![Event::PointerMoved(pos), button(true)]);
        frame(&mut app, vec![button(false)]);
        assert_eq!(app.documents.active_session.document, original);
        app.redo();
        assert_eq!(app.documents.active_session.document.layers.len(), 3);
    }

    #[test]
    fn stationary_spray_ticks_frozen_brush_and_stops_on_release_focus_loss_navigation_and_dialogs()
     {
        for stop in 0..5 {
            let dir = tempfile::tempdir().unwrap();
            let mut app =
                crate::app::Parfait::open_legacy(dir.path().to_path_buf())
                    .unwrap();
            app.documents.active_session.document =
                parfait_core::Document::new(64, 64);
            app.brush = parfait_core::Brush {
                continuous_spray: true,
                pressure: false,
                size: 20.,
                flow: 0.03,
                ..Default::default()
            };
            let ctx = eframe::egui::Context::default();
            let frame = |app: &mut crate::app::Parfait, time, events| {
                let mut output = ctx.run_ui(
                    eframe::egui::RawInput {
                        time: Some(time),
                        screen_rect: Some(eframe::egui::Rect::from_min_size(
                            eframe::egui::Pos2::ZERO,
                            eframe::egui::vec2(400., 400.),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| app.canvas(ui),
                );
                output.textures_delta.clear();
            };
            let position = eframe::egui::pos2(210., 210.);
            let button = |pressed| eframe::egui::Event::PointerButton {
                pos: position,
                button: eframe::egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            frame(&mut app, 0., vec![]);
            frame(
                &mut app,
                0.01,
                vec![eframe::egui::Event::PointerMoved(position), button(true)],
            );
            let started = app.documents.active_session.document.revision;
            let starting_alpha: u64 =
                app.documents.active_session.document.layers[1]
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|pixel| u64::from(pixel[3]))
                    .sum();
            app.brush.continuous_spray = false;
            app.brush.operation = parfait_core::BrushOperation::Blend;
            frame(&mut app, 0.11, vec![]);
            assert!(app.documents.active_session.document.revision > started);
            assert!(
                app.documents.active_session.document.layers[1]
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|pixel| u64::from(pixel[3]))
                    .sum::<u64>()
                    > starting_alpha
            );
            let painted = app.documents.active_session.document.composite();
            let event = match stop {
                0 => button(false),
                1 => eframe::egui::Event::WindowFocused(false),
                2 => {
                    app.navigation_tool = 1;
                    eframe::egui::Event::PointerMoved(position)
                }
                3 => {
                    app.brush_details.open_stroke_settings();
                    eframe::egui::Event::PointerMoved(position)
                }
                _ => eframe::egui::Event::PointerGone,
            };
            frame(&mut app, 0.21, vec![event]);
            frame(&mut app, 0.31, vec![]);
            assert!(app.documents.active_session.editing.stroke.is_none());
            assert_eq!(
                app.documents.active_session.document.composite(),
                painted
            );
        }
    }
    use super::*;
    #[test]
    fn quarter_turn_rulers_follow_document_axes_after_flips_and_pan() {
        let rect =
            Rect::from_min_size(egui::pos2(33., 17.), egui::vec2(564., 380.));
        let size = egui::vec2(1024., 768.);
        for angle in [0_f32, 30., 60., 90., 180., 270., -90.] {
            for flip in 0..4 {
                let view = View {
                    angle: angle.to_radians(),
                    pan: egui::vec2(25., -19.),
                    zoom: 0.7,
                    flip_horizontal: flip & 1 != 0,
                    flip_vertical: flip & 2 != 0,
                    ..Default::default()
                };
                let (start, slope) = view.ruler_axes(rect, size);
                let swapped = matches!(angle, 60. | 90. | 270. | -90.);
                for axis in 0..2 {
                    assert!(slope[axis].abs() > 1.);
                    let mut pos = rect.left_top();
                    pos[axis] += 125.;
                    let document = view.document(pos, rect, size);
                    assert!(
                        (start[axis] + 125. * slope[axis]
                            - document[if swapped { 1 - axis } else { axis }])
                        .abs()
                            < 0.001
                    );
                }
            }
        }
    }

    #[test]
    fn pan_moves_painted_ruler_labels_without_editing_or_uploading_artwork() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(512, 512);
        app.documents.active_session.view.initialized = true;
        app.navigation_tool = 1;
        let original = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(600., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| app.canvas(ui),
            );
            let labels: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape {
                        Some((
                            text.galley.job.text.clone(),
                            text.pos,
                            text.angle,
                        ))
                    } else {
                        None
                    }
                })
                .collect();
            let uploaded = output
                .textures_delta
                .set
                .contains_key(&app.render_cache.texture.as_ref().unwrap().id());
            output.textures_delta.clear();
            (labels, uploaded)
        };
        let (before, _) = frame(&mut app, vec![]);
        let start = egui::pos2(230., 180.);
        let delta = egui::vec2(37.25, 31.5);
        let end = start + delta;
        let button = |position, pressed| Event::PointerButton {
            pos: position,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![Event::PointerMoved(start)]);
        frame(&mut app, vec![button(start, true)]);
        frame(&mut app, vec![Event::PointerMoved(end)]);
        let (after, uploaded) = frame(&mut app, vec![button(end, false)]);
        assert_eq!(app.documents.active_session.view.pan, delta);
        assert_eq!(app.documents.active_session.document, original);
        assert!(!uploaded);
        for angle in [0., -std::f32::consts::FRAC_PI_2] {
            let before = before
                .iter()
                .find(|(label, _, rotation)| {
                    label == "100" && *rotation == angle
                })
                .unwrap()
                .1;
            let after = after
                .iter()
                .find(|(label, _, rotation)| {
                    label == "100" && *rotation == angle
                })
                .unwrap()
                .1;
            let moved = if angle == 0. {
                after.x - before.x
            } else {
                after.y - before.y
            };
            let expected = if angle == 0. { delta.x } else { delta.y };
            assert!((moved - expected).abs() < 0.001);
        }
        app.documents.active_session.undo_edit();
        assert_eq!(app.documents.active_session.document, original);
    }

    fn zoom_frame(
        app: &mut Parfait,
        ctx: &egui::Context,
        events: Vec<Event>,
    ) -> Rect {
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(400., 400.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                app.shortcuts(ui.ctx());
                egui::CentralPanel::default().show(ui, |ui| {
                    let outer = ui.available_rect_before_wrap();
                    rect = Rect::from_min_max(
                        outer.min + egui::vec2(18., 18.),
                        outer.max,
                    );
                    app.canvas(ui);
                });
            },
        );
        output.textures_delta.clear();
        rect
    }
    #[test]
    fn command_plus_equals_minus_zoom_canvas_without_scaling_ui() {
        for (key, shift, factor) in [
            (Key::Plus, true, 1.5),
            (Key::Equals, false, 1.5),
            (Key::Minus, false, 0.667),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let mut app =
                Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
            app.documents.active_session.document =
                parfait_core::Document::new(64, 64);
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            let rect = zoom_frame(&mut app, &ctx, vec![]);
            app.documents.active_session.view.pan = egui::vec2(35., -18.);
            let size = egui::vec2(64., 64.);
            let center = app.documents.active_session.view.document(
                rect.center(),
                rect,
                size,
            );
            let zoom = app.documents.active_session.view.zoom;
            let modifiers = egui::Modifiers {
                ctrl: !cfg!(target_os = "macos"),
                mac_cmd: cfg!(target_os = "macos"),
                command: true,
                shift,
                ..Default::default()
            };
            let key_event = |pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            };
            zoom_frame(
                &mut app,
                &ctx,
                vec![
                    Event::ModifiersChanged(modifiers),
                    key_event(true),
                    key_event(false),
                    Event::ModifiersChanged(Default::default()),
                ],
            );
            assert!(
                (app.documents.active_session.view.zoom - zoom * factor).abs()
                    < 1e-6
            );
            assert!(
                (app.documents.active_session.view.document(
                    rect.center(),
                    rect,
                    size
                ) - center)
                    .length()
                    < 1e-4
            );
            assert_eq!(ctx.zoom_factor(), 1.);
            zoom_frame(&mut app, &ctx, vec![key_event(false)]);
            app.brush_details.open = true;
            let zoom = app.documents.active_session.view.zoom;
            zoom_frame(&mut app, &ctx, vec![key_event(true)]);
            assert_eq!(app.documents.active_session.view.zoom, zoom);
        }
    }
    #[test]
    fn wheel_with_or_without_control_and_pinch_zoom_at_pointer() {
        for ctrl in [false, true] {
            for delta in [-30., 30.] {
                let dir = tempfile::tempdir().unwrap();
                let mut app =
                    Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
                app.documents.active_session.document =
                    parfait_core::Document::new(64, 64);
                let ctx = egui::Context::default();
                crate::theme::apply(&ctx);
                let pointer = egui::pos2(170., 240.);
                let rect = zoom_frame(
                    &mut app,
                    &ctx,
                    vec![Event::PointerMoved(pointer)],
                );
                let size = egui::vec2(64., 64.);
                let anchor = app
                    .documents
                    .active_session
                    .view
                    .document(pointer, rect, size);
                let before = app.documents.active_session.view.zoom;
                let modifiers = egui::Modifiers {
                    ctrl,
                    command: ctrl,
                    ..Default::default()
                };
                zoom_frame(
                    &mut app,
                    &ctx,
                    vec![
                        Event::ModifiersChanged(modifiers),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0., delta),
                            phase: egui::TouchPhase::Move,
                            modifiers,
                        },
                    ],
                );
                assert!(
                    (app.documents.active_session.view.zoom - before) * delta
                        > 0.,
                    "ctrl={ctrl}, delta={delta}"
                );
                assert!(
                    (app.documents
                        .active_session
                        .view
                        .document(pointer, rect, size)
                        - anchor)
                        .length()
                        < 1e-4
                );
                assert_eq!(ctx.zoom_factor(), 1.);
                let before = app.documents.active_session.view.zoom;
                zoom_frame(
                    &mut app,
                    &ctx,
                    vec![
                        Event::PointerMoved(egui::pos2(-10., -10.)),
                        Event::Zoom(1.5),
                    ],
                );
                assert_eq!(app.documents.active_session.view.zoom, before);
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(64, 64);
        let ctx = egui::Context::default();
        zoom_frame(
            &mut app,
            &ctx,
            vec![Event::PointerMoved(egui::pos2(150., 160.))],
        );
        let before = app.documents.active_session.view.zoom;
        zoom_frame(&mut app, &ctx, vec![Event::Zoom(1.1)]);
        assert!(
            (app.documents.active_session.view.zoom - before * 1.1).abs()
                < 1e-6
        );
    }
    #[test]
    fn unused_control_pointer_combinations_keep_panning_and_drawing() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(64, 64);
        let ctx = egui::Context::default();
        let modifiers =
            egui::Modifiers { ctrl: true, command: true, ..Default::default() };
        let start = egui::pos2(210., 210.);
        let end = start + egui::vec2(12., 8.);
        let button = |pos, button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        zoom_frame(
            &mut app,
            &ctx,
            vec![
                Event::ModifiersChanged(modifiers),
                Event::PointerMoved(start),
            ],
        );
        let before = app.documents.active_session.document.composite();
        let zoom = app.documents.active_session.view.zoom;
        zoom_frame(
            &mut app,
            &ctx,
            vec![button(start, PointerButton::Middle, true)],
        );
        zoom_frame(&mut app, &ctx, vec![Event::PointerMoved(end)]);
        zoom_frame(
            &mut app,
            &ctx,
            vec![button(end, PointerButton::Middle, false)],
        );
        assert_eq!(app.documents.active_session.view.pan, egui::vec2(12., 8.));
        assert_eq!(app.documents.active_session.view.zoom, zoom);
        assert_eq!(app.documents.active_session.document.composite(), before);
        zoom_frame(
            &mut app,
            &ctx,
            vec![
                button(end, PointerButton::Primary, true),
                button(end, PointerButton::Primary, false),
            ],
        );
        assert_ne!(app.documents.active_session.document.composite(), before);
    }
    #[test]
    fn hand_drag_moves_view_without_painting_then_pen_draws() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(64, 64);
        let ctx = egui::Context::default();
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(400., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
                },
            );
            output.textures_delta.clear();
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![]);
        let start = egui::pos2(210., 210.);
        let end = start + egui::vec2(15., 10.);
        let before = app.documents.active_session.document.composite();
        app.navigation_tool = 1;
        frame(&mut app, vec![Event::PointerMoved(start)]);
        frame(&mut app, vec![button(start, true)]);
        frame(&mut app, vec![Event::PointerMoved(end)]);
        frame(&mut app, vec![button(end, false)]);
        assert_eq!(app.documents.active_session.view.pan, egui::vec2(15., 10.));
        assert_eq!(app.documents.active_session.document.composite(), before);
        app.navigation_tool = 0;
        frame(&mut app, vec![button(end, true)]);
        frame(&mut app, vec![button(end, false)]);
        assert_ne!(app.documents.active_session.document.composite(), before);
        // Press Space after starting a pen stroke: subsequent moves must only pan,
        // even if Space is released before the mouse button.
        frame(&mut app, vec![button(end, true)]);
        let painted = app.documents.active_session.document.composite();
        let space = |pressed| Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&mut app, vec![space(true)]);
        frame(&mut app, vec![Event::PointerMoved(end + egui::vec2(12., 0.))]);
        frame(&mut app, vec![space(false)]);
        frame(&mut app, vec![Event::PointerMoved(end + egui::vec2(24., 0.))]);
        assert_eq!(app.documents.active_session.document.composite(), painted);
        assert!(app.documents.active_session.editing.stroke.is_none());
        frame(&mut app, vec![button(end + egui::vec2(24., 0.), false)]);
    }
    #[test]
    fn texture_updates_are_partial_for_strokes_and_full_for_external_edits() {
        for folder_mode in [
            None,
            Some(parfait_core::BlendMode::Normal),
            Some(parfait_core::BlendMode::Through),
        ] {
            verify_texture_updates(folder_mode);
        }
    }

    fn verify_texture_updates(folder_mode: Option<parfait_core::BlendMode>) {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(128, 128);
        app.documents.active_session.document.layers[0].visible = false; // exercise checkerboard origin in partial updates
        if let Some(mode) = folder_mode {
            app.documents
                .active_session
                .document
                .group_layers_in_folder(2, "Folder".into())
                .unwrap();
            app.documents.active_session.document.layers[2].opacity = 0.63;
            app.documents.active_session.document.layers[2].blend_mode = mode;
            assert!(
                app.documents.active_session.document.create_layer_mask(2, 193)
            );
            app.documents.active_session.document.active = 1;
        }
        let ctx = egui::Context::default();
        let mut cache = vec![Color32::TRANSPARENT; 128 * 128];
        let mut frame = |app: &mut Parfait,
                         events: Vec<Event>,
                         partial: bool| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(400., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
                },
            );
            let id = app.render_cache.texture.as_ref().unwrap().id();
            let updates =
                out.textures_delta.set.get(&id).expect("canvas upload");
            assert_eq!(updates.len(), 1);
            let delta = &updates[0];
            assert_eq!(delta.pos.is_some(), partial);
            let egui::ImageData::Color(image) = &delta.image;
            let [x, y] = delta.pos.unwrap_or([0, 0]);
            if partial {
                assert!(image.size[0] * image.size[1] < 128 * 128);
            }
            for row in 0..image.size[1] {
                let at = (y + row) * 128 + x;
                cache[at..at + image.size[0]].copy_from_slice(
                    &image.pixels
                        [row * image.size[0]..(row + 1) * image.size[0]],
                );
            }
            for (i, p) in app
                .documents
                .active_session
                .document
                .composite()
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
            {
                let bg = if (i % 128 / 16 + i / 128 / 16).is_multiple_of(2) {
                    235.
                } else {
                    218.
                };
                let a = p[3] as f32 / 255.;
                let rgb: [u8; 3] = std::array::from_fn(|c| {
                    (p[c] as f32 * a + bg * (1. - a)).round() as u8
                });
                assert_eq!(cache[i], Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
            }
            out.textures_delta.clear();
        };
        frame(&mut app, vec![], false);
        let p = egui::pos2(210., 210.);
        let button = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![Event::PointerMoved(p), button(true), button(false)],
            true,
        );
        app.documents.active_session.document.layers[1].opacity = 0.2;
        app.documents.active_session.document.touch();
        frame(&mut app, vec![], false);
        app.edit(|d| {
            d.layers[1].blend_mode = parfait_core::BlendMode::Multiply
        });
        frame(&mut app, vec![], false);
        app.documents.active_session.undo_edit();
        frame(&mut app, vec![], false);
    }

    #[test]
    fn automatic_fit_tracks_bounds_and_rotation_until_manual_navigation() {
        let size = egui::vec2(640., 480.);
        let mut view = View::default();
        let large = Rect::from_min_size(Pos2::ZERO, egui::vec2(1200., 900.));
        view.update_zoom(large, egui::vec2(64., 48.), &Default::default());
        assert_eq!(view.zoom, 1., "opening a small drawing keeps pixel size");
        view.request_zoom(ViewZoom::Fit);
        view.update_zoom(large, egui::vec2(64., 48.), &Default::default());
        assert!(view.zoom > 12., "explicit fitting enlarges small drawings");
        assert!(!view.auto_fit);
        view.angle = std::f32::consts::FRAC_PI_4;
        view.set_auto_fit(true);
        let small = Rect::from_min_size(Pos2::ZERO, egui::vec2(200., 300.));
        let biggest = egui::vec2(4096., 4096.);
        view.update_zoom(small, biggest, &Default::default());
        assert!(view.zoom < 0.05);
        assert!(
            [
                Vec2::ZERO,
                biggest,
                egui::vec2(biggest.x, 0.),
                egui::vec2(0., biggest.y)
            ]
            .into_iter()
            .all(|p| small
                .shrink(39.9)
                .contains(view.screen(p, small, biggest)))
        );
        for angle in [0., 0.7, std::f32::consts::FRAC_PI_2] {
            view.angle = angle;
            view.flip_horizontal = true;
            view.set_auto_fit(true);
            for dimensions in
                [egui::vec2(800., 600.), large.size(), egui::vec2(470., 900.)]
            {
                let rect =
                    Rect::from_min_size(egui::pos2(-1200., 180.), dimensions);
                view.update_zoom(rect, size, &Default::default());
                assert!(view.auto_fit && view.pan == Vec2::ZERO);
                assert_eq!(view.angle, angle);
                assert!(view.flip_horizontal);
                let inner = rect.shrink(39.9);
                let corners = [
                    Vec2::ZERO,
                    size,
                    egui::vec2(0., size.y),
                    egui::vec2(size.x, 0.),
                ]
                .map(|p| view.screen(p, rect, size));
                assert!(corners.iter().all(|p| inner.contains(*p)));
                assert!(
                    corners.iter().any(|p| {
                        [
                            p.x - inner.left(),
                            inner.right() - p.x,
                            p.y - inner.top(),
                            inner.bottom() - p.y,
                        ]
                        .into_iter()
                        .any(|gap| gap < 0.2)
                    }),
                    "fitted drawing should reach an available edge"
                );
            }
        }
        let zoom = view.zoom;
        view.set_auto_fit(false);
        view.update_zoom(large, size, &Default::default());
        assert_eq!(
            view.zoom, zoom,
            "turning fitting off freezes the current view"
        );
        view.set_auto_fit(true);
        view.update_zoom(large, size, &Default::default());
        view.request_zoom(ViewZoom::Scale(f32::NAN));
        assert!(view.auto_fit, "invalid requests do not change fitting mode");
        view.step_zoom(0);
        view.pan_by(Vec2::ZERO);
        assert!(view.auto_fit);
        view.pan_by(egui::vec2(8., 3.));
        assert!(!view.auto_fit);
        view.set_auto_fit(true);
        view.update_zoom(large, size, &Default::default());
        let zoom = view.zoom;
        view.step_zoom(1);
        view.update_zoom(large, size, &Default::default());
        assert!(zoom < 1.5);
        assert!(!view.auto_fit && (view.zoom - 1.5).abs() < 0.001);
        view.set_auto_fit(true);
        view.update_zoom(large, size, &Default::default());
        let anchor = egui::pos2(300., 200.);
        let point = view.document(anchor, large, size);
        view.zoom_at(1.5, anchor, large, size);
        assert!(
            !view.auto_fit
                && (view.document(anchor, large, size) - point).length()
                    < 0.001
        );
        view.set_auto_fit(true);
        view.center_on(egui::vec2(200., 300.), size);
        assert!(!view.auto_fit);
        view.update_zoom(large, size, &Default::default());
        assert!(
            (view.document(large.center(), large, size)
                - egui::vec2(200., 300.))
            .length()
                < 0.001
        );
    }

    #[test]
    fn coordinate_roundtrip_and_zoom_anchor() {
        let mut v = View {
            angle: 0.7,
            zoom: 1.3,
            pan: egui::vec2(35., -8.),
            ..Default::default()
        };
        let r = Rect::from_min_size(Pos2::ZERO, egui::vec2(900., 700.));
        let size = egui::vec2(1024., 768.);
        let p = egui::vec2(123., 456.);
        let screen = v.screen(p, r, size);
        assert!((v.document(screen, r, size) - p).length() < 0.001);
        v.zoom_at(1.5, screen, r, size);
        assert!((v.document(screen, r, size) - p).length() < 0.001);
    }

    #[test]
    fn flipped_views_roundtrip_zoom_fit_and_bound_document_pixel_grid() {
        let rect =
            Rect::from_min_size(egui::pos2(18., 18.), egui::vec2(900., 700.));
        let size = egui::vec2(1024., 768.);
        for flip_horizontal in [false, true] {
            for flip_vertical in [false, true] {
                for angle in [0., 0.7, std::f32::consts::FRAC_PI_2, 3.5] {
                    let mut view = View {
                        flip_horizontal,
                        flip_vertical,
                        angle,
                        zoom: 2.,
                        pan: egui::vec2(37., -58.),
                        ..Default::default()
                    };
                    let point = egui::vec2(123., 456.);
                    let screen = view.screen(point, rect, size);
                    assert!(
                        (view.document(screen, rect, size) - point).length()
                            < 0.001
                    );
                    view.zoom_at(1.5, screen, rect, size);
                    assert!(
                        (view.document(screen, rect, size) - point).length()
                            < 0.001
                    );
                    let center = view.document(rect.center(), rect, size);
                    view.request_zoom(ViewZoom::Scale(1.));
                    view.update_zoom(rect, size, &Default::default());
                    assert_eq!(view.zoom, 1.);
                    assert!(
                        (view.document(rect.center(), rect, size) - center)
                            .length()
                            < 0.001
                    );
                    view.request_zoom(ViewZoom::Fit);
                    view.update_zoom(rect, size, &Default::default());
                    assert_eq!(view.angle, angle);
                    assert_eq!(view.flip_horizontal, flip_horizontal);
                    assert_eq!(view.flip_vertical, flip_vertical);
                    for corner in [
                        Vec2::ZERO,
                        size,
                        egui::vec2(size.x, 0.),
                        egui::vec2(0., size.y),
                    ] {
                        assert!(
                            rect.shrink(39.9)
                                .contains(view.screen(corner, rect, size))
                        );
                    }
                    assert!(view.grid_bounds(rect, size).is_none());
                    view.zoom = 8.;
                    let (horizontal, vertical) =
                        view.grid_bounds(rect, size).unwrap();
                    assert!(horizontal[0] >= 0 && horizontal[1] <= 1024);
                    assert!(vertical[0] >= 0 && vertical[1] <= 768);
                    assert!(
                        horizontal[1] - horizontal[0] + vertical[1]
                            - vertical[0]
                            < 4096
                    );
                }
            }
        }
        let mut view = View { zoom: 8., ..Default::default() };
        assert!(
            view.grid_bounds(
                Rect::from_min_size(Pos2::ZERO, Vec2::splat(100_000.)),
                Vec2::splat(100_000.)
            )
            .is_none()
        );
        view.pan = Vec2::splat(1e9);
        assert!(view.grid_bounds(rect, size).is_none());
        view.angle = f32::NAN;
        assert!(view.grid_bounds(rect, size).is_none());
    }

    #[test]
    fn view_commands_and_display_toggles_never_upload_or_edit_pixels_and_flipped_input_maps_back()
     {
        use crate::display::ViewCommand;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(64, 64);
        let ctx = egui::Context::default();
        zoom_frame(&mut app, &ctx, vec![]);
        let original = app.documents.active_session.document.clone();
        for command in [
            ViewCommand::FlipHorizontal,
            ViewCommand::FlipVertical,
            ViewCommand::RotateLeft,
            ViewCommand::RotateRight,
            ViewCommand::QuarterTurns(1),
            ViewCommand::QuarterTurns(2),
            ViewCommand::QuarterTurns(-1),
            ViewCommand::ActualSize,
            ViewCommand::DoubleSize,
            ViewCommand::Fit,
            ViewCommand::ResetRotation,
            ViewCommand::ResetOrientation,
            ViewCommand::Reset,
        ] {
            app.view_command(command);
            app.display.rulers = !app.display.rulers;
            app.display.pixel_grid = true;
            app.display.grid.visible = true;
            app.display.background = 80;
            app.display.brush_cursor = false;
            let mut output =
                ctx.run_ui(Default::default(), |ui| app.canvas(ui));
            assert!(!output.textures_delta.set.contains_key(
                &app.render_cache.texture.as_ref().unwrap().id()
            ));
            output.textures_delta.clear();
            assert_eq!(app.documents.active_session.document, original);
        }
        app.undo();
        assert_eq!(app.documents.active_session.document, original);
        app.documents.active_session.view.zoom = 8.;
        let mut output = ctx.run_ui(Default::default(), |ui| app.canvas(ui));
        assert!(
            !output
                .textures_delta
                .set
                .contains_key(&app.render_cache.texture.as_ref().unwrap().id())
        );
        assert!(output.shapes.iter().any(|shape| matches!(
            shape.shape,
            egui::Shape::LineSegment { .. }
        )));
        output.textures_delta.clear();
        app.display.rulers = true;
        app.documents.active_session.view.flip_horizontal = true;
        app.documents.active_session.view.flip_vertical = true;
        app.documents.active_session.view.angle = 0.4;
        app.documents.active_session.view.pan = Vec2::ZERO;
        app.documents.active_session.view.zoom = 4.;
        app.brush.size = 4.;
        app.brush.pressure = false;
        let rect = zoom_frame(&mut app, &ctx, vec![]);
        let point = egui::vec2(12.5, 45.5);
        let position = app.documents.active_session.view.screen(
            point,
            rect,
            egui::vec2(64., 64.),
        );
        zoom_frame(&mut app, &ctx, vec![Event::PointerMoved(position)]);
        zoom_frame(
            &mut app,
            &ctx,
            vec![true, false]
                .into_iter()
                .map(|pressed| Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                })
                .collect(),
        );
        let pixels = &app.documents.active_session.document.layers[1].pixels;
        assert!(pixels[(45 * 64 + 12) * 4 + 3] > 0);
        assert_eq!(pixels[(18 * 64 + 51) * 4 + 3], 0);
        app.undo();
        assert_eq!(
            app.documents.active_session.document.composite(),
            original.composite()
        );
    }
}
