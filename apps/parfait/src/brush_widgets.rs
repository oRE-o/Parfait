use eframe::egui::{self, Rect, Response, Sense, Stroke};
use std::ops::RangeInclusive;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterLayout {
    Palette,
    Detail,
}

pub struct Parameter<'a> {
    pub label: &'a str,
    pub range: RangeInclusive<f32>,
    pub decimals: usize,
    pub unit: &'a str,
    pub logarithmic: bool,
    pub dynamics: Option<bool>,
    pub layout: ParameterLayout,
}

pub struct ParameterResponse {
    pub response: Response,
    pub dynamics_clicked: bool,
}

struct ParameterGeometry {
    number: Rect,
    track: Rect,
    track_hit: Rect,
    arrows: Rect,
    dynamics: Rect,
}

impl ParameterLayout {
    fn height(self) -> f32 {
        match self {
            Self::Palette => 28.,
            Self::Detail => 36.,
        }
    }

    fn geometry(self, rect: Rect) -> ParameterGeometry {
        let right = rect.right() - 2.;
        // Keep a fixed dynamics column, including rows without that control.
        let number_right = right - 36.;
        let (
            number_width,
            top,
            bottom,
            track_top,
            dynamics_top,
            dynamics_height,
        ) = match self {
            Self::Palette => (45., 1., 23., 19., 1., 23.),
            Self::Detail => (49., 1., 22., 27., 1., 23.),
        };
        let number = Rect::from_min_max(
            egui::pos2(number_right - number_width, rect.top() + top),
            egui::pos2(number_right, rect.top() + bottom),
        );
        let track = Rect::from_min_max(
            rect.min + egui::vec2(8., track_top),
            egui::pos2(
                if self == Self::Palette {
                    (number.left() - 12.).min(rect.left() + 100.)
                } else {
                    right - 26.
                },
                rect.top() + track_top + 5.,
            ),
        );
        let track_hit = Rect::from_min_max(
            egui::pos2(
                track.left() - 1.,
                track.top() - if self == Self::Palette { 2. } else { 4. },
            ),
            egui::pos2(track.right() + 1., rect.bottom() - 1.),
        );
        ParameterGeometry {
            number,
            track,
            track_hit,
            arrows: Rect::from_min_max(
                egui::pos2(number_right + 1., rect.top() + top),
                egui::pos2(number_right + 14., rect.top() + bottom),
            ),
            dynamics: Rect::from_min_size(
                egui::pos2(right - 19., rect.top() + dynamics_top),
                egui::vec2(19., dynamics_height),
            ),
        }
    }
}

fn fraction(value: f32, range: &RangeInclusive<f32>, logarithmic: bool) -> f32 {
    let minimum = *range.start();
    let maximum = *range.end();
    if logarithmic {
        (value.clamp(minimum, maximum) / minimum).ln()
            / (maximum / minimum).ln()
    } else {
        (value.clamp(minimum, maximum) - minimum) / (maximum - minimum)
    }
}

fn from_fraction(
    fraction: f32,
    range: &RangeInclusive<f32>,
    logarithmic: bool,
) -> f32 {
    let minimum = *range.start();
    let maximum = *range.end();
    let fraction = fraction.clamp(0., 1.);
    if logarithmic {
        minimum * (maximum / minimum).powf(fraction)
    } else {
        minimum + fraction * (maximum - minimum)
    }
}

// Preserve keyboard/accessibility activation, but require actual pointer presses
// and releases inside these small controls rather than egui's nearest target.
fn exact_clicked(ui: &egui::Ui, response: &Response) -> bool {
    let admitted = crate::widgets::track_pointer_in(
        ui,
        response.id.with("exact_click"),
        response.rect,
        response.rect,
    )
    .is_some();
    response.clicked()
        && (!response.clicked_by(egui::PointerButton::Primary)
            || (admitted
                && response.interact_pointer_pos().is_some_and(|point| {
                    response.rect.contains(point)
                        && ui.clip_rect().contains(point)
                })))
}

