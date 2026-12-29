use eframe::egui::{self, Color32};
mod accent;
mod skin;
pub(crate) use accent::{Accent, Appearance, classic_defaults};
pub(crate) use skin::{Brightness, Skin};

pub(crate) const DEFAULT_UI_FONT_SIZE: f32 = 11.;

pub(crate) fn set_ui_text_size(style: &mut egui::Style, size: f32) {
    for text in [
        egui::TextStyle::Body,
        egui::TextStyle::Button,
        egui::TextStyle::Monospace,
    ] {
        style.text_styles.insert(text, egui::FontId::proportional(size));
    }
}

pub(crate) fn title_size(ui: &egui::Ui, limit: f32) -> f32 {
    (egui::TextStyle::Body.resolve(ui.style()).size + 1.).clamp(11., limit)
}

const ACCENT: Color32 = Color32::from_rgb(179, 194, 214);
fn classic() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::from_gray(61);
    v.window_fill = Color32::from_gray(65);
    v.extreme_bg_color = Color32::from_gray(43);
    v.faint_bg_color = Color32::from_gray(56);
    v.override_text_color = Some(Color32::from_gray(209));
    v.selection.bg_fill = Color32::from_rgb(91, 105, 126);
    v.selection.stroke.color = ACCENT;
    v.window_corner_radius = egui::CornerRadius::ZERO;
    v.menu_corner_radius = egui::CornerRadius::ZERO;
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(72),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 2],
        blur: 6,
        spread: 0,
        color: Color32::from_black_alpha(64),
    };
    for widget in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::ZERO;
    }
    v.button_frame = true;
    v.widgets.inactive.bg_stroke =
        egui::Stroke::new(1., Color32::from_gray(133));
    v.widgets.hovered.bg_stroke =
        egui::Stroke::new(1., Color32::from_gray(183));
    v.widgets.active.bg_stroke = egui::Stroke::new(1., ACCENT);
    v.widgets.open.bg_stroke = egui::Stroke::new(1., ACCENT);
    v.widgets.active.bg_fill = Color32::from_gray(58);
    v.widgets.active.weak_bg_fill = Color32::from_gray(58);
    v.widgets.open.bg_fill = Color32::from_gray(74);
    v.widgets.open.weak_bg_fill = Color32::from_gray(74);
    v.widgets.inactive.bg_fill = Color32::from_gray(87);
    v.widgets.inactive.weak_bg_fill = Color32::from_gray(87);
    v.widgets.hovered.bg_fill = Color32::from_gray(88);
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(82);
    v.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1., Color32::from_gray(46));
    v
}

pub fn apply(ctx: &egui::Context) {
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    Appearance::default().install(ctx);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(4., 4.);
    style.spacing.button_padding = egui::vec2(5., 2.);
    style.spacing.interact_size = egui::vec2(20., 20.);
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.slider_width = 100.;
    set_ui_text_size(&mut style, DEFAULT_UI_FONT_SIZE);
    ctx.set_style_of(egui::Theme::Dark, style);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_fonts(font_definitions());
}

pub(crate) fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Pretendard".into(),
        egui::FontData::from_static(include_bytes!(
            "../assets/pretendard/Pretendard-Regular.otf"
        ))
        .into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace]
    {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "Pretendard".into());
    }
    fonts.font_data.insert(
        "fontawesome-solid".into(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fontawesome/fa-solid-900.ttf"
        ))
        .into(),
    );
    fonts.families.insert(
        egui::FontFamily::Name("icons".into()),
        vec!["fontawesome-solid".into()],
    );
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pretendard_is_shared_by_all_text_families_and_icons_remain_separate() {
        let definitions = font_definitions();
        for family in
            [egui::FontFamily::Proportional, egui::FontFamily::Monospace]
        {
            assert_eq!(definitions.families[&family][0], "Pretendard");
        }
        assert_eq!(
            definitions.families[&egui::FontFamily::Name("icons".into())],
            vec!["fontawesome-solid"]
        );
        assert!(!definitions.font_data.contains_key("system-cjk"));
        let ctx = egui::Context::default();
        apply(&ctx);
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.label("가나다 브러시 설정 100% 200px");
            ui.ctx().fonts_mut(|fonts| {
                for family in [
                    egui::FontFamily::Proportional,
                    egui::FontFamily::Monospace,
                ] {
                    assert!(fonts.has_glyphs(
                        &egui::FontId::new(12., family),
                        "가나다힣ABC0123%°×"
                    ));
                }
                let icon_font = egui::FontId::new(
                    14.,
                    egui::FontFamily::Name("icons".into()),
                );
                let missing = fonts.layout_no_wrap(
                    "\u{10ffff}".into(),
                    icon_font.clone(),
                    Color32::WHITE,
                );
                for kind in
                    [crate::widgets::Icon::Pen, crate::widgets::Icon::Grip]
                {
                    let icon = fonts.layout_no_wrap(
                        kind.glyph().into(),
                        icon_font.clone(),
                        Color32::WHITE,
                    );
                    assert!(!icon.rows[0].visuals.mesh.vertices.is_empty());
                    assert_ne!(
                        icon.rows[0].glyphs[0].uv_rect,
                        missing.rows[0].glyphs[0].uv_rect
                    );
                }
            });
        });
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }

    #[test]
    fn control_plus_does_not_change_ui_scale() {
        let ctx = egui::Context::default();
        apply(&ctx);
        let modifiers =
            egui::Modifiers { ctrl: true, command: true, ..Default::default() };
        for events in [
            vec![egui::Event::ModifiersChanged(modifiers)],
            vec![egui::Event::Key {
                key: egui::Key::Plus,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            vec![],
        ] {
            let mut out = ctx.run_ui(
                egui::RawInput { events, ..Default::default() },
                |ui| {
                    ui.label("Scale test");
                },
            );
            out.textures_delta.clear();
        }
        assert_eq!(ctx.zoom_factor(), 1.);
    }
}

/// Custom painters retain their original neutral tones in the square Classic skin.
pub(crate) fn tone(ui: &egui::Ui, classic: u8, modern: Color32) -> Color32 {
    if classic_defaults(ui) { Color32::from_gray(classic) } else { modern }
}
