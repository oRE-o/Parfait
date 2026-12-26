//! Child windows keep their viewport IDs when switching layouts. The first
//! report from the OS can still describe the previous position or size.
use super::{Location, Placement, Workspace, egui};
use egui::{Rect, ViewportCommand};
use std::time::Duration;

#[derive(Clone, Copy, Default)]
pub(super) struct Pending {
    deadline: Option<f64>,
}

impl Workspace {
    pub(super) fn prepare_window_restore(&mut self, previous: &Self) {
        for item in &mut self.panels {
            if !item.visible
                || item.location != Location::Window
                || item.window_rect.is_none()
            {
                continue;
            }
            let unchanged = previous.panels.iter().any(|old| {
                old.palette == item.palette
                    && old.visible
                    && old.location == Location::Window
                    && old.window_rect == item.window_rect
                    && old.collapsed == item.collapsed
            });
            if !unchanged {
                item.restore = Some(Pending::default());
            }
        }
    }
}

impl Placement {
    pub(super) fn observe_native_rect(&mut self, ctx: &egui::Context) {
        let (reported, now, interacting) = ctx.input(|i| {
            (
                i.viewport()
                    .inner_rect
                    .filter(|r| r.is_finite() && r.is_positive()),
                i.time,
                i.pointer.any_down() || i.pointer.any_pressed(),
            )
        });
        if let (Some(pending), Some([x, y, w, h])) =
            (&mut self.restore, self.window_rect)
            && !interacting
        {
            let target = Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(w, if self.collapsed { 23. } else { h }),
            );
            let arrived = reported.is_some_and(|r| {
                (r.min - target.min).length() <= 1.5
                    && (r.size() - target.size()).length() <= 1.5
            });
            if !arrived {
                // Send once, then let the window manager constrain the target.
                // Never pin the palette if the OS clamps it to a visible display.
                if pending.deadline.is_none() {
                    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(
                        target.min,
                    ));
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(
                        target.size(),
                    ));
                    pending.deadline = Some(now + 0.35);
                }
                if pending.deadline.is_some_and(|until| now < until) {
                    ctx.request_repaint_after(Duration::from_millis(32));
                    return;
                }
            }
        }
        self.restore = None;
        let Some(r) = reported else {
            return;
        };
        // Preserve expanded height through collapsed and transient reports.
        let expanded = if !self.collapsed && r.height() >= 89. {
            r.height()
        } else {
            self.window_rect
                .filter(|rect| rect[3] >= 89.)
                .map_or(self.height + 29., |rect| rect[3])
        };
        self.window_rect = Some([
            r.left(),
            r.top(),
            r.width().max(self.palette.minimum_width()),
            expanded,
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Palette;

    fn report(
        ctx: &egui::Context,
        item: &mut Placement,
        time: f64,
        rect: [f32; 4],
        pressed: bool,
    ) -> Vec<ViewportCommand> {
        let viewport = item.palette.viewport_id();
        let mut input = egui::RawInput {
            viewport_id: viewport,
            time: Some(time),
            ..Default::default()
        };
        let info = input.viewports.entry(viewport).or_default();
        info.parent = Some(egui::ViewportId::ROOT);
        info.inner_rect = Some(Rect::from_min_size(
            egui::pos2(rect[0], rect[1]),
            egui::vec2(rect[2], rect[3]),
        ));
        if pressed {
            input.events.push(egui::Event::PointerButton {
                pos: egui::pos2(5., 5.),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        let mut out =
            ctx.run_ui(input, |ui| item.observe_native_rect(ui.ctx()));
        out.textures_delta.clear();
        out.viewport_output.remove(&viewport).unwrap().commands
    }

    #[test]
    fn stale_geometry_waits_for_saved_target_and_releases_on_clamp_or_drag() {
        let ctx = egui::Context::default();
        let old = [100., 70., 240., 320.];
        let target = [-330., 150., 270., 400.];
        let mut a = Workspace::default();
        a.panels[0].location = Location::Window;
        a.panels[0].window_rect = Some(old);
        let mut b = a.clone();
        b.panels[0].window_rect = Some(target);
        b.prepare_window_restore(&a);
        let p = &mut b.panels[0];
        assert_eq!(p.palette, Palette::Brushes);
        let commands = report(&ctx, p, 1., old, false);
        assert!(commands.contains(&ViewportCommand::OuterPosition(
            egui::pos2(-330., 150.)
        )));
        assert!(
            commands
                .contains(&ViewportCommand::InnerSize(egui::vec2(270., 400.)))
        );
        assert_eq!(p.window_rect, Some(target));
        let commands = report(&ctx, p, 1.05, [-330., 150., 240., 320.], false);
        assert!(!commands.iter().any(|c| matches!(
            c,
            ViewportCommand::OuterPosition(_) | ViewportCommand::InnerSize(_)
        )));
        assert_eq!(p.window_rect, Some(target));
        report(&ctx, p, 1.1, target, false);
        assert!(p.restore.is_none());
        p.collapsed = true;
        b.prepare_window_restore(&a);
        let p = &mut b.panels[0];
        let commands = report(&ctx, p, 2., old, false);
        assert!(
            commands
                .contains(&ViewportCommand::InnerSize(egui::vec2(270., 23.)))
        );
        report(&ctx, p, 2.5, [0., 150., 270., 23.], false);
        assert!(p.restore.is_none());
        assert_eq!(p.window_rect, Some([0., 150., 270., 400.]));
        a.prepare_window_restore(&b);
        let p = &mut a.panels[0];
        report(&ctx, p, 3., target, true);
        assert!(p.restore.is_none());
        assert_eq!(p.window_rect, Some(target));
    }
}
