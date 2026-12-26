//! A color preview never edits a brush, the canvas, or recent inks.
use super::{Command, Ink, Parfait, grid, hex_text, hsv_text, rgb_text, tile};
use crate::widgets::{self, hsv_to_rgb, rgb_to_hsv};
use eframe::egui::{self, Color32, Key, Rect, Sense, Stroke, Ui, vec2};
mod channels;
use channels::Channel;

pub(crate) struct ColorGrid {
    approximate: bool,
    inks: [Ink; 2],
    front: usize,
    target: usize,
    corners: [Ink; 4],
    corner: usize,
    base: Ink,
    axes: [Channel; 2],
    ranges: [u8; 2],
    size: usize,
    cursor: [usize; 2],
    focus: bool,
}

impl ColorGrid {
    fn new(approximate: bool, inks: [Ink; 2], front: usize) -> Self {
        let base = inks[front];
        Self {
            approximate,
            inks,
            front,
            target: front,
            corners: [base, inks[1 - front], [255; 3], [0; 3]],
            corner: 0,
            base,
            axes: [Channel::Hue, Channel::Value],
            ranges: [18, 35],
            size: 9,
            cursor: if approximate { [4, 4] } else { [0, 0] },
            focus: true,
        }
    }

    fn at(&self, [x, y]: [usize; 2]) -> Ink {
        let end = (self.size - 1) as f32;
        let (u, v) = (x as f32 / end, y as f32 / end);
        if self.approximate {
            let [dx, dy] = self.ranges.map(|p| f32::from(p) * 0.01);
            return channels::offset(
                self.base,
                self.axes,
                [(u * 2. - 1.) * dx, (1. - 2. * v) * dy],
            );
        }
        // Interpolate once per channel, retaining full precision between rows.
        let [tl, tr, bl, br] = self.corners.map(|rgb| rgb.map(f32::from));
        std::array::from_fn(|i| {
            let top = tl[i] + (tr[i] - tl[i]) * u;
            let bottom = bl[i] + (br[i] - bl[i]) * u;
            (top + (bottom - top) * v).round() as u8
        })
    }

    fn source(&self) -> Ink {
        if self.approximate { self.base } else { self.corners[self.corner] }
    }

    fn set_source(&mut self, ink: Ink) {
        if self.approximate {
            self.base = ink;
            self.cursor = [self.size / 2; 2];
        } else {
            self.corners[self.corner] = ink;
            self.cursor =
                [self.corner % 2, self.corner / 2].map(|n| n * (self.size - 1));
        }
        self.focus = true;
    }

