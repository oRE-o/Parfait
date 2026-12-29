//! Row appearance and labels. Selection, dragging and metadata edits live in the list.
use super::{Icon, search};
use crate::{layer_controls, theme, ui_text, widgets};
use eframe::egui::{self, Color32, Rect, Response, Ui, pos2, vec2};
use parfait_core::{BlendMode, Document};

pub(super) fn focus(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.),
            3.,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
}

pub(super) fn background(ui: &Ui, rect: Rect, chosen: bool, active: bool) {
    let classic = theme::classic_defaults(ui);
    let v = ui.visuals();
    let fill = if chosen {
        if !active && !classic {
            v.panel_fill.lerp_to_gamma(v.selection.bg_fill, 0.58)
        } else {
            v.selection.bg_fill
        }
    } else if ui.is_enabled() && ui.rect_contains_pointer(rect) {
        theme::tone(ui, 75, v.widgets.hovered.weak_bg_fill)
    } else {
        theme::tone(ui, 60, v.panel_fill)
    };
    if classic {
        ui.painter().rect_filled(rect, 0., fill);
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            (1., Color32::from_gray(40)),
        );
    } else {
        let inset = rect.shrink2(vec2(0., 1.));
        ui.painter().rect_filled(inset, 4., fill);
        if active {
            ui.painter().rect_stroke(
                inset,
                4.,
                (1., v.selection.stroke.color.gamma_multiply(0.6)),
                egui::StrokeKind::Inside,
            );
        } else if !chosen {
            ui.painter().hline(
                rect.shrink(2.).x_range(),
                rect.bottom(),
                v.widgets.noninteractive.bg_stroke,
            );
        }
    }
}

pub(super) fn name_font(ui: &Ui, rect: Rect) -> egui::FontId {
    let mut font = egui::TextStyle::Body.resolve(ui.style());
    font.size = font.size.clamp(11., ((rect.height() - 4.) * 0.82).max(11.));
    font
}

fn badge(ui: &Ui, rect: Rect, icon: Icon) {
    let p = ui.painter();
    p.rect_filled(rect, 2., theme::tone(ui, 44, ui.visuals().extreme_bg_color));
    if icon == Icon::Rectangle {
        // Folded sheet for paper; the regular rectangle icon means shape editing.
        let c = rect.center();
        let stroke = egui::Stroke::new(1.2, ui.visuals().text_color());
        p.add(egui::Shape::line(
            vec![
                c + vec2(1., -5.),
                c + vec2(-4., -5.),
                c + vec2(-4., 5.),
                c + vec2(4., 5.),
                c + vec2(4., -2.),
                c + vec2(1., -5.),
                c + vec2(1., -2.),
                c + vec2(4., -2.),
            ],
            stroke,
        ));
    } else if icon == Icon::LayerMask {
        p.circle_filled(rect.center(), 5., ui.visuals().selection.stroke.color);
        p.circle_filled(rect.center(), 2.5, ui.visuals().extreme_bg_color);
    } else {
        widgets::paint_flat_icon(ui, rect, icon, false, rect.width());
    }
}

