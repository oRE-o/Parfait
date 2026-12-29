//! Shared drawing inks. Only committed paint operations promote a color.
use super::color_readout::{hex_text, hsv_text, rgb_text};
use crate::{app::Parfait, shortcuts::Command};
mod aco;
mod exchange;
mod gpl;
mod mixing;
mod palette;
mod panel;
mod sets;
pub(super) use sets::{ColorSets, read_sets};
mod swatches;
mod variations;
use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, vec2};
pub(crate) use mixing::{MixedSheet, Mixing};
use serde::{Deserialize, Serialize};
pub(crate) use swatches::SwatchDialog;
pub(crate) use variations::ColorGrid;

type Ink = [u8; 3];
const LIMIT: usize = 24;
const OTHER: &str =
    if cfg!(target_os = "macos") { "Option + 클릭" } else { "Alt + 클릭" };

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Swatches(Vec<Ink>);

impl Swatches {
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
        let response = response.on_hover_text(
            "최근 사용 색상 · 고정 견본\nRecent colors and swatches",
        );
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
        // Leave room for two recent colors before adding a shortcut.
        let pin = area.width() >= 92. && !crate::theme::classic_defaults(ui);
        let mut end = area.right();
        if pin {
            end -= 24.;
            let rect = Rect::from_min_size(
                egui::pos2(end, area.top()),
                vec2(24., 24.),
            );
            let sets = &mut self.tools.pinned_colors;
            let blocker = sets.pin_blocker(current);
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            if blocker.is_some() {
                child.disable();
            }
            let label = format!(
                "현재 색 고정 · Pin to {}  ({}/{LIMIT})",
                sets.name(),
                sets.pins().0.len()
            );
            let add = crate::widgets::flat_icon(
                &mut child,
                crate::widgets::Icon::Plus,
                false,
                &label,
                24.,
            )
            .on_disabled_hover_text(blocker.unwrap_or_default());
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("wheel_pin"),
                    (add.rect, add.enabled()),
                )
            });
            if add.clicked()
                && blocker.is_none()
                && let Some(ink) = current
            {
                sets.pins_mut().0.push(ink);
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                ui.ctx().request_repaint();
            }
        }
        let colors = &self.tools.recent_colors.0;
        let capacity = ((end - more.right()) / 22.).floor() as usize;
        let count = capacity.min(colors.len());
        let mut pick = None;
        let mut clear = false;
        let mut manage = false;
        for (index, &ink) in colors.iter().take(count).enumerate() {
            let r = Rect::from_min_size(
                area.min + vec2(25. + index as f32 * 22., 2.),
                vec2(20., 20.),
            );
            if tile(ui, r, ink, current, ("recent_ink", false, index)) {
                pick = Some(ink);
            }
        }

        // Fill the unused end with distinct saved colors. Most recent
        // colors always keep their original order and hit rectangles.
        let pins = &self.tools.pinned_colors.pins().0;
        let room = (capacity - count).saturating_sub(usize::from(count > 0));
        let mut shown = 0;
        for (index, &ink) in pins.iter().enumerate() {
            if shown >= room {
                break;
            }
            if colors[..count].contains(&ink) {
                continue;
            }
            let x = more.right()
                + 1.
                + (count + shown) as f32 * 22.
                + if count > 0 { 8. } else { 0. };
            let r = Rect::from_min_size(
                egui::pos2(x, area.top() + 2.),
                vec2(20., 20.),
            );
            if shown == 0 && count > 0 {
                ui.painter().vline(
                    x - 5.,
                    r.shrink(2.).y_range(),
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
            }
            if tile(ui, r, ink, current, ("pinned_ink", false, index)) {
                pick = Some(ink);
            }
            shown += 1;
        }
        if count == 0 && shown == 0 && end - more.right() >= 65. {
            let space = Rect::from_min_max(
                more.right_top(),
                egui::pos2(end, area.bottom()),
            );
            let response =
                ui.interact(space, id.with("manage"), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    "견본 관리 · Manage swatches",
                )
            });
            let color = if response.hovered() || response.has_focus() {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.painter().text(
                space.center(),
                egui::Align2::CENTER_CENTER,
                "견본 관리",
                egui::FontId::proportional(12.),
                color,
            );
            if response.on_hover_text("견본 관리 · Manage swatches").clicked()
            {
                manage = true;
            }
        }
        let screen = ui.ctx().content_rect();
        let width = (screen.width() - 28.).clamp(84., 192.);
        let height = (screen.height() - 30.).max(60.);
        // On a short detached palette neither side of the anchor may have
        // enough room. Keep the top edge stable as the grid starts scrolling.
        let popup = if screen.height() < 500. && screen.width() < 480. {
            popup
                .at_position(screen.min + vec2(6., 6.))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[])
        } else {
            popup
        };
        let sets = &self.tools.pinned_colors;
        let mut selected_set = sets.index();
        let pinned = &sets.pins().0;
        popup
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(width);
                let button = ui
                    .add(egui::Button::new("견본 관리…").truncate())
                    .on_hover_text("컬러 세트 · 현재 색이나 최근 색을 고정");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("manage_inks"), button.rect)
                });
                if button.clicked() {
                    manage = true;
                    ui.close();
                }
                // Keep both actions reachable when the grids need to scroll.
                let row = ui
                    .text_style_height(&egui::TextStyle::Button)
                    .max(ui.spacing().interact_size.y);
                let mut body = (height - 2. * row - 24.).max(28.);
                if sets.len() > 1 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        let button = |ui: &mut Ui, label: &str, help: &str| {
                            let response = ui
                                .add_sized([24., row], egui::Button::new(label))
                                .on_hover_text(help);
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("wheel_set", help)),
                                    response.rect,
                                )
                            });
                            response.clicked()
                        };
                        if button(ui, "◀", "이전 세트") {
                            selected_set =
                                (selected_set + sets.len() - 1) % sets.len();
                        }
                        let w = (ui.available_width() - 26.).max(12.);
                        ui.add_sized(
                            [w, row],
                            egui::Label::new(sets.name()).truncate(),
                        )
                        .on_hover_text(format!(
                            "{}  ·  {} / {}",
                            sets.name(),
                            sets.index() + 1,
                            sets.len()
                        ));
                        if button(ui, "▶", "다음 세트") {
                            selected_set = (selected_set + 1) % sets.len();
                        }
                    });
                    body = (body - row - ui.spacing().item_spacing.y).max(28.);
                }
                egui::ScrollArea::vertical().max_height(body).show(ui, |ui| {
                    if !pinned.is_empty() {
                        ui.separator();
                        if sets.len() == 1 {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(sets.name()).strong(),
                                )
                                .truncate(),
                            )
                            .on_hover_text(
                                format!("고정 견본 · {}", sets.name()),
                            );
                        }
                        if let Some(ink) =
                            grid(ui, pinned, current, "pinned_ink", 8)
                        {
                            pick = Some(ink);
                            ui.close();
                        }
                    }
                    ui.separator();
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
                    if let Some(ink) =
                        grid(ui, colors, current, "recent_ink", 8)
                    {
                        pick = Some(ink);
                        ui.close();
                    }
                });
                if !colors.is_empty() {
                    ui.separator();
                    let asking = ui
                        .data(|d| d.get_temp::<bool>(confirm).unwrap_or(false));
                    let label = if asking {
                        "최근 색 지우기"
                    } else {
                        "기록 지우기…"
                    };
                    let button = ui
                        .add(egui::Button::new(label).truncate())
                        .on_hover_text("고정 견본은 유지합니다");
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
                }
            });
        if selected_set != sets.index() {
            self.tools.pinned_colors.select(selected_set);
            ui.data_mut(|d| d.remove::<bool>(confirm));
            ui.ctx().request_repaint();
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        }
        if manage {
            self.execute_command(Command::ColorSet, ui.ctx());
        }
        if let Some(ink) = pick {
            let other = ui.input(|i| i.modifiers.alt);
            self.use_ink(ink, other);
            ui.ctx().request_repaint();
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
        } else if clear {
            self.tools.recent_colors.0.clear();
            ui.ctx().request_repaint();
        }
    }

    pub(crate) fn drawing_inks(&self) -> ([Ink; 2], usize) {
        let front = usize::from(if self.tools.color_slot < 2 {
            self.tools.color_slot
        } else {
            self.tools.front_color
        });
        let mut inks = [self.tools.primary, self.tools.secondary];
        if self.tools.color_slot < 2 {
            inks[front] = self.brush.color;
        }
        (inks, front)
    }

    pub(crate) fn set_sampled_ink(&mut self, ink: Ink) {
        if self.tools.color_slot < 2 {
            self.tools.front_color = self.tools.color_slot;
        }
        self.use_ink(ink, false);
    }

    fn use_ink(&mut self, ink: Ink, other: bool) {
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
    }
}

