use super::Options;
use crate::theme::{Accent, Appearance, Brightness, Skin};
use eframe::egui::{
    self, Align2, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, vec2,
};

pub(super) fn controls(ui: &mut Ui, draft: &mut Options, original: &Options) {
    let width = ui.available_width();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let min = (font.size * 5. + 32.).max(106.);
    let gap = 6.;
    let columns = if width >= 4. * min + 3. * gap {
        4
    } else if width >= 2. * min + gap {
        2
    } else {
        1
    };
    let cell = (width - (columns - 1) as f32 * gap) / columns as f32;
    for row in Skin::ALL.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &skin in row {
                if sample(
                    ui,
                    Appearance { skin, ..draft.appearance() },
                    draft.skin == skin,
                    cell,
                    &font,
                ) {
                    draft.skin = skin;
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        let changed = draft.skin != original.skin || draft.brightness != original.brightness;
        let revert = ui
            .add_enabled(changed, egui::Button::new("변경 전으로"))
            .on_hover_text("스킨과 패널 밝기를 설정 창을 열기 전으로 되돌립니다.");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("skin_revert"), revert.rect)
        });
        if revert.clicked() {
            draft.skin = original.skin;
            draft.brightness = original.brightness;
        }
        let reset = ui.add_enabled(
            draft.skin != Skin::default() || draft.brightness != Brightness::Normal,
            egui::Button::new("기본값으로"),
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("skin_reset"), reset.rect));
        if reset.clicked() {
            draft.skin = Skin::default();
            draft.brightness = Brightness::Normal;
        }
        let classic = draft.skin == Skin::Classic;
        let hint = if classic {
            "클래식은 고정 밝기를 사용합니다. 다른 스킨을 선택하면 이전 밝기가 복원됩니다."
        } else {
            "그림과 캔버스 배경은 유지됩니다."
        };
        ui.label("패널 밝기").on_hover_text(hint);
        for level in Brightness::ALL {
            let response = ui.add_enabled(!classic,
                egui::Button::selectable(!classic && level == draft.brightness, level.label()))
                .on_hover_text(hint)
                .on_disabled_hover_text(hint);
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(("skin_brightness", level)), response.rect));
            if response.clicked() { draft.brightness = level; }
        }
        if classic { ui.weak("클래식은 고정"); }
    });
}

fn sample(
    ui: &mut Ui,
    appearance: Appearance,
    selected: bool,
    width: f32,
    font: &FontId,
) -> bool {
    let skin = appearance.skin;
    let preview = if width >= 108. { 46. } else { 32. };
    let text_h = ui.text_style_height(&egui::TextStyle::Button) + 10.;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, preview + text_h), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            skin.name(),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new(("skin_sample", skin)), rect));
    if ui.is_rect_visible(rect) {
        let paint = ui.painter_at(rect);
        let v = appearance.visuals();
        let active = selected || response.has_focus() || response.hovered();
        let border = if active {
            v.selection.stroke.color
        } else {
            ui.visuals().widgets.inactive.bg_stroke.color
        };
        let x = rect.left();
        let y = rect.top();
        let r = |l: f32, t: f32, w: f32, h: f32| {
            Rect::from_min_size(Pos2::new(x + l, y + t), vec2(w, h))
        };
        paint.rect_filled(rect, 6., v.panel_fill);
        // A miniature workspace with its own tab, canvas, tool rail and inspector.
        paint.rect_filled(
            r(6., 6., width - 12., preview - 6.),
            3.,
            v.extreme_bg_color,
        );
        paint.rect_filled(
            r(10., 10., width * 0.37, 3.),
            1.,
            v.selection.stroke.color,
        );
        let body = preview - 19.;
        paint.rect_filled(
            r(10., 16., 7., body),
            2.,
            v.widgets.inactive.bg_fill,
        );
        paint.rect_filled(r(10., 16., 7., 7.), 2., v.selection.stroke.color);
        paint.rect_filled(
            r(20., 16., width * 0.58 - 20., body),
            2.,
            v.faint_bg_color,
        );
        paint.rect_filled(
            r(width * 0.58 + 3., 16., width * 0.42 - 13., body),
            2.,
            v.widgets.inactive.bg_fill,
        );
        paint.rect_filled(
            r(width * 0.58 + 3., 16., width * 0.42 - 13., body * 0.5),
            2.,
            v.selection.bg_fill,
        );
        if selected {
            let center = rect.right_top() + vec2(-14., 14.);
            paint.circle_filled(center, 9., v.selection.stroke.color);
            paint.text(
                center,
                Align2::CENTER_CENTER,
                crate::widgets::Icon::Check.glyph(),
                FontId::new(10., egui::FontFamily::Name("icons".into())),
                v.extreme_bg_color,
            );
        }
        paint.text(
            rect.center_bottom() - vec2(0., text_h * 0.5),
            Align2::CENTER_CENTER,
            skin.name(),
            font.clone(),
            if selected { v.selection.stroke.color } else { v.text_color() },
        );
        paint.rect_stroke(
            rect,
            6.,
            Stroke::new(if selected { 2. } else { 1. }, border),
            StrokeKind::Inside,
        );
    }
    response
        .on_hover_text(format!("{} 스킨 미리보기 · 확인으로 저장", skin.name()))
        .clicked()
}