    fn keyboard(&mut self, ui: &Ui, id: egui::Id) -> bool {
        if egui::Popup::is_any_open(ui.ctx()) || !ui.memory(|m| m.has_focus(id))
        {
            return false;
        }
        let mut accept = false;
        let mut moved = false;
        let last = self.size - 1;
        ui.input_mut(|input| {
            input.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    repeat,
                    ..
                } = event
                else {
                    return true;
                };
                if !modifiers.is_none() {
                    return true;
                }
                let [x, y] = &mut self.cursor;
                match key {
                    Key::ArrowLeft => *x = x.saturating_sub(1),
                    Key::ArrowRight => *x = (*x + 1).min(last),
                    Key::ArrowUp => *y = y.saturating_sub(1),
                    Key::ArrowDown => *y = (*y + 1).min(last),
                    Key::Home => *x = 0,
                    Key::End => *x = last,
                    Key::Enter => accept |= !repeat,
                    _ => return true,
                }
                moved = true;
                false
            })
        });
        if moved {
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        accept
    }

    fn matrix(&mut self, ui: &mut Ui, side: f32) -> bool {
        let (rect, response) =
            ui.allocate_exact_size(vec2(side, side), Sense::click_and_drag());
        let pitch = rect.size() / self.size as f32;
        let cell = |[x, y]: [usize; 2]| {
            Rect::from_min_size(
                rect.min + vec2(x as f32, y as f32) * pitch,
                pitch,
            )
        };
        let locate = |p: egui::Pos2| {
            let xy = (p - rect.min) / pitch;
            [xy.x, xy.y].map(|n| (n as usize).min(self.size - 1))
        };
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
        if (response.is_pointer_button_down_on()
            || response.clicked()
            || response.dragged()
            || response.drag_stopped())
            && let Some(p) = response.interact_pointer_pos()
        {
            self.cursor = locate(p);
            response.request_focus();
        }
        let hover = response.hover_pos().map(locate);
        let accept = self.keyboard(ui, response.id);
        for y in 0..self.size {
            for x in 0..self.size {
                let [r, g, b] = self.at([x, y]);
                ui.painter().rect_filled(
                    cell([x, y]).shrink(0.5),
                    0.,
                    Color32::from_rgb(r, g, b),
                );
            }
        }
        let highlight = |r: Rect, color| {
            ui.painter().rect_stroke(
                r,
                1.,
                Stroke::new(3., Color32::BLACK),
                egui::StrokeKind::Inside,
            );
            ui.painter().rect_stroke(
                r.shrink(1.),
                1.,
                Stroke::new(1.5, color),
                egui::StrokeKind::Inside,
            );
        };
        if let Some(xy) = hover
            && xy != self.cursor
        {
            highlight(cell(xy), crate::theme::ACCENT);
        }
        highlight(cell(self.cursor), Color32::WHITE);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(1.),
                1.,
                Stroke::new(1., crate::theme::ACCENT),
                egui::StrokeKind::Outside,
            );
        }
        let selected = self.at(self.cursor);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("색상 격자 · {} · 방향키로 이동", hex_text(selected)),
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("variation_grid"),
                (rect, self.cursor, selected),
            )
        });
        let double = response.double_clicked();
        if let Some(xy) = hover {
            response.on_hover_ui(|ui| {
                let ink = self.at(xy);
                ui.strong(hex_text(ink));
                ui.label(rgb_text(ink));
                ui.label(hsv_text(ink));
                ui.weak("두 번 클릭하여 적용");
            });
        }
        accept || double
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [(false, "중간색"), (true, "유사색")] {
                let r = ui.selectable_label(self.approximate == mode, label);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("variation_mode", mode)),
                        r.rect,
                    )
                });
                if r.clicked() && mode != self.approximate {
                    let ink = self.at(self.cursor);
                    self.approximate = mode;
                    if mode {
                        self.set_source(ink)
                    } else {
                        self.cursor = [self.size / 2; 2];
                        self.focus = true;
                    }
                }
            }
            ui.separator();
            for n in [5, 9, 13] {
                let r = ui.selectable_label(self.size == n, format!("{n}×{n}"));
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("variation_size", n)), r.rect)
                });
                if r.clicked() {
                    let end = self.size - 1;
                    self.cursor =
                        self.cursor.map(|i| (i * (n - 1) + end / 2) / end);
                    self.size = n;
                    self.focus = true;
                }
            }
        });
    }

    fn controls(&mut self, ui: &mut Ui, pinned: &[Ink], recent: &[Ink]) {
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("variation_controls_clip"),
                ui.clip_rect(),
            )
        });
        ui.spacing_mut().item_spacing.y = 3.;
        if self.approximate {
            ui.horizontal(|ui| {
                ui.strong("기준색");
                ui.label(hex_text(self.base));
            });
            for (i, name) in ["가로", "세로"].into_iter().enumerate() {
                self.axis_ui(ui, i, name);
            }
            if ui
                .add(egui::Button::new("선택색을 기준으로").truncate())
                .clicked()
            {
                self.set_source(self.at(self.cursor));
            }
        } else {
            ui.strong("바꿀 모서리");
            let width =
                (ui.available_width() - ui.spacing().item_spacing.x) / 2.;
            for row in 0..2 {
                ui.horizontal(|ui| {
                    for i in row * 2..row * 2 + 2 {
                        let (r, _) = ui.allocate_exact_size(
                            vec2(width, 26.),
                            Sense::hover(),
                        );
                        let ink = self.corners[i];
                        if tile(
                            ui,
                            r,
                            ink,
                            (self.corner == i).then_some(ink),
                            ("editor_corner", false, i),
                        ) {
                            self.corner = i;
                            self.set_source(ink);
                        }
                    }
                });
            }
            ui.label(hex_text(self.source()));
        }
        ui.separator();
        ui.strong(if self.approximate {
            "기준색 선택"
        } else {
            "모서리에 넣을 색"
        });
        ui.horizontal(|ui| {
            for (i, label) in ["메인", "서브"].into_iter().enumerate() {
                let ink = self.inks[i];
                let (r, _) =
                    ui.allocate_exact_size(vec2(25., 23.), Sense::hover());
                if tile(
                    ui,
                    r,
                    ink,
                    Some(self.source()),
                    ("editor_slot", false, i),
                ) {
                    self.set_source(ink);
                }
                ui.label(label);
            }
        });
        for (group, label, colors) in [
            ("editor_grid_pins", "고정 견본", pinned),
            ("editor_grid_recent", "최근 색상", recent),
        ] {
            if !colors.is_empty() {
                ui.weak(label);
                if let Some(ink) =
                    grid(ui, colors, Some(self.source()), group, 8)
                {
                    self.set_source(ink);
                }
            }
        }
    }

    fn preview(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let color = self.at(self.cursor);
            for ink in [self.inks[self.target], color] {
                let [r, g, b] = ink;
                let (rect, res) =
                    ui.allocate_exact_size(vec2(30., 23.), Sense::hover());
                ui.painter().rect_filled(rect, 1., Color32::from_rgb(r, g, b));
                res.on_hover_text(hex_text(ink));
            }
            ui.strong(hex_text(color));
            for (i, label) in ["메인", "서브"].into_iter().enumerate() {
                let r = ui.selectable_value(&mut self.target, i, label);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("variation_target", i)),
                        r.rect,
                    )
                });
                if r.clicked() {
                    self.focus = true;
                }
            }
        });
    }
}

