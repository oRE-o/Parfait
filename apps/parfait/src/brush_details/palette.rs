//! Compact inspector controls for the active brush or native subtool.
use super::{BrushDetails, Property};
use crate::{
    ui_text,
    widgets::{self, Icon},
};
use eframe::egui::{self, Align2, Rect, Sense, Ui, pos2, vec2};

pub(crate) fn heading(
    ui: &mut Ui,
    icon: Icon,
    name: &str,
    full: &str,
    changed: bool,
) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.available_width();
    let height = (ui.text_style_height(&egui::TextStyle::Body) + 4.).max(23.);
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    let ink = ui.visuals().strong_text_color();
    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + 11., rect.center().y),
        vec2(18., 18.),
    );
    widgets::paint_flat_icon(ui, icon_rect, icon, true, 18.);
    let text = ui_text::fit_name(
        ui,
        &ui_text::display_name(name),
        (width - if changed { 41. } else { 28. }).max(1.),
        font,
        ink,
    );
    painter.galley(
        pos2(rect.left() + 24., rect.center().y - text.size().y / 2.),
        text,
        ink,
    );
    if changed {
        painter.circle_filled(
            rect.right_center() - vec2(8., 0.),
            3.5,
            ui.visuals().selection.stroke.color,
        );
    }
    let label = if changed {
        format!(
            "{full} · 변경됨\n현재 설정을 유지하려면 디스크 아이콘으로 저장하세요.\nModified · Save brush settings"
        )
    } else {
        full.to_owned()
    };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Label,
            ui.is_enabled(),
            &label,
        )
    });
    response.on_hover_text(label)
}

const TEST: &str = "시험 그리기 · Test brush";
const VISIBLE: &str = "표시 항목 · Show properties";

impl BrushDetails {
    pub(super) fn sample_button(&mut self, ui: &mut Ui, size: egui::Vec2) {
        let (bounds, button) = ui.allocate_exact_size(size, Sense::click());
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new(TEST), bounds));
        button.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                TEST,
            )
        });
        let painter = ui.painter().with_clip_rect(bounds);
        let round = ui.visuals().widgets.inactive.corner_radius;
        let hot = button.hovered() || button.has_focus();
        if let Some((_, texture)) = &self.preview {
            // Never stretch a mark across a wide undocked palette.
            painter.rect_filled(bounds, round, egui::Color32::from_gray(188));
            let image = Rect::from_center_size(
                bounds.center(),
                vec2(size.x.min(size.y * 5.5), size.y),
            );
            painter.add(
                egui::epaint::RectShape::filled(
                    image,
                    if image.width() == size.x {
                        round
                    } else {
                        egui::CornerRadius::ZERO
                    },
                    egui::Color32::WHITE,
                )
                .with_texture(
                    texture.id(),
                    Rect::from_min_max(egui::Pos2::ZERO, pos2(1., 1.)),
                ),
            );
        }
        if hot || size.x >= 150. {
            let badge = Align2::RIGHT_BOTTOM
                .anchor_size(bounds.max - vec2(3., 3.), vec2(20., 20.));
            painter.rect_filled(
                badge,
                4.,
                if hot {
                    ui.visuals().selection.bg_fill
                } else {
                    ui.visuals().panel_fill
                },
            );
            widgets::paint_flat_icon(ui, badge, Icon::Pencil, hot, 16.);
        }
        if hot {
            painter.rect_stroke(
                bounds,
                round,
                egui::Stroke::new(2., ui.visuals().selection.stroke.color),
                egui::StrokeKind::Inside,
            );
        }
        if button.clicked() && self.scratch.is_none() {
            self.open_scratchpad();
        }
        button.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(
            format!("{TEST}\n누르면 작품에 영향을 주지 않는 시험판이 열립니다.\n견본은 중립색·최대 38 px로 표시하며 지우기, 장치 보정, 손떨림 보정과 정지 분사는 반영하지 않습니다.")
        );
    }

    pub(super) fn property_picker(&mut self, ui: &mut Ui) {
        let button = widgets::flat_icon(ui, Icon::Eye, false, VISIBLE, 24.);
        let screen = ui.ctx().content_rect();
        let width = (screen.width() - 26.).clamp(90., 224.);
        let mut popup = egui::Popup::menu(&button)
            .width(width)
            .align(egui::RectAlign::TOP_START)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if screen.height() < 400. {
            popup = popup
                .at_position(screen.min + vec2(5., 5.))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
        }
        if ui
            .data_mut(|d| {
                d.remove_temp::<bool>(egui::Id::new("capture_property_picker"))
            })
            .unwrap_or(false)
        {
            egui::Popup::open_id(
                ui.ctx(),
                egui::Popup::default_response_id(&button),
            );
        }
        popup.show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 2.;
            ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
            egui::ScrollArea::vertical()
                .max_height((screen.height() - 34.).clamp(28., 395.))
                .min_scrolled_height(26.)
                .show(ui, |ui| {
                    ui.strong("도구 속성에 표시");
                    ui.separator();
                    ui.spacing_mut().interact_size.y = 23.;
                    for property in Property::ALL {
                        let check = ui.checkbox(
                            self.properties.visibility_mut(property),
                            property.label(),
                        );
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new((VISIBLE, property.label())),
                                check.rect,
                            )
                        });
                        if check.changed() {
                            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                        }
                        check.on_hover_text(property.help());
                    }
                    ui.separator();
                    ui.weak("저장하면 이 브러시에 적용됩니다.");
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Parfait;
    use egui::{Event, PointerButton, Pos2};

    #[test]
    fn picker_changes_only_pins_and_sample_opens_an_isolated_test() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let original = app.brush.clone();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(960., 640.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(210.);
                    app.brush_properties_ui(ui, 310.);
                },
            );
            out.textures_delta.clear();
        };
        let click = |app: &mut Parfait, pos| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            pressed,
                            button: PointerButton::Primary,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            frame(app, vec![]);
        };
        let target = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        let eye = target(egui::Id::new(("flat_icon", VISIBLE)));
        click(&mut app, eye.center());
        frame(&mut app, vec![]);
        assert!(egui::Popup::is_any_open(&ctx));
        for property in [Property::Flow, Property::Hardness] {
            let previous = app.brush_details.properties.visibility(property);
            let check = target(egui::Id::new((VISIBLE, property.label())));
            assert!(screen.contains_rect(check));
            click(&mut app, check.center());
            assert_eq!(
                app.brush_details.properties.visibility(property),
                !previous
            );
            assert!(egui::Popup::is_any_open(&ctx));
        }
        assert!(app.preset_modified());
        click(&mut app, pos2(700., 500.));
        assert!(!egui::Popup::is_any_open(&ctx));
        click(&mut app, target(egui::Id::new(TEST)).center());
        assert!(app.brush_details.open && app.brush_details.scratch.is_some());
        assert!(app.brush == original);
        assert_eq!(app.documents.active_session.document, artwork);
    }
}
