//! Paired foreground and selection colors for the application chrome only.
use super::{Brightness, Color32, Skin, egui};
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
    Custom([u8; 3]),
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
            Self::Custom(_) => "직접 지정",
        }
    }

    pub(crate) fn input_rgb(self, skin: Skin) -> [u8; 3] {
        if let Self::Custom(rgb) = self {
            rgb
        } else {
            let [r, g, b, _] = self.colors(skin).0.to_array();
            [r, g, b]
        }
    }

    pub(crate) fn colors(self, skin: Skin) -> (Color32, Color32) {
        let (ink, fill) = match self {
            Self::Auto => {
                let s = skin.visuals().selection;
                return (s.stroke.color, s.bg_fill);
            }
            Self::Custom(rgb) => return custom_pair(rgb),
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

// Use the same pair on all four dark skins. Preserve the requested sRGB
// separately so copy, undo and file exchange never accumulate corrections.
fn custom_pair(rgb: [u8; 3]) -> (Color32, Color32) {
    let mix = |target: u8, amount: u32| {
        let [r, g, b] = rgb.map(|v| {
            ((u32::from(v) * (255 - amount) + u32::from(target) * amount + 127)
                / 255) as u8
        });
        Color32::from_rgb(r, g, b)
    };
    let luminance = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    // Find the least tint satisfying the target, including 8-bit rounding.
    let adjust = |target, acceptable: &dyn Fn(f32) -> bool| {
        let mut low = 0;
        let mut high = 255;
        while low < high {
            let mid = (low + high) / 2;
            if acceptable(luminance(mix(target, mid))) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        mix(target, low)
    };
    let ink = adjust(255, &|l| l >= 0.48);
    // A dark selection tinted with the original hue, even for very dark inks.
    let fill = if luminance(mix(0, 0)) > 0.060 {
        adjust(0, &|l| l <= 0.060)
    } else {
        adjust(255, &|l| l >= 0.060)
    };
    (ink, fill)
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Appearance {
    pub skin: Skin,
    pub brightness: Brightness,
    pub accent: Accent,
}

impl Appearance {
    pub(crate) fn visuals(self) -> egui::Visuals {
        let mut v = self.skin.at_brightness(self.brightness);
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
    matches!(
        ui.data(
            |d| d.get_temp::<Appearance>(egui::Id::new("parfait_appearance"))
        ),
        Some(Appearance { skin: Skin::Classic, accent: Accent::Auto, .. })
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        r * 0.2126 + g * 0.7152 + b * 0.0722
    }

    #[test]
    fn brightness_preserves_classic_and_surface_hierarchy_and_contrast() {
        for skin in Skin::ALL {
            for accent in Accent::ALL.into_iter().chain([
                Accent::Custom([0; 3]),
                Accent::Custom([255; 3]),
                Accent::Custom([23, 5, 210]),
            ]) {
                let normal =
                    Appearance { skin, accent, ..Default::default() }.visuals();
                let mut last = 0.;
                for brightness in Brightness::ALL {
                    let v = Appearance { skin, accent, brightness }.visuals();
                    if skin == Skin::Classic {
                        assert_eq!(normal, v);
                        continue;
                    }
                    assert!(luminance(v.panel_fill) > last);
                    last = luminance(v.panel_fill);
                    assert_eq!(v.selection, normal.selection);
                    let layers = [
                        v.extreme_bg_color,
                        v.panel_fill,
                        v.faint_bg_color,
                        v.widgets.inactive.bg_fill,
                        v.widgets.hovered.bg_fill,
                    ];
                    assert!(
                        layers
                            .windows(2)
                            .all(|w| luminance(w[0]) < luminance(w[1]))
                    );
                    let contrast =
                        |a, b| (luminance(a) + 0.05) / (luminance(b) + 0.05);
                    for bg in layers
                        .into_iter()
                        .chain([v.window_fill, v.selection.bg_fill])
                    {
                        assert!(contrast(v.text_color(), bg) >= 4.5);
                        if bg != v.widgets.hovered.bg_fill
                            && bg != v.widgets.inactive.bg_fill
                        {
                            for fg in
                                [v.selection.stroke.color, v.weak_text_color()]
                            {
                                assert!(
                                    contrast(fg, bg) >= 4.5,
                                    "{skin:?} {brightness:?} {accent:?} {fg:?} {bg:?} {}",
                                    contrast(fg, bg)
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn custom_accent_keeps_input_and_contrast_on_each_skin() {
        for skin in Skin::ALL {
            for r in [0, 16, 73, 128, 204, 255] {
                for g in [0, 25, 64, 130, 170, 242, 255] {
                    for b in [0, 50, 127, 175, 255] {
                        let rgb = [r, g, b];
                        let accent = Accent::Custom(rgb);
                        let visuals =
                            Appearance { skin, accent, ..Default::default() }
                                .visuals();
                        assert_eq!(accent.input_rgb(skin), rgb);
                        let (ink, fill) = accent.colors(skin);
                        assert_eq!(visuals.selection.stroke.color, ink);
                        assert_eq!(visuals.selection.bg_fill, fill);
                        for bg in
                            [fill, visuals.panel_fill, visuals.window_fill]
                        {
                            for fg in [ink, visuals.text_color()] {
                                assert!(
                                    (luminance(fg) + 0.05)
                                        / (luminance(bg) + 0.05)
                                        >= 4.5,
                                    "{skin:?} {rgb:?} {bg:?} {fg:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
        let color = Accent::Custom([120, 243, 221]);
        assert_eq!(
            color.colors(Skin::Plum).0,
            Color32::from_rgb(120, 243, 221)
        );
        assert_ne!(
            Accent::Custom([0; 3]).colors(Skin::Classic).0,
            Color32::BLACK
        );
    }

    #[test]
    fn accent_pairs_keep_text_legible_and_auto_restores_the_full_skin() {
        for skin in Skin::ALL {
            let base = skin.visuals();
            for accent in Accent::ALL {
                let v =
                    Appearance { skin, accent, ..Default::default() }.visuals();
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