pub(super) fn accents(
    ui: &mut Ui,
    skin: Skin,
    draft: &mut Accent,
    original: Accent,
    input: &mut Option<String>,
) {
    let width = ui.available_width();
    let gap = 5.;
    let invalid = input
        .as_deref()
        .is_some_and(|text| crate::color_settings::parse_hex(text).is_none());
    let side = ((width - 7. * gap) / 8.).clamp(29., 38.);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for accent in Accent::ALL {
            let selected = *draft == accent;
            let (rect, response) =
                ui.allocate_exact_size(vec2(side, 30.), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    ui.is_enabled(),
                    selected,
                    accent.label(),
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("accent_sample", accent)), rect)
            });
            if ui.is_rect_visible(rect) {
                let (ink, fill) = accent.colors(skin);
                let paint = ui.painter_at(rect);
                let active = response.has_focus() || response.hovered();
                let outline =
                    if active { ui.visuals().strong_text_color() } else { ink };
                if selected || active {
                    paint.rect_stroke(
                        rect,
                        6.,
                        Stroke::new(if selected { 2. } else { 1. }, outline),
                        StrokeKind::Inside,
                    );
                }
                let swatch = rect.shrink(3.);
                paint.rect_filled(swatch, 4., fill);
                let bar = Rect::from_min_max(
                    swatch.min + vec2(3., 3.),
                    swatch.right_top() + vec2(-3., 7.),
                );
                paint.rect_filled(bar, 2., ink);
                let c = swatch.center() + vec2(0., 3.);
                if selected {
                    paint.text(
                        c,
                        Align2::CENTER_CENTER,
                        crate::widgets::Icon::Check.glyph(),
                        FontId::new(
                            12.,
                            egui::FontFamily::Name("icons".into()),
                        ),
                        ink,
                    );
                } else if accent == Accent::Auto {
                    paint.text(
                        c,
                        Align2::CENTER_CENTER,
                        "A",
                        FontId::proportional(12.),
                        ink,
                    );
                }
            }
            if response
                .on_hover_text(if accent == Accent::Auto {
                    "스킨 기본 · 스킨을 바꾸면 강조색도 바뀝니다."
                } else {
                    accent.label()
                })
                .clicked()
            {
                *draft = accent;
                *input = None;
            }
        }
        ui.colored_label(draft.colors(skin).0, draft.label());
    });
    ui.horizontal_wrapped(|ui| {
        let revert = ui.add_enabled(
            *draft != original || invalid,
            egui::Button::new("변경 전으로"),
        );
        let reset = ui.add_enabled(
            *draft != Accent::Auto || invalid,
            egui::Button::new("스킨 기본색"),
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("accent_revert"), revert.rect);
            d.insert_temp(egui::Id::new("accent_reset"), reset.rect);
        });
        if revert.clicked() {
            *draft = original;
            *input = None;
        }
        if reset.clicked() {
            *draft = Accent::Auto;
            *input = None;
        }
        custom_accent(ui, skin, draft, input);
    });
}

fn custom_accent(
    ui: &mut Ui,
    skin: Skin,
    draft: &mut Accent,
    input: &mut Option<String>,
) {
    use crate::color_settings::{hex, parse_hex};
    let mut rgb = draft.input_rgb(skin);
    let label = ui.label("HEX");
    if ui
        .color_edit_button_srgb(&mut rgb)
        .on_hover_text("직접 지정 · UI 강조색 선택")
        .changed()
    {
        *draft = Accent::Custom(rgb);
        *input = None;
    }
    let mut text = input.clone().unwrap_or_else(|| hex(rgb));
    let width =
        (ui.text_style_height(&egui::TextStyle::Monospace) * 4.7).max(86.);
    let field = ui
        .add(
            egui::TextEdit::singleline(&mut text)
                .char_limit(16)
                .desired_width(width)
                .hint_text("#RRGGBB"),
        )
        .labelled_by(label.id)
        .on_hover_text(
            "여섯 자리 색상 코드 · 어두운 색은 화면에서만 밝게 표시합니다.",
        );
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new("accent_hex"), field.rect));
    if field.gained_focus() {
        crate::settings::search::select_all(&field, &text);
    }
    if field.changed() {
        if let Some(rgb) = parse_hex(&text) {
            *draft = Accent::Custom(rgb);
        }
        *input = Some(text.clone());
    }
    if parse_hex(&text).is_none() {
        ui.colored_label(ui.visuals().error_fg_color, "HEX 6자리를 입력하세요");
    } else {
        let ink = draft.colors(skin).0;
        let [r, g, b, _] = ink.to_array();
        if [r, g, b] != draft.input_rgb(skin) {
            ui.colored_label(ink,format!("표시 {}",hex([r,g,b])))
                .on_hover_text("선택한 색을 저장하고 글자와 아이콘은 읽기 쉽게 밝기를 조절합니다.");
        }
    }
}
