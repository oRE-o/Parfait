//! A single visual header shared by docked, floating and native palettes.
use super::{Palette, Rect, egui};
use crate::widgets::Icon;

impl Palette {
    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Brushes => Icon::PenPresets,
            Self::Properties => Icon::Properties,
            Self::Sizes => Icon::Sizes,
            Self::Color => Icon::Palette,
            Self::Navigator => Icon::Navigator,
            Self::Layers => Icon::Layers,
            Self::Sliders => Icon::ColorChannels,
            Self::Swatches => Icon::Swatches,
            Self::History => Icon::History,
            Self::Tools => Icon::Tools,
            Self::QuickAccess => Icon::Quick,
            Self::Alignment => Icon::Alignment,
            Self::WorkInfo => Icon::Information,
            Self::SubView => Icon::Material,
            Self::LayerProperties => Icon::LayerProperties,
            Self::ToolSliders => Icon::ToolSliders,
        }
    }
}

pub(super) fn paint(
    ui: &egui::Ui,
    rect: Rect,
    drag: &egui::Response,
    palette: Palette,
    compact: bool,
    collapsed: bool,
    fixed: bool,
) {
    let v = ui.visuals();
    let classic = crate::theme::classic_defaults(ui);
    let active =
        drag.has_focus() || drag.dragged() || drag.is_pointer_button_down_on();
    let hot = active || drag.hovered();
    let fill = if active {
        v.selection.bg_fill
    } else if hot {
        v.widgets.inactive.bg_fill
    } else {
        crate::theme::tone(ui, 48, v.extreme_bg_color)
    };
    ui.painter().rect_filled(rect, if classic { 0. } else { 4. }, fill);
    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(drag.rect));
    let icon = if compact {
        rect.center()
    } else {
        rect.left_center() + egui::vec2(12., 0.)
    };
    let accent = v.selection.stroke.color;
    p.text(
        icon,
        egui::Align2::CENTER_CENTER,
        if fixed && compact {
            Icon::Lock.glyph()
        } else {
            palette.icon().glyph()
        },
        egui::FontId::new(
            if classic { 11. } else { 12. },
            egui::FontFamily::Name("icons".into()),
        ),
        if collapsed && !hot { v.weak_text_color() } else { accent },
    );
    if !compact {
        // The 23 pt title bar must never grow into the row below it.
        let ink = if collapsed && !hot {
            v.weak_text_color()
        } else {
            v.text_color()
        };
        let size = if classic {
            12.
        } else {
            egui::TextStyle::Body.resolve(ui.style()).size.clamp(13., 15.)
        };
        let left = rect.left() + 26.;
        let right = drag.rect.right() - if fixed { 21. } else { 3. };
        let mut job = egui::text::LayoutJob::simple_singleline(
            palette.title().into(),
            egui::FontId::proportional(size),
            ink,
        );
        job.wrap.max_width = (right - left).max(1.);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let text = p.layout_job(job);
        let end = left + text.size().x;
        p.galley(
            egui::pos2(left, rect.center().y - text.size().y / 2.),
            text,
            ink,
        );
        let mid = drag.rect.right_center() - egui::vec2(10., 0.);
        if fixed {
            p.text(
                mid,
                egui::Align2::CENTER_CENTER,
                Icon::Lock.glyph(),
                egui::FontId::new(10., egui::FontFamily::Name("icons".into())),
                accent,
            );
        } else if drag.rect.right() - end > 25. {
            let color = if hot {
                accent
            } else {
                v.weak_text_color().gamma_multiply(0.55)
            };
            for x in [-2., 2.] {
                for y in [-4., 0., 4.] {
                    p.circle_filled(mid + egui::vec2(x, y), 1., color);
                }
            }
        }
    }
    if drag.has_focus() {
        p.rect_stroke(
            drag.rect.shrink(1.),
            3.,
            v.selection.stroke,
            egui::StrokeKind::Inside,
        );
    }
}

pub(super) enum Action {
    Fold,
    Expand,
    Hide,
}

