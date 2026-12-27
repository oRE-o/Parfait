use super::*;

// Disabling a UI normally dims it. Keep the selected opacity visible even
// while the settings window owns input, on both kinds of detached surfaces.
pub(super) fn set_surface(ui: &mut egui::Ui, enabled: bool, opacity: f32) {
    let base = ui.opacity();
    if !enabled {
        ui.disable();
    }
    ui.set_opacity(base * opacity);
}

impl Placement {
    pub(crate) fn opacity_controls(&mut self, ui: &mut egui::Ui, track: f32) {
        // Edit in displayed units. Keep existing fractional preferences intact
        // until this particular control receives an edit.
        let mut percent = (self.inactive_opacity * 100.).round() as u8;
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = track;
            let slid = track >= 32.
                && ui
                    .add(
                        egui::Slider::new(&mut percent, 20..=100)
                            .show_value(false)
                            .step_by(1.),
                    )
                    .on_hover_text("포인터가 팔레트 밖에 있을 때의 불투명도")
                    .changed();
            let width = if track <= 40. {
                48.
            } else {
                (ui.text_style_height(&egui::TextStyle::Button) * 2.9).max(58.)
            };
            let height =
                ui.text_style_height(&egui::TextStyle::Button).max(18.) + 4.;
            let number = ui
                .add_sized(
                    [width, height],
                    egui::DragValue::new(&mut percent)
                        .range(20..=100)
                        .speed(1.)
                        .custom_formatter(|value, _| format!("{value:.0}%"))
                        .custom_parser(parse_opacity_percent),
                )
                .on_hover_text("클릭해서 20~100 입력 · ↑ ↓ 1%씩 조절");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("opacity_number", self.palette)),
                    number.rect,
                )
            });
            if slid || number.changed() {
                self.inactive_opacity = f32::from(percent) / 100.;
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
}

impl Workspace {
    pub(crate) fn opacity_for(&self, panel: &Placement) -> f32 {
        self.panels
            .iter()
            .find(|p| p.palette == panel.palette)
            .map_or(panel.inactive_opacity, |p| p.inactive_opacity)
    }

    pub(crate) fn copy_opacities_from(&mut self, other: &Workspace) {
        for panel in &mut self.panels {
            panel.inactive_opacity = other.opacity_for(panel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};

    #[test]
    fn palette_opacity_native_context_menu_keeps_numeric_entry_open() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let palette = Palette::Color;
        let mut workspace = Workspace::default();
        let index =
            workspace.panels.iter().position(|p| p.palette == palette).unwrap();
        workspace.panels[index].location = Location::Window;
        let viewport = palette.viewport_id();
        let frame = |workspace: &mut Workspace, events| {
            let size = egui::vec2(240., 320.);
            let mut input = egui::RawInput {
                viewport_id: viewport,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            input.viewports.insert(
                viewport,
                egui::ViewportInfo {
                    parent: Some(egui::ViewportId::ROOT),
                    inner_rect: Some(Rect::from_min_size(
                        egui::pos2(20., 70.),
                        size,
                    )),
                    ..Default::default()
                },
            );
            let mut out =
                ctx.run_ui(input, |ui| workspace.header(ui, palette, false));
            out.textures_delta.clear();
        };
        let click = |ws: &mut Workspace, pos: Pos2, button| {
            frame(ws, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    ws,
                    vec![Event::PointerButton {
                        pos,
                        pressed,
                        button,
                        modifiers: Default::default(),
                    }],
                );
            }
            frame(ws, vec![]);
        };
        frame(&mut workspace, vec![]);
        let header = workspace.headers[0].1.center();
        click(&mut workspace, header, PointerButton::Secondary);
        let number = ctx
            .data(|d| {
                d.get_temp::<Rect>(egui::Id::new(("opacity_number", palette)))
            })
            .unwrap();
        assert!(
            Rect::from_min_size(Pos2::ZERO, egui::vec2(240., 320.))
                .contains_rect(number),
            "{number:?}"
        );
        click(&mut workspace, number.center(), PointerButton::Primary);
        for ch in ["3", "5"] {
            frame(&mut workspace, vec![Event::Text(ch.into())]);
        }
        frame(
            &mut workspace,
            vec![Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert_eq!(workspace.panels[index].inactive_opacity, 0.35);
        assert_eq!(workspace.panels[index].location, Location::Window);
    }
}