fn grid(
    ui: &mut Ui,
    colors: &[Ink],
    current: Option<Ink>,
    group: &'static str,
    max_cols: usize,
) -> Option<Ink> {
    let cols =
        ((ui.available_width() / 24.).floor() as usize).clamp(1, max_cols);
    let pitch = (ui.available_width() / cols as f32).floor().clamp(1., 36.);
    let size =
        vec2(pitch * cols as f32, pitch * colors.len().div_ceil(cols) as f32);
    let (grid, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut pick = None;
    for (i, &ink) in colors.iter().enumerate() {
        let origin =
            grid.min + vec2((i % cols) as f32, (i / cols) as f32) * pitch;
        let r = Rect::from_min_size(origin, vec2(pitch, pitch)).shrink(1.);
        if tile(ui, r, ink, current, (group, true, i)) {
            pick = Some(ink);
        }
    }
    pick
}

fn tile(
    ui: &mut Ui,
    r: Rect,
    ink: Ink,
    current: Option<Ink>,
    id: (&'static str, bool, usize),
) -> bool {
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
    let radius = if crate::theme::classic_defaults(ui) { 2. } else { 4. };
    ui.painter().rect_filled(r, radius, Color32::from_rgb(red, green, blue));
    let highlight = response.hovered() || response.has_focus();
    let line = if highlight {
        Color32::WHITE
    } else if selected {
        ui.visuals().selection.stroke.color
    } else {
        crate::theme::tone(ui, 48, ui.visuals().extreme_bg_color)
    };
    ui.painter().rect_stroke(
        r,
        radius,
        Stroke::new(if selected || highlight { 2. } else { 1. }, line),
        egui::StrokeKind::Inside,
    );
    if selected || highlight {
        ui.painter().rect_stroke(
            r.shrink(2.),
            (radius - 2.).max(1.),
            Stroke::new(1., Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }
    response
        .on_hover_ui(|ui| {
            if id.0 == "pinned_ink" || id.0 == "panel_pinned" {
                ui.weak("고정 견본 · Pinned swatch");
            }
            ui.strong(hex_text(ink));
            ui.label(rgb_text(ink));
            ui.label(hsv_text(ink));
            if !id.0.starts_with("editor_") {
                ui.weak(format!("{OTHER} · 다른 색상 칸에 적용"));
            }
        })
        .clicked()
}

#[cfg(test)]
mod tests;