pub(super) fn action(
    ui: &egui::Ui,
    slot: Rect,
    palette: Palette,
    action: Action,
) -> bool {
    use egui::vec2;
    let (id, label) = match action {
        Action::Fold => ("fold", "접기 · Collapse"),
        Action::Expand => ("fold", "펼치기 · Expand"),
        Action::Hide => ("hide", "숨기기 · Hide"),
    };
    let label = format!("{} {label}", palette.title());
    let r = ui.interact(
        slot,
        ui.id().with(("palette-action", palette, id)),
        egui::Sense::click(),
    );
    r.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, r.enabled(), &label)
    });
    let p = ui.painter_at(slot);
    let hot = r.hovered() || r.is_pointer_button_down_on() || r.has_focus();
    let v = ui.visuals();
    if hot {
        let bounds = slot.shrink2(vec2(1., 2.));
        p.rect_filled(bounds, 4., ui.style().interact(&r).bg_fill);
        if r.has_focus() {
            p.rect_stroke(
                bounds,
                4.,
                v.selection.stroke,
                egui::StrokeKind::Inside,
            );
        }
    }
    let c = slot.center();
    let stroke = egui::Stroke::new(
        1.4,
        if hot { v.text_color() } else { v.weak_text_color() },
    );
    match action {
        Action::Hide => {
            for y in [-3.5, 3.5] {
                p.line_segment([c - vec2(3.5, y), c + vec2(3.5, y)], stroke);
            }
        }
        Action::Fold | Action::Expand => {
            let offsets = if matches!(action, Action::Fold) {
                [vec2(-4., -2.), vec2(0., 2.), vec2(4., -2.)]
            } else {
                [vec2(-2., -4.), vec2(2., 0.), vec2(-2., 4.)]
            };
            p.add(egui::Shape::line(offsets.map(|o| c + o).to_vec(), stroke));
        }
    }
    let help = if matches!(action, Action::Hide) {
        format!("{label}\n창 메뉴에서 다시 열기 · Reopen from Window")
    } else {
        label
    };
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(help)
        .clicked()
}

#[test]
fn palette_symbols_are_in_the_bundled_font() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let font =
            egui::FontId::new(11., egui::FontFamily::Name("icons".into()));
        let mut icons = std::collections::HashSet::new();
        for palette in Palette::ALL {
            assert!(icons.insert(palette.icon()), "{palette:?}");
        }
        ui.ctx().fonts_mut(|fonts| {
            let mut render = |s: &str| {
                fonts.layout_no_wrap(
                    s.into(),
                    font.clone(),
                    egui::Color32::WHITE,
                )
            };
            let missing = render("\u{10ffff}");
            for palette in Palette::ALL {
                let icon = render(palette.icon().glyph());
                assert!(!icon.rows[0].visuals.mesh.vertices.is_empty());
                assert_ne!(
                    icon.rows[0].glyphs[0].uv_rect,
                    missing.rows[0].glyphs[0].uv_rect,
                    "{palette:?}"
                );
            }
        });
    });
    out.textures_delta.clear();
}

#[test]
fn shared_header_double_click_folds_then_enter_restores_without_moving() {
    use super::Workspace;
    use egui::{Event, Modifiers, PointerButton};
    let mut workspace = Workspace::default();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut now = 0.;
    let mut frame = |w: &mut Workspace, events: Vec<Event>, focus: bool| {
        now += 0.03;
        let mut out = ctx.run_ui(
            egui::RawInput { events, time: Some(now), ..Default::default() },
            |ui| {
                ui.set_width(180.);
                if focus {
                    ui.memory_mut(|m| m.request_focus(ui.id().with("move")));
                }
                w.header(ui, Palette::Brushes, false);
            },
        );
        out.textures_delta.clear();
    };
    let item = |w: &Workspace| {
        w.panels.iter().find(|p| p.palette == Palette::Brushes).unwrap().clone()
    };
    let original = item(&workspace);
    frame(&mut workspace, vec![], false);
    let center = workspace.headers.last().unwrap().1.center();
    for folded in [false, true] {
        for pressed in [true, false] {
            frame(
                &mut workspace,
                vec![
                    Event::PointerMoved(center),
                    Event::PointerButton {
                        pos: center,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
                false,
            );
        }
        assert_eq!(item(&workspace).collapsed, folded);
        assert!(!workspace.has_drag());
    }
    frame(&mut workspace, vec![], true);
    frame(
        &mut workspace,
        vec![Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        false,
    );
    let restored = item(&workspace);
    assert!(!restored.collapsed);
    assert_eq!(restored.location, original.location);
    assert_eq!(restored.height, original.height);
}
