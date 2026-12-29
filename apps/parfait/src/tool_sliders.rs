//! Direct edits to the active tool. No separate copy of brush or subtool state.
use crate::{
    app::Parfait,
    brush_widgets::{Parameter, ParameterLayout},
    tools::ToolKind,
    widgets::{self, Icon},
};
use eframe::egui::{self, Align2, Rect, Ui, pos2, vec2};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
enum Control {
    Size,
    Opacity,
}

impl Control {
    fn caption(self, tool: Option<ToolKind>) -> (&'static str, Icon) {
        match (self, tool) {
            (Self::Size, Some(ToolKind::Text)) => {
                ("글자 크기 · Text size", Icon::Text)
            }
            (
                Self::Size,
                Some(ToolKind::Line | ToolKind::Rectangle | ToolKind::Ellipse),
            ) => ("선 두께 · Line width", Icon::Line),
            (Self::Size, _) => ("브러시 크기 · Brush size", Icon::Sizes),
            (Self::Opacity, Some(t)) if t.is_selection_brush() => {
                ("선택 농도 · Selection opacity", Icon::Blend)
            }
            (Self::Opacity, _) => ("불투명도 · Opacity", Icon::Blend),
        }
    }
}

impl Parfait {
    pub(crate) fn tool_sliders(&mut self, ui: &mut Ui, height: f32) {
        use ToolKind::*;
        let tool = self.active_tool();
        let size = tool.is_none_or(ToolKind::has_size)
            && !(matches!(tool, Some(Rectangle | Ellipse))
                && self.tools.shape_fill);
        let opacity = matches!(
            tool,
            None | Some(
                SelectionPen
                    | SelectionEraser
                    | Line
                    | Rectangle
                    | Ellipse
                    | FillAll
                    | FillLayer
                    | FillReference
                    | LinearGradient
                    | RadialGradient
            )
        );
        let name = if let Some(kind) = tool {
            self.tools
                .subtools
                .iter()
                .find(|t| Some(t.id) == self.tools.active_id && t.kind == kind)
                .map_or_else(
                    || crate::menus::menu_label(kind.command()),
                    |t| t.name.as_str(),
                )
        } else {
            self.tip_name.as_str()
        };

        // Switching between two presets or two copies of the same subtool
        // must not transfer a drag or an unfinished number edit.
        let id = ui.id().with((
            "tool_sliders",
            self.navigation_tool,
            self.tools.active_id,
            name,
        ));
        let width = ui.available_width();
        let (mut body, _) =
            ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        body = body.shrink2(vec2(4., 2.));
        if !size && !opacity {
            let hint = format!("{name} · 조절할 항목이 없습니다.");
            ui.put(
                body,
                egui::Label::new(egui::RichText::new(hint.as_str()).weak())
                    .truncate(),
            )
            .on_hover_text(hint);
            return;
        }
        let vertical = height >= 170. && height > width;
        if height >= 100. {
            let title = Rect::from_min_size(body.min, vec2(body.width(), 21.));
            let display = if tool.is_none() {
                crate::brushes::brush_label(name)
            } else {
                std::borrow::Cow::Borrowed(name)
            };
            ui.put(
                title,
                egui::Label::new(
                    egui::RichText::new(display.as_ref())
                        .size(
                            egui::TextStyle::Body
                                .resolve(ui.style())
                                .size
                                .min(12.),
                        )
                        .strong(),
                )
                .truncate(),
            )
            .on_hover_text(display.as_ref());
            body.min.y += 23.;
        }
        let controls: &[Control] = match (size, opacity) {
            (true, true) => &[Control::Size, Control::Opacity],
            (true, false) => &[Control::Size],
            _ => &[Control::Opacity],
        };
        let count = controls.len() as f32;
        let step = if vertical {
            body.width() / count
        } else {
            (body.height() / count).min(56.)
        };
        for (index, &control) in controls.iter().enumerate() {
            let offset = index as f32 * step;
            let rect = if vertical {
                Rect::from_min_size(
                    body.min + vec2(offset, 0.),
                    vec2(step, body.height()),
                )
            } else {
                Rect::from_min_size(
                    body.min + vec2(0., offset),
                    vec2(body.width(), step),
                )
            };
            let (caption, _) = control.caption(tool);
            let pressure = match (control, tool) {
                (Control::Size, None) => Some(&mut self.brush.pressure),
                (Control::Opacity, None) => {
                    Some(&mut self.brush.pressure_opacity)
                }
                (Control::Size, Some(kind)) if kind.is_selection_brush() => {
                    Some(&mut self.tools.size_pressure)
                }
                _ => None,
            };
            let target = match (control, tool) {
                (Control::Size, None) => &mut self.brush.size,
                (Control::Size, Some(_)) => &mut self.tools.size,
                (Control::Opacity, None) => &mut self.brush.opacity,
                (Control::Opacity, Some(_)) => &mut self.tools.opacity,
            };
            ui.scope_builder(
                egui::UiBuilder::new().id_salt(id.with(caption)).max_rect(rect),
                |ui| {
                    ui.shrink_clip_rect(rect);
                    control.show(ui, target, rect, vertical, tool, pressure);
                },
            );
        }
    }
}