fn chevron(ui: &mut egui::Ui, rect: Rect, upward: bool, label: &str) -> bool {
    let response = ui.interact(rect, ui.id().with(upward), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            label,
        )
    });
    let visuals = ui.style().interact(&response);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 1., visuals.bg_fill);
    }
    let center = rect.center();
    let direction = if upward { -1. } else { 1. };
    ui.painter().add(egui::Shape::line(
        vec![
            center + egui::vec2(-3.5, -direction * 1.5),
            center + egui::vec2(0., direction * 1.5),
            center + egui::vec2(3.5, -direction * 1.5),
        ],
        Stroke::new(1., visuals.text_color()),
    ));
    let clicked = exact_clicked(ui, &response);
    response.on_hover_text(label);
    clicked
}

impl Parameter<'_> {
    pub(crate) fn step(&self) -> f32 {
        10_f32.powi(-(self.decimals as i32))
    }
    pub(crate) fn fraction(&self, value: f32) -> f32 {
        fraction(value, &self.range, self.logarithmic)
    }
    pub(crate) fn track_input(
        &self,
        ui: &mut egui::Ui,
        value: &mut f32,
        track: Rect,
        hit: Rect,
        vertical: bool,
    ) -> Response {
        let slider =
            ui.interact(hit, ui.id().with("bar"), Sense::click_and_drag());
        // egui may select the closest small widget outside its exact rectangle.
        // The ordered tracker alone admits presses, clips them and keeps drag state.
        if let Some(f) =
            crate::widgets::track_axis(ui, slider.id, track, hit, vertical)
        {
            *value = from_fraction(f, &self.range, self.logarithmic);
            let multiplier = 10_f32.powi(self.decimals as i32);
            *value = (*value * multiplier).round() / multiplier;
            slider.request_focus();
        }
        if slider.clicked() && !slider.clicked_by(egui::PointerButton::Primary)
        {
            slider.request_focus();
        }
        let step = self.step();
        if ui.is_enabled() && slider.has_focus() {
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    slider.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            ui.input_mut(|input| {
                for (key, delta) in [
                    (egui::Key::ArrowRight, step),
                    (egui::Key::ArrowUp, step),
                    (egui::Key::ArrowLeft, -step),
                    (egui::Key::ArrowDown, -step),
                ] {
                    if input.consume_key(egui::Modifiers::SHIFT, key) {
                        *value += delta * 10.;
                    } else if input.consume_key(egui::Modifiers::NONE, key) {
                        *value += delta;
                    }
                }
                if input.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                    *value = *self.range.start();
                }
                if input.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                    *value = *self.range.end();
                }
            });
        }
        *value = value.clamp(*self.range.start(), *self.range.end());
        slider.widget_info(|| {
            egui::WidgetInfo::slider(
                ui.is_enabled(),
                f64::from(*value),
                self.label,
            )
        });

        slider
    }
}

