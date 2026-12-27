//! Local mixing paper is kept for this session only, outside document history.
use super::{Ink, OTHER, Parfait, grid, hex_text, tile};
use crate::widgets;
use eframe::egui::{
    self, Color32, Event, Key, Modifiers, PointerButton, Pos2, Rect, Sense,
    Stroke, Ui, vec2,
};
mod sheet;
pub(crate) use sheet::MixedSheet;
use sheet::{H, Paper, Tool, W};

pub(super) const STARTERS: [Ink; 12] = [
    [27, 28, 33],
    [124, 125, 131],
    [255, 255, 255],
    [136, 74, 45],
    [223, 50, 61],
    [247, 134, 44],
    [247, 216, 55],
    [90, 187, 73],
    [42, 174, 178],
    [37, 98, 220],
    [127, 73, 206],
    [227, 72, 146],
];

pub(crate) struct Mixing {
    inks: [Ink; 2],
    target: usize,
    color: Ink,
    paper: Paper,
    tool: Tool,
    diameter: u8,
    texture: Option<egui::TextureHandle>,
    last_frame: Option<u64>,
    sampling: bool,
}

impl Mixing {
    fn input(&mut self, ui: &Ui, r: Rect) {
        let frame = ui.ctx().cumulative_frame_nr();
        if self.last_frame == Some(frame) {
            return;
        }
        self.last_frame = Some(frame);
        let (enabled, down, events) = ui.input(|i| {
            (
                i.focused && ui.is_enabled(),
                i.pointer.primary_down(),
                i.events
                    .iter()
                    .filter(|e| {
                        matches!(
                            e,
                            Event::PointerMoved(_)
                                | Event::PointerGone
                                | Event::PointerButton {
                                    button: PointerButton::Primary,
                                    ..
                                }
                        )
                    })
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        });
        let finish = |s: &mut Self| {
            s.sampling = false;
            s.paper.end();
        };
        if !enabled {
            finish(self);
            return;
        }
        let transform = ui.ctx().layer_transform_from_global(ui.layer_id());
        let local = |p: Pos2| transform.map_or(p, |t| t * p);
        let point = |p: Pos2| {
            [
                ((p.x - r.left()) / r.width()).clamp(0., 1.) * W as f32,
                ((p.y - r.top()) / r.height()).clamp(0., 1.) * H as f32,
            ]
        };
        let visible = ui.clip_rect().intersect(r);
        for e in events {
            match e {
                Event::PointerButton {
                    pressed: true, pos, modifiers, ..
                } => {
                    finish(self);
                    if !visible.contains(local(pos))
                        || ui
                            .ctx()
                            .layer_id_at(pos)
                            .is_some_and(|id| id != ui.layer_id())
                    {
                        continue;
                    }
                    let p = point(local(pos));
                    if self.tool == Tool::Pick || modifiers.alt {
                        self.sampling = true;
                        self.color = self.paper.sample(p);
                    } else {
                        self.paper.begin(
                            self.tool,
                            self.diameter,
                            self.color,
                            p,
                        );
                    }
                }
                Event::PointerMoved(pos)
                | Event::PointerButton { pressed: false, pos, .. }
                    if self.sampling || self.paper.active() =>
                {
                    let p = local(pos);
                    if self.sampling {
                        self.color = self.paper.sample(point(p));
                    } else {
                        self.paper.extend(point(p));
                    }
                    if !visible.contains(p)
                        || matches!(e, Event::PointerButton { .. })
                    {
                        finish(self);
                    }
                }
                Event::PointerGone => finish(self),
                _ => {}
            }
        }
        if !down {
            finish(self);
        }
    }

    fn surface(&mut self, ui: &mut Ui, width: f32) {
        let (r, response) = ui.allocate_exact_size(
            vec2(width, width * H as f32 / W as f32),
            Sense::click_and_drag(),
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("mix_paper"), r));
        self.input(ui, r);
        if let Some((offset, size, data)) =
            self.paper.pixels(self.texture.is_none())
        {
            let image = egui::ColorImage::from_rgb(size, &data);
            let filter = egui::TextureOptions::LINEAR;
            if let Some(texture) = self.texture.as_mut() {
                texture.set_partial(offset, image, filter);
            } else {
                self.texture = Some(ui.ctx().load_texture(
                    "ink-mixing-sheet",
                    image,
                    filter,
                ));
            }
        }
        let painter = ui.painter_at(r);
        if let Some(texture) = &self.texture {
            painter.image(
                texture.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        painter.rect_stroke(
            r,
            0.,
            Stroke::new(1., Color32::from_gray(36)),
            egui::StrokeKind::Inside,
        );
        if let Some(p) = response.hover_pos() {
            if self.tool == Tool::Pick
                || self.sampling
                || ui.input(|i| i.modifiers.alt)
            {
                response.on_hover_cursor(egui::CursorIcon::Crosshair);
            } else {
                response.on_hover_cursor(egui::CursorIcon::None);
                let radius =
                    (width * self.diameter as f32 / (2. * W as f32)).max(2.);
                painter.circle_stroke(
                    p,
                    radius,
                    Stroke::new(1., Color32::BLACK),
                );
                painter.circle_stroke(
                    p,
                    radius - 1.,
                    Stroke::new(1., Color32::WHITE),
                );
            }
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (mode, name, key) in [
                (Tool::Paint, "붓", "B"),
                (Tool::Blend, "섞기", "M"),
                (Tool::Pick, "스포이트", "I"),
                (Tool::Erase, "지우개", "E"),
            ] {
                let button = ui
                    .selectable_label(self.tool == mode, name)
                    .on_hover_text(format!("{name} ({key})"));
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("mix_mode", name)),
                        button.rect,
                    )
                });
                if button.clicked() {
                    self.tool = mode;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (label, enabled, forward) in [
                ("실행 취소", self.paper.can_undo(), false),
                ("다시 실행", self.paper.can_redo(), true),
            ] {
                let r = ui.add_enabled(enabled, egui::Button::new(label));
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("mix_action", label)), r.rect)
                });
                if r.clicked() {
                    self.paper.history(forward);
                }
            }
            let clear = ui.button("비우기").on_hover_text(
                "혼합한 색을 지웁니다. 실행 취소할 수 있습니다.",
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("mix_action", "비우기")),
                    clear.rect,
                )
            });
            if clear.clicked() {
                self.paper.clear();
            }
        });
    }

    fn sources(
        &mut self,
        ui: &mut Ui,
        sets: &super::ColorSets,
        recent: &[Ink],
    ) {
        widgets::numeric_slider(
            ui,
            &mut self.diameter,
            4..=96,
            "붓 크기",
            0,
            " px",
        );
        ui.horizontal_wrapped(|ui| {
            for (label, n) in [("소", 12), ("중", 36), ("대", 72)] {
                let r = ui.selectable_label(self.diameter == n, label);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("mix_size", label)), r.rect)
                });
                if r.clicked() {
                    self.diameter = n;
                }
            }
        });
        ui.separator();
        for (label, group, colors) in [
            ("메인 · 서브", "editor_mix_inks", self.inks.as_slice()),
            ("기본색", "editor_mix_base", STARTERS.as_slice()),
            (sets.name(), "editor_mix_pins", sets.pins().0.as_slice()),
            ("최근 색", "editor_mix_recent", recent),
        ] {
            if !colors.is_empty() {
                ui.add(egui::Label::new(label).truncate()).on_hover_text(label);
                if let Some(ink) = grid(ui, colors, Some(self.color), group, 6)
                {
                    self.color = ink;
                    self.tool = Tool::Paint;
                }
            }
        }
    }

    fn keyboard(&mut self, ctx: &egui::Context) -> bool {
        if ctx.text_edit_focused() || self.paper.active() || self.sampling {
            return false;
        }
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
                || i.consume_key(Modifiers::COMMAND, Key::Y)
            {
                self.paper.history(true);
            } else if i.consume_key(Modifiers::COMMAND, Key::Z) {
                self.paper.history(false);
            }
            for (k, tool) in [
                (Key::B, Tool::Paint),
                (Key::M, Tool::Blend),
                (Key::I, Tool::Pick),
                (Key::E, Tool::Erase),
            ] {
                if i.consume_key(Modifiers::NONE, k) {
                    self.tool = tool;
                }
            }
            i.consume_key(Modifiers::COMMAND, Key::Enter)
        })
    }

    fn preview(&mut self, ui: &mut Ui) {
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("mix_preview"),
                (self.color, self.diameter),
            )
        });
        ui.horizontal_wrapped(|ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(42., 26.), Sense::hover());
            let [r, g, b] = self.color;
            ui.painter().rect_filled(rect, 2., Color32::from_rgb(r, g, b));
            ui.label(hex_text(self.color));
            for (i, name) in ["메인", "서브"].into_iter().enumerate() {
                let selected = i == self.target;
                let choice = ui
                    .selectable_label(selected, name)
                    .on_hover_text("선택한 칸에 혼합색 적용");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("mix_target", i)), choice.rect)
                });
                let (rect, _) =
                    ui.allocate_exact_size(vec2(24., 24.), Sense::hover());
                if tile(
                    ui,
                    rect,
                    self.inks[i],
                    selected.then_some(self.inks[i]),
                    ("editor_mix_target", false, i),
                ) || choice.clicked()
                {
                    self.target = i;
                }
            }
        });
    }
}

