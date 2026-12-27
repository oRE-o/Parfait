//! A small, pen-friendly creation form. No pixels are allocated until confirmation.
use crate::app::Parfait;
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
    error: Option<String>,
}
const PRESETS: [(&str, u32, u32); 5] = [
    ("기본", 1024, 768),
    ("정사각", 2048, 2048),
    ("가로 화면", 1920, 1080),
    ("세로 화면", 1080, 1920),
    ("A4 비율", 2480, 3508),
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
        let mut open = true;
        let mut accept = false;
        let mut cancel = false;
        egui::Window::new("새 그림")
            .id(egui::Id::new("new_drawing"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(600.)
            .default_pos(ctx.content_rect().center() - egui::vec2(300., 180.))
            .constrain_to(ctx.content_rect().shrink(8.))
            .show(ctx, |ui| {
                ui.set_width(600.);
                ui.horizontal_top(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(210., 250.),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter();
                    painter.rect_filled(rect, 2., Color32::from_gray(43));
                    painter.text(
                        rect.center_top() + egui::vec2(0., 12.),
                        egui::Align2::CENTER_TOP,
                        "미리보기",
                        egui::FontId::proportional(11.),
                        Color32::from_gray(165),
                    );
                    let width = draft.candidate.width.max(1) as f32;
                    let height = draft.candidate.height.max(1) as f32;
                    let zoom = ((rect.width() - 40.) / width)
                        .min((rect.height() - 70.) / height);
                    let canvas = Rect::from_center_size(
                        rect.center(), egui::vec2(width, height) * zoom,
                    );
                    if let Some(color) = draft.candidate.paper {
                        painter.rect_filled(canvas, 0., Color32::from_rgb(
                            color[0], color[1], color[2],
                        ));
                    } else {
                        for y in 0..(canvas.height() / 10.).ceil() as usize {
                            for x in 0..(canvas.width() / 10.).ceil() as usize {
                                let cell = Rect::from_min_size(
                                    canvas.min + egui::vec2(x as f32 * 10., y as f32 * 10.),
                                    egui::vec2(10., 10.),
                                ).intersect(canvas);
                                painter.rect_filled(cell, 0., Color32::from_gray(
                                    if (x + y) % 2 == 0 { 235 } else { 218 },
                                ));
                            }
                        }
                    }
                    painter.rect_stroke(
                        canvas, 0., egui::Stroke::new(1., Color32::from_gray(135)),
                        egui::StrokeKind::Outside,
                    );
                    painter.text(
                        rect.center_bottom() - egui::vec2(0., 12.),
                        egui::Align2::CENTER_BOTTOM,
                        format!("{} × {} px", draft.candidate.width, draft.candidate.height),
                        egui::FontId::proportional(11.), Color32::LIGHT_GRAY,
                    );
                    ui.add_space(12.);
                    ui.vertical(|ui| {
                        ui.set_width(366.);
                        ui.spacing_mut().item_spacing.y = 10.;
                        ui.label("그림 이름");
                        let name = ui.add(
                            egui::TextEdit::singleline(&mut draft.name)
                                .char_limit(128).desired_width(f32::INFINITY),
                        );
                        if draft.focus_name {
                            name.request_focus();
                            draft.focus_name = false;
                        }
                        accept |= name.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.horizontal(|ui| {
                            ui.label("프리셋");
                            let label = PRESETS.iter().find(|(_, width, height)| {
                                *width == draft.candidate.width && *height == draft.candidate.height
                            }).map_or("사용자 지정", |(name, _, _)| *name);
                            egui::ComboBox::from_id_salt("canvas_preset")
                                .selected_text(label).width(245.)
                                .show_ui(ui, |ui| {
                                    for (name, width, height) in PRESETS {
                                        if ui.selectable_label(
                                            draft.candidate.width == width && draft.candidate.height == height,
                                            format!("{name}   {width} × {height}"),
                                        ).clicked() {
                                            draft.candidate.width = width;
                                            draft.candidate.height = height;
                                            ui.close();
                                        }
                                    }
                                });
                        });
                        ui.separator();
                        egui::Grid::new("new_canvas_dimensions")
                            .spacing(egui::vec2(12., 10.))
                            .show(ui, |ui| {
                                ui.label("너비");
                                ui.add(egui::DragValue::new(&mut draft.candidate.width)
                                    .range(1..=4096).suffix(" px"));
                                if ui.button("가로 ↔ 세로").clicked() {
                                    std::mem::swap(&mut draft.candidate.width, &mut draft.candidate.height);
                                }
                                ui.end_row();
                                ui.label("높이");
                                ui.add(egui::DragValue::new(&mut draft.candidate.height)
                                    .range(1..=4096).suffix(" px"));
                                ui.end_row();
                            });
                        ui.horizontal(|ui| {
                            let mut paper = draft.candidate.paper.is_some();
                            ui.checkbox(&mut paper, "용지 색");
                            ui.add_enabled_ui(paper, |ui| {
                                ui.color_edit_button_srgb(&mut draft.paper_color);
                            });
                            draft.candidate.paper = paper.then_some(draft.paper_color);
                            if !paper { ui.weak("투명 배경"); }
                        });
                        ui.weak(format!("새 그림 픽셀 메모리  {:.1} MiB",
                            draft.candidate.bytes() as f64 / (1024. * 1024.)));
                    });
                });
                if let Some(error) = &draft.error {
                    ui.colored_label(Color32::LIGHT_RED, error);
                }
                ui.separator();
                crate::widgets::action_row(ui, |ui| {
                    let button = ui.add_sized([100., 24.], egui::Button::new(
                        egui::RichText::new("만들기").color(Color32::WHITE),
                    ).fill(ui.visuals().selection.bg_fill));
                    accept |= button.clicked();
                    cancel = crate::widgets::action_button(ui, "취소", 80.).clicked();
                });
            });
        if !egui::Popup::is_any_open(ctx) {
            cancel |= ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
            if !ctx.egui_wants_keyboard_input() {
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

#[cfg(test)]
mod tests {
    use super::*;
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
