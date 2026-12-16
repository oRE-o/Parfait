//! macOS winit 0.30 does not implement drag_resize_window. Track window
//! geometry locally, including press/move/release delivered in one UI frame.
use eframe::egui::{
    self, CursorIcon, Event, Id, Pos2, Rect, ResizeDirection, Vec2,
};

#[derive(Clone, Copy)]
struct Drag {
    initial: Rect,
    origin: Pos2,
    direction: ResizeDirection,
    cursor: CursorIcon,
}

#[derive(Clone, Default)]
struct State {
    frame: Option<u64>,
    drag: Option<Drag>,
    requested: Option<Rect>,
}

fn state_id(ctx: &egui::Context) -> Id {
    Id::new(("native_window_resize", ctx.viewport_id()))
}

pub(super) fn cancel(ctx: &egui::Context) {
    let id = state_id(ctx);
    ctx.data_mut(|data| data.remove::<State>(id));
}

fn resized(
    initial: Rect,
    delta: Vec2,
    direction: ResizeDirection,
    minimum: Vec2,
    maximum: Vec2,
) -> Rect {
    use ResizeDirection::*;
    let west = matches!(direction, West | NorthWest | SouthWest);
    let east = matches!(direction, East | NorthEast | SouthEast);
    let north = matches!(direction, North | NorthWest | NorthEast);
    let south = matches!(direction, South | SouthWest | SouthEast);
    let mut size = initial.size();
    let minimum = minimum.max(Vec2::splat(1.));
    let maximum = maximum.max(minimum);
    if west || east {
        size.x = (size.x + if west { -delta.x } else { delta.x })
            .clamp(minimum.x, maximum.x);
    }
    if north || south {
        size.y = (size.y + if north { -delta.y } else { delta.y })
            .clamp(minimum.y, maximum.y);
    }
    Rect::from_min_size(
        Pos2::new(
            if west { initial.right() - size.x } else { initial.left() },
            if north { initial.bottom() - size.y } else { initial.top() },
        ),
        size,
    )
}

pub(super) fn track(
    ui: &egui::Ui,
    edges: &[(Rect, ResizeDirection, CursorIcon)],
    minimum: Vec2,
    maximum: Vec2,
) -> Option<Rect> {
    let ctx = ui.ctx();
    let id = state_id(ctx);
    let mut state =
        ctx.data(|data| data.get_temp::<State>(id)).unwrap_or_default();
    let frame = ctx.cumulative_frame_nr();
    if state.frame == Some(frame) {
        return state.requested;
    }
    state.frame = Some(frame);
    state.requested = None;
    let bounds = ui.input(|input| input.viewport().inner_rect);
    let Some(bounds) = bounds.filter(|r| r.is_finite() && r.is_positive())
    else {
        cancel(ctx);
        return None;
    };
    let enabled = ui.is_enabled() && ui.input(|input| input.focused);
    let press = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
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
    if !enabled {
        state.drag = None;
    }
    ui.input(|input| {
        for event in &input.events {
            match *event {
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } if enabled
                    && layer_matches
                    && pos.is_finite()
                    && ui.clip_rect().contains(pos) =>
                {
                    if let Some(&(_, direction, cursor)) =
                        edges.iter().find(|(rect, _, _)| rect.contains(pos))
                    {
                        state.drag = Some(Drag {
                            initial: bounds,
                            origin: bounds.min + pos.to_vec2(),
                            direction,
                            cursor,
                        });
                    }
                }
                Event::PointerMoved(pos)
                | Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } if pos.is_finite() => {
                    if let Some(drag) = state.drag {
                        // Local coordinates change when resizing north/west.
                        // Convert every event through the reported OS origin.
                        let delta = bounds.min + pos.to_vec2() - drag.origin;
                        state.requested = Some(resized(
                            drag.initial,
                            delta,
                            drag.direction,
                            minimum,
                            maximum,
                        ));
                    }
                    if matches!(event, Event::PointerButton { .. }) {
                        state.drag = None;
                    }
                }
                Event::WindowFocused(false)
                | Event::Key {
                    key: egui::Key::Escape, pressed: true, ..
                } => {
                    state.drag = None;
                    state.requested = None;
                }
                _ => {}
            }
        }
        if !input.pointer.primary_down() {
            state.drag = None;
        }
    });
    if let Some(drag) = state.drag {
        ctx.set_cursor_icon(drag.cursor);
    }
    let requested = state.requested;
    ctx.data_mut(|data| data.insert_temp(id, state));
    requested
}

#[cfg(test)]
mod tests;
