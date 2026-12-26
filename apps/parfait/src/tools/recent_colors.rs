//! Shared drawing inks. Only committed paint operations promote a color.
use super::color_readout::{hex_text, hsv_text, rgb_text};
use crate::app::Parfait;
use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, vec2};
use serde::{Deserialize, Serialize};

type Ink = [u8; 3];
const LIMIT: usize = 24;
const OTHER: &str =
    if cfg!(target_os = "macos") { "Option + 클릭" } else { "Alt + 클릭" };

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct RecentColors(Vec<Ink>);

impl RecentColors {
    pub(crate) fn record(&mut self, color: Ink) {
        if self.0.first() == Some(&color) {
            return;
        }
        if let Some(index) = self.0.iter().position(|&c| c == color) {
            self.0.remove(index);
        } else if self.0.len() == LIMIT {
            self.0.pop();
        }
        self.0.insert(0, color);
    }

    pub(super) fn valid(&self) -> bool {
        self.0.len() <= LIMIT
            && self.0.iter().enumerate().all(|(i, c)| !self.0[..i].contains(c))
    }

    #[cfg(test)]
    pub(crate) fn inks(&self) -> &[Ink] {
        &self.0
    }
}

impl Parfait {
    // Use the existing space beside the foreground/background pair so recording
    // the first stroke never moves the wheel under a stylus.
    pub(super) fn recent_colors_ui(&mut self, ui: &mut Ui, area: Rect) {
        if area.width() < 20. {
            return;
        }
        let id = ui.id().with("ink_history");
        let more =
            Rect::from_min_size(area.min, vec2(area.width().min(24.), 24.));
        let response = ui.interact(more, id, Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                "최근 사용 색상",
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("recent_more"), more));
        let response = response.on_hover_text("최근 사용 색상 · Color History");
        let confirm = id.with("confirm_clear");
        if response.clicked() {
            ui.data_mut(|d| d.remove::<bool>(confirm));
        }
        let popup = egui::Popup::menu(&response);
        let visual = ui.style().interact_selectable(&response, popup.is_open());
        if response.hovered() || response.has_focus() || popup.is_open() {
            ui.painter().rect_filled(more, 3., visual.weak_bg_fill);
        }
        let c = more.center();
        let pen = Stroke::new(1.5, visual.fg_stroke.color);
        ui.painter().circle_stroke(c, 7., pen);
        ui.painter().line_segment([c - vec2(0., 4.), c], pen);
        ui.painter().line_segment([c, c + vec2(3., 2.)], pen);

        let current = (self.tools.color_slot < 2).then_some(self.brush.color);
        let colors = &self.tools.recent_colors.0;
        let count =
            (((area.width() - 24.) / 22.).floor() as usize).min(colors.len());
        let mut pick = None;
        let mut clear = false;
        for (index, &ink) in colors.iter().take(count).enumerate() {
            let r = Rect::from_min_size(
                area.min + vec2(25. + index as f32 * 22., 2.),
                vec2(20., 20.),
            );
            if tile(ui, r, ink, current, false, index) {
                pick = Some(ink);
            }
        }

        let width = (ui.ctx().content_rect().width() - 28.).clamp(84., 192.);
        let height = (ui.ctx().content_rect().height() - 30.).max(60.);
        popup
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(width);
                egui::ScrollArea::vertical().max_height(height).show(
                    ui,
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("최근 사용 색상").strong(),
                            )
                            .truncate(),
                        );
                        if colors.is_empty() {
                            ui.label("그림에 사용한 색이 여기에 표시됩니다.");
                            return;
                        }
                        ui.separator();
                        let cols = ((ui.available_width() / 24.).floor()
                            as usize)
                            .clamp(1, 8);
                        let pitch =
                            (ui.available_width() / cols as f32).floor();
                        let size = vec2(
                            pitch * cols as f32,
                            pitch * colors.len().div_ceil(cols) as f32,
                        );
                        let (grid, _) =
                            ui.allocate_exact_size(size, Sense::hover());
                        for (i, &ink) in colors.iter().enumerate() {
                            let origin = grid.min
                                + vec2((i % cols) as f32, (i / cols) as f32)
                                    * pitch;
                            let rect =
                                Rect::from_min_size(origin, vec2(pitch, pitch))
                                    .shrink(1.);
                            if tile(ui, rect, ink, current, true, i) {
                                pick = Some(ink);
                                ui.close();
                            }
                        }
                        ui.separator();
                        let asking = ui.data(|d| {
                            d.get_temp::<bool>(confirm).unwrap_or(false)
                        });
                        let label = if asking {
                            "모두 지우기"
                        } else {
                            "기록 지우기…"
                        };
                        let button =
                            ui.add(egui::Button::new(label).truncate());
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new("recent_clear"),
                                button.rect,
                            )
                        });
                        if button.clicked() {
                            if asking {
                                clear = true;
                                ui.close();
                            } else {
                                ui.data_mut(|d| d.insert_temp(confirm, true));
                            }
                        }
                    },
                );
            });
        if let Some(ink) = pick {
            let other = ui.input(|i| i.modifiers.alt);
            let slot = self.tools.front_color ^ u8::from(other);
            if slot == 0 {
                self.tools.primary = ink;
            } else {
                self.tools.secondary = ink;
            }
            if !other {
                self.tools.color_slot = slot;
                self.brush.color = ink;
            }
            ui.ctx().request_repaint();
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        } else if clear {
            self.tools.recent_colors.0.clear();
            ui.ctx().request_repaint();
        }
    }
}

fn tile(
    ui: &mut Ui,
    r: Rect,
    ink: Ink,
    current: Option<Ink>,
    grid: bool,
    index: usize,
) -> bool {
    let id = ("recent_ink", grid, index);
    let response = ui.interact(r, ui.id().with(id), Sense::click());
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::new(id), r));
    let selected = Some(ink) == current;
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            hex_text(ink),
        )
    });
    let [red, green, blue] = ink;
    ui.painter().rect_filled(r, 2., Color32::from_rgb(red, green, blue));
    let highlight = response.hovered() || response.has_focus();
    let line = if highlight {
        Color32::WHITE
    } else if selected {
        crate::theme::ACCENT
    } else {
        Color32::from_gray(48)
    };
    ui.painter().rect_stroke(
        r,
        2.,
        Stroke::new(if selected || highlight { 2. } else { 1. }, line),
        egui::StrokeKind::Inside,
    );
    if selected || highlight {
        ui.painter().rect_stroke(
            r.shrink(2.),
            1.,
            Stroke::new(1., Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }
    response
        .on_hover_ui(|ui| {
            ui.strong(hex_text(ink));
            ui.label(rgb_text(ink));
            ui.label(hsv_text(ink));
            ui.weak(format!("{OTHER} · 다른 색상 칸에 적용"));
        })
        .clicked()
}

#[cfg(test)]
mod tests;
