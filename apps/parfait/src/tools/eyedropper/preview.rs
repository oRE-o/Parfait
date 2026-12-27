//! Keep the ink unchanged until release. A gesture belongs to one canvas view.
use super::{Parfait, Reference, SampleSize, ToolKind, egui, sample};
use egui::{Color32, Pos2, Rect, Vec2};
use std::f32::consts::PI;

#[derive(Clone, Copy)]
pub(crate) struct Pick {
    kind: ToolKind,
    tool: Option<u64>,
    revision: u64,
    layer: usize,
    slot: u8,
    original: [u8; 3],
    size: SampleSize,
    reference: Reference,
    show: bool,
}

impl Pick {
    pub(crate) fn start(
        app: &Parfait,
        modifiers: egui::Modifiers,
    ) -> Option<Self> {
        let kind = match app.active_tool() {
            Some(kind @ (ToolKind::Picker | ToolKind::PickerLayer)) => kind,
            None if app.navigation_tool == 0
                && modifiers.alt
                && app.gesture_enabled(crate::settings::Gesture::Pick) =>
            {
                ToolKind::Picker
            }
            _ => return None,
        };
        let tool =
            app.tools.sampler_index(kind).map(|i| &app.tools.subtools[i]);
        let doc = &app.documents.active_session.document;
        let (inks, front) = app.drawing_inks();
        Some(Self {
            kind,
            tool: app.tools.active_id,
            revision: doc.revision,
            layer: doc.active,
            slot: app.tools.color_slot,
            original: inks[front],
            size: tool.map(|t| t.sample_size).unwrap_or_default(),
            reference: tool.map(|t| t.sampler).unwrap_or_default(),
            show: tool.is_none_or(|t| !t.hide_sample_ring),
        })
    }

    pub(crate) fn valid(self, app: &Parfait) -> bool {
        let doc = &app.documents.active_session.document;
        let (inks, front) = app.drawing_inks();
        self.revision == doc.revision
            && self.layer == doc.active
            && self.slot == app.tools.color_slot
            && self.tool == app.tools.active_id
            && self.original == inks[front]
    }

    pub(crate) fn color(self, app: &Parfait, p: Vec2) -> Option<[u8; 3]> {
        sample(
            &app.documents.active_session.document,
            p,
            self.kind,
            self.size,
            self.reference,
        )
    }

    pub(crate) fn paint(
        self,
        app: &Parfait,
        ui: &egui::Ui,
        rect: Rect,
        pos: Pos2,
        p: Vec2,
    ) {
        if !self.show || rect.width() < 104. || rect.height() < 130. {
            return;
        }
        let doc = &app.documents.active_session.document;
        if !p.is_finite()
            || p.x < 0.
            || p.y < 0.
            || p.x >= doc.width as f32
            || p.y >= doc.height as f32
        {
            return;
        }
        let color = self.color(app, p);
        let painter = ui.painter().with_clip_rect(rect);
        let center = rect.shrink2(egui::vec2(51., 62.)).clamp(
            pos + egui::vec2(
                0.,
                if pos.y - rect.top() > 119. { -68. } else { 68. },
            ),
        );
        let rgb = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b);
        painter.circle_filled(center, 46., Color32::from_black_alpha(175));
        // Two annular halves, candidate above and current drawing ink below.
        let mut mesh = egui::Mesh::default();
        for (start, tint) in [
            (PI, color.map(rgb).unwrap_or(Color32::GRAY)),
            (0., rgb(self.original)),
        ] {
            for step in 0..=32 {
                let v = Vec2::angled(start + PI * step as f32 / 32.);
                let base = mesh.vertices.len() as u32;
                mesh.colored_vertex(center + v * 32., tint);
                mesh.colored_vertex(center + v * 44., tint);
                if step > 0 {
                    mesh.add_triangle(base - 2, base - 1, base);
                    mesh.add_triangle(base, base - 1, base + 1);
                }
            }
        }
        painter.add(egui::Shape::mesh(mesh));
        for radius in [31., 44.5] {
            painter.circle_stroke(
                center,
                radius,
                (1., Color32::from_white_alpha(190)),
            );
        }
        // Magnify the visible image, retaining the orientation of the canvas.
        // Read only the 7x7 neighbourhood, regardless of the document size.
        let (x, y) = (p.x as u32, p.y as u32);
        let area = parfait_core::PixelRect {
            x0: x.saturating_sub(3),
            y0: y.saturating_sub(3),
            x1: (x + 4).min(doc.width),
            y1: (y + 4).min(doc.height),
        };
        let pixels = doc.composite_region(area);
        let view = &app.documents.active_session.view;
        let size = Vec2::new(doc.width as f32, doc.height as f32);
        let anchor = view.screen(Vec2::new(x as f32, y as f32), rect, size);
        let project = |point: Vec2| {
            center
                + (view.screen(point, rect, size) - anchor) * (6. / view.zoom)
        };
        let corners = [
            Vec2::new(-0.5, -0.5),
            Vec2::new(0.5, -0.5),
            Vec2::new(0.5, 0.5),
            Vec2::new(-0.5, 0.5),
        ];
        let mut grid = egui::Mesh::default();
        for (i, pixel) in pixels.chunks_exact(4).enumerate() {
            let width = area.x1 - area.x0;
            let col = area.x0 + i as u32 % width;
            let row = area.y0 + i as u32 / width;
            let background = if (col + row) % 2 == 0 { 170 } else { 225 };
            let a = u32::from(pixel[3]);
            let blend = |channel: u8| {
                ((u32::from(channel) * a + background * (255 - a) + 127) / 255)
                    as u8
            };
            let fill = Color32::from_rgb(
                blend(pixel[0]),
                blend(pixel[1]),
                blend(pixel[2]),
            );
            let base = grid.vertices.len() as u32;
            for delta in corners {
                grid.colored_vertex(
                    project(Vec2::new(col as f32, row as f32) + delta),
                    fill,
                );
            }
            grid.add_triangle(base, base + 1, base + 2);
            grid.add_triangle(base, base + 2, base + 3);
        }
        painter.add(egui::Shape::mesh(grid));
        let points =
            corners.map(|delta| project(Vec2::new(x as f32, y as f32) + delta));
        for stroke in [(2.5, Color32::BLACK), (1., Color32::WHITE)] {
            painter.add(egui::Shape::closed_line(points.to_vec(), stroke));
        }
        let label = color
            .map(crate::color_settings::hex)
            .unwrap_or_else(|| "투명".into());
        let y_offset = if center.y > pos.y { 51. } else { -51. };
        let tag = Rect::from_center_size(
            center + egui::vec2(0., y_offset),
            egui::vec2(76., 19.),
        );
        painter.rect_filled(tag, 4., Color32::from_black_alpha(220));
        painter.text(
            tag.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.),
            Color32::WHITE,
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("picker_ring"),
                (center, color, self.original),
            )
        });
    }
}
