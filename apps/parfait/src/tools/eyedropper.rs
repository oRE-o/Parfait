//! Sample only the requested artwork pixels. Editor overlays are never inputs.
use super::{Parfait, ToolKind, ToolSettings, Vec2, egui};
use parfait_core::{Document, PixelRect};
use serde::{Deserialize, Serialize};
mod preview;
pub(crate) use preview::Pick;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
pub(super) enum SampleSize {
    #[default]
    Point,
    Three,
    Five,
    Eleven,
    ThirtyOne,
}

impl SampleSize {
    const ALL: [Self; 5] =
        [Self::Point, Self::Three, Self::Five, Self::Eleven, Self::ThirtyOne];
    fn diameter(self) -> u32 {
        match self {
            Self::Point => 1,
            Self::Three => 3,
            Self::Five => 5,
            Self::Eleven => 11,
            Self::ThirtyOne => 31,
        }
    }
    fn label(self) -> String {
        if self == Self::Point {
            return "한 점".into();
        }
        let d = self.diameter();
        format!("{d}×{d}")
    }
}

#[derive(
    Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize,
)]
#[serde(default)]
pub(super) struct Reference {
    top: bool,
    drafts: bool,
    paper: bool,
    locked: bool,
    text: bool,
}

impl Reference {
    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            for (top, label, hint) in [
                (false, "표시 색", "참조 대상의 합성 결과를 가져옵니다."),
                (true, "최상단", "클릭한 위치에서 보이는 가장 위 레이어의 원본 색을 가져옵니다. 주변색도 같은 레이어에서 읽습니다."),
            ] {
                let button = ui.selectable_value(&mut self.top, top, label);
                #[cfg(test)]
                ui.data_mut(|d|d.insert_temp(egui::Id::new(("pick_reference", label)),button.rect));
                button.on_hover_text(hint);
            }
        });
        ui.label("참조에서 제외");
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [
                (&mut self.drafts, "밑그림"),
                (&mut self.paper, "용지"),
                (&mut self.locked, "잠금"),
                (&mut self.text, "텍스트"),
            ] {
                let check = ui.checkbox(value, label);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("pick_reference", label)),
                        check.rect,
                    )
                });
                check.on_hover_text(format!(
                    "{label} 레이어를 색 추출에서 제외합니다."
                ));
            }
        });
    }

    fn filtered<'a>(self, doc: &'a Document) -> std::borrow::Cow<'a, Document> {
        let mut result = std::borrow::Cow::Borrowed(doc);
        if self.drafts || self.paper || self.locked || self.text {
            // Keep the tree and clip bases intact. Document clones share pixels.
            for (i, layer) in doc.layers.iter().enumerate() {
                if layer.visible
                    && ((self.drafts && layer.draft)
                        || (self.locked && layer.locked)
                        || (self.paper && layer.kind.is_paper())
                        || (self.text
                            && doc.native_content(i).is_some_and(|n| {
                                matches!(
                                    n.body().as_ref(),
                                    parfait_core::LayerContent::Text(_)
                                )
                            })))
                {
                    result.to_mut().layers[i].visible = false;
                }
            }
        }
        result
    }
}

impl ToolSettings {
    // A temporary Alt/Option sample uses the displayed-color subtool,
    // independent of the brush and of the current-layer sampler.
    fn sampler_index(&self, kind: ToolKind) -> Option<usize> {
        self.subtools
            .iter()
            .position(|t| Some(t.id) == self.active_id && t.kind == kind)
            .or_else(|| self.subtools.iter().position(|t| t.kind == kind))
    }
}

