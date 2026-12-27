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
    ui.painter().rect_filled(rect, 0., fill);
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
        egui::FontId::new(11., egui::FontFamily::Name("icons".into())),
        if collapsed && !hot { v.weak_text_color() } else { accent },
    );
    if !compact {
        let text = p.text(
            rect.left_center() + egui::vec2(24., 0.),
            egui::Align2::LEFT_CENTER,
            palette.title(),
            egui::FontId::proportional(12.),
            if collapsed && !hot {
                v.weak_text_color()
            } else {
                v.text_color()
            },
        );
        if drag.rect.right() - text.right() > 26. {
            p.text(
                drag.rect.right_center() - egui::vec2(10., 0.),
                egui::Align2::CENTER_CENTER,
                if fixed { Icon::Lock.glyph() } else { Icon::Grip.glyph() },
                egui::FontId::new(9., egui::FontFamily::Name("icons".into())),
                if hot {
                    accent
                } else {
                    v.weak_text_color().gamma_multiply(0.55)
                },
            );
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
