//! Palette-only templates. The drawing, tool bindings and named layouts are
//! deliberately outside the template so switching never replaces them.
use super::{Command, Location, Workspace, egui};
use crate::workspace::Palette::{self, *};

struct Preset {
    title: &'static str,
    summary: &'static str,
    shortcut: Option<Command>,
    left: &'static [(Palette, f32)],
    right: &'static [(Palette, f32)],
    widths: [f32; 2],
}

const PRESETS: [Preset; 6] = [
    Preset {
        title: "선화",
        shortcut: None,
        summary: "보조 도구와 크기를 한쪽에 모아 선을 그리면서 전체 구도를 확인합니다.",
        left: &[(Brushes, 300.), (Properties, 285.), (Sizes, 140.)],
        right: &[(Navigator, 190.), (Layers, 490.)],
        widths: [238., 230.],
    },
    Preset {
        title: "채색",
        shortcut: None,
        summary: "컬러 휠로 고른 색을 세밀하게 조절하고 자주 쓰는 색을 견본에 모읍니다.",
        left: &[(Brushes, 225.), (Properties, 240.), (Color, 275.)],
        right: &[(Sliders, 184.), (Swatches, 186.), (Layers, 360.)],
        widths: [270., 274.],
    },
    Preset {
        title: "일러스트",
        shortcut: Some(Command::IllustrationWorkspace),
        summary: "서브 뷰로 참조 그림을 보면서 도구 슬라이더와 컬러 휠로 붓과 색을 조절합니다.",
        left: &[(Brushes, 300.), (ToolSliders, 130.), (Color, 270.)],
        right: &[(SubView, 310.), (Layers, 390.)],
        widths: [244., 278.],
    },
    Preset {
        title: "코믹",
        shortcut: Some(Command::ComicWorkspace),
        summary: "내비게이터로 페이지를 확인하고 정렬 도구로 글자와 레이어를 배치합니다.",
        left: &[(Brushes, 260.), (Properties, 215.), (QuickAccess, 215.)],
        right: &[(Navigator, 184.), (Alignment, 210.), (Layers, 300.)],
        widths: [225., 264.],
    },
    Preset {
        title: "레이어 편집",
        shortcut: None,
        summary: "레이어와 작업 내역을 넓게 펼쳐 놓고 내비게이터로 결과를 확인합니다.",
        left: &[(Navigator, 218.), (Properties, 380.)],
        right: &[(Layers, 475.), (History, 210.)],
        widths: [225., 318.],
    },
    Preset {
        title: "넓은 캔버스",
        shortcut: None,
        summary: "한쪽에 보조 도구와 레이어만 모아 그림을 그릴 공간을 넓힙니다.",
        left: &[],
        right: &[(Brushes, 280.), (Layers, 420.)],
        widths: [248., 222.],
    },
];

impl Preset {
    fn columns(
        &self,
        mirrored: bool,
    ) -> [(Location, &[(Palette, f32)], f32); 2] {
        let [l, r] = self.widths;
        if mirrored {
            [(Location::Left, self.right, r), (Location::Right, self.left, l)]
        } else {
            [(Location::Left, self.left, l), (Location::Right, self.right, r)]
        }
    }
    fn build(&self, current: &Workspace, mirrored: bool) -> Workspace {
        let mut workspace = Workspace::default();
        let columns = self.columns(mirrored);
        workspace.left_width = columns[0].2;
        workspace.right_width = columns[1].2;
        for panel in &mut workspace.panels {
            // Retain the user's window size and fade setting for later undocking.
            if let Some(old) =
                current.panels.iter().find(|p| p.palette == panel.palette)
            {
                panel.inactive_opacity = old.inactive_opacity;
                panel.window_rect = old.window_rect;
                panel.rect = old.rect;
            }
            panel.visible = panel.palette == Tools;
            for (side, rows, _) in columns {
                if let Some(&(_, height)) =
                    rows.iter().find(|&&(palette, _)| palette == panel.palette)
                {
                    panel.visible = true;
                    panel.collapsed = false;
                    panel.location = side;
                    panel.height = height;
                }
            }
        }
        workspace.panels.sort_by_key(|p| {
            self.left
                .iter()
                .chain(self.right)
                .position(|&(palette, _)| palette == p.palette)
                .unwrap_or(usize::MAX)
        });
        workspace
    }

    fn thumbnail(
        &self,
        ui: &egui::Ui,
        rect: egui::Rect,
        selected: bool,
        mirrored: bool,
    ) {
        let color = if selected {
            ui.visuals().selection.stroke.color
        } else {
            ui.visuals().weak_text_color()
        };
        let paint = ui.painter();
        let unit = (rect.width() / 1000.).min(0.22);
        let mut canvas = rect;
        paint.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(5., rect.height())),
            1.,
            color,
        );
        canvas.min.x += 8.;
        for (side, rows, width) in self.columns(mirrored) {
            let left = side == Location::Left;
            if rows.is_empty() {
                continue;
            }
            let w = width * unit;
            let x = if left { canvas.left() } else { canvas.right() - w };
            if left {
                canvas.min.x += w + 3.;
            } else {
                canvas.max.x -= w + 3.;
            }
            let total: f32 = rows.iter().map(|(_, h)| h).sum();
            // Reserve enough room for the small size/slider palettes. Keep the
            // remaining height proportional and never draw into another row.
            let minimum = 14_f32.min(rect.height() / rows.len() as f32);
            let remaining =
                (rect.height() - minimum * rows.len() as f32).max(0.);
            let mut y = rect.top();
            for &(palette, h) in rows {
                let height = minimum + remaining * h / total;
                let slot = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    egui::vec2(w, height),
                )
                .shrink2(egui::vec2(0., 1.));
                let strong = matches!(palette, Brushes | Layers);
                paint.rect_filled(
                    slot,
                    2.,
                    color.gamma_multiply(if strong { 0.9 } else { 0.65 }),
                );
                if slot.width() >= 15. && slot.height() >= 10. {
                    paint.text(
                        slot.center(),
                        egui::Align2::CENTER_CENTER,
                        palette.icon().glyph(),
                        egui::FontId::new(
                            10_f32.min(slot.height() - 1.),
                            egui::FontFamily::Name("icons".into()),
                        ),
                        ui.visuals().extreme_bg_color,
                    );
                }
                y += height;
            }
        }
        paint.rect_filled(canvas, 2., ui.visuals().extreme_bg_color);
        let side = (canvas.width() * 0.64).min(canvas.height() * 0.9);
        paint.rect_filled(
            egui::Rect::from_center_size(
                canvas.center(),
                egui::vec2(side, side * 0.74),
            ),
            1.,
            ui.visuals().text_color(),
        );
    }
}

