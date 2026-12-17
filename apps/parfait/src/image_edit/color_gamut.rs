//! Noncontiguous color selection. The existing cancellable preview worker owns
//! sampling and coverage; clicks and controls never modify the source drawing.
use super::*;
use parfait_core::{Document, LayerKind, SampleSource, SelectionMode};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ColorGamut {
    pub point: Option<[u32; 2]>,
    tolerance: f32,
    source: u8,
    mode: SelectionMode,
    selected: u64,
    folder: u64,
}
impl ColorGamut {
    pub fn new(app: &Parfait) -> Self {
        let doc = &app.documents.active_session.document;
        let layer = &doc.layers[doc.active];
        let folder = if layer.kind == LayerKind::Folder {
            Some(doc.active)
        } else {
            layer.parent.and_then(|id| doc.layer_index(id))
        };
        Self {
            point: None,
            tolerance: 10.,
            source: 0,
            mode: SelectionMode::Replace,
            selected: app.selected_layer_mask(),
            folder: folder.and_then(|i| doc.layer_subtree_mask(i)).unwrap_or(0),
        }
    }
    fn sample_source(&self) -> SampleSource {
        match self.source {
            1 => SampleSource::Active,
            2 => SampleSource::Reference,
            3 => SampleSource::Layers(self.selected),
            4 => SampleSource::Layers(self.folder),
            _ => SampleSource::Composite,
        }
    }
    pub fn reason(&self, doc: &Document) -> Option<&'static str> {
        if let Some(reason) = parfait_storage::selection_update_error(doc, true)
        {
            return Some(reason);
        }
        if self.source == 2 && !doc.layers.iter().any(|l| l.reference) {
            return Some("레이어 팔레트에서 참조 레이어를 먼저 지정해 주세요.");
        }
        if self.source == 4 && self.folder == 0 {
            return Some("폴더 또는 폴더 안의 레이어를 선택해 주세요.");
        }
        if self.mode == SelectionMode::Subtract && doc.selection.is_none() {
            return Some("삭제할 선택 범위를 먼저 만들어 주세요.");
        }
        if self.point.is_some_and(|[x, y]| x >= doc.width || y >= doc.height) {
            return Some("캔버스 안의 색을 눌러 주세요.");
        }
        None
    }
    pub fn apply(
        &self,
        doc: &mut Document,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        let Some([x, y]) = self.point else {
            return false;
        };
        if self.reason(doc).is_some() {
            return false;
        }
        let Some(coverage) = doc.region_at_cancellable(
            x,
            y,
            self.tolerance,
            false,
            self.sample_source(),
            &cancelled,
        ) else {
            return false;
        };
        doc.combine_selection_cancellable(coverage, self.mode, cancelled)
    }
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        ui.label("그림에서 원하는 색을 누르세요.");
        ui.weak("서로 떨어진 영역도 같은 색이면 함께 선택합니다.");
        crate::widgets::numeric_slider(
            ui,
            &mut self.tolerance,
            0. ..=100.,
            "색의 오차",
            1,
            "",
        );
        ui.horizontal(|ui| {
            ui.label("작성 방법");
            for (mode, label) in [
                (SelectionMode::Replace, "새 선택"),
                (SelectionMode::Add, "추가"),
                (SelectionMode::Subtract, "삭제"),
            ] {
                let response = ui.selectable_value(&mut self.mode, mode, label);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("gamut_mode", label)),
                        response.rect,
                    )
                });
                let _ = response;
            }
        });
        ui.horizontal(|ui| {
            ui.label("참조 대상");
            egui::ComboBox::from_id_salt("gamut_source")
                .selected_text(
                    [
                        "전체 레이어",
                        "편집 레이어",
                        "참조 레이어",
                        "선택한 레이어",
                        "같은 폴더",
                    ][usize::from(self.source)],
                )
                .show_ui(ui, |ui| {
                    for (i, label) in [
                        "전체 레이어",
                        "편집 레이어",
                        "참조 레이어",
                        "선택한 레이어",
                        "같은 폴더",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.selectable_value(&mut self.source, i as u8, *label);
                    }
                });
        });
        if let Some([x, y]) = self.point {
            ui.weak(format!("선택 위치: {}, {} px", x + 1, y + 1));
        }
        ui.weak("파란색은 적용할 선택 범위입니다. 확인 전에는 원래 선택이 유지됩니다.");
    }
}
impl Parfait {
    pub(super) fn color_gamut_canvas(
        &self,
        ctx: &egui::Context,
        draft: &mut EditDialog,
    ) {
        if draft.command != Command::SelectColorGamut {
            return;
        }
        let Some(rect) = self.image_edit.canvas_rect else {
            return;
        };
        let doc = &self.documents.active_session.document;
        let size = egui::vec2(doc.width as f32, doc.height as f32);
        let view = &self.documents.active_session.view;
        egui::Area::new(egui::Id::new("color_gamut_canvas"))
            .order(egui::Order::Middle)
            .fixed_pos(rect.min)
            .movable(false)
            .constrain(false)
            .fade_in(false)
            .show(ctx, |ui| {
                let (_, response) =
                    ui.allocate_exact_size(rect.size(), egui::Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        "그림에서 색역 선택",
                    )
                });
                let response =
                    response.on_hover_cursor(egui::CursorIcon::Crosshair);
                if response.clicked()
                    && let Some(pos) = response.interact_pointer_pos()
                {
                    let p = view.document(pos, rect, size);
                    if p.x >= 0. && p.y >= 0. && p.x < size.x && p.y < size.y {
                        draft.gamut.point =
                            Some([p.x.floor() as u32, p.y.floor() as u32]);
                        draft.error = None;
                    }
                }
                if let Some([x, y]) = draft.gamut.point {
                    let center = view.screen(
                        egui::vec2(x as f32 + 0.5, y as f32 + 0.5),
                        rect,
                        size,
                    );
                    let painter = ui.painter().with_clip_rect(rect);
                    painter.circle_stroke(
                        center,
                        6.,
                        egui::Stroke::new(3., egui::Color32::BLACK),
                    );
                    painter.circle_stroke(
                        center,
                        6.,
                        egui::Stroke::new(1., egui::Color32::WHITE),
                    );
                }
            });
    }
}

#[cfg(test)]
mod tests;
