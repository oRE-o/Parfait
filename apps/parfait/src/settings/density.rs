//! UI point sizes only. Thumbnail textures stay cached at their native size.
use super::*;

#[derive(
    Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Density {
    Compact,
    #[default]
    Standard,
    Large,
}

impl Density {
    pub(crate) fn layer_height(self) -> f32 {
        match self {
            Self::Compact => 34.,
            Self::Standard => 42.,
            Self::Large => 56.,
        }
    }

    pub(crate) fn layer_row_height(self, ui: &egui::Ui) -> f32 {
        let body = egui::TextStyle::Body.resolve(ui.style());
        if body.size <= 12. {
            return self.layer_height();
        }
        let secondary =
            egui::FontId::proportional((body.size - 1.).clamp(11., 15.));
        let min_height = ui.fonts_mut(|fonts| {
            fonts.row_height(&body).ceil()
                + fonts.row_height(&secondary).ceil()
                + 6.
        });
        self.layer_height().max(min_height)
    }

    pub(crate) fn subtool_height(self, ui: &egui::Ui, brush: bool) -> f32 {
        let extra =
            (ui.text_style_height(&egui::TextStyle::Body) - 15.).max(0.).ceil();
        self.base_height(brush) + extra
    }

    fn base_height(self, brush: bool) -> f32 {
        match self {
            Self::Compact => 32.,
            Self::Standard if brush => 40.,
            Self::Standard => 42.,
            Self::Large => 56.,
        }
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui, layers: bool) {
        ui.horizontal_wrapped(|ui| {
            for (density, label) in [
                (Self::Compact, "좁게"),
                (Self::Standard, "기본"),
                (Self::Large, "크게"),
            ] {
                let button = ui.selectable_value(self, density, label);
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(("density", layers, label)),
                        button.rect,
                    )
                });
                if button.changed() {
                    ui.ctx().request_repaint();
                }
            }
        });
        if layers {
            ui.weak(format!("행 높이 {:.0} pt · 좁은 열에서는 레이어 이름에 맞춰 썸네일을 줄입니다.", self.layer_row_height(ui)));
        } else {
            ui.weak(format!("기본 높이 {:.0} pt · 큰 글꼴에 맞춰 높이를 늘리고 넓은 팔레트는 여러 열로 표시합니다.", self.base_height(true)));
        }
    }
}

#[derive(
    Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BrushSamples {
    #[default]
    Stroke,
    Tip,
    Name,
}

impl BrushSamples {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Stroke => "획과 이름",
            Self::Tip => "끝 모양과 이름",
            Self::Name => "이름만",
        }
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        ui.label("브러시 견본");
        ui.horizontal_wrapped(|ui| {
            for (mode, hint) in [
                (Self::Stroke, "저장된 설정으로 그린 획 · Brush stroke"),
                (
                    Self::Tip,
                    "이미지 끝의 원본 마스크 또는 기본 끝의 한 점 · Brush tip",
                ),
                (Self::Name, "견본을 만들지 않고 이름 표시 · Names only"),
            ] {
                let button = ui
                    .selectable_value(self, mode, mode.label())
                    .on_hover_text(hint);
                #[cfg(test)]
                ui.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(("brush_samples", mode.label())),
                        button.rect,
                    )
                });
                if button.changed() {
                    ui.ctx().request_repaint();
                }
            }
        });
    }
}