pub fn parameter(
    ui: &mut egui::Ui,
    value: &mut f32,
    options: Parameter<'_>,
) -> ParameterResponse {
    let original = *value;
    let (rect, mut response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), options.layout.height()),
        Sense::hover(),
    );
    let geometry = options.layout.geometry(rect);
    let number_rect = geometry.number;
    let mut label = egui::text::LayoutJob::simple_singleline(
        options.label.to_owned(),
        egui::FontId::proportional(11.5),
        ui.visuals().strong_text_color(),
    );
    label.wrap = egui::text::TextWrapping::truncate_at_width(
        (number_rect.left() - rect.left() - 12.).max(1.),
    );
    let galley = ui.painter().layout_job(label);
    ui.painter().galley(
        rect.min + egui::vec2(6., 3.),
        galley,
        ui.visuals().strong_text_color(),
    );
    let track = geometry.track;
    let slider =
        options.track_input(ui, value, track, geometry.track_hit, false);
    let step = options.step();
    let border = if slider.hovered() || slider.has_focus() {
        crate::theme::tone(ui, 185, ui.visuals().selection.stroke.color)
    } else {
        crate::theme::tone(
            ui,
            126,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        )
    };
    let filled = Rect::from_min_max(
        track.min,
        egui::pos2(
            track.left() + track.width() * options.fraction(*value),
            track.bottom(),
        ),
    );
    ui.painter().rect_filled(
        filled,
        ui.visuals().widgets.inactive.corner_radius,
        crate::theme::tone(ui, 88, ui.visuals().selection.stroke.color),
    );
    ui.painter().rect_stroke(
        track,
        ui.visuals().widgets.inactive.corner_radius,
        Stroke::new(0.7, border),
        egui::StrokeKind::Inside,
    );
    let caption = if options.unit.trim().is_empty() {
        options.label.to_owned()
    } else {
        format!("{} ({})", options.label, options.unit.trim())
    };
    slider.on_hover_text(format!(
        "{caption}\n드래그 또는 방향키로 조절 · Shift+방향키는 10배"
    ));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(number_rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
        |ui| {
            // Detail rows can inherit taller pin buttons; the number editor
            // must remain inside its own target above the slider.
            ui.spacing_mut().interact_size.y = number_rect.height();
            ui.set_clip_rect(number_rect.intersect(ui.clip_rect()));
            ui.style_mut().override_font_id =
                Some(egui::FontId::proportional(13.));
            ui.visuals_mut().button_frame = false;
            ui.add_sized(
                number_rect.size(),
                egui::DragValue::new(value)
                    .range(options.range.clone())
                    .update_while_editing(false)
                    .speed(step)
                    .fixed_decimals(options.decimals),
            )
            .on_hover_text(format!(
                "{caption}\n드래그로 조절 · 클릭하여 숫자 입력"
            ));
        },
    );
    let arrows = geometry.arrows;
    if chevron(
        ui,
        Rect::from_min_max(arrows.min, arrows.right_center()),
        true,
        &format!("{} 높이기", options.label),
    ) {
        *value += step;
    }
    if chevron(
        ui,
        Rect::from_min_max(arrows.left_center(), arrows.max),
        false,
        &format!("{} 낮추기", options.label),
    ) {
        *value -= step;
    }
    let mut dynamics_clicked = false;
    if let Some(active) = options.dynamics {
        let button_rect = geometry.dynamics;
        let button =
            ui.interact(button_rect, ui.id().with("dynamics"), Sense::click());
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new(("parameter_dynamics", options.label)),
                button_rect,
            )
        });
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("{} 필압 설정", options.label),
            )
        });
        let visuals = ui.style().interact(&button);
        ui.painter().rect(
            button_rect,
            2.,
            if button.hovered() || button.has_focus() {
                visuals.bg_fill
            } else {
                crate::theme::tone(
                    ui,
                    76,
                    ui.visuals().widgets.inactive.bg_fill,
                )
            },
            Stroke::new(
                if button.has_focus() { 1.2 } else { 0.7 },
                if button.has_focus() {
                    ui.visuals().selection.stroke.color
                } else {
                    crate::theme::tone(
                        ui,
                        130,
                        ui.visuals().widgets.noninteractive.bg_stroke.color,
                    )
                },
            ),
            egui::StrokeKind::Inside,
        );
        let center = button_rect.center();
        let ink = Stroke::new(1.2, visuals.text_color());
        if active {
            ui.painter().line_segment(
                [center + egui::vec2(0., -6.), center + egui::vec2(0., 3.)],
                ink,
            );
            ui.painter().add(egui::Shape::line(
                vec![
                    center + egui::vec2(-3., 0.),
                    center + egui::vec2(0., 3.),
                    center + egui::vec2(3., 0.),
                ],
                ink,
            ));
            ui.painter().line_segment(
                [center + egui::vec2(-5., 6.), center + egui::vec2(5., 6.)],
                ink,
            );
        } else {
            ui.painter().rect_stroke(
                Rect::from_center_size(center, egui::vec2(9., 10.)),
                1.,
                ink,
                egui::StrokeKind::Inside,
            );
            ui.painter().line_segment(
                [center + egui::vec2(-4., 5.), center + egui::vec2(4., -5.)],
                ink,
            );
        }
        dynamics_clicked = exact_clicked(ui, &button);
        button.on_hover_text(format!(
            "{} 필압 설정 · 현재 {}",
            options.label,
            if active { "사용" } else { "사용 안 함" }
        ));
    }
    *value = value.clamp(*options.range.start(), *options.range.end());
    if *value != original {
        response.mark_changed();
    }
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(
            0.7,
            crate::theme::tone(
                ui,
                107,
                ui.visuals().widgets.noninteractive.bg_stroke.color,
            ),
        ),
    );
    ParameterResponse { response, dynamics_clicked }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_arrows_track_keyboard_and_dynamics_are_independent() {
        for layout in [ParameterLayout::Palette, ParameterLayout::Detail] {
            check_row_interactions(layout);
        }
    }

    fn check_row_interactions(layout: ParameterLayout) {
        let ctx = egui::Context::default();
        let mut value = 12.;
        let mut frame = |events| {
            let mut rect = Rect::NOTHING;
            let mut clicked = false;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(260., 200.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let row = parameter(
                        ui,
                        &mut value,
                        Parameter {
                            label: "Brush size",
                            range: 1. ..=512.,
                            decimals: 1,
                            unit: "px",
                            logarithmic: true,
                            dynamics: Some(true),
                            layout,
                        },
                    );
                    rect = row.response.rect;
                    clicked = row.dynamics_clicked;
                },
            );
            output.textures_delta.clear();
            (rect, value, clicked)
        };
        let (rect, _, _) = frame(vec![]);
        assert_eq!(rect.height(), layout.height());
        let geometry = layout.geometry(rect);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        let increase = geometry.arrows.center_top()
            + egui::vec2(0., geometry.arrows.height() * 0.25);
        frame(vec![
            egui::Event::PointerMoved(increase),
            button(increase, true),
        ]);
        let (_, increased, _) = frame(vec![button(increase, false)]);
        assert!((increased - 12.1).abs() < 0.001);
        let dynamics = geometry.dynamics.center();
        frame(vec![
            egui::Event::PointerMoved(dynamics),
            button(dynamics, true),
        ]);
        let (_, unchanged, clicked) = frame(vec![button(dynamics, false)]);
        assert!(clicked);
        assert_eq!(unchanged, increased);
        let track_end = geometry.track.right_center();
        frame(vec![
            egui::Event::PointerMoved(track_end),
            button(track_end, true),
        ]);
        let (_, maximum, _) = frame(vec![button(track_end, false)]);
        assert_eq!(maximum, 512.);
        frame(vec![
            egui::Event::PointerMoved(track_end),
            button(track_end, true),
        ]);
        let middle = geometry.track.center();
        frame(vec![egui::Event::PointerMoved(middle)]);
        let (_, dragged, _) = frame(vec![button(middle, false)]);
        assert!((dragged - 22.6).abs() < 0.001);
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let (_, fine, _) =
            frame(vec![key(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert!((fine - dragged - 0.1).abs() < 0.001);
        let (_, coarse, _) =
            frame(vec![key(egui::Key::ArrowLeft, egui::Modifiers::SHIFT)]);
        assert!((coarse - fine + 1.).abs() < 0.001);
        let (_, minimum, _) = frame(vec![egui::Event::Key {
            key: egui::Key::Home,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        assert_eq!(minimum, 1.);
        let number = geometry.number.center();
        frame(vec![egui::Event::PointerMoved(number), button(number, true)]);
        frame(vec![button(number, false)]);
        frame(vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        }]);
        let (_, partial, _) = frame(vec![egui::Event::Text("3".into())]);
        assert_eq!(partial, 1.);
        frame(vec![egui::Event::Text("7.0".into())]);
        let (_, committed, _) = frame(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        assert_eq!(committed, 37.);
    }

    #[test]
    fn both_row_densities_keep_targets_separate_and_disabled_values_unchanged()
    {
        for layout in [ParameterLayout::Palette, ParameterLayout::Detail] {
            let ctx = egui::Context::default();
            let mut value = 100.;
            let mut row_rect = Rect::NOTHING;
            let mut frame = |events| {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(210., 160.),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        ui.add_enabled_ui(false, |ui| {
                            let row = parameter(
                                ui,
                                &mut value,
                                Parameter {
                                    label: "Opacity",
                                    range: 0. ..=100.,
                                    decimals: 0,
                                    unit: "%",
                                    logarithmic: false,
                                    dynamics: Some(false),
                                    layout,
                                },
                            );
                            row_rect = row.response.rect;
                            assert!(!row.dynamics_clicked);
                            assert!(!row.response.changed());
                        });
                    },
                );
                output.textures_delta.clear();
                (row_rect, value)
            };
            let (rect, _) = frame(vec![]);
            let geometry = layout.geometry(rect);
            for target in [
                geometry.track,
                geometry.number,
                geometry.arrows,
                geometry.dynamics,
            ] {
                assert!(rect.contains_rect(target));
            }
            assert!(rect.contains_rect(geometry.track_hit));
            assert!(!geometry.track_hit.intersects(geometry.number));
            assert!(!geometry.track_hit.intersects(geometry.arrows));
            assert!(!geometry.track_hit.intersects(geometry.dynamics));
            assert!(geometry.track.right() < geometry.dynamics.left());
            assert!(geometry.number.right() < geometry.arrows.left());
            assert!(geometry.arrows.right() < geometry.dynamics.left());
            for target in [
                geometry.track,
                geometry.number,
                geometry.arrows,
                geometry.dynamics,
            ] {
                for pressed in [true, false] {
                    let (_, unchanged) = frame(vec![
                        egui::Event::PointerMoved(target.center()),
                        egui::Event::PointerButton {
                            pos: target.center(),
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: Default::default(),
                        },
                    ]);
                    assert_eq!(unchanged, 100.);
                }
            }
        }
    }

    #[test]
    fn clicking_between_rows_does_not_change_either_parameter() {
        for layout in [ParameterLayout::Palette, ParameterLayout::Detail] {
            let ctx = egui::Context::default();
            let mut values = [50., 60.];
            let mut frame = |events| {
                let mut rects = Vec::new();
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(210., 160.),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 1.;
                        for (index, value) in values.iter_mut().enumerate() {
                            let row = ui
                                .push_id(index, |ui| {
                                    parameter(
                                        ui,
                                        value,
                                        Parameter {
                                            label: "불투명도",
                                            range: 0. ..=100.,
                                            decimals: 0,
                                            unit: "%",
                                            logarithmic: false,
                                            dynamics: None,
                                            layout,
                                        },
                                    )
                                })
                                .inner;
                            rects.push(row.response.rect);
                        }
                    },
                );
                output.textures_delta.clear();
                (rects, values)
            };
            let (rects, _) = frame(vec![]);
            let point = egui::pos2(
                layout.geometry(rects[0]).track.right(),
                rects[0].bottom() + 0.5,
            );
            assert!(point.y < rects[1].top());
            // One batched press/release must also obey the hit region; egui's
            // end-of-frame pointer response alone does not cover this path.
            let events = vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
            ];
            let (_, unchanged) = frame(events);
            assert_eq!(unchanged, [50., 60.]);
        }
    }

    #[test]
    fn tracks_round_trip_and_clamp() {
        for logarithmic in [false, true] {
            for value in [1., 7., 32., 256., 512.] {
                let position = fraction(value, &(1. ..=512.), logarithmic);
                assert!(
                    (from_fraction(position, &(1. ..=512.), logarithmic)
                        - value)
                        .abs()
                        < 0.001
                );
            }
            assert_eq!(from_fraction(-1., &(1. ..=512.), logarithmic), 1.);
            assert_eq!(from_fraction(2., &(1. ..=512.), logarithmic), 512.);
        }
    }
}
