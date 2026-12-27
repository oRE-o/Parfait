//! A schematic, independent of monitor coordinates and document contents.
use super::*;
use crate::workspace::Palette;
use egui::{Pos2, Rect, vec2};

impl Workspace {
    fn sketch(&self, bounds: Rect) -> (Vec<(Palette, Rect)>, Rect) {
        let mut slots = vec![];
        let mut canvas = bounds;
        let shows =
            |side| self.panels.iter().any(|p| p.visible && p.location == side);
        if let Some(rail) = self
            .panels
            .iter()
            .find(|p| p.visible && p.location == Location::Rail)
        {
            let mut strip = bounds;
            strip.set_width(5.);
            slots.push((rail.palette, strip));
            canvas.min.x += 7.;
        }
        if shows(Location::Top) {
            let mut strip = canvas;
            strip.set_height(bounds.height() * 0.18);
            let top = self.dock_columns(Location::Top);
            let width = strip.width() / top[0].len() as f32;
            for (i, palette) in top[0].iter().enumerate() {
                slots.push((
                    *palette,
                    Rect::from_min_size(
                        strip.min + vec2(i as f32 * width, 0.),
                        vec2(width, strip.height()),
                    ),
                ));
            }
            canvas.min.y = strip.bottom() + 2.;
        }
        for side in [Location::Left, Location::Right] {
            if !shows(side) {
                continue;
            }
            let width = self.dock_width(side, 0.);
            let panels = self.dock_layout(
                side,
                Rect::from_min_size(Pos2::ZERO, vec2(width, 900.)),
            );
            let full =
                panels.iter().fold(vec2(width, 900.), |extent, (_, r)| {
                    extent.max(r.max.to_vec2())
                });
            let w = bounds.width() * (full.x / 1300.).clamp(0.13, 0.36);
            let x = if side == Location::Left {
                canvas.left()
            } else {
                canvas.right() - w
            };
            let map = |point: Pos2| {
                egui::pos2(
                    x + w * point.x / full.x,
                    canvas.top() + canvas.height() * point.y / full.y,
                )
            };
            slots.extend(
                panels.into_iter().map(|(p, r)| {
                    (p, Rect::from_min_max(map(r.min), map(r.max)))
                }),
            );
            if side == Location::Left {
                canvas.min.x += w + 2.;
            } else {
                canvas.max.x -= w + 2.;
            }
        }
        (slots, canvas)
    }

    pub(super) fn layout_preview(&self, ui: &mut egui::Ui) {
        let visible = || self.panels.iter().filter(|p| p.visible);
        let detached = visible()
            .filter(|p| {
                matches!(p.location, Location::Floating | Location::Window)
            })
            .collect::<Vec<_>>();
        ui.horizontal_top(|ui|{
            let width=(ui.available_width()*0.35).clamp(84.,164.);
            let (area,hover)=ui.allocate_exact_size(vec2(width,72.),egui::Sense::hover());
            let (slots,canvas)=self.sketch(area.shrink(3.));
            let painter=ui.painter();
            let accent=ui.visuals().selection.stroke.color;
            painter.rect_filled(area,4.,ui.visuals().extreme_bg_color);
            for (palette,slot) in slots {
                let strong=matches!(palette,Palette::Brushes|Palette::Layers);
                let inset=(slot.width().min(slot.height())*0.16).min(0.75);
                painter.rect_filled(slot.shrink(inset),1.,accent.gamma_multiply(if strong {0.9} else {0.55}));
            }
            let size=(canvas.width()*0.72).min(canvas.height());
            painter.rect_filled(Rect::from_center_size(canvas.center(),vec2(size,size*0.72)),1.,ui.visuals().text_color());
            for i in 0..detached.len().min(3) {
                let center=canvas.center()+vec2(canvas.width()*0.20-i as f32*3.,i as f32*4.-7.);
                let window=Rect::from_center_size(center,vec2(12.,22.));
                painter.rect(window,2.,ui.visuals().panel_fill,egui::Stroke::new(1.,accent),egui::StrokeKind::Inside);
            }
            hover.on_hover_text(format!(
                "왼쪽 폭 {:.0} · 오른쪽 폭 {:.0}\n분리 창은 최대 세 개까지 겹쳐 표시합니다.",
                self.left_width,self.right_width
            ));
            ui.vertical(|ui|{
                ui.label(format!("팔레트 {}개 · 분리 {}개",visible().count(),detached.len()));
                let summary=|side|self.dock_columns(side).len();
                ui.weak(format!("왼쪽 {}열 · 오른쪽 {}열",summary(Location::Left),summary(Location::Right)));
                let names=visible().map(|p|p.palette.title()).collect::<Vec<_>>().join(" · ");
                ui.add(egui::Label::new(egui::RichText::new(&names).weak()).truncate()).on_hover_text(names);
            });
        });
    }
}

#[test]
fn sketch_maps_split_rows_secondary_columns_collapsed_and_hidden_panels() {
    let mut layout = Workspace::default();
    for p in &mut layout.panels {
        p.visible = true;
        p.location = match p.palette {
            Palette::History => Location::Window,
            Palette::Swatches | Palette::Sliders => Location::Top,
            _ => p.location,
        };
        if p.palette == Palette::Properties {
            p.column = Some(Palette::Properties);
        }
        if p.palette == Palette::Navigator {
            p.collapsed = true;
        }
        if p.palette == Palette::Sizes {
            p.row = Some(Palette::Brushes);
        }
        if p.palette == Palette::Color {
            p.visible = false;
        }
    }
    let bounds = Rect::from_min_size(Pos2::ZERO, vec2(106., 70.));
    let (slots, canvas) = layout.sketch(bounds);
    assert!(bounds.contains_rect(canvas) && canvas.is_positive());
    assert!(
        slots
            .iter()
            .all(|(_, r)| bounds.expand(0.01).contains_rect(*r)
                && r.is_positive())
    );
    assert!(
        !slots
            .iter()
            .any(|(p, _)| matches!(p, Palette::History | Palette::Color))
    );
    let slot = |palette| slots.iter().find(|(p, _)| *p == palette).unwrap().1;
    assert_eq!(slot(Palette::Sizes).top(), slot(Palette::Brushes).top());
    assert!(
        slot(Palette::Properties).left() >= slot(Palette::Sizes).right() - 0.1
    );
    assert!(slot(Palette::Navigator).height() < slot(Palette::Layers).height());
    assert!(slot(Palette::Sliders).bottom() < canvas.top());
}
