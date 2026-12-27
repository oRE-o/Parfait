//! UI colors only. The document, view background and brush inks are independent.
use super::{Color32, egui};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Skin {
    #[default]
    Graphite,
    Lagoon,
    Plum,
    Classic,
}

/// Adjust neutral surfaces together, without shifting selection or ink colors.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Brightness {
    Dim,
    #[default]
    Normal,
    Bright,
}

impl Brightness {
    pub(crate) const ALL: [Self; 3] = [Self::Dim, Self::Normal, Self::Bright];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Dim => "어둡게",
            Self::Normal => "기본",
            Self::Bright => "밝게",
        }
    }

    fn surface(self, c: Color32, lift: i8) -> Color32 {
        // Keep some separation between dark buttons and hovers. On the
        // bright end, lift controls less than panels to retain text contrast.
        let offset = match self {
            Self::Dim => -15,
            Self::Normal => return c,
            Self::Bright => lift,
        };
        let [r, g, b, _] =
            c.to_array().map(|x| x.saturating_add_signed(offset));
        Color32::from_rgb(r, g, b)
    }
}

impl Skin {
    pub(crate) const ALL: [Self; 4] =
        [Self::Graphite, Self::Lagoon, Self::Plum, Self::Classic];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Graphite => "그래파이트",
            Self::Lagoon => "라군",
            Self::Plum => "자두",
            Self::Classic => "클래식",
        }
    }

    pub(crate) fn visuals(self) -> egui::Visuals {
        self.at_brightness(Brightness::Normal)
    }

    pub(super) fn at_brightness(self, brightness: Brightness) -> egui::Visuals {
        // Base, panel, raised surface, button, hover, line, selection and accent.
        let colors = match self {
            Self::Classic => return super::classic(),
            Self::Graphite => [
                0x17191e, 0x22252c, 0x2a2d36, 0x343945, 0x404756, 0x454b59,
                0x344873, 0x9dbbff,
            ],
            Self::Lagoon => [
                0x101d22, 0x182b30, 0x20363c, 0x294349, 0x34545a, 0x39585e,
                0x225350, 0x7be6cd,
            ],
            Self::Plum => [
                0x211822, 0x302432, 0x392d3c, 0x47384a, 0x56445a, 0x5b455c,
                0x613858, 0xffadd4,
            ],
        };
        let [base, panel, raised, button, hover, line, selection, accent] =
            colors.map(|n: u32| {
                Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
            });
        let base = brightness.surface(base, 18);
        let panel = brightness.surface(panel, 18);
        let raised = brightness.surface(raised, 17);
        let button = brightness.surface(button, 14);
        let hover = brightness.surface(hover, 12);
        let line = brightness.surface(line, 14);
        let mut v = egui::Visuals::dark();
        let text = Color32::from_rgb(231, 234, 242);
        let muted = Color32::from_rgb(181, 188, 202);
        v.override_text_color = Some(text);
        v.weak_text_color = Some(muted);
        v.window_fill = panel;
        v.panel_fill = panel;
        v.extreme_bg_color = base;
        v.faint_bg_color = raised;
        v.code_bg_color = base;
        v.hyperlink_color = accent;
        v.selection.bg_fill = selection;
        v.selection.stroke = egui::Stroke::new(1., accent);
        v.text_cursor.stroke.color = accent;
        v.window_stroke = egui::Stroke::new(1., line);
        v.window_corner_radius = 10.into();
        v.menu_corner_radius = 7.into();
        v.window_shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 22,
            spread: 1,
            color: Color32::from_black_alpha(96),
        };
        v.popup_shadow = egui::epaint::Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(88),
        };
        for (widget, fill, edge, ink) in [
            (&mut v.widgets.noninteractive, raised, line, muted),
            (&mut v.widgets.inactive, button, line, text),
            (
                &mut v.widgets.hovered,
                hover,
                accent.gamma_multiply(0.75),
                Color32::WHITE,
            ),
            (&mut v.widgets.active, selection, accent, Color32::WHITE),
            (&mut v.widgets.open, selection, accent, text),
        ] {
            widget.corner_radius = 5.into();
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = egui::Stroke::new(1., edge);
            widget.fg_stroke.color = ink;
        }
        v
    }
}
