//! Snap in document coordinates, with a constant screen-space capture radius.
use super::{Color32, Grid, Rect, Vec2, View, egui, vec2};
use crate::tools::ToolKind;

const RADIUS: f32 = 9.;
#[derive(Clone, Copy)]
pub(crate) struct Snap {
    origin: Vec2,
    step: Option<f32>,
    size: Vec2,
    zoom: f32,
    edges: bool,
    center: bool,
}

impl Snap {
    fn axis(self, value: f32, extent: f32) -> Option<f32> {
        let middle = extent * 0.5;
        let edge = if value < middle { 0. } else { extent };
        match (self.edges, self.center) {
            (true, true) if (edge - value).abs() < (middle - value).abs() => {
                Some(edge)
            }
            (_, true) => Some(middle),
            (true, false) => Some(edge),
            _ => None,
        }
    }

    pub(crate) fn target(
        self,
        point: Vec2,
        modifiers: egui::Modifiers,
    ) -> Option<Vec2> {
        if modifiers.command || modifiers.ctrl || !point.is_finite() {
            return None;
        }
        let radius = RADIUS / self.zoom;
        let inside = |p: Vec2| {
            p.x >= 0. && p.y >= 0. && p.x <= self.size.x && p.y <= self.size.y
        };
        let grid = self.step.and_then(|step| {
            let index = (point - self.origin) / step;
            let hit =
                self.origin + vec2(index.x.round(), index.y.round()) * step;
            (inside(hit) && (hit - point).length_sq() <= radius * radius)
                .then_some(hit)
        });
        if !self.edges && !self.center {
            return grid;
        }
        let mut canvas = point;
        let mut found = false;
        for axis in 0..2 {
            if let Some(value) = self.axis(point[axis], self.size[axis])
                && (point[axis] - value).abs() <= radius
            {
                found = true;
                canvas[axis] = value;
            }
        }
        // Keep intersections whole. Prefer the nearer candidate on conflicts,
        // with ties going to the canvas. Never pull distant board drags in.
        // Near a corner the intersection may be out of range while one
        // edge is still almost under the pointer. Keep the closer axis.
        let delta = (canvas - point).abs();
        if delta.length_sq() > radius * radius {
            let farther = usize::from(delta.y > delta.x);
            canvas[farther] = point[farther];
        }
        let distance = (canvas - point).length_sq();
        if !found || !inside(canvas) || distance > radius * radius {
            return grid;
        }
        if let Some(hit) = grid
            && (hit - point).length_sq() < distance
        {
            return grid;
        }
        Some(canvas)
    }

    pub(crate) fn paint(
        self,
        ui: &egui::Ui,
        view: &View,
        rect: Rect,
        hit: Vec2,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        let accent = ui.visuals().selection.stroke.color;
        for axis in 0..2 {
            if self.axis(hit[axis], self.size[axis]) != Some(hit[axis]) {
                continue;
            }
            let mut a = hit;
            let mut b = hit;
            a[1 - axis] = 0.;
            b[1 - axis] = self.size[1 - axis];
            let segment = [a, b].map(|v| view.screen(v, rect, self.size));
            painter
                .line_segment(segment, (2.5, Color32::from_black_alpha(132)));
            painter.line_segment(segment, (1., accent));
        }
        let center = view.screen(hit, rect, self.size);
        painter.circle_stroke(center, 5., (3., Color32::BLACK));
        painter.circle_stroke(center, 5., (1.5, Color32::WHITE));
        painter.circle_filled(center, 2., accent);
    }
}

impl Grid {
    pub(crate) fn snap_enabled(self) -> bool {
        (self.visible && self.snap) || self.snap_edges || self.snap_center
    }
    pub(crate) fn supports_snap(self, kind: Option<ToolKind>) -> bool {
        use ToolKind::*;
        self.snap_enabled()
            && matches!(
                kind,
                Some(
                    Line | Rectangle
                        | Ellipse
                        | RectangleSelect
                        | EllipseSelect
                        | PolylineSelect
                )
            )
    }

    pub(crate) fn snap_hint(self) -> &'static str {
        match (
            self.snap_edges || self.snap_center,
            self.snap,
            cfg!(target_os = "macos"),
        ) {
            (false, _, true) => "그리드 스냅 · Cmd로 일시 해제",
            (false, _, false) => "그리드 스냅 · Ctrl로 일시 해제",
            (true, false, true) => "캔버스 스냅 · Cmd로 일시 해제",
            (true, false, false) => "캔버스 스냅 · Ctrl로 일시 해제",
            (true, true, true) => "그리드·캔버스 스냅 · Cmd로 일시 해제",
            (true, true, false) => "그리드·캔버스 스냅 · Ctrl로 일시 해제",
        }
    }

    pub(crate) fn snapping(
        self,
        kind: Option<ToolKind>,
        zoom: f32,
        rect: Rect,
        size: Vec2,
    ) -> Option<Snap> {
        if !self.supports_snap(kind)
            || !zoom.is_finite()
            || zoom <= 0.
            || !size.is_finite()
            || size.min_elem() <= 0.
            || !rect.is_positive()
            || !rect.is_finite()
        {
            return None;
        }
        let step =
            if self.snap { Some(self.step(zoom, rect, size)?.0) } else { None };
        Some(Snap {
            origin: self.offset(size),
            step,
            size,
            zoom,
            edges: self.snap_edges,
            center: self.snap_center,
        })
    }

    pub(super) fn snap_controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("스냅");
        ui.horizontal_wrapped(|ui| {
            let mut snap = self.snap;
            if ui.checkbox(&mut snap, "그리드 교차점").changed() {
                self.toggle_snap();
            }
            ui.checkbox(&mut self.snap_edges, "캔버스 가장자리");
            ui.checkbox(&mut self.snap_center, "캔버스 중심선");
        });
        ui.checkbox(&mut self.show_guides, "스냅 중 안내선 표시")
            .on_hover_text("표시를 꺼도 스냅은 유지됩니다.");
        ui.add(
            egui::Label::new(
                "직선·사각형·타원과 사각형·타원·꺾은선 선택에 적용합니다.",
            )
            .wrap(),
        );
        if self.snap_enabled() {
            ui.add(
                egui::Label::new(egui::RichText::new(self.snap_hint()).weak())
                    .wrap(),
            );
        }
    }
}

#[cfg(test)]
#[path = "snap_tests.rs"]
mod tests;
