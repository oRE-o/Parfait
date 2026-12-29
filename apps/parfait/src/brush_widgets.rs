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

#[derive(Clone, Copy, Debug)]
struct ParameterGeometry {
    #[cfg(test)]
    label: Rect,
    number: Rect,
    unit: Option<Rect>,
    track: Rect,
    track_hit: Rect,
    arrows: Rect,
    dynamics: Rect,
}

impl Parameter<'_> {
    // Reserve space for the full numeric range, not the current value. Crossing
    // 99 -> 100 while dragging must never move the track under the pointer.
    fn arrange(
        &self,
        ui: &mut egui::Ui,
    ) -> (Response, ParameterGeometry, egui::FontId) {
        let width = ui.available_width();
        let font = egui::TextStyle::Body.resolve(ui.style());
        let mut numeric = font.clone();
        let large = font.size > 16.;
        let button = if large { 24. } else { 19. };
        let arrow = if large { 18. } else { 13. };
        let palette = self.layout == ParameterLayout::Palette;
        // Keep editor and track positions stable across px, percent and degrees.
        let unit_width = if palette
            && width >= 202.
            && !large
            && !self.unit.trim().is_empty()
        {
            19.
        } else {
            0.
        };
        let right = width - 2. - button - arrow - 4. - unit_width;
        let limit = right.max(36.) - 8.;
        let minimum =
            if self.layout == ParameterLayout::Palette { 45. } else { 49. };
        let (number_width, line, mut label) = ui.fonts_mut(|fonts| {
            let widest =
                self.range.start().abs().max(self.range.end().abs()) as u32;
            let digits = widest.max(1).ilog10() as usize + 1;
            let digit = ('0'..='9')
                .map(|c| fonts.glyph_width(&font, c))
                .fold(0., f32::max);
            // Align the editors of size, opacity, density and smoothing.
            let mut w = digit * (digits + self.decimals) as f32;
            let dot = fonts.glyph_width(&font, '.');
            if self.decimals > 0 {
                w += dot;
            }
            if *self.range.start() < 0. {
                w += fonts
                    .glyph_width(&font, '−')
                    .max(fonts.glyph_width(&font, '-'));
            }
            w = w.max(4. * digit + dot);
            if w + 8. > limit {
                numeric.size =
                    (numeric.size * (limit - 8.) / w).floor().max(8.);
            }
            let line = fonts.row_height(&font).ceil();
            let label = fonts.layout_no_wrap(
                self.label.into(),
                font.clone(),
                ui.visuals().strong_text_color(),
            );
            (
                (w.ceil() + 8.).max(minimum).min(limit),
                line.max(label.size().y.ceil()),
                label,
            )
        });
        let left_width = right - number_width;
        if palette && left_width < label.size().x + 12. {
            let compact = match self.label {
                "브러시 크기" => "크기",
                "브러시 농도" => "농도",
                "손떨림 보정" => "손떨림",
                "고정 흐림 반경" => "흐림 반경",
                _ => self.label,
            };
            // Only shorten the visible caption if this saves a whole row.
            // Keep the original label for accessibility, tooltip and widget IDs.
            if compact != self.label {
                let short = ui.painter().layout_no_wrap(
                    compact.into(),
                    font.clone(),
                    ui.visuals().strong_text_color(),
                );
                if short.size().x + 12. <= left_width {
                    label = short;
                }
            }
        }
        let below = left_width < 48.;
        let stacked = left_width < label.size().x + 12. || below;
        let controls = (line + 4.).max(22.);
        let height = if stacked {
            line + controls + if below { 17. } else { 6. }
        } else if self.layout == ParameterLayout::Detail {
            36_f32.max(controls + 14.)
        } else {
            28_f32.max(line + 14.)
        };
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        let y = rect.top() + if stacked { line + 3. } else { 1. };
        let x = rect.left() + right;
        let number = Rect::from_min_size(
            egui::pos2(x - number_width, y),
            egui::vec2(number_width, controls),
        );
        let unit = (unit_width > 0.).then(|| {
            Rect::from_min_size(
                number.right_top(),
                egui::vec2(unit_width, controls),
            )
        });
        let arrows = Rect::from_min_size(
            number.right_top() + egui::vec2(1. + unit_width, 0.),
            egui::vec2(arrow, controls),
        );
        let dynamics = Rect::from_min_size(
            arrows.right_top() + egui::vec2(3., 0.),
            egui::vec2(button, controls),
        );
        let label_rect = Rect::from_min_size(
            rect.min + egui::vec2(6., 1.),
            egui::vec2(
                (if stacked { width } else { left_width } - 10.).max(1.),
                line,
            ),
        );
        let color = ui.visuals().strong_text_color();
        let label = if label.size().x > label_rect.width() {
            let mut job = egui::text::LayoutJob::simple_singleline(
                self.label.into(),
                font,
                color,
            );
            job.wrap =
                egui::text::TextWrapping::truncate_at_width(label_rect.width());
            ui.painter().layout_job(job)
        } else {
            label
        };
        ui.painter().with_clip_rect(label_rect).galley(
            label_rect.min,
            label,
            color,
        );
        let track = if stacked && !below {
            let track_height = if large { 8. } else { 6. };
            Rect::from_min_size(
                egui::pos2(
                    rect.left() + 5.,
                    number.center().y - track_height / 2.,
                ),
                egui::vec2((left_width - 11.).max(2.), track_height),
            )
        } else {
            let end = if below {
                rect.right() - 8.
            } else if self.layout == ParameterLayout::Palette {
                (number.left() - 10.).min(rect.left() + 100.)
            } else {
                dynamics.left() - 5.
            };
            Rect::from_min_max(
                egui::pos2(rect.left() + 8., rect.bottom() - 10.),
                egui::pos2(end, rect.bottom() - 4.),
            )
        };
        let track_hit = Rect::from_min_max(
            egui::pos2(
                track.left() - 1.,
                if stacked && !below { y } else { track.top() - 2. },
            ),
            egui::pos2(track.right() + 1., rect.bottom() - 1.),
        );
        (
            response,
            ParameterGeometry {
                #[cfg(test)]
                label: label_rect,
                number,
                unit,
                track,
                track_hit,
                arrows,
                dynamics,
            },
            numeric,
        )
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
    let (mut response, geometry, numeric) = options.arrange(ui);
    let rect = response.rect;
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("row_geometry", options.label)), geometry)
    });
    let number_rect = geometry.number;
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
    let modern = !crate::theme::classic_defaults(ui);
    if modern {
        ui.painter().rect_filled(track, 3., ui.visuals().extreme_bg_color);
    }
    ui.painter().rect_filled(
        filled,
        ui.visuals().widgets.inactive.corner_radius,
        crate::theme::tone(ui, 155, ui.visuals().selection.stroke.color),
    );
    ui.painter().rect_stroke(
        track,
        ui.visuals().widgets.inactive.corner_radius,
        Stroke::new(0.7, border),
        egui::StrokeKind::Inside,
    );
    if modern {
        let hot = slider.hovered() || slider.has_focus();
        let thumb = egui::pos2(filled.right(), track.center().y);
        ui.painter().circle(
            thumb,
            if hot { 4.5 } else { 3.5 },
            if hot {
                ui.visuals().strong_text_color()
            } else {
                ui.visuals().selection.stroke.color
            },
            Stroke::new(1., ui.visuals().extreme_bg_color),
        );
        let field =
            geometry.unit.map_or(number_rect, |unit| number_rect.union(unit));
        ui.painter().rect_filled(field, 3., ui.visuals().extreme_bg_color);
    }
    if let Some(unit) = geometry.unit {
        ui.painter().text(
            unit.center(),
            egui::Align2::CENTER_CENTER,
            options.unit.trim(),
            egui::FontId::proportional(numeric.size.min(12.)),
            ui.visuals().weak_text_color(),
        );
    }
    let caption = if options.unit.trim().is_empty() {
        options.label.to_owned()
    } else {
        format!("{} ({})", options.label, options.unit.trim())
    };
    slider.on_hover_text(format!(
        "{caption}\n드래그 또는 방향키로 조절 · Shift+방향키는 10배\nHome / End · 최솟값 / 최댓값"
    ));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(number_rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
        |ui| {
            // Detail rows can inherit taller pin buttons; the number editor
            // must remain inside its own target above the slider.
            ui.spacing_mut().interact_size = number_rect.size();
            ui.spacing_mut().button_padding = egui::vec2(2., 1.);
            ui.set_clip_rect(number_rect.intersect(ui.clip_rect()));
            let text_style = ui.style().drag_value_text_style.clone();
            ui.style_mut().text_styles.insert(text_style, numeric.clone());
            ui.style_mut().override_font_id = Some(numeric);
            ui.visuals_mut().button_frame = false;
            let editor = ui
                .add_sized(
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
            if editor.has_focus() || editor.hovered() {
                ui.painter().rect_stroke(
                    number_rect,
                    3.,
                    ui.visuals().selection.stroke,
                    egui::StrokeKind::Inside,
                );
            }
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
            egui::WidgetInfo::selected(
                egui::WidgetType::Button,
                ui.is_enabled(),
                active,
                format!("{} 필압 설정", options.label),
            )
        });
        let visuals = ui.style().interact_selectable(&button, active);
        ui.painter().rect(
            button_rect,
            2.,
            if active || button.hovered() || button.has_focus() {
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
        // A curve and its nodes match the pressure editor. Use a dashed
        // diagonal when inactive so the state remains visible without color.
        let side = (button_rect.width() - 7.).min(16.);
        let at =
            |x: f32, y: f32| button_rect.center() + egui::vec2(x, y) * side;
        let ink = Stroke::new(1.35, visuals.text_color());
        if active {
            let points = vec![
                at(-0.46, 0.44),
                at(-0.34, 0.04),
                at(-0.20, -0.20),
                at(0.04, -0.34),
                at(0.46, -0.44),
            ];
            ui.painter().add(egui::Shape::line(points, ink));
            for p in [at(-0.46, 0.44), at(-0.20, -0.20), at(0.46, -0.44)] {
                ui.painter().circle_filled(p, 1.55, ink.color);
            }
        } else {
            for x in [-0.46, -0.08, 0.30] {
                ui.painter()
                    .line_segment([at(x, -x), at(x + 0.16, -x - 0.16)], ink);
            }
            for p in [at(-0.46, 0.46), at(0.46, -0.46)] {
                ui.painter().circle_stroke(p, 1.6, ink);
            }
        }
        dynamics_clicked = exact_clicked(ui, &button);
        button.on_hover_text(format!(
            "{} 필압 설정 · 현재 {}\nPressure settings",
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
    fn default_palette_fits_maximum_text_without_covering_smoothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut app =
            crate::app::Parfait::open_legacy(dir.path().to_owned()).unwrap();
        for font in [12., 16., 24.] {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            app.options.font_size = font;
            app.apply_font_options(&ctx).unwrap();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(233.);
                    app.brush_properties_ui(ui, 288.);
                },
            );
            output.textures_delta.clear();
            let mut last = 0.;
            for label in
                ["브러시 크기", "불투명도", "브러시 농도", "손떨림 보정"]
            {
                let row = row_geometry(&ctx, label);
                assert!(
                    row.label.top() > last && !row.label.intersects(row.number),
                    "{font} {label} {row:?}"
                );
                assert!(!row.label.intersects(row.track_hit));
                if font == 12. {
                    let unit = row.unit.unwrap();
                    assert!(
                        unit.left() >= row.number.right()
                            && unit.right() < row.arrows.left()
                    );
                }
                last = row.track_hit.bottom();
            }
            assert!(last <= 257., "{font}pt settings extend to {last}");
        }
    }

    #[test]
    fn row_arrows_track_keyboard_and_dynamics_are_independent() {
        for layout in [ParameterLayout::Palette, ParameterLayout::Detail] {
            check_row_interactions(layout, 260., 12.);
            check_row_interactions(layout, 156., 24.);
        }
    }

    fn row_geometry(ctx: &egui::Context, label: &str) -> ParameterGeometry {
        ctx.data(|d| d.get_temp(egui::Id::new(("row_geometry", label))))
            .unwrap()
    }
    fn check_row_interactions(layout: ParameterLayout, width: f32, font: f32) {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.text_styles.get_mut(&egui::TextStyle::Body).unwrap().size =
                font;
        });
        let mut value = 12.;
        let mut frame = |events| {
            let mut rect = Rect::NOTHING;
            let mut clicked = false;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 200.),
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
        let geometry = row_geometry(&ctx, "Brush size");
        assert!(rect.contains_rect(geometry.track));
        assert!(geometry.track.width() >= 36.);
        assert!(!geometry.label.intersects(geometry.track_hit));
        assert!(!geometry.label.intersects(geometry.number));
        if font == 12. && layout == ParameterLayout::Palette {
            assert!(rect.height() <= 30.);
        }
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
        let after = row_geometry(&ctx, "Brush size");
        assert_eq!(geometry.track, after.track);
        assert_eq!(geometry.number, after.number);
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
            let geometry = row_geometry(&ctx, "Opacity");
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
                row_geometry(&ctx, "불투명도").track.right(),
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
