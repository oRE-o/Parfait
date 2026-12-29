//! A small, pen-friendly creation form. No pixels are allocated until confirmation.
mod presets;
use crate::{
    app::Parfait,
    widgets::{
        self, Icon,
        dialog_keys::{APPLY, DialogKeys},
    },
};
use eframe::egui::{self, Color32, Rect};
use parfait_core::{Document, LayerKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Defaults {
    pub width: u32,
    pub height: u32,
    pub paper: Option<[u8; 3]>,
}
impl Default for Defaults {
    fn default() -> Self {
        Self { width: 1024, height: 768, paper: Some([255; 3]) }
    }
}
impl Defaults {
    pub(crate) fn validate(self) -> bool {
        (1..=4096).contains(&self.width) && (1..=4096).contains(&self.height)
    }
    fn bytes(self) -> u64 {
        u64::from(self.width) * u64::from(self.height) * 4
    }
}
pub(crate) struct NewDrawing {
    name: String,
    candidate: Defaults,
    paper_color: [u8; 3],
    focus_name: bool,
    ratio: Option<[u32; 2]>,
    keys: DialogKeys,
    composing: bool,
    error: Option<String>,
}
const PRESETS: [(&str, u32, u32); 8] = [
    ("기본", 1024, 768),
    ("정사각", 2048, 2048),
    ("가로 화면", 1920, 1080),
    ("세로 화면", 1080, 1920),
    ("A4 비율", 2480, 3508),
    ("정사각 · SNS", 1080, 1080),
    ("세로 · SNS", 1080, 1350),
    ("UHD", 3840, 2160),
];
impl Parfait {
    pub(crate) fn request_new_drawing(&mut self) {
        if self.dialog_open() {
            return;
        }
        if !self.tabs.enabled {
            self.new_document();
            return;
        }
        if !self.documents.is_empty() {
            self.finish_stroke();
            self.finish_layer_edit();
        }
        let candidate = self.options.new_canvas;
        self.new_drawing = Some(NewDrawing {
            name: "Untitled".into(),
            paper_color: candidate.paper.unwrap_or([255; 3]),
            candidate,
            focus_name: true,
            ratio: None,
            keys: Default::default(),
            composing: false,
            error: None,
        });
    }
    fn create_drawing(
        &mut self,
        name: &str,
        options: Defaults,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            options.validate(),
            "가로·세로는 1~4096 픽셀이어야 합니다."
        );
        anyhow::ensure!(
            self.documents.tab_order.len() + self.tabs.pending.len()
                < self.documents.max_tabs,
            "열 수 있는 그림 수를 초과했습니다. 다른 그림을 닫아 주세요."
        );
        anyhow::ensure!(
            self.documents.logical_bytes().saturating_add(options.bytes())
                <= self.documents.logical_limit
                && self
                    .can_reserve_pixel_headroom(options.bytes() + 1024 * 1024),
            "새 그림에 필요한 메모리가 부족합니다. 다른 그림을 닫은 뒤 다시 시도해 주세요."
        );
        let mut document =
            Document::new_with_paper(options.width, options.height);
        if let Some(color) = options.paper {
            document.layers[0].kind = LayerKind::Paper(color);
        } else {
            document.layers.remove(0);
            document.active = 0;
        }
        document.name = if name.trim().is_empty() {
            "Untitled".into()
        } else {
            name.trim().chars().take(128).collect()
        };
        document.layers[document.active].name = "레이어 1".into();
        // An explicit custom canvas is user intent, unlike the automatic startup
        // scratch canvas: register its name, dimensions and paper for recovery.
        self.new_document_tab_as(document, false)?;
        self.options.new_canvas = options;
        self.persist_preferences(false);
        Ok(())
    }
    pub(crate) fn new_drawing_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.new_drawing.take() else {
            return;
        };
        let screen = ctx.content_rect();
        let width = (screen.width() - 48.).clamp(254., 656.);
        let current = self.documents.active_key().map(|_| {
            let doc = &self.documents.active_session.document;
            [doc.width, doc.height]
        });
        let mut open = true;
        let popup = egui::Popup::is_any_open(ctx);
        let mut ime = draft.composing;
        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit {
                        text, ..
                    }) => {
                        ime = true;
                        draft.composing = !text.is_empty();
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        draft.composing = false;
                        ime = true;
                    }
                    _ => {}
                }
            }
        });
        let mut accept = draft.keys.apply_shortcut(ctx);
        // The name editor can consume Enter before the window sees it. Never
        // accept a repeat or the same press that committed an IME candidate.
        let enter = !popup && !ime && ctx.input(|input|input.events.iter().any(|event|matches!(event,
            egui::Event::Key { key:egui::Key::Enter, pressed:true, repeat:false, modifiers, .. } if modifiers.is_none()
        )));
        let mut cancel = false;
        egui::Window::new("새 그림")
            .id(egui::Id::new("new_drawing"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(width)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                let tall = ui.text_style_height(&egui::TextStyle::Body) > 22.;
                let max_height = (screen.height()
                    - if tall { 150. } else { 124. })
                .max(110.);
                egui::ScrollArea::vertical()
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let before = draft.candidate;
                        let gallery = width >= 566. && max_height >= 436.;
                        if ui.available_width() >= 530. {
                            ui.horizontal_top(|ui| {
                                let w = (ui.available_width() * 0.35).min(220.);
                                draft.preview(
                                    ui,
                                    egui::vec2(
                                        w,
                                        if tall { 324. } else { 238. },
                                    ),
                                );
                                ui.add_space(9.);
                                ui.vertical(|ui| {
                                    accept |= draft
                                        .fields(ui, current, enter, gallery)
                                });
                            });
                        } else {
                            draft.preview(
                                ui,
                                egui::vec2(ui.available_width(), 98.),
                            );
                            accept |= draft.fields(ui, current, enter, false);
                        }
                        if gallery {
                            ui.separator();
                            draft.size_gallery(ui);
                        }
                        if draft.candidate != before {
                            draft.error = None;
                            ui.ctx().request_repaint();
                        }
                        if let Some(error) = &draft.error {
                            ui.colored_label(
                                ui.visuals().error_fg_color,
                                error,
                            );
                        }
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    let w = ((width - 42.) / 2.).min(106.);
                    cancel = widgets::action_button(ui, "취소", w)
                        .on_hover_text("취소 · Cancel · Esc")
                        .clicked();
                    accept |= widgets::primary_button(ui, "만들기", w)
                        .on_hover_text(format!(
                            "새 그림 만들기 · Create · {APPLY}"
                        ))
                        .clicked();
                    if widgets::flat_icon(
                        ui,
                        Icon::Rotate,
                        false,
                        "크기와 용지 초기화 · Reset size and paper",
                        24.,
                    )
                    .clicked()
                    {
                        draft.ratio = None;
                        draft.candidate = Defaults::default();
                        draft.paper_color = [255; 3];
                        draft.error = None;
                    }
                    if ui.available_width() > 165. {
                        ui.label(
                            egui::RichText::new(format!(
                                "{APPLY} 만들기   ·   Esc 취소"
                            ))
                            .weak()
                            .size(12.),
                        );
                    }
                });
            });
        if !popup && !ime && !egui::Popup::is_any_open(ctx) {
            cancel |= ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
            if enter && !ctx.egui_wants_keyboard_input() {
                accept |= ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                });
            }
        }
        if cancel || !open {
            return;
        }
        if accept {
            match self.create_drawing(&draft.name, draft.candidate) {
                Ok(()) => return,
                Err(error) => draft.error = Some(error.to_string()),
            }
        }
        self.new_drawing = Some(draft);
    }
}

