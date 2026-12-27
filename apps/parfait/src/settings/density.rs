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

    pub(crate) fn subtool_height(self, brush: bool) -> f32 {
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
            ui.weak(format!("행 높이 {:.0} pt · 좁은 열에서는 레이어 이름에 맞춰 썸네일을 줄입니다.", self.layer_height()));
        } else {
            ui.weak(format!("브러시 높이 {:.0} pt · 팔레트를 넓히면 브러시를 여러 열로 표시합니다.", self.subtool_height(true)));
        }
    }
}
