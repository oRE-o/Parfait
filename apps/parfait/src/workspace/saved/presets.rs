//! Palette-only templates. The drawing, tool bindings and named layouts are
//! deliberately outside the template so switching never replaces them.
use super::{Location, Workspace, egui};
use crate::workspace::Palette::{self, *};

struct Preset {
    title: &'static str,
    summary: &'static str,
    left: &'static [(Palette, f32)],
    right: &'static [(Palette, f32)],
    widths: [f32; 2],
}

const PRESETS: [Preset; 4] = [
    Preset {
        title: "선화",
        summary: "왼쪽에 보조 도구와 속성, 크기를 모으고 오른쪽에 내비게이터와 레이어를 둡니다.",
        left: &[(Brushes, 300.), (Properties, 285.), (Sizes, 140.)],
        right: &[(Navigator, 190.), (Layers, 490.)],
        widths: [238., 230.],
    },
    Preset {
        title: "채색",
        summary: "왼쪽에서 브러시와 컬러 휠을 고르고 오른쪽에서 색상과 레이어를 조절합니다.",
        left: &[(Brushes, 225.), (Properties, 240.), (Color, 275.)],
        right: &[(Sliders, 184.), (Swatches, 186.), (Layers, 360.)],
        widths: [270., 274.],
    },
    Preset {
        title: "레이어 편집",
        summary: "넓은 오른쪽 열에 레이어와 작업 내역을 표시하고 왼쪽에 내비게이터와 속성을 둡니다.",
        left: &[(Navigator, 218.), (Properties, 380.)],
        right: &[(Layers, 475.), (History, 210.)],
        widths: [225., 318.],
    },
    Preset {
        title: "넓은 캔버스",
        summary: "도구 아이콘은 왼쪽에 두고 보조 도구와 레이어만 오른쪽에 모읍니다.",
        left: &[],
        right: &[(Brushes, 280.), (Layers, 420.)],
        widths: [248., 222.],
    },
];

impl Preset {
    fn build(&self, current: &Workspace) -> Workspace {
        let mut workspace = Workspace::default();
        [workspace.left_width, workspace.right_width] = self.widths;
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
            for (side, rows) in
                [(Location::Left, self.left), (Location::Right, self.right)]
            {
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

    fn thumbnail(&self, ui: &egui::Ui, rect: egui::Rect, selected: bool) {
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
        for (left, rows, width) in [
            (true, self.left, self.widths[0]),
            (false, self.right, self.widths[1]),
        ] {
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
            let mut y = rect.top();
            for &(palette, h) in rows {
                let height = rect.height() * h / total;
                let slot = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    egui::vec2(w, height),
                )
                .shrink2(egui::vec2(0., 1.));
                let strong = matches!(palette, Brushes | Layers);
                paint.rect_filled(
                    slot,
                    2.,
                    color.gamma_multiply(if strong { 0.85 } else { 0.5 }),
                );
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
}

impl Picker {
    pub(super) fn new(current: &Workspace) -> Self {
        let index = PRESETS
            .iter()
            .position(|preset| preset.build(current).same_preferences(current))
            .unwrap_or(0);
        Self { index }
    }

    pub(super) fn layout(&self, current: &Workspace) -> Workspace {
        PRESETS[self.index].build(current)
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
        let width = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
        let height = (ui.ctx().content_rect().height() * 0.15).clamp(75., 108.);
        let text_height = ui.text_style_height(&egui::TextStyle::Button);
        for row in 0..2 {
            ui.horizontal(|ui| {
                for index in row * 2..row * 2 + 2 {
                    let preset = &PRESETS[index];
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
                    preset.thumbnail(ui, preview, selected);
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
                    if selected && focus {
                        response.request_focus();
                        response.scroll_to_me(None);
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
                    response.on_hover_text(preset.summary);
                }
            });
        }
        ui.label(PRESETS[self.index].summary);
        ui.weak("원래 배치로 돌아가려면 창 → 워크스페이스 → ‘직전 팔레트 배치로 전환’을 선택하세요.");
        switch
    }
}
