#[cfg(test)]
use eframe::egui::Rect;
use eframe::egui::{self, Sense, Stroke};
use parfait_core::{Brush, BrushOperation, GapMode};

const MODES: [(GapMode, &str, usize, f32); 4] = [
    (GapMode::Fixed, "고정", 1, 0.),
    (GapMode::Wide, "넓게", 2, 11.),
    (GapMode::Normal, "표준", 3, 7.),
    (GapMode::Narrow, "좁게", 4, 4.),
];

pub fn gap_selector(ui: &mut egui::Ui, brush: &mut Brush) {
    let label = ui.painter().layout_no_wrap(
        "간격 방식".into(),
        egui::TextStyle::Body.resolve(ui.style()),
        ui.visuals().text_color(),
    );
    let stacked = ui.available_width()
        < label.size().x + 96. + ui.spacing().item_spacing.x;
    if stacked {
        ui.label("간격 방식");
    }
    ui.horizontal(|ui| {
        if !stacked {ui.label("간격 방식");}
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            for (mode, label, count, distance) in MODES.into_iter().rev() {
                let (rect, response) = ui.allocate_exact_size(egui::vec2(24., 24.), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        format!("간격 방식: {label}"),
                    )
                });
                let active = brush.gap_mode == mode;
                let visuals = ui.style().interact_selectable(&response, active);
                ui.painter().rect(
                    rect,
                    0.,
                    visuals.bg_fill,
                    Stroke::new(1., visuals.bg_stroke.color),
                    egui::StrokeKind::Inside,
                );
                let start = rect.center() - egui::vec2(distance * (count - 1) as f32 * 0.5, 0.);
                for dot in 0..count {
                    ui.painter().circle_filled(
                        start + egui::vec2(dot as f32 * distance, 0.),
                        3.,
                        visuals.text_color(),
                    );
                }
                if response.clicked() {
                    brush.gap_mode = mode;
                }
                #[cfg(test)]
                ui.data_mut(|data| data.insert_temp(egui::Id::new(("gap_mode", label)), rect));
                response.on_hover_text(format!(
                    "{}\n현재 간격: {:.2} px\n고정 방식의 필압별 간격: {:.2}–{:.2} px (0–100%)",
                    match mode {
                        GapMode::Fixed => "고정: 아래에서 설정한 간격 사용",
                        GapMode::Wide => "넓게: 최대 브러시 지름의 50%",
                        GapMode::Normal => "표준: 최대 브러시 지름의 25%",
                        GapMode::Narrow => {
                            "좁게: 최대 브러시 지름의 10% · 더 자주 찍습니다"
                        }
                    },
                    brush.spacing_pixels(), brush.spacing_pixels_at(0.), brush.spacing_pixels_at(1.)
                ));
            }
        });
    });
}

pub fn spray_controls(ui: &mut egui::Ui, brush: &mut Brush) {
    ui.separator();
    let supported = brush.operation() != BrushOperation::Smudge;
    let response = ui.add_enabled(supported, egui::Checkbox::new(&mut brush.continuous_spray, "연속 분사")).on_hover_text("펜을 멈추고 있어도 효과를 쌓습니다. 손가락 도구는 이동이 필요하므로 정지 분사를 사용하지 않습니다. 다른 처리 방식의 설정값은 기억해 둡니다.");
    #[cfg(test)]
    ui.data_mut(|data| {
        data.insert_temp(egui::Id::new("continuous_spray"), response.rect)
    });
    let _ = response;
    ui.push_id("spray_rate", |ui| {
        ui.add_enabled_ui(supported && brush.continuous_spray, |ui| {
            crate::brush_widgets::parameter(
                ui,
                &mut brush.spray_rate,
                crate::brush_widgets::Parameter {
                    label: "분사 속도",
                    range: 1. ..=120.,
                    decimals: 0,
                    unit: " dabs/s",
                    logarithmic: false,
                    dynamics: None,
                    layout: crate::brush_widgets::ParameterLayout::Detail,
                },
            );
        });
    });
    if !supported {
        ui.weak("손가락 도구는 이동할 때 효과가 납니다. 정지 분사는 사용하지 않습니다.");
    }
    ui.collapsing("간격·분사 안내", |ui| {
        ui.label("간격은 최대 지름을 기준으로 정합니다. 고정 방식은 별도 필압 곡선을 설정할 수 있습니다. 좁은 간격과 높은 분사 속도는 더 많은 처리가 필요하며, 미리보기에는 정지 분사를 반영하지 않습니다.");
        ui.label("간격에 적용할 필압은 간격 옆의 필압 설정 버튼에서 조절합니다.");
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mode_buttons_preserve_fixed_value_and_spray_toggle_changes_only_its_setting()
     {
        let ctx = egui::Context::default();
        let mut brush = Brush { size: 10., spacing: 2.5, ..Default::default() };
        let frame = |brush: &mut Brush, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(500., 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    gap_selector(ui, brush);
                    spray_controls(ui, brush);
                },
            );
            output.textures_delta.clear();
        };
        frame(&mut brush, vec![]);
        frame(&mut brush, vec![]);
        let click = |brush: &mut Brush, id| {
            let center =
                ctx.data(|data| data.get_temp::<Rect>(id)).unwrap().center();
            let event = |pressed| egui::Event::PointerButton {
                pos: center,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            };
            frame(brush, vec![egui::Event::PointerMoved(center), event(true)]);
            frame(brush, vec![event(false)]);
        };
        for (label, mode, pixels) in [
            ("넓게", GapMode::Wide, 5.),
            ("표준", GapMode::Normal, 2.5),
            ("좁게", GapMode::Narrow, 1.),
            ("고정", GapMode::Fixed, 25.),
        ] {
            click(&mut brush, egui::Id::new(("gap_mode", label)));
            assert_eq!(brush.gap_mode, mode);
            assert_eq!(brush.spacing_pixels(), pixels);
            assert_eq!(brush.spacing, 2.5);
        }
        let before = brush.clone();
        click(&mut brush, egui::Id::new("continuous_spray"));
        assert!(brush.continuous_spray);
        brush.continuous_spray = false;
        assert!(brush == before);
        brush.operation = BrushOperation::Smudge;
        brush.continuous_spray = true;
        let retained = brush.clone();
        frame(&mut brush, vec![]);
        click(&mut brush, egui::Id::new("continuous_spray"));
        assert!(brush == retained);
    }
}