pub(super) fn label(
    ui: &Ui,
    doc: &Document,
    layer: usize,
    thumbnail: Rect,
    response: &Response,
    chosen: bool,
    editing: bool,
) -> Rect {
    let info = response.rect;
    // Preserve the focusable row and drag geometry for scrolled-out items.
    // Do not format strings or shape two text runs for each invisible layer.
    if !ui.is_rect_visible(info) && !editing {
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                ui.is_enabled(),
                chosen,
                &doc.layers[layer].name,
            )
        });
        return info;
    }
    let entry = &doc.layers[layer];
    let (kind, icon) = search::row_kind(doc, layer);
    if !matches!(icon, Icon::Raster | Icon::Folder) {
        // Reference marks occupy the upper right on small thumbnails.
        let side = 15.;
        let left = if entry.reference && thumbnail.height() < 34. {
            thumbnail.left() - 2.
        } else {
            thumbnail.right() - side + 1.
        };
        badge(
            ui,
            Rect::from_min_size(
                pos2(left, thumbnail.bottom() - side + 1.),
                vec2(side, side),
            ),
            icon,
        );
    }
    let classic = theme::classic_defaults(ui);
    let name = ui_text::display_name(&entry.name);
    let blend = layer_controls::blend_label(entry.blend_mode);
    let percent = format!("{:.0}%", entry.opacity * 100.);
    let metadata = format!("{percent}  {blend}");
    let suppressed = entry.blend_mode == BlendMode::Through && entry.clipped;
    let flags = [
        (entry.reference, "참조"),
        (entry.draft, "밑그림"),
        (entry.locked, "잠금"),
        (entry.alpha_locked, "투명 픽셀 잠금"),
        (entry.clipped, "클리핑"),
        (!entry.visible, "숨김"),
    ];
    response.widget_info(|| {
        let mut description = format!("{name} · {kind} · {metadata}");
        for (set, label) in flags {
            if set {
                description.push_str(" · ");
                description.push_str(label);
            }
        }
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            chosen,
            description,
        )
    });
    response.clone().on_hover_ui(|ui| {
        let (_, _, path) = search::layer_identity(doc, layer);
        if !path.is_empty() {
            ui.weak(path);
        }
        ui.strong(&name);
        ui.label(format!("{kind} · {metadata}"));
        ui.horizontal_wrapped(|ui| {
            for (set, label) in flags {
                if set {
                    ui.weak(label);
                }
            }
        });
        if suppressed {
            ui.label("클리핑 중에는 통과 효과가 억제됩니다.");
        }
        ui.weak("두 번 클릭해 이름 변경 · 드래그해 순서 변경");
    });
    // Always give in-place editing the complete height of the row.
    if editing {
        return info.shrink2(vec2(0., 1.));
    }
    let v = ui.visuals();
    let muted = if chosen { v.text_color() } else { v.weak_text_color() };
    let primary = if !entry.visible { muted } else { v.strong_text_color() };
    let secondary =
        if suppressed { layer_controls::SUPPRESSED_BLEND } else { muted };
    let meta_size =
        (egui::TextStyle::Body.resolve(ui.style()).size - 1.).clamp(10.5, 15.);
    let meta_font = egui::FontId::proportional(meta_size);
    let line = ui.fonts_mut(|f| f.row_height(&meta_font)).ceil();
    let mut title = info;
    let mut subtitle = info;
    if classic {
        subtitle.max.y = info.top() + line;
        title.min.y = subtitle.bottom();
    } else {
        subtitle.min.y = info.bottom() - line - 2.;
        title.max.y = subtitle.top();
    }
    let font = name_font(ui, title);
    let budget = (title.width() - 1.).max(1.);
    let title_galley = if budget < font.size * 6. {
        // Keep a meaningful prefix even when the five-character tail used
        // by wider controls would consume the whole line.
        let digits = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let suffix = &name[digits.len()..];
        let mut job = egui::text::LayoutJob::simple_singleline(
            name.clone(),
            font.clone(),
            primary,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(budget);
        let full = ui.painter().layout_job(job);
        if full.elided && !suffix.is_empty() && suffix.len() <= 3 {
            let mut prefix = digits.trim_end();
            if let Some((end, _)) = prefix.char_indices().nth(8) {
                prefix = &prefix[..end];
            }
            let mut fitted = full;
            while !prefix.is_empty() {
                let candidate = ui.painter().layout_no_wrap(
                    format!("{prefix}…{suffix}"),
                    font.clone(),
                    primary,
                );
                if candidate.size().x <= budget {
                    fitted = candidate;
                    break;
                }
                prefix =
                    &prefix[..prefix.char_indices().next_back().unwrap().0];
            }
            fitted
        } else {
            full
        }
    } else {
        ui_text::fit_name(ui, &name, budget, font, primary)
    };
    let mut detail =
        ui.painter().layout_no_wrap(metadata, meta_font.clone(), secondary);
    if detail.size().x > subtitle.width() {
        detail = ui.painter().layout_no_wrap(percent, meta_font, secondary);
    }
    for (rect, galley, color) in
        [(title, title_galley, primary), (subtitle, detail, secondary)]
    {
        ui.painter().with_clip_rect(rect).galley(
            pos2(rect.left(), rect.center().y - galley.size().y / 2.),
            galley,
            color,
        );
    }
    title
}

/// Synthetic screenshot fixture. The caller requires a fresh QA profile.
pub(crate) fn preview_stack() -> Document {
    let mut doc = Document::new_with_paper(800, 600);
    doc.name = "레이어 연습".into();
    doc.layers[0].name = "용지".into();
    doc.layers[1].name = "밑그림".into();
    doc.layers[1].draft = true;
    doc.layers[1].visible = false;
    doc.create_solid_layer([184, 204, 233], false, "배경".into()).unwrap();
    doc.layers[2].opacity = 0.45;
    doc.layers[2].locked = true;
    doc.add_layer();
    doc.layers[3].name = "기본색".into();
    doc.layers[3].alpha_locked = true;
    doc.add_layer();
    doc.layers[4].name = "그림자 · Shade 02".into();
    doc.layers[4].opacity = 0.68;
    doc.layers[4].blend_mode = BlendMode::Multiply;
    doc.layers[4].clipped = true;
    let folder = doc.group_layers_in_folder(0b11000, "채색".into()).unwrap();
    doc.set_layer_color(folder, Some([82, 165, 226]));
    doc.active = 2;
    doc.add_layer();
    doc.layers[3].name = "선화".into();
    doc.layers[3].reference = true;
    doc.set_layer_color(doc.layers[3].id, Some([230, 157, 81]));
    doc.active = 5;
    doc
}