impl Parfait {
    pub(crate) fn open_color_grid(&mut self, command: Command) {
        let front = usize::from(if self.tools.color_slot < 2 {
            self.tools.color_slot
        } else {
            self.tools.front_color
        });
        let mut inks = [self.tools.primary, self.tools.secondary];
        if self.tools.color_slot < 2 {
            inks[front] = self.brush.color;
        }
        self.settings.color_grid = Some(ColorGrid::new(
            command == Command::ApproximateColor,
            inks,
            front,
        ));
    }

    pub(crate) fn color_grid_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.settings.color_grid.take() else { return };
        let mut open = true;
        let mut accept = false;
        let mut cancel = false;
        let popup = egui::Popup::is_any_open(ctx);
        let size = ctx.content_rect().size();
        let width = (size.x - 44.).clamp(268., 526.);
        let height = (size.y - 220.).clamp(136., 360.);
        egui::Window::new("중간색 · 유사색")
            .id(egui::Id::new("variation_window"))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .default_pos(
                ctx.content_rect().center()
                    - vec2(width / 2., height / 2. + 82.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                draft.toolbar(ui);
                ui.separator();
                let pins = &self.tools.pinned_colors.0;
                let recent = &self.tools.recent_colors.0;
                if width >= 452. {
                    let side = (width - 218.).min(height - 36.);
                    ui.allocate_ui_with_layout(
                        vec2(width, height),
                        egui::Layout::left_to_right(egui::Align::Min),
                        |ui| {
                            ui.set_height(height);
                            ui.vertical(|ui| {
                                ui.set_width(side);
                                accept |= draft.matrix(ui, side);
                                ui.add(
                                    egui::Label::new(
                                        "방향키로 이동 · Enter로 적용",
                                    )
                                    .truncate(),
                                );
                            });
                            ui.add_space(10.);
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .max_height(height)
                                    .show(ui, |ui| {
                                        draft.controls(ui, pins, recent)
                                    });
                            });
                        },
                    );
                } else {
                    egui::ScrollArea::vertical().max_height(height).show(
                        ui,
                        |ui| {
                            let side = ui.available_width().min(248.);
                            accept |= draft.matrix(ui, side);
                            draft.controls(ui, pins, recent);
                        },
                    );
                }
                ui.separator();
                draft.preview(ui);
                widgets::action_row(ui, |ui| {
                    cancel = widgets::action_button(ui, "취소", 68.).clicked();
                    accept |=
                        widgets::action_button(ui, "색상 적용", 98.).clicked();
                    if widgets::action_button(ui, "초기화", 80.).clicked() {
                        draft = ColorGrid::new(
                            draft.approximate,
                            draft.inks,
                            draft.front,
                        );
                    }
                });
            });
        if !open
            || cancel
            || (!popup && ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            return;
        }
        if accept {
            let color = draft.at(draft.cursor);
            self.tools.primary = draft.inks[0];
            self.tools.secondary = draft.inks[1];
            self.tools.front_color = draft.target as u8;
            self.use_ink(color, false);
            ctx.request_repaint();
        } else {
            self.settings.color_grid = Some(draft);
        }
    }
}