impl Parfait {
    pub(crate) fn open_mixing_palette(&mut self) {
        let (inks, target) = self.drawing_inks();
        self.settings.mixing = Some(Mixing {
            inks,
            target,
            color: inks[target],
            paper: Paper::from_sheet(
                self.settings.mixed_sheet.clone().unwrap_or_default(),
            ),
            tool: Tool::Paint,
            diameter: 36,
            texture: None,
            last_frame: None,
            sampling: false,
        });
    }

    pub(crate) fn mixing_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.settings.mixing.take() else {
            return;
        };
        let mut open = true;
        let mut cancel = false;
        let mut accept = draft.keyboard(ctx);
        let size = ctx.content_rect().size();
        let width = (size.x - 44.).clamp(270., 620.);
        let height = (size.y - 205.).clamp(125., 375.);
        egui::Window::new("색 혼합 팔레트")
            .id(egui::Id::new("color_mixing"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                ctx.content_rect().center()
                    - vec2(width / 2., height / 2. + 80.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                let pins = &self.tools.pinned_colors;
                let recent = &self.tools.recent_colors.0;
                if width >= 525. {
                    ui.horizontal_top(|ui| {
                        let left = width - 208.;
                        ui.vertical(|ui| {
                            ui.set_width(left);
                            draft.controls(ui);
                            let field =
                                left.min(((height - 105.) * 1.5).max(150.));
                            draft.surface(ui, field);
                            ui.add(
                                egui::Label::new(format!("{OTHER} · 색 추출"))
                                    .truncate(),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical()
                                .max_height(height)
                                .show(ui, |ui| draft.sources(ui, pins, recent));
                        });
                    });
                } else {
                    egui::ScrollArea::vertical().max_height(height).show(
                        ui,
                        |ui| {
                            draft.controls(ui);
                            let field = ui
                                .available_width()
                                .min(360.)
                                .min(((height - 110.) * 1.5).max(160.));
                            draft.surface(ui, field);
                            ui.label(format!("{OTHER} · 색 추출"));
                            draft.sources(ui, pins, recent);
                        },
                    );
                }
                ui.separator();
                draft.preview(ui);
                widgets::action_row(ui, |ui| {
                    cancel = widgets::action_button(ui, "취소", 64.).clicked();
                    let apply = widgets::primary_button(ui, "색상 적용", 100.);
                    let hint = "혼합판 유지 · Cmd/Ctrl + Enter";
                    accept |= apply.on_hover_text(hint).clicked();
                });
            });
        if !open || cancel || ctx.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        if accept {
            self.tools.primary = draft.inks[0];
            self.tools.secondary = draft.inks[1];
            self.tools.front_color = draft.target as u8;
            self.use_ink(draft.color, false);
            self.settings.mixed_sheet = Some(draft.paper.sheet);
            ctx.request_repaint();
        } else {
            self.settings.mixing = Some(draft);
        }
    }
}
