//! Track borderless macOS palette headers without handing pointer ownership to
//! the OS move loop, so the main viewport can preview and commit a dock drop.
use eframe::egui::{self, Event, Id, Pos2, Rect, Vec2, ViewportCommand};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pointer {
    pub point: Pos2,
    pub released: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Output {
    pub pointer: Option<Pointer>,
    pub requested: Option<Rect>,
}
#[derive(Clone, Copy)]
struct Gesture {
    initial: Rect,
    anchor: Vec2,
    started: bool,
}
#[derive(Clone, Default)]
struct State {
    frame: Option<u64>,
    gesture: Option<Gesture>,
    output: Output,
}
fn state_id(ctx: &egui::Context) -> Id {
    Id::new(("native_palette_drag", ctx.viewport_id()))
}
pub(super) fn cancel(ctx: &egui::Context, viewport: egui::ViewportId) {
    let id = Id::new(("native_palette_drag", viewport));
    let state = ctx.data_mut(|data| data.remove_temp::<State>(id));
    if let Some(gesture) = state.and_then(|s| s.gesture).filter(|g| g.started) {
        ctx.send_viewport_cmd_to(
            viewport,
            ViewportCommand::OuterPosition(gesture.initial.min),
        );
    }
}
pub(super) fn track(ui: &egui::Ui, header: Rect) -> Option<Output> {
    let ctx = ui.ctx();
    let bounds = ui
        .input(|i| i.viewport().inner_rect)
        .filter(|r| r.is_finite() && r.is_positive());
    let Some(bounds) = bounds else {
        cancel(ctx, ctx.viewport_id());
        return None;
    };
    let id = state_id(ctx);
    let mut state = ctx.data(|d| d.get_temp::<State>(id)).unwrap_or_default();
    let frame = ctx.cumulative_frame_nr();
    if state.frame == Some(frame) {
        return Some(state.output);
    }
    state.frame = Some(frame);
    state.output.released_reset();
    let enabled = ui.is_enabled();
    // RawInput.focused is the final frame state. Respect an ordered release
    // before focus loss instead of cancelling a drop that already finished.
    let mut focused = ui.input(|i| {
        i.events
            .iter()
            .find_map(|e| match e {
                Event::WindowFocused(value) => Some(!*value),
                _ => None,
            })
            .unwrap_or(i.focused)
    });
    let press = ui.input(|i| {
        i.events.iter().find_map(|event| match event {
            Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } => Some(*pos),
            _ => None,
        })
    });
    let layer_matches = press.is_none_or(|pos| {
        ctx.layer_id_at(pos).is_none_or(|layer| layer == ui.layer_id())
    });
    let restore = |state: &mut State| {
        if state.output.pointer.is_some_and(|p| p.released) {
            return;
        }
        if let Some(gesture) = state.gesture.take().filter(|g| g.started) {
            state.output.requested = Some(gesture.initial);
        }
        state.output.pointer = None;
    };
    if !enabled || !focused {
        restore(&mut state);
    }
    let header = header.intersect(ctx.content_rect().shrink(6.));
    let mut escape = false;
    ui.input(|i| {
        for event in &i.events {
            match *event {
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } if enabled
                    && focused
                    && pos.is_finite()
                    && header.contains(pos)
                    && ui.clip_rect().contains(pos)
                    && layer_matches =>
                {
                    state.gesture = Some(Gesture {
                        initial: bounds,
                        anchor: pos.to_vec2(),
                        started: false,
                    });
                    state.output = Output::default();
                }
                Event::PointerMoved(pos)
                | Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if pos.is_finite() => {
                    if let Some(gesture) = &mut state.gesture {
                        let global = bounds.min + pos.to_vec2();
                        gesture.started |=
                            (global - gesture.initial.min - gesture.anchor)
                                .length_sq()
                                > 16.;
                        if gesture.started {
                            state.output.pointer = Some(Pointer {
                                point: global,
                                released: matches!(
                                    event,
                                    Event::PointerButton { .. }
                                ),
                            });
                            state.output.requested = Some(Rect::from_min_size(
                                global - gesture.anchor,
                                gesture.initial.size(),
                            ));
                        }
                    }
                    if matches!(event, Event::PointerButton { .. }) {
                        state.gesture = None;
                    }
                }
                Event::Key {
                    key: egui::Key::Escape, pressed: true, ..
                } => {
                    escape = state.gesture.is_some();
                    restore(&mut state);
                }
                Event::WindowFocused(value) => {
                    focused = value;
                    if !value {
                        restore(&mut state);
                    }
                }
                // mouseDragged can continue outside this NSView. Keep capture
                // until its release, Escape or focus loss, including PointerGone.
                _ => {}
            }
        }
        if state.gesture.is_some() && !i.pointer.primary_down() {
            restore(&mut state);
        }
    });
    if escape {
        ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        });
    }
    if let Some(rect) = state.output.requested {
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(rect.min));
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    let output = state.output;
    ctx.data_mut(|d| d.insert_temp(id, state));
    Some(output)
}
impl Output {
    fn released_reset(&mut self) {
        self.requested = None;
        if self.pointer.is_some_and(|p| p.released) {
            self.pointer = None;
        }
    }
}

#[cfg(test)]
mod tests;
