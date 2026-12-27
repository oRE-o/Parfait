//! Pan in screen axes. The center can travel to either edge of the rotated image.
use super::*;

pub(super) const THICKNESS: f32 = 14.;

#[derive(Clone, Copy)]
struct Grab {
    origin: f32,
    initial: f32,
    anchor: f32,
    auto_fit: bool,
}

impl Parfait {
    pub(super) fn canvas_scrollbars(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        rect: Rect,
        size: Vec2,
    ) -> bool {
        let enabled = ui.is_enabled()
            && !self.dialog_open()
            && !self.workspace.has_drag()
            && !self.workspace.resizing
            && !self.settings.bar_owns_pointer()
            && !self.navigator.owns_pointer
            && self.documents.active_session.editing.stroke.is_none()
            && !self.documents.active_session.layer_ui.list.owns_pointer()
            && !self.documents.active_session.view.canvas_gesture_active()
            && (self.tools.drag.is_none() || self.has_polyline_selection())
            && !crate::file_dialog::input_blocked(ui.ctx());
        let view = &mut self.documents.active_session.view;
        let (s, c) = view.angle.sin_cos();
        let span =
            (size * c.abs() + egui::vec2(size.y, size.x) * s.abs()) * view.zoom;
        let mut owns = false;
        ui.painter().rect_filled(
            Rect::from_min_max(rect.max, area.max),
            0.,
            ui.visuals().extreme_bg_color,
        );
        for axis in 0..2 {
            let mut track = area;
            track.min[1 - axis] = rect.max[1 - axis];
            track.max[axis] = rect.max[axis];
            let length = track.size()[axis];
            let visible = rect.size()[axis];
            let range = span[axis].max(1.);
            let thumb =
                (length * visible / (visible + range)).clamp(22., length - 2.);
            let travel = length - thumb;
            let id = ui.id().with(("canvas_scrollbar", axis));
            let response = ui.interact(
                track,
                id,
                if enabled {
                    egui::Sense::click_and_drag()
                } else {
                    egui::Sense::hover()
                },
            );
            let label = if axis == 0 {
                "가로 이동 · Scroll horizontally"
            } else {
                "세로 이동 · Scroll vertically"
            };
            let fraction = |pan: f32| (0.5 - pan / range).clamp(0., 1.);
            response.widget_info(|| {
                egui::WidgetInfo::slider(
                    enabled,
                    f64::from(fraction(view.pan[axis])),
                    label,
                )
            });
            let (origin, pos, down, escape, focused) = ui.input(|i| {
                (
                    i.pointer.press_origin(),
                    i.pointer.interact_pos(),
                    i.pointer.primary_down(),
                    i.key_pressed(Key::Escape),
                    i.focused,
                )
            });
            let mut grab = ui.data(|d| d.get_temp::<Grab>(id));
            if !enabled || !focused || escape {
                if let Some(g) = grab.take() {
                    owns = true;
                    if escape {
                        view.pan[axis] = g.initial;
                        view.set_auto_fit(g.auto_fit);
                    }
                }
            } else {
                if grab.is_none()
                    && (response.is_pointer_button_down_on()
                        && ui.input(|i| i.pointer.primary_pressed())
                        || response.clicked())
                    && let Some(start) =
                        origin.or(pos).filter(|p| track.contains(*p))
                {
                    let offset = start[axis] - track.min[axis];
                    let base = fraction(view.pan[axis]) * travel;
                    let anchor = if (base..=base + thumb).contains(&offset) {
                        view.pan[axis]
                    } else {
                        (0.5 - ((offset - thumb / 2.) / travel).clamp(0., 1.))
                            * range
                    };
                    grab = Some(Grab {
                        origin: start[axis],
                        initial: view.pan[axis],
                        anchor,
                        auto_fit: view.auto_fit,
                    });
                }
                if let Some(g) = grab {
                    owns = true;
                    if let Some(p) = pos {
                        let shift = (p[axis] - g.origin) / travel * range;
                        let limit = range * 0.5;
                        let next = (g.anchor - shift)
                            .clamp((-limit).min(g.anchor), limit.max(g.anchor));
                        let mut delta = Vec2::ZERO;
                        delta[axis] = next - view.pan[axis];
                        view.pan_by(delta);
                    }
                    if !down {
                        grab = None;
                    }
                }
            }
            ui.data_mut(|d| {
                if let Some(g) = grab {
                    d.insert_temp(id, g);
                } else {
                    d.remove::<Grab>(id);
                }
            });
            let mut handle = track;
            handle.min[axis] += fraction(view.pan[axis]) * travel;
            handle.max[axis] = handle.min[axis] + thumb;
            let fill = if grab.is_some() {
                ui.visuals().selection.stroke.color
            } else if response.hovered() && enabled {
                ui.visuals().strong_text_color()
            } else {
                ui.visuals().weak_text_color()
            };
            ui.painter().rect_filled(track, 0., ui.visuals().extreme_bg_color);
            ui.painter().rect_filled(handle.shrink(3.), 4., fill);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("canvas_thumb", axis)), handle)
            });
            response.on_hover_text(label);
        }
        owns
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::Command;

    #[test]
    fn bars_move_only_the_rotated_view_and_escape_restores_automatic_fit() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(512, 384);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let draw = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(620., 450.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
                },
            );
            out.textures_delta.clear();
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let thumb = |axis: usize| {
            ctx.data(|d| {
                d.get_temp::<Rect>(egui::Id::new(("canvas_thumb", axis)))
            })
            .unwrap()
        };
        let document = app.documents.active_session.document.clone();
        draw(&mut app, vec![]);
        let full = app.image_edit.canvas_rect.unwrap();
        let size = egui::vec2(512., 384.);
        let view = &mut app.documents.active_session.view;
        view.flip_horizontal = true;
        view.rotate_to(90_f32.to_radians());
        view.request_zoom(ViewZoom::Scale(2.));
        app.execute_command(Command::CanvasScrollbars, &ctx);
        assert!(app.command_selected(Command::CanvasScrollbars));
        for _ in 0..3 {
            draw(&mut app, vec![]);
        }
        let canvas = app.image_edit.canvas_rect.unwrap();
        assert_eq!(full.size() - canvas.size(), Vec2::splat(THICKNESS));
        for axis in 0usize..2 {
            let p = thumb(axis).center();
            let mut q = p;
            q[axis] += 50.;
            q[1 - axis] -= 90.;
            let old = app.documents.active_session.view.pan;
            draw(&mut app, vec![Event::PointerMoved(p), button(p, true)]);
            draw(&mut app, vec![Event::PointerMoved(q)]);
            draw(&mut app, vec![button(q, false)]);
            let pan = app.documents.active_session.view.pan;
            assert!(pan[axis] < old[axis] - 50., "{axis}: {old:?} {pan:?}");
            assert_eq!(pan[1 - axis], old[1 - axis]);
            assert!(app.documents.active_session.editing.stroke.is_none());
        }
        let center = app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        );
        app.execute_command(Command::CanvasScrollbars, &ctx);
        draw(&mut app, vec![]);
        assert_eq!(app.image_edit.canvas_rect.unwrap(), full);
        assert!(
            (center
                - app.documents.active_session.view.document(
                    full.center(),
                    full,
                    size
                ))
            .length()
                < 0.001
        );
        app.execute_command(Command::CanvasScrollbars, &ctx);
        app.documents.active_session.view.set_auto_fit(true);
        for _ in 0..3 {
            draw(&mut app, vec![]);
        }
        let p = thumb(0).center();
        let q = p + egui::vec2(30., 0.);
        draw(&mut app, vec![Event::PointerMoved(p), button(p, true)]);
        draw(&mut app, vec![Event::PointerMoved(q)]);
        assert!(!app.documents.active_session.view.auto_fit);
        draw(
            &mut app,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        draw(&mut app, vec![button(q, false)]);
        assert!(app.documents.active_session.view.auto_fit);
        assert_eq!(app.documents.active_session.view.pan, Vec2::ZERO);
        assert_eq!(document, app.documents.active_session.document);
        assert!(!app.documents.active_session.history.can_undo());
    }
}
