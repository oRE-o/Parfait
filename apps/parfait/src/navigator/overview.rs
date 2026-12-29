//! Keep the locator legible over both dark and light artwork. All geometry
//! here is in the preview's point space, independent of the backing texture.
use super::clipped_frame;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

/// Four adjoining quads around the actual (unclipped) viewport. A rectangle
/// aligned with its axes and wider than the image diagonal covers every
/// possible corner when the viewport intersects the image. Reflections just
/// reverse the winding. Scissoring the mesh avoids seams at the image edge.
fn surround(points: [Pos2; 4], image: Rect) -> Option<egui::Mesh> {
    let center = points[0] + (points[2] - points[0]) * 0.5;
    let distance = center.distance(image.center()) + image.size().length();
    let half_x = (points[1] - points[0]) * 0.5;
    let half_y = (points[3] - points[0]) * 0.5;
    if !distance.is_finite()
        || half_x.length_sq().min(half_y.length_sq()) < 1e-10
    {
        return None;
    }
    let x = half_x.normalized() * (distance + half_x.length());
    let y = half_y.normalized() * (distance + half_y.length());
    let mut mesh = egui::Mesh::default();
    let shade = Color32::from_black_alpha(108);
    for (inner, delta) in points.into_iter().zip([-x - y, x - y, x + y, y - x])
    {
        mesh.colored_vertex(inner, shade);
        mesh.colored_vertex(center + delta, shade);
    }
    for i in [0, 2, 4, 6] {
        let j = (i + 2) % 8;
        mesh.add_triangle(i, i + 1, j);
        mesh.add_triangle(j, i + 1, j + 1);
    }
    Some(mesh)
}

pub(super) fn locator(
    ui: &egui::Ui,
    painter: &egui::Painter,
    image: Rect,
    points: [Pos2; 4],
) {
    if !image.is_positive() || !points.iter().all(|p| p.is_finite()) {
        return;
    }
    let frame = clipped_frame(points, image);
    let painter = painter.with_clip_rect(image.intersect(ui.clip_rect()));
    let classic = crate::theme::classic_defaults(ui);
    if frame.len() < 3 {
        if !classic {
            painter.rect_filled(image, 0., Color32::from_black_alpha(108));
        }
        return;
    }
    let color = if classic {
        Color32::from_rgb(235, 73, 73)
    } else {
        // At fit the complete image is already visible. Avoid tinting even
        // one row of artwork with an outline along the paper edge.
        if frame.len() == 4
            && frame.iter().all(|p| {
                (p.x - image.left()).abs().min((p.x - image.right()).abs())
                    < 0.01
                    && (p.y - image.top())
                        .abs()
                        .min((p.y - image.bottom()).abs())
                        < 0.01
            })
        {
            return;
        }
        if let Some(mesh) = surround(points, image) {
            painter.add(mesh);
        }
        ui.visuals().selection.stroke.color
    };
    painter.add(egui::Shape::closed_line(
        frame.clone(),
        Stroke::new(3., Color32::from_black_alpha(205)),
    ));
    painter.add(egui::Shape::closed_line(frame, Stroke::new(1.4, color)));
}

/// Only use empty letterboxing. Tall artwork and short palettes get the
/// entire available area, with no permanent overlay covering the drawing.
impl super::Parfait {
    pub(super) fn overview_scale(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        image: Rect,
        menu: Rect,
        id: egui::Id,
    ) {
        let gap = image.top() - rect.top();
        if gap < 20. || crate::theme::classic_defaults(ui) {
            return;
        }
        let view = &self.documents.active_session.view;
        let angle = view.angle_degrees();
        let zoom = view.zoom * 100.;
        let mut text = format!("{zoom:.1}%");
        if angle.abs() >= 0.05 {
            text.push_str(&format!("   /   {angle:.1}°"));
        }
        let ink = ui.visuals().text_color();
        let label = ui.painter().layout_no_wrap(
            text,
            egui::FontId::proportional(12.),
            ink,
        );
        let width = label.size().x + 28.;
        if width > menu.left() - rect.left() - 2. || label.size().y > gap {
            return;
        }
        let button = Rect::from_min_size(rect.min, egui::vec2(width, 20.));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(button));
        if !self.navigator_input_enabled(ui) {
            child.disable();
        }
        let response =
            child.interact(button, id.with("button"), egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                child.is_enabled(),
                format!("배율 단계 {zoom:.1}%"),
            )
        });
        let open = egui::Popup::is_id_open(ui.ctx(), id);
        let accent = ui.visuals().selection.stroke.color;
        if response.hovered() || open || response.has_focus() {
            child.painter().rect_filled(
                button,
                4.,
                ui.visuals().selection.bg_fill,
            );
            if response.has_focus() {
                child.painter().rect_stroke(
                    button,
                    4.,
                    Stroke::new(1., accent),
                    egui::StrokeKind::Inside,
                );
            }
        }
        child.painter().galley(
            button.left_center() + egui::vec2(6., -label.size().y * 0.5),
            label,
            ink,
        );
        let c = button.right_center() - egui::vec2(10., 1.);
        child.painter().add(egui::Shape::line(
            vec![
                c - egui::vec2(3., 1.),
                c + egui::vec2(0., 2.),
                c + egui::vec2(3., -1.),
            ],
            Stroke::new(1.5, accent),
        ));
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("navigator_scale_menu"), button)
        });
        self.own_navigator_control(&response);
        let response = response.on_hover_text("배율 단계 · Zoom presets");
        if ui
            .data_mut(|d| {
                d.remove_temp::<bool>(egui::Id::new("capture_scale_menu"))
            })
            .unwrap_or(false)
        {
            egui::Popup::open_id(ui.ctx(), id);
        }
        self.navigator.owns_pointer |= egui::Popup::menu(&response)
            .id(id)
            .show(|ui| {
                self.zoom_choices(ui);
            })
            .is_some();
    }
}

#[test]
fn shade_covers_only_the_outside_under_rotation_and_reflection() {
    let image =
        Rect::from_min_size(egui::pos2(12., 11.), egui::vec2(140., 100.));
    for center in [image.center(), image.left_top(), image.right_center()] {
        for flip in [1., -1.] {
            let x = egui::vec2(20., 15.) * flip;
            let y = egui::vec2(-9., 12.);
            let points = [-x - y, x - y, x + y, y - x].map(|v| center + v);
            let mesh = surround(points, image).unwrap();
            assert_eq!(mesh.vertices.len(), 8);
            for i in 0..2 {
                let unit = [x.normalized(), y.normalized()][i];
                let extent = (mesh.vertices[1].pos - center).dot(unit).abs();
                for point in [
                    image.left_top(),
                    image.right_top(),
                    image.left_bottom(),
                    image.right_bottom(),
                ] {
                    assert!((point - center).dot(unit).abs() < extent);
                }
            }
            for triangle in mesh.indices.chunks_exact(3) {
                let vertices = triangle
                    .iter()
                    .map(|index| mesh.vertices[*index as usize].pos - center);
                assert!([x, -x, y, -y].into_iter().any(|edge| {
                    vertices
                        .clone()
                        .all(|p| p.dot(edge) >= edge.length_sq() - 0.001)
                }));
            }
        }
    }
    assert!(surround([image.center(); 4], image).is_none());
}
