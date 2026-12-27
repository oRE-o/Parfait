//! Paired foreground and selection colors for the application chrome only.
use super::{Color32, Skin, egui};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Accent {
    #[default]
    Auto,
    Blue,
    Mint,
    Amber,
    Coral,
    Rose,
    Violet,
    Silver,
}

impl Accent {
    pub(crate) const ALL: [Self; 8] = [
        Self::Auto,
        Self::Blue,
        Self::Mint,
        Self::Amber,
        Self::Coral,
        Self::Rose,
        Self::Violet,
        Self::Silver,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Auto => "스킨 기본",
            Self::Blue => "하늘",
            Self::Mint => "민트",
            Self::Amber => "호박",
            Self::Coral => "산호",
            Self::Rose => "장미",
            Self::Violet => "보라",
            Self::Silver => "은빛",
        }
    }

    pub(crate) fn colors(self, skin: Skin) -> (Color32, Color32) {
        let (ink, fill) = match self {
            Self::Auto => {
                let s = skin.visuals().selection;
                return (s.stroke.color, s.bg_fill);
            }
            Self::Blue => (0x96ceff, 0x244668),
            Self::Mint => (0x84eacb, 0x174d45),
            Self::Amber => (0xffd176, 0x56401a),
            Self::Coral => (0xffb89a, 0x63352b),
            Self::Rose => (0xffabd1, 0x63304b),
            Self::Violet => (0xcdbaff, 0x493869),
            Self::Silver => (0xd5dce7, 0x404650),
        };
        let rgb = |n: u32| {
            Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
        };
        (rgb(ink), rgb(fill))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Appearance {
    pub skin: Skin,
    pub accent: Accent,
}

impl Appearance {
    pub(crate) fn visuals(self) -> egui::Visuals {
        let mut v = self.skin.visuals();
        if self.accent == Accent::Auto {
            return v;
        }
        let (ink, fill) = self.accent.colors(self.skin);
        v.selection.stroke.color = ink;
        v.selection.bg_fill = fill;
        v.hyperlink_color = ink;
        v.text_cursor.stroke.color = ink;
        v.ime_composition.active_underline_stroke.color = ink;
        v.widgets.hovered.bg_stroke.color = ink.gamma_multiply(0.75);
        for state in [&mut v.widgets.active, &mut v.widgets.open] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke.color = ink;
        }
        v
    }

    pub(crate) fn install(self, ctx: &egui::Context) {
        // Settings previews and detached windows share this context.
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("parfait_appearance"), self)
        });
        ctx.set_visuals_of(egui::Theme::Dark, self.visuals());
        ctx.request_repaint();
    }
}

pub(crate) fn classic_defaults(ui: &egui::Ui) -> bool {
    ui.data(|d| d.get_temp::<Appearance>(egui::Id::new("parfait_appearance")))
        == Some(Appearance { skin: Skin::Classic, accent: Accent::Auto })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        r * 0.2126 + g * 0.7152 + b * 0.0722
    }

    #[test]
    fn accent_pairs_keep_text_legible_and_auto_restores_the_full_skin() {
        for skin in Skin::ALL {
            let base = skin.visuals();
            for accent in Accent::ALL {
                let v = Appearance { skin, accent }.visuals();
                if accent == Accent::Auto {
                    assert_eq!(v, base);
                    continue;
                }
                assert_eq!(v.panel_fill, base.panel_fill);
                assert_eq!(v.window_fill, base.window_fill);
                assert_eq!(v.window_corner_radius, base.window_corner_radius);
                assert_eq!(v.warn_fg_color, base.warn_fg_color);
                assert_eq!(v.error_fg_color, base.error_fg_color);
                let ink = v.selection.stroke.color;
                assert_eq!(ink, v.text_cursor.stroke.color);
                for bg in [v.selection.bg_fill, v.panel_fill, v.window_fill] {
                    for fg in [ink, v.text_color()] {
                        let contrast =
                            (luminance(fg) + 0.05) / (luminance(bg) + 0.05);
                        assert!(
                            contrast >= 4.5,
                            "{skin:?} {accent:?} {fg:?} {bg:?} {contrast}"
                        );
                    }
                }
            }
        }
    }
}