pub(super) struct Picker {
    index: usize,
    mirrored: bool,
}

impl Picker {
    pub(super) fn new(current: &Workspace, command: Command) -> Self {
        let requested =
            PRESETS.iter().position(|preset| preset.shortcut == Some(command));
        for mirrored in [false, true] {
            if let Some(index) = PRESETS.iter().position(|preset| {
                preset.build(current, mirrored).same_preferences(current)
            }) {
                return Self { index: requested.unwrap_or(index), mirrored };
            }
        }
        Self { index: requested.unwrap_or(0), mirrored: false }
    }

    pub(super) fn layout(&self, current: &Workspace) -> Workspace {
        PRESETS[self.index].build(current, self.mirrored)
    }

    pub(super) fn navigate(&mut self, ctx: &egui::Context) -> bool {
        use egui::{Key, Modifiers};
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::Home) {
                self.index = 0;
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                self.index = PRESETS.len() - 1;
            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                self.index = self.index.saturating_sub(1);
            } else if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                self.index = (self.index + 1).min(PRESETS.len() - 1);
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                if self.index >= 2 {
                    self.index -= 2;
                }
            } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                if self.index + 2 < PRESETS.len() {
                    self.index += 2;
                }
            } else {
                return false;
            }
            true
        })
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, focus: bool) -> bool {
        let mut switch = false;
        let swapped = ui.horizontal_wrapped(|ui| {
            let toggle = ui.checkbox(&mut self.mirrored, "좌우 배치 바꾸기")
                .on_hover_text("왼쪽과 오른쪽 팔레트 열을 서로 바꿉니다. 도구 아이콘과 그림은 그대로 둡니다. · Swap palette columns");
            ui.add_space(8.);
            ui.weak("방향키로 선택 · Enter로 전환");
            toggle.changed()
        }).inner;
        let width = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
        let height = (ui.ctx().content_rect().height() * 0.12).clamp(76., 104.);
        let text_height = ui.text_style_height(&egui::TextStyle::Button);
        for (row, pair) in PRESETS.chunks(2).enumerate() {
            ui.horizontal(|ui| {
                for (col, preset) in pair.iter().enumerate() {
                    let index = row * 2 + col;
                    let selected = self.index == index;
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(width, height),
                        egui::Sense::click(),
                    );
                    let style =
                        ui.style().interact_selectable(&response, selected);
                    ui.painter().rect(
                        rect,
                        5.,
                        style.weak_bg_fill,
                        if selected || response.has_focus() {
                            ui.visuals().selection.stroke
                        } else {
                            style.bg_stroke
                        },
                        egui::StrokeKind::Inside,
                    );
                    let mut preview = rect.shrink2(egui::vec2(12., 9.));
                    preview.max.y -= text_height + 5.;
                    preset.thumbnail(ui, preview, selected, self.mirrored);
                    ui.painter().text(
                        rect.center_bottom() - egui::vec2(0., 7.),
                        egui::Align2::CENTER_BOTTOM,
                        preset.title,
                        egui::TextStyle::Button.resolve(ui.style()),
                        style.fg_stroke.color,
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            selected,
                            preset.title,
                        )
                    });
                    if selected && (focus || swapped) {
                        response.request_focus();
                        if focus {
                            response.scroll_to_me(None);
                        }
                    }
                    if selected {
                        ui.painter().text(
                            rect.left_bottom()
                                + egui::vec2(15., -7. - text_height * 0.5),
                            egui::Align2::CENTER_CENTER,
                            crate::widgets::Icon::Check.glyph(),
                            egui::FontId::new(
                                10.,
                                egui::FontFamily::Name("icons".into()),
                            ),
                            ui.visuals().selection.stroke.color,
                        );
                    }
                    if response.clicked() {
                        self.index = index;
                        // egui can count a recent activation of the dialog's
                        // switch button as the first of three clicks.
                        switch = selected
                            && (response.double_clicked()
                                || response.triple_clicked()
                                || ui.input(|i| {
                                    i.key_pressed(egui::Key::Enter)
                                }));
                        ui.ctx().request_repaint();
                    }
                    response.on_hover_ui(|ui| {
                        ui.strong(preset.title);
                        for (side, rows, _) in preset.columns(self.mirrored) {
                            if !rows.is_empty() {
                                let side = if side == Location::Left {
                                    "왼쪽"
                                } else {
                                    "오른쪽"
                                };
                                let names = rows
                                    .iter()
                                    .map(|(p, _)| p.title())
                                    .collect::<Vec<_>>()
                                    .join(" · ");
                                ui.label(format!("{side}  {names}"));
                            }
                        }
                    });
                }
            });
        }
        ui.label(PRESETS[self.index].summary);
        ui.weak("되돌리기  ·  창 → 워크스페이스 → 직전 팔레트 배치로 전환");
        switch
    }
}
