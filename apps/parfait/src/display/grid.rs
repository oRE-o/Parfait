//! Document-aligned guides. Never bake these into the composite or thumbnails.
use crate::{canvas::View, tools::ToolKind, widgets};
use eframe::egui::{self, Color32, Rect, Vec2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Grid {
    pub visible: bool,
    pub snap: bool,
    pub spacing: u16,
    pub divisions: u8,
    pub origin: u8,
    pub opacity: u8,
    pub color: [u8; 3],
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            visible: false,
            snap: false,
            spacing: 100,
            divisions: 4,
            origin: 0,
            opacity: 55,
            color: [63, 141, 183],
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Snap {
    origin: Vec2,
    step: f32,
    size: Vec2,
    zoom: f32,
}

impl Snap {
    pub(crate) fn target(
        self,
        point: Vec2,
        modifiers: egui::Modifiers,
    ) -> Option<Vec2> {
        if modifiers.command || modifiers.ctrl || !point.is_finite() {
            return None;
        }
        let index = (point - self.origin) / self.step;
        let hit =
            self.origin + vec2(index.x.round(), index.y.round()) * self.step;
        (hit.x >= 0.
            && hit.y >= 0.
            && hit.x <= self.size.x
            && hit.y <= self.size.y
            && (hit - point).length_sq() * self.zoom * self.zoom <= 81.)
            .then_some(hit)
    }
}

impl Grid {
    pub(crate) fn toggle_visible(&mut self) {
        self.visible = !self.visible;
        self.snap &= self.visible;
    }

    pub(crate) fn toggle_snap(&mut self) {
        self.snap = !self.snap;
        self.visible |= self.snap;
    }

    pub(crate) fn supports_snap(self, kind: Option<ToolKind>) -> bool {
        use ToolKind::*;
        self.visible
            && self.snap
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

    pub(crate) fn snap_hint() -> &'static str {
        if cfg!(target_os = "macos") {
            "그리드 스냅 · Cmd로 일시 해제"
        } else {
            "그리드 스냅 · Ctrl로 일시 해제"
        }
    }

    pub(crate) fn snapping(
        self,
        kind: Option<ToolKind>,
        zoom: f32,
        rect: Rect,
        size: Vec2,
    ) -> Option<Snap> {
        if !self.supports_snap(kind) {
            return None;
        }
        let (step, _) = self.step(zoom, rect, size)?;
        Some(Snap { origin: self.offset(size), step, size, zoom })
    }

    pub(crate) fn validate(self) -> bool {
        (!self.snap || self.visible)
            && (2..=2048).contains(&self.spacing)
            && (1..=16).contains(&self.divisions)
            && self.origin < 9
            && (5..=100).contains(&self.opacity)
    }

    fn offset(self, size: Vec2) -> Vec2 {
        size * vec2((self.origin % 3) as f32, (self.origin / 3) as f32) * 0.5
    }

    /// At small zooms only draw every second, fourth, ... major line.
    /// Use a single spacing for both axes and keep the same origin.
    fn step(self, zoom: f32, rect: Rect, size: Vec2) -> Option<(f32, i32)> {
        if !self.visible
            || !rect.is_positive()
            || !rect.is_finite()
            || !self.validate()
            || !zoom.is_finite()
            || zoom <= 0.
            || !size.is_finite()
            || size.x <= 0.
            || size.y <= 0.
        {
            return None;
        }
        let major = f32::from(self.spacing);
        let minor = major / f32::from(self.divisions);
        // The sum of extents of the rotated viewport is bounded by
        // sqrt(2) times its original sum. Large documents can still show
        // their finest subdivisions when zoomed in.
        let extent =
            (rect.width() + rect.height()) * std::f32::consts::SQRT_2 / zoom;
        let minimum = (6. / zoom).max((size.x + size.y).min(extent) / 2040.);
        if minor >= minimum {
            return Some((minor, i32::from(self.divisions)));
        }
        let multiplier = (minimum / major).max(1.).log2().ceil().exp2();
        let step = major * multiplier;
        step.is_finite().then_some((step, 1))
    }

    fn lines(
        self,
        view: &View,
        rect: Rect,
        size: Vec2,
        mut emit: impl FnMut([Vec2; 2], bool),
    ) {
        let Some((step, period)) = self.step(view.zoom, rect, size) else {
            return;
        };
        let mut min = size;
        let mut max = Vec2::ZERO;
        for p in [
            rect.left_top(),
            rect.left_bottom(),
            rect.right_top(),
            rect.right_bottom(),
        ] {
            let d = view.document(p, rect, size);
            if !d.is_finite() {
                return;
            }
            min = min.min(d);
            max = max.max(d);
        }
        let origin = self.offset(size);
        min = min.max(Vec2::ZERO);
        max = max.min(size);
        if min.x >= max.x || min.y >= max.y {
            return;
        }
        for axis in 0..2 {
            let start = ((min[axis] - origin[axis]) / step).ceil() as i32;
            let end = ((max[axis] - origin[axis]) / step).floor() as i32;
            for index in start..=end {
                let v = origin[axis] + index as f32 * step;
                let mut a = min;
                let mut b = max;
                a[axis] = v;
                b[axis] = v;
                emit([a, b], index % period == 0);
            }
        }
    }

    pub(crate) fn paint(
        self,
        ui: &egui::Ui,
        view: &View,
        rect: Rect,
        size: Vec2,
    ) {
        if !self.visible {
            return;
        }
        let painter = egui::Painter::new(
            ui.ctx().clone(),
            ui.layer_id(),
            ui.clip_rect().intersect(rect),
        );
        let [r, g, b] = self.color;
        let color = Color32::from_rgb(r, g, b);
        let alpha = f32::from(self.opacity) / 100.;
        let major = egui::Stroke::new(1., color.gamma_multiply(alpha));
        let minor = egui::Stroke::new(1., color.gamma_multiply(alpha * 0.42));
        self.lines(view, rect, size, |line, strong| {
            painter.line_segment(
                line.map(|v| view.screen(v, rect, size)),
                if strong { major } else { minor },
            );
        });
    }

    pub(crate) fn controls(&mut self, ui: &mut egui::Ui) {
        let before = *self;
        ui.horizontal_wrapped(|ui| {
            let mut visible = self.visible;
            let _toggle = ui.checkbox(&mut visible, "그리드 표시");
            if _toggle.changed() {
                self.toggle_visible();
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("drawing_grid_visible"),
                    _toggle.rect,
                )
            });
            ui.separator();
            ui.label("선 색");
            ui.color_edit_button_srgb(&mut self.color);
            if ui
                .small_button("기본값")
                .on_hover_text(
                    "표시 여부를 유지하고 그리드 모양과 기준점을 초기화합니다.",
                )
                .clicked()
            {
                *self = Self {
                    visible: self.visible,
                    snap: self.snap,
                    ..Default::default()
                };
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (label, spacing, divisions) in [
                ("16 px", 16, 1),
                ("32 px", 32, 2),
                ("64 px", 64, 4),
                ("100 px", 100, 4),
            ] {
                let choice = ui
                    .selectable_label(
                        (self.spacing, self.divisions) == (spacing, divisions),
                        label,
                    )
                    .on_hover_text(format!(
                        "간격 {spacing} px · {divisions}분할"
                    ));
                if choice.clicked() {
                    self.spacing = spacing;
                    self.divisions = divisions;
                    self.visible = true;
                }
            }
        });
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(76.);
                ui.spacing_mut().item_spacing = vec2(2., 2.);
                for y in 0..3 {
                    ui.horizontal(|ui| {
                        for x in 0..3 {
                            let index = y * 3 + x;
                            let active = self.origin == index;
                            let response = ui
                                .add_sized(
                                    [23., 23.],
                                    egui::Button::selectable(active, ""),
                                )
                                .on_hover_text(
                                    [
                                        "왼쪽 위",
                                        "위",
                                        "오른쪽 위",
                                        "왼쪽",
                                        "중앙",
                                        "오른쪽",
                                        "왼쪽 아래",
                                        "아래",
                                        "오른쪽 아래",
                                    ][index as usize],
                                );
                            let marker = if active {
                                ui.visuals().text_color()
                            } else {
                                ui.visuals().weak_text_color()
                            };
                            ui.painter().circle_filled(
                                response.rect.center(),
                                if active { 4. } else { 1.8 },
                                marker,
                            );
                            if response.clicked() {
                                self.origin = index;
                                self.visible = true;
                            }
                        }
                    });
                }
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.strong("기준점");
                ui.label(format!(
                    "작은 칸 {:.2} px",
                    f32::from(self.spacing) / f32::from(self.divisions)
                ));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("축소하면 촘촘한 선은 생략합니다.")
                            .weak(),
                    )
                    .wrap(),
                );
            });
        });
        widgets::numeric_slider(
            ui,
            &mut self.spacing,
            2..=2048,
            "간격",
            0,
            " px",
        );
        widgets::numeric_slider(
            ui,
            &mut self.divisions,
            1..=16,
            "분할 수",
            0,
            "",
        );
        widgets::numeric_slider(
            ui,
            &mut self.opacity,
            5..=100,
            "선 불투명도",
            0,
            "%",
        );
        ui.separator();
        let mut snap = self.snap;
        if ui.checkbox(&mut snap, "그리드에 스냅").changed() {
            self.toggle_snap();
        }
        ui.add(
            egui::Label::new(
                "도형과 사각형·타원·꺾은선 선택을 가까운 교차점에 맞춥니다.",
            )
            .wrap(),
        );
        if self.snap {
            ui.weak(Self::snap_hint());
        }
        if before != *self {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snap_uses_visible_step_and_fixed_screen_radius_only_for_supported_tools()
    {
        use ToolKind::*;
        let mut grid =
            Grid { origin: 4, spacing: 8, divisions: 4, ..Default::default() };
        let size = vec2(16001., 10001.);
        let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(640., 480.));
        assert!(grid.snapping(Some(Line), 8., rect, size).is_none());
        grid.toggle_snap();
        for kind in [
            None,
            Some(Lasso),
            Some(SelectionPen),
            Some(SelectionEraser),
            Some(Hand),
            Some(Picker),
            Some(MoveLayer),
        ] {
            assert!(grid.snapping(kind, 8., rect, size).is_none());
        }
        let center = size * 0.5;
        for kind in [
            Line,
            Rectangle,
            Ellipse,
            RectangleSelect,
            EllipseSelect,
            PolylineSelect,
        ] {
            let fine = grid.snapping(Some(kind), 12., rect, size).unwrap();
            assert_eq!(fine.step, 2.);
            let offset = vec2(2.5, 0.);
            assert_eq!(
                fine.target(center + offset, egui::Modifiers::NONE),
                Some(center + vec2(2., 0.))
            );
            assert_eq!(
                fine.target(center + offset, egui::Modifiers::COMMAND),
                None
            );
            assert_eq!(
                fine.target(center + vec2(1., 0.), egui::Modifiers::NONE),
                None
            );
            let coarse = grid.snapping(Some(kind), 1., rect, size).unwrap();
            assert_eq!(coarse.step, 8.);
            assert_eq!(
                coarse.target(center + offset, egui::Modifiers::ALT),
                Some(center)
            );
            assert_eq!(
                coarse.target(vec2(-10., 0.), egui::Modifiers::NONE),
                None
            );
        }
        grid.toggle_visible();
        assert!(!grid.snap);
    }

    #[test]
    fn grid_visible_lines_track_origin_flips_and_pan_with_bounded_work() {
        let size = vec2(4096., 3000.);
        let rect = Rect::from_min_size(egui::pos2(20., 32.), vec2(800., 600.));
        let mut grid = Grid { visible: true, origin: 4, ..Default::default() };
        let mut view = View::default();
        for zoom in [0.0078, 0.2, 1., 12., 32.] {
            view.zoom = zoom;
            for angle in [0., 0.9, 2.1] {
                view.angle = angle;
                view.flip_horizontal = angle > 0.;
                view.flip_vertical = angle > 1.;
                view.pan = vec2(8., -6.);
                let mut count = 0;
                let mut center = 0;
                grid.lines(&view, rect, size, |[a, b], major| {
                    count += 1;
                    for p in [a, b] {
                        assert!(
                            p.x >= 0.
                                && p.x <= size.x
                                && p.y >= 0.
                                && p.y <= size.y
                        );
                        let roundtrip = view.document(
                            view.screen(p, rect, size),
                            rect,
                            size,
                        );
                        assert!((roundtrip - p).length() < 0.02);
                    }
                    let d = if a.x == b.x {
                        a.x - size.x / 2.
                    } else {
                        a.y - size.y / 2.
                    };
                    if d == 0. {
                        center += 1;
                        assert!(major);
                    }
                    assert_eq!(major, d % 100. == 0.);
                });
                assert!(count >= 2 && count <= 2048);
                assert_eq!(center, 2);
            }
        }
        grid.spacing = 2;
        grid.divisions = 16;
        let huge =
            Rect::from_center_size(egui::Pos2::ZERO, Vec2::splat(1_000_000.));
        let mut n = 0;
        grid.lines(&view, huge, size, |_, _| n += 1);
        assert!((1..=2048).contains(&n));
        grid.visible = false;
        grid.lines(&view, rect, size, |_, _| panic!("hidden grid"));
        grid.visible = true;
        grid.divisions = 0;
        assert!(!grid.validate());
        grid.lines(&view, rect, size, |_, _| panic!("invalid grid"));
    }
}
