//! A live, dockable view of the same library used by the transactional editor.
use super::{
    ColorSets, Command, LIMIT, Parfait, Ui, egui, grid, sets::MAX_SETS, vec2,
};
use crate::widgets::{self, Icon};

impl ColorSets {
    /// Constrain the available width as ComboBox::width only sets a minimum.
    pub(super) fn selector(
        &mut self,
        ui: &mut Ui,
        width: f32,
        id: &'static str,
    ) -> bool {
        let mut index = self.index();
        let combo = ui
            .allocate_ui(vec2(width, 25.), |ui| {
                ui.set_width(width);
                egui::ComboBox::from_id_salt(id)
                    .width(width)
                    .truncate()
                    .selected_text(self.name())
                    .show_ui(ui, |ui| {
                        ui.set_width((width - 14.).max(64.));
                        for (i, (name, count)) in self.labels().enumerate() {
                            let option = ui
                                .add(
                                    egui::Button::selectable(
                                        index == i,
                                        format!("{name}  ·  {count}"),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(name);
                            #[cfg(test)]
                            ui.data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new(("set_choice", i)),
                                    option.rect,
                                )
                            });
                            if option.clicked() {
                                index = i;
                                ui.close();
                            }
                        }
                    })
                    .response
            })
            .inner
            .on_hover_text(format!(
                "{} · {} / {MAX_SETS} 세트",
                self.name(),
                self.len()
            ));
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new(id), combo.rect));
        let _ = combo;
        let changed = index != self.index();
        if changed {
            self.select(index);
        }
        changed
    }
}

impl Parfait {
    pub(crate) fn swatch_palette_ui(&mut self, ui: &mut Ui, body_height: f32) {
        let disabled = self.command_disabled_reason(Command::ColorSet);
        ui.add_enabled_ui(disabled.is_none(), |ui| {
            let top = ui.cursor().top();
            let current =
                (self.tools.color_slot < 2).then_some(self.brush.color);
            let sets = &mut self.tools.pinned_colors;
            let mut changed = false;
            let mut manage = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.;
                let width = (ui.available_width() - 58.).max(54.);
                changed = sets.selector(ui, width, "panel_set_combo");
                let pins = &mut sets.pins_mut().0;
                let unavailable = match current {
                    None => Some("메인 또는 서브 컬러를 선택하세요."),
                    Some(ink) if pins.contains(&ink) => {
                        Some("이미 등록된 색입니다.")
                    }
                    _ if pins.len() == LIMIT => {
                        Some("세트가 가득 찼습니다. 견본 관리에서 교체하세요.")
                    }
                    _ => None,
                };
                let add = ui
                    .add_enabled_ui(unavailable.is_none(), |ui| {
                        widgets::icon(ui, Icon::Plus, false, "현재 색 고정")
                    })
                    .inner
                    .on_disabled_hover_text(unavailable.unwrap_or_default());
                let edit = widgets::icon(ui, Icon::Pencil, false, "견본 관리…");
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("panel_add"),
                        (add.rect, add.enabled()),
                    );
                    d.insert_temp(egui::Id::new("panel_manage"), edit.rect);
                });
                manage = edit.clicked();
                if add.clicked()
                    && let Some(ink) = current
                {
                    pins.push(ink);
                    changed = true;
                }
            });
            let available = (body_height - (ui.cursor().top() - top)).max(24.);
            let pins = &sets.pins().0;
            let recent = &self.tools.recent_colors.0;
            let choice = egui::ScrollArea::vertical()
                .id_salt(("swatch_tiles", sets.index()))
                .max_height(available)
                .min_scrolled_height(available)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.add_space(3.);
                    // A full set should make complete rows when possible.
                    let cols = [24, 12, 8, 6, 4]
                        .into_iter()
                        .find(|&n| ui.available_width() >= 24. * n as f32)
                        .unwrap_or(3);
                    let mut selected = None;
                    if pins.is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("＋로 현재 색 고정").weak(),
                            )
                            .truncate(),
                        );
                        if ui
                            .add(egui::Button::new("견본 관리…").truncate())
                            .clicked()
                        {
                            manage = true;
                        }
                    } else {
                        selected =
                            grid(ui, pins, current, "panel_pinned", cols);
                    }
                    if !recent.is_empty() {
                        ui.separator();
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("최근 사용 색상").weak(),
                            )
                            .truncate(),
                        );
                        if let Some(ink) =
                            grid(ui, recent, current, "panel_recent", cols)
                        {
                            selected = Some(ink);
                        }
                    }
                    selected
                })
                .inner;
            if manage {
                self.execute_command(Command::ColorSet, ui.ctx());
            } else if let Some(ink) = choice {
                self.use_ink(ink, ui.input(|i| i.modifiers.alt));
                changed = true;
            }
            if changed {
                ui.ctx().request_repaint();
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
}