impl Parfait {
    pub(super) fn eyedropper_controls(
        &mut self,
        ui: &mut egui::Ui,
        kind: ToolKind,
    ) {
        let Some(index) = self.tools.sampler_index(kind) else {
            return;
        };
        let tool = &mut self.tools.subtools[index];
        if kind == ToolKind::Picker {
            tool.sampler.controls(ui);
            ui.separator();
        } else {
            ui.weak("편집 레이어 원본 색 참조");
        }
        let size = &mut tool.sample_size;
        ui.label("샘플 크기");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            for mode in SampleSize::ALL {
                let response = ui.selectable_value(size, mode, mode.label());
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("sample_size", mode)),
                        response.rect,
                    )
                });
                response.on_hover_text(if mode == SampleSize::Point {
                    "한 픽셀의 색을 가져옵니다."
                } else {
                    "주변 픽셀의 투명도를 반영한 평균색을 가져옵니다."
                });
            }
        });
        ui.weak(if *size == SampleSize::Point {
            "투명한 픽셀은 건너뜁니다."
        } else {
            "주변색 평균 · 투명한 픽셀 제외"
        });
        let mut show = !tool.hide_sample_ring;
        if ui.checkbox(&mut show, "색 비교 원").on_hover_text("누른 채 움직여 색을 비교하고 놓아서 선택합니다. Esc로 취소합니다.").changed() {
            tool.hide_sample_ring = !show;
        }
    }

    pub(super) fn eyedropper_reset(
        &mut self,
        ui: &mut egui::Ui,
        kind: ToolKind,
    ) {
        let Some(index) = self.tools.sampler_index(kind) else {
            return;
        };
        let tool = &mut self.tools.subtools[index];
        let modified = tool.hide_sample_ring
            || tool.sample_size != SampleSize::Point
            || tool.sampler != Reference::default();
        ui.add_enabled_ui(modified, |ui| {
            let reset = crate::widgets::flat_icon(
                ui,
                crate::widgets::Icon::Undo,
                false,
                "이 스포이드의 설정만 초기화 · Reset eyedropper",
                24.,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("pick_reference", "초기화")),
                    reset.rect,
                )
            });
            if reset.clicked() {
                tool.hide_sample_ring = false;
                tool.sampler = Reference::default();
                tool.sample_size = SampleSize::Point;
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
}

fn sample(
    doc: &Document,
    p: Vec2,
    kind: ToolKind,
    size: SampleSize,
    reference: Reference,
) -> Option<[u8; 3]> {
    if !p.is_finite()
        || p.x < 0.
        || p.y < 0.
        || p.x >= doc.width as f32
        || p.y >= doc.height as f32
    {
        return None;
    }
    let (x, y) = (p.x as u32, p.y as u32);
    let radius = size.diameter() / 2;
    let rect = PixelRect {
        x0: x.saturating_sub(radius),
        y0: y.saturating_sub(radius),
        x1: (x + radius + 1).min(doc.width),
        y1: (y + radius + 1).min(doc.height),
    };
    // Straight RGB weighted by coverage, at most 31 × 31 pixels.
    let mut sum = [0u32; 3];
    let mut weight = 0u32;
    let mut add = |pixel: &[u8]| {
        let alpha = u32::from(pixel[3]);
        weight += alpha;
        for (total, &value) in sum.iter_mut().zip(pixel) {
            *total += u32::from(value) * alpha;
        }
    };
    let view = if kind == ToolKind::PickerLayer {
        std::borrow::Cow::Borrowed(doc)
    } else {
        reference.filtered(doc)
    };
    let source = if kind == ToolKind::PickerLayer {
        Some(doc.active)
    } else if reference.top {
        Some(view.layer_at(x, y)?)
    } else {
        None
    };
    if let Some(index) = source {
        let layer = &view.layers[index];
        for y in rect.y0..rect.y1 {
            for x in rect.x0..rect.x1 {
                add(&layer.source_pixel((y * doc.width + x) as usize));
            }
        }
    } else {
        for pixel in view.composite_region(rect).chunks_exact(4) {
            add(pixel);
        }
    }
    (weight != 0).then(|| sum.map(|s| ((s + weight / 2) / weight) as u8))
}

#[cfg(test)]
mod tests;