impl Control {
    fn show(
        self,
        ui: &mut Ui,
        target: &mut f32,
        rect: Rect,
        vertical: bool,
        tool: Option<ToolKind>,
        pressure: Option<&mut bool>,
    ) {
        let (caption, icon) = self.caption(tool);
        let size = matches!(self, Self::Size);
        let param = Parameter {
            label: caption,
            range: if size { 1. ..=512. } else { 0. ..=100. },
            decimals: usize::from(size),
            unit: if size { " px" } else { "%" },
            logarithmic: size,
            dynamics: None,
            layout: ParameterLayout::Palette,
        };
        let scale = if size { 1. } else { 100. };
        let before = *target * scale;
        let mut value = before;
        let number_width = 68_f32.min(rect.width() - 4.);
        let label = caption.split_once(" · ").unwrap().0;
        let (symbol, number, hit) = if vertical {
            let x = rect.center().x;
            let number = Rect::from_center_size(
                pos2(x, rect.bottom() - 14.),
                vec2(number_width, 23.),
            );
            let hit = Rect::from_min_max(
                pos2(x - 22., rect.top() + 39.),
                pos2(x + 22., number.top() - 3.),
            );
            ui.painter().text(
                pos2(x, rect.top() + 28.),
                Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(11.),
                ui.visuals().text_color(),
            );
            (pos2(x, rect.top() + 10.), number, hit)
        } else {
            let number = Rect::from_center_size(
                rect.right_center() - vec2(number_width / 2., 0.),
                vec2(number_width, 23.),
            );
            let mut hit = Rect::from_min_max(
                rect.min + vec2(24., 1.),
                pos2(number.left() - 5., rect.bottom() - 1.),
            );
            if rect.height() >= 40. {
                ui.painter().text(
                    hit.left_top() + vec2(5., 0.),
                    Align2::LEFT_TOP,
                    label,
                    egui::FontId::proportional(11.),
                    ui.visuals().text_color(),
                );
                hit.min.y += 14.;
            }
            (rect.left_center() + vec2(11., 0.), number, hit)
        };
        let symbol = Rect::from_center_size(symbol, vec2(20., 20.));
        if let Some(enabled) = pressure {
            let hint = if size {
                "크기에 필압 적용 · Size pressure"
            } else {
                "불투명도에 필압 적용 · Opacity pressure"
            };
            let response = ui
                .scope_builder(egui::UiBuilder::new().max_rect(symbol), |ui| {
                    widgets::flat_icon(ui, icon, *enabled, hint, 20.)
                })
                .inner;
            if response.clicked() {
                *enabled = !*enabled;
            }
        } else {
            widgets::paint_flat_icon(ui, symbol, icon, false, 20.);
            ui.interact(symbol, ui.id().with("symbol"), egui::Sense::hover())
                .on_hover_text(caption);
        }
        let track = if vertical {
            Rect::from_center_size(hit.center(), vec2(6., hit.height() - 12.))
        } else {
            Rect::from_center_size(hit.center(), vec2(hit.width() - 12., 6.))
        };
        let slider = param.track_input(ui, &mut value, track, hit, vertical);
        let active = slider.hovered() || slider.has_focus() || slider.dragged();
        slider.on_hover_text(format!("{caption}\n드래그 또는 방향키로 조절 · Shift+방향키는 10배 · Home / End로 최솟값 / 최댓값"));
        let number_response = ui
            .scope_builder(egui::UiBuilder::new().max_rect(number), |ui| {
                ui.style_mut().override_font_id =
                    Some(egui::FontId::proportional(
                        egui::TextStyle::Body.resolve(ui.style()).size.min(12.),
                    ));
                ui.spacing_mut().interact_size.y = number.height();
                ui.add_sized(
                    number.size(),
                    egui::DragValue::new(&mut value)
                        .range(param.range.clone())
                        .fixed_decimals(param.decimals)
                        .speed(param.step())
                        .suffix(param.unit)
                        .update_while_editing(false),
                )
                .on_hover_text(format!("{caption} · 클릭하여 숫자 입력"))
            })
            .inner;
        number_response.widget_info(|| egui::WidgetInfo {
            label: Some(caption.into()),
            ..egui::WidgetInfo::drag_value(ui.is_enabled(), value.into())
        });
        if value != before && value.is_finite() {
            *target = value / scale;
        }
        let f = param.fraction(value);
        let mut fill = track;
        let handle = if vertical {
            fill.min.y = track.bottom() - f * track.height();
            fill.center_top()
        } else {
            fill.max.x = track.left() + f * track.width();
            fill.right_center()
        };
        let ink = ui.visuals().selection.stroke.color;
        let p = ui.painter();
        p.rect_filled(track, 3., ui.visuals().extreme_bg_color);
        p.rect_filled(fill, 3., ink.gamma_multiply(0.72));
        if active {
            p.circle_filled(handle, 9., ink.gamma_multiply(0.25));
        }
        p.circle_filled(
            handle,
            5.5,
            if active { ink } else { ui.visuals().text_color() },
        );
        p.circle_stroke(
            handle,
            5.5,
            egui::Stroke::new(1., ui.visuals().extreme_bg_color),
        );
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new(("tool_slider", size)),
                (track, number_response.rect, vertical),
            )
        });
    }
}
