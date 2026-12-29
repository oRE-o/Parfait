//! Notifications share the existing status row, so a save never recenters art.
use crate::{
    app::Parfait,
    widgets::{self, Icon},
};
use eframe::egui;

impl Parfait {
    pub(crate) fn hidden_selection_status(&mut self, ui: &mut egui::Ui) {
        let session = &self.documents.active_session;
        if !session.view.hide_selection_edges
            || session.document.selection.is_none()
        {
            return;
        }
        let width = ui.available_width();
        let label = if width > 190. {
            "선택 중 · 경계선 표시"
        } else if width > 100. {
            "선택 중"
        } else {
            "!"
        };
        let button =
            egui::Button::new(egui::RichText::new(label).size(11.).strong())
                .selected(true)
                .min_size(egui::vec2(18., 18.));
        let response = ui.add(button).on_hover_text(concat!(
            "경계선을 숨겨도 선택 범위는 유지됩니다. ",
            "클릭하면 이 탭의 경계선을 다시 표시합니다."
        ));
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("hidden_selection_status"),
                response.rect,
            )
        });
        if response.clicked() {
            self.execute_command(
                crate::shortcuts::Command::SelectionEdges,
                ui.ctx(),
            );
        }
    }

    pub(crate) fn status_notice_ui(&mut self, ui: &mut egui::Ui) {
        let mut dismiss = false;
        let slot = ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width().max(1.), 20.),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_min_size(egui::vec2(ui.available_width().max(1.), 20.));
                let Some(message) = self.notice.as_ref() else {
                    if let Some((hint, guide)) = self.quick_mask_context_hint()
                    {
                        ui.add_sized(
                            [ui.available_width().max(1.), 20.],
                            egui::Label::new(
                                egui::RichText::new(hint).size(11.).weak(),
                            )
                            .truncate(),
                        )
                        .on_hover_text(guide);
                    } else if ui.available_width() >= 24. {
                        let spring = self.spring_hint(ui.ctx());
                        let hint = match ui.available_width() {
                            w if w > 160.
                                && spring.is_none()
                                && self.display.grid.snap_enabled()
                                && self
                                    .display
                                    .grid
                                    .supports_snap(self.active_tool()) =>
                            {
                                self.display.grid.snap_hint()
                            }
                            w if w > 260. => {
                                spring.as_deref().unwrap_or_else(|| {
                                    self.options
                                        .gesture_hint(self.tools.category)
                                })
                            }
                            w if w > 72. => {
                                spring.as_deref().unwrap_or("단축키 안내")
                            }
                            _ => "",
                        };
                        let tip = "키보드 단축키와 보조키 안내 열기 · Keyboard shortcuts";
                        let response = if hint.is_empty() {
                            widgets::flat_icon(ui, Icon::Keyboard, false, tip, 20.)
                        } else {
                            let key = egui::RichText::new(Icon::Keyboard.glyph())
                                .family(egui::FontFamily::Name("icons".into()))
                                .size(12.);
                            let text = egui::RichText::new(hint).size(11.).weak();
                            ui.add(
                                egui::Button::new((key, text))
                                    .frame_when_inactive(false)
                                    .truncate(),
                            ).on_hover_text(format!("{hint}\n{tip}"))
                        };
                        response.widget_info(|| egui::WidgetInfo::labeled(
                            egui::WidgetType::Button, ui.is_enabled(), tip,
                        ));
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(
                                egui::Id::new("status_shortcut_guide"),
                                response.rect,
                            )
                        });
                        if response.clicked() {
                            self.execute_command(
                                crate::shortcuts::Command::ShortcutGuide,
                                ui.ctx(),
                            );
                        }
                    }
                    return;
                };
                let close = widgets::flat_icon(
                    ui, Icon::Close, false, "알림 닫기 · Dismiss", 20.,
                );
                dismiss |= close.clicked();
                let details = widgets::flat_icon(
                    ui, Icon::Information, false, "알림 전체 보기 · Notification details", 20.,
                );
                egui::Popup::menu(&details).show(|ui| {
                    let screen = ui.ctx().content_rect();
                    ui.set_width((screen.width() - 40.).clamp(1., 460.));
                    ui.label("알림 내용");
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("status_notice_details")
                        .max_height((screen.height() - 160.).clamp(40., 240.))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(message)
                                    .wrap()
                                    .selectable(true),
                            );
                        });
                    ui.separator();
                    let copy = ui.button("알림 내용 복사");
                    if copy.clicked() {
                        ui.ctx().copy_text(message.clone());
                        ui.close();
                    }
                    let close = ui.button("알림 닫기");
                    if close.clicked() {
                        dismiss = true;
                        ui.close();
                    }
                    #[cfg(test)]
                    ui.data_mut(|data| {
                        data.insert_temp(
                            egui::Id::new("status_notice_copy"),
                            copy.rect,
                        );
                        data.insert_temp(
                            egui::Id::new("status_notice_popup_close"),
                            close.rect,
                        );
                        data.insert_temp(
                            egui::Id::new("status_notice_popup"),
                            ui.min_rect(),
                        );
                    });
                });
                let label = ui
                    .add_sized(
                        [ui.available_width().max(1.), 20.],
                        egui::Label::new(
                            egui::RichText::new(message).size(11.),
                        )
                        .truncate(),
                    )
                    .on_hover_text(message);
                #[cfg(test)]
                ui.data_mut(|data| {
                    for (name, rect) in [
                        ("status_notice_close", close.rect),
                        ("status_notice_details", details.rect),
                        ("status_notice_label", label.rect),
                    ] {
                        data.insert_temp(egui::Id::new(name), rect);
                    }
                });
                let _ = label;
            },
        );
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("status_notice_slot"),
                slot.response.rect,
            )
        });
        let _ = slot;
        if dismiss {
            self.notice = None;
        }
    }
}

#[cfg(test)]
mod tests;