impl NewDrawing {
    fn size(&self) -> [u32; 2] {
        [self.candidate.width, self.candidate.height]
    }
    fn set_size(&mut self, size: [u32; 2]) {
        [self.candidate.width, self.candidate.height] = size;
        if self.ratio.is_some() {
            self.ratio = Some(size);
        }
    }
    fn change_dimension(&mut self, axis: usize, value: u32) {
        let mut size = self.size();
        size[axis] = value.clamp(1, 4096);
        if let Some(ratio) = self.ratio {
            let other = 1 - axis;
            let scaled = |n: u32, a: u32, b: u32| (n * b + a / 2) / a;
            let derived = scaled(size[axis], ratio[axis], ratio[other]);
            size[other] = derived.clamp(1, 4096);
            if derived != size[other] {
                size[axis] = scaled(size[other], ratio[other], ratio[axis])
                    .clamp(1, 4096);
            }
        }
        [self.candidate.width, self.candidate.height] = size;
    }

    fn fields(
        &mut self,
        ui: &mut egui::Ui,
        current: Option<[u32; 2]>,
        accept_enter: bool,
        gallery: bool,
    ) -> bool {
        ui.spacing_mut().item_spacing.y = 7.;
        let large = ui.text_style_height(&egui::TextStyle::Body) > 22.;
        ui.label("그림 이름");
        let name = ui.add(
            egui::TextEdit::singleline(&mut self.name)
                .char_limit(128)
                .desired_width(f32::INFINITY),
        );
        if self.focus_name {
            crate::settings::search::select_all(&name, &self.name);
            self.focus_name = false;
        }
        let accept = accept_enter && name.lost_focus();
        let size = self.size();
        let preset = PRESETS
            .iter()
            .find(|&&(_, w, h)| [w, h] == size)
            .map_or("사용자 지정", |p| p.0);
        ui.horizontal(|ui| {
            if gallery {
                ui.label("크기");
                let caption = format!("{preset}  ·  {}", presets::aspect(size));
                let w = (ui.available_width() - 34.).max(85.);
                ui.add_sized(
                    [w, 25.],
                    egui::Label::new(
                        egui::RichText::new(caption)
                            .color(ui.visuals().selection.stroke.color),
                    )
                    .truncate(),
                );
            } else {
                ui.label("프리셋");
                egui::ComboBox::from_id_salt("canvas_preset")
                    .width((ui.available_width() - 34.).max(85.))
                    .truncate()
                    .selected_text(preset)
                    .show_ui(ui, |ui| {
                        for (name, w, h) in PRESETS {
                            if ui
                                .selectable_label(
                                    [w, h] == size,
                                    format!("{name}   {w} × {h}"),
                                )
                                .clicked()
                            {
                                self.set_size([w, h]);
                                ui.close();
                            }
                        }
                    });
            }
            let match_canvas = ui
                .add_enabled_ui(current.is_some(), |ui| {
                    widgets::flat_icon(
                        ui,
                        Icon::MatchCanvas,
                        false,
                        "현재 그림 크기 사용 · Match canvas size",
                        25.,
                    )
                })
                .inner;
            if match_canvas.clicked()
                && let Some(size) = current
            {
                self.set_size(size);
            }
        });
        ui.separator();
        for (axis, label) in ["너비", "높이"].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [if large { 64. } else { 52. }, 24.],
                    egui::Label::new(label),
                );
                let mut value = self.size()[axis];
                let field = ui.add_sized(
                    [(ui.available_width() - 40.).clamp(90., 320.), 24.],
                    egui::DragValue::new(&mut value)
                        .range(1..=4096)
                        .suffix(" px"),
                );
                if field.changed() {
                    self.change_dimension(axis, value);
                }
                if axis == 0 {
                    if widgets::flat_icon(
                        ui,
                        Icon::SwapDimensions,
                        false,
                        "너비와 높이 교환 · Swap width and height",
                        25.,
                    )
                    .clicked()
                    {
                        self.set_size([
                            self.candidate.height,
                            self.candidate.width,
                        ]);
                    }
                } else {
                    let locked = self.ratio.is_some();
                    if widgets::flat_icon(
                        ui,
                        if locked { Icon::Lock } else { Icon::Unlock },
                        locked,
                        "가로세로 비율 유지 · Lock aspect ratio",
                        25.,
                    )
                    .clicked()
                    {
                        self.ratio = (!locked).then(|| self.size());
                    }
                }
            });
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let mut paper = self.candidate.paper.is_some();
            if ui.selectable_label(paper, "용지 색").clicked() {
                paper = true;
            }
            if ui.selectable_label(!paper, "투명").clicked() {
                paper = false;
            }
            if gallery {
                for (label, rgb) in [
                    ("흰색", [255; 3]),
                    ("미색", [249, 245, 232]),
                    ("회색", [128; 3]),
                    ("검정", [0; 3]),
                ] {
                    let [r, g, b] = rgb;
                    let color = Color32::from_rgb(r, g, b);
                    let selected = paper && self.paper_color == rgb;
                    let stroke = if selected {
                        ui.visuals().selection.stroke
                    } else {
                        ui.visuals().widgets.inactive.bg_stroke
                    };
                    let button = ui.add(
                        egui::Button::new("")
                            .fill(color)
                            .stroke(stroke)
                            .min_size(egui::Vec2::splat(22.)),
                    );
                    if selected {
                        let ink = if r >= 180 {
                            Color32::BLACK
                        } else {
                            Color32::WHITE
                        };
                        ui.painter_at(button.rect).text(
                            button.rect.center(),
                            egui::Align2::CENTER_CENTER,
                            Icon::Check.glyph(),
                            egui::FontId::new(
                                11.,
                                egui::FontFamily::Name("icons".into()),
                            ),
                            ink,
                        );
                    }
                    button.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            button.enabled(),
                            selected,
                            label,
                        )
                    });
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("canvas_paper", label)),
                            button.rect,
                        )
                    });
                    if button.on_hover_text(format!("{label} 용지")).clicked()
                    {
                        paper = true;
                        self.paper_color = rgb;
                    }
                }
            }
            if gallery {
                ui.add_space(6.);
                ui.weak("직접 지정");
            }
            ui.add_enabled_ui(paper, |ui| {
                ui.color_edit_button_srgb(&mut self.paper_color)
                    .on_hover_text("용지 색 · Paper color")
            });
            self.candidate.paper = paper.then_some(self.paper_color);
        });
        ui.weak(format!(
            "픽셀 메모리  {:.1} MiB",
            self.candidate.bytes() as f64 / (1024. * 1024.)
        ));
        accept
    }
    fn preview(&self, ui: &mut egui::Ui, size: egui::Vec2) {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            ui.visuals().menu_corner_radius,
            ui.visuals().extreme_bg_color,
        );
        let [w, h] = self.size();
        let dims = egui::vec2(w as f32, h as f32);
        let full = rect.height() >= 160.;
        let margin = if full { 92. } else { 50. };
        let zoom = ((rect.width() - 32.) / dims.x)
            .min((rect.height() - margin) / dims.y);
        let canvas = Rect::from_center_size(
            rect.center() - egui::vec2(0., if full { 17. } else { 9. }),
            (dims * zoom).max(egui::Vec2::splat(1.)),
        );
        if let Some([r, g, b]) = self.candidate.paper {
            painter.rect_filled(canvas, 0., Color32::from_rgb(r, g, b));
        } else {
            for y in 0..(canvas.height() / 9.).ceil() as usize {
                for x in 0..(canvas.width() / 9.).ceil() as usize {
                    let cell = Rect::from_min_size(
                        canvas.min + egui::vec2(x as f32, y as f32) * 9.,
                        egui::Vec2::splat(9.),
                    )
                    .intersect(canvas);
                    painter.rect_filled(
                        cell,
                        0.,
                        Color32::from_gray(if (x + y) % 2 == 0 {
                            235
                        } else {
                            205
                        }),
                    );
                }
            }
        }
        painter.rect_stroke(
            canvas,
            0.,
            egui::Stroke::new(1., ui.visuals().weak_text_color()),
            egui::StrokeKind::Outside,
        );
        if full {
            let orientation = match w.cmp(&h) {
                std::cmp::Ordering::Greater => "가로",
                std::cmp::Ordering::Less => "세로",
                std::cmp::Ordering::Equal => "정사각",
            };
            let background = if self.candidate.paper.is_some() {
                "용지"
            } else {
                "투명"
            };
            painter.text(
                rect.center_bottom() - egui::vec2(0., 10.),
                egui::Align2::CENTER_BOTTOM,
                format!(
                    "{orientation}  ·  {}  ·  {background}",
                    presets::aspect([w, h])
                ),
                egui::FontId::proportional(
                    egui::TextStyle::Body
                        .resolve(ui.style())
                        .size
                        .clamp(11., 14.),
                ),
                ui.visuals().weak_text_color(),
            );
        }
        painter.text(
            rect.center_bottom() - egui::vec2(0., if full { 30. } else { 10. }),
            egui::Align2::CENTER_BOTTOM,
            format!("{w} × {h} px"),
            egui::FontId::proportional(if full { 15. } else { 12. }),
            ui.visuals().text_color(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visual_presets_change_only_the_draft_and_follow_the_ratio_lock() {
        use egui::{Event, Id, Key};
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen =
            Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960., 720.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.new_drawing_ui(ui.ctx()),
            );
            out.textures_delta.clear();
        };
        let original = app.options.new_canvas;
        let count = app.documents.tab_order.len();
        app.request_new_drawing();
        for _ in 0..5 {
            frame(&mut app, vec![]);
        }
        frame(&mut app, vec![Event::Text("여름".into())]);
        assert_eq!(app.new_drawing.as_ref().unwrap().name, "여름");
        let click = |app: &mut Parfait, id: Id| {
            let r = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
            assert!(screen.contains_rect(r), "{r:?}");
            let pos = r.center();
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    }],
                );
            }
            frame(app, vec![]);
        };
        click(
            &mut app,
            Id::new(("flat_icon", "가로세로 비율 유지 · Lock aspect ratio")),
        );
        click(&mut app, Id::new(("canvas_paper", "미색")));
        for (_, w, h) in PRESETS {
            click(&mut app, Id::new(("canvas_size", [w, h])));
            let draft = app.new_drawing.as_ref().unwrap();
            assert_eq!(draft.size(), [w, h]);
            assert_eq!(draft.ratio, Some([w, h]));
            assert_eq!(draft.candidate.paper, Some([249, 245, 232]));
            assert_eq!(draft.name, "여름");
        }
        let draft = app.new_drawing.as_mut().unwrap();
        draft.change_dimension(0, 1600);
        assert_eq!(draft.size(), [1600, 900]);
        assert_eq!(presets::aspect(draft.size()), "16:9");
        frame(
            &mut app,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert!(app.new_drawing.is_none());
        assert_eq!(app.options.new_canvas, original);
        assert_eq!(app.documents.tab_order.len(), count);
    }

    #[test]
    fn compact_canvas_form_handles_ratio_swaps_and_composition_without_creating()
     {
        use egui::{Event, Key, Pos2};
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(410., 520.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.new_drawing_ui(ui.ctx()),
            );
            out.textures_delta.clear();
        };
        let original = app.options.new_canvas;
        let count = app.documents.tab_order.len();
        app.request_new_drawing();
        for _ in 0..5 {
            frame(&mut app, vec![]);
        }
        for name in ["만들기", "취소"] {
            let r = ctx
                .data(|d| {
                    d.get_temp::<Rect>(egui::Id::new(("action_button", name)))
                })
                .unwrap();
            assert!(screen.contains_rect(r), "{name} {r:?}");
        }
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(
            &mut app,
            vec![
                Event::Ime(egui::ImeEvent::Preedit {
                    text: "한".into(),
                    active_range_chars: None,
                }),
                key(Key::Enter),
            ],
        );
        assert!(app.new_drawing.is_some());
        frame(
            &mut app,
            vec![
                Event::Ime(egui::ImeEvent::Commit("한글".into())),
                key(Key::Enter),
            ],
        );
        assert!(app.new_drawing.is_some());
        // Repeating the Enter held across IME commit must not create a tab.
        frame(&mut app, vec![key(Key::Enter)]);
        assert!(app.new_drawing.is_some());
        let click = |app: &mut Parfait, label: &str| {
            let r = ctx
                .data(|d| {
                    d.get_temp::<Rect>(egui::Id::new(("flat_icon", label)))
                })
                .unwrap();
            assert!(screen.contains_rect(r), "{label} {r:?}");
            let pos = r.center();
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        click(&mut app, "가로세로 비율 유지 · Lock aspect ratio");
        let draft = app.new_drawing.as_mut().unwrap();
        draft.change_dimension(0, 400);
        assert_eq!(draft.size(), [400, 300]);
        draft.change_dimension(1, 4096);
        assert_eq!(draft.size(), [4096, 3072]);
        click(&mut app, "너비와 높이 교환 · Swap width and height");
        let draft = app.new_drawing.as_mut().unwrap();
        assert_eq!(draft.size(), [3072, 4096]);
        draft.change_dimension(1, 800);
        assert_eq!(draft.size(), [600, 800]);
        click(&mut app, "현재 그림 크기 사용 · Match canvas size");
        let doc = &app.documents.active_session.document;
        assert_eq!(
            app.new_drawing.as_ref().unwrap().size(),
            [doc.width, doc.height]
        );
        frame(&mut app, vec![key(Key::Escape)]);
        assert!(app.new_drawing.is_none());
        assert_eq!(app.options.new_canvas, original);
        assert_eq!(app.documents.tab_order.len(), count);
    }

    #[test]
    fn creation_form_cancel_and_preflight_preserve_existing_document_then_recover_custom_canvas()
     {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_document_tabs(directory.path().to_owned()).unwrap();
        let before = app.documents.active_session.document.clone();
        let owner = app.documents.active_session.key;
        let count = app.documents.tab_order.len();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.request_new_drawing();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| app.new_drawing_ui(ui.ctx()),
        );
        output.textures_delta.clear();
        assert!(app.new_drawing.is_none());
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert_eq!(app.documents.active_session.key, owner);
        let defaults = Defaults { width: 7, height: 9, paper: None };
        assert!(
            app.create_drawing("wrong", Defaults { width: 0, ..defaults })
                .is_err()
        );
        let limit = app.documents.logical_limit;
        app.documents.logical_limit = 0;
        assert!(app.create_drawing("too large", defaults).is_err());
        app.documents.logical_limit = limit;
        assert_eq!(app.documents.tab_order.len(), count);
        app.create_drawing("세로 캔버스", defaults).unwrap();
        let doc = &app.documents.active_session.document;
        assert_eq!((doc.width, doc.height), (7, 9));
        assert_eq!(doc.name, "세로 캔버스");
        assert_eq!(doc.layers.len(), 1);
        assert!(doc.composite().iter().all(|value| *value == 0));
        assert_eq!(app.documents.tab_order.len(), count + 1);
        assert!(
            app.documents
                .get_by_key(owner)
                .unwrap()
                .document
                .same_edit_state(&before)
        );
        assert_eq!(app.options.new_canvas, defaults);
        app.persist_preferences(true);
        let saved = parfait_storage::load_preferences(
            &directory.path().join("preferences.sqlite"),
        )
        .unwrap()
        .unwrap();
        let saved: crate::preferences::Preferences =
            serde_json::from_str(&saved).unwrap();
        assert_eq!(saved.options.new_canvas, defaults);
        let custom_id = app.documents.active_id().unwrap();
        eframe::App::on_exit(&mut app, None);
        drop(app);
        let restored = Parfait::open(directory.path().to_owned()).unwrap();
        let doc = &restored.documents.get(custom_id).unwrap().document;
        assert_eq!((doc.width, doc.height), (7, 9));
        assert_eq!(doc.name, "세로 캔버스");
        assert_eq!(doc.layers.len(), 1);
        assert!(doc.composite().iter().all(|value| *value == 0));
    }
}
