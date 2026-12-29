//! Pointer capture is determined by the initial hit. Dragging across the
//! other region must never change which channels the stylus is editing.
use super::*;
use egui::{Event, Key, PointerButton};

#[derive(Clone, Copy)]
enum Target {
    Hue,
    Square,
}

#[derive(Clone, Copy)]
struct Gesture {
    target: Target,
    original: [f32; 3],
    transparent: bool,
}

pub(super) fn input(
    ui: &mut egui::Ui,
    response: &egui::Response,
    channels: &mut [f32; 3],
    square: Rect,
    inner: f32,
    outer: f32,
    transparent: bool,
) -> bool {
    let id = response.id.with("wheel_capture");
    let mut gesture = ui.data(|data| data.get_temp::<Gesture>(id));
    let enabled = ui.is_enabled() && ui.input(|i| i.focused);
    if !enabled {
        ui.data_mut(|d| d.remove::<Gesture>(id));
        return false;
    }
    let transform = ui.ctx().layer_transform_from_global(ui.layer_id());
    let local = |p| transform.map_or(p, |t| t * p);
    let center = square.center();
    let hit = |pos: Pos2| {
        let distance = pos.distance(center);
        if square.contains(pos) {
            Some(Target::Square)
        } else if (inner - 3. ..=outer + 4.).contains(&distance) {
            Some(Target::Hue)
        } else {
            None
        }
    };
    // Query the layer outside input() to avoid re-entering the context lock.
    let press = ui.input(|i| {
        i.events.iter().rev().find_map(|e| match e {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                ..
            } => Some(*pos),
            _ => None,
        })
    });
    let exposed = press.is_none_or(|p| {
        ui.ctx().layer_id_at(p).is_none_or(|layer| layer == ui.layer_id())
    });
    let mut touched = false;
    let mut restore_transparent = false;
    ui.input(|i| {
        for event in &i.events {
            let (pos, release) = match *event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    ..
                } => {
                    let point = local(pos);
                    gesture = None;
                    if exposed
                        && response.interact_rect.contains(point)
                        && let Some(target) = hit(point)
                    {
                        gesture = Some(Gesture {
                            target,
                            original: *channels,
                            transparent,
                        });
                        touched = true;
                    }
                    (point, false)
                }
                Event::PointerMoved(pos) => (local(pos), false),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    ..
                } => (local(pos), true),
                Event::PointerGone | Event::WindowFocused(false) => {
                    gesture = None;
                    continue;
                }
                Event::Key { key: Key::Escape, pressed: true, .. } => {
                    if let Some(drag) = gesture.take() {
                        *channels = drag.original;
                        restore_transparent = drag.transparent;
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(drag) = gesture else { continue };
            let delta = pos - center;
            if delta.is_finite() {
                match drag.target {
                    Target::Square => {
                        channels[1] =
                            (0.5 + delta.x / square.width()).clamp(0., 1.);
                        channels[2] =
                            (0.5 - delta.y / square.height()).clamp(0., 1.);
                    }
                    Target::Hue if delta.length_sq() > 0.01 => {
                        channels[0] = (delta.angle() / std::f32::consts::TAU)
                            .rem_euclid(1.);
                    }
                    _ => {}
                }
            }
            if release {
                gesture = None;
            }
        }
        if !i.pointer.primary_down() {
            gesture = None;
        }
    });
    ui.data_mut(|d| {
        if let Some(g) = gesture {
            d.insert_temp(id, g);
        } else {
            d.remove::<Gesture>(id);
        }
    });
    if gesture.is_some() || response.hover_pos().and_then(hit).is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    if touched {
        // Leave single-key drawing shortcuts available after a pen or mouse tap.
        response.surrender_focus();
    }
    if response.has_focus() && gesture.is_none() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        let [h, s, v] = channels;
        ui.input_mut(|i| {
            i.events.retain(|event| {
                let Event::Key { key, pressed: true, modifiers, .. } = event
                else {
                    return true;
                };
                if !modifiers.is_none() && !modifiers.shift_only() {
                    return true;
                }
                let step = if modifiers.shift { 10. } else { 1. };
                match key {
                    Key::ArrowLeft => *s = (*s - step / 100.).max(0.),
                    Key::ArrowRight => *s = (*s + step / 100.).min(1.),
                    Key::ArrowDown => *v = (*v - step / 100.).max(0.),
                    Key::ArrowUp => *v = (*v + step / 100.).min(1.),
                    Key::PageDown => *h = (*h - step / 360.).rem_euclid(1.),
                    Key::PageUp => *h = (*h + step / 360.).rem_euclid(1.),
                    _ => return true,
                }
                false
            });
        });
        ui.painter().rect_stroke(
            response.rect,
            5.,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
    restore_transparent
}
