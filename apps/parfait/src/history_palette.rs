use crate::{
    app::Parfait,
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui;
mod labels;

impl Parfait {
    pub(crate) fn history_navigation_reason(&self) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("열린 그림이 없습니다.");
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 마쳐 주세요.");
        }
        if self.workspace.has_drag()
            || self.workspace.resizing
            || self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
        {
            return Some("그리기·레이어·팔레트 이동을 마쳐 주세요.");
        }
        None
    }
    pub(crate) fn history_palette(
        &mut self,
        ui: &mut egui::Ui,
        body_height: f32,
    ) {
        let key = self.documents.active_session.key;
        ui.push_id(key, |ui| self.history_palette_contents(ui, body_height));
    }
    fn history_palette_contents(
        &mut self,
        ui: &mut egui::Ui,
        body_height: f32,
    ) {
        let reason = self.history_navigation_reason();
        let rows: Vec<_> =
            self.documents.active_session.history.rows().collect();
        let current = rows.iter().position(|r| r.current).unwrap_or(0);
        let current_id = rows.get(current).map_or(0, |r| r.id);
        let scope =
            ui.id().with(("history_navigation", ui.ctx().viewport_id()));
        let focus_key = scope.with("row_ids");
        let previous_rows = ui
            .data(|d| d.get_temp::<Vec<(u64, egui::Id)>>(focus_key))
            .unwrap_or_default();
        let focused = ui.memory(|m| m.focused());
        let focused_row = previous_rows
            .iter()
            .find(|(_, id)| Some(*id) == focused)
            .and_then(|(row, _)| rows.iter().position(|r| r.id == *row));
        let previous_current = ui.data(|d| d.get_temp::<u64>(scope));
        let changed = previous_current != Some(current_id);
        ui.data_mut(|d| d.insert_temp(scope, current_id));
        let reveal_key = scope.with("reveal");
        let now = ui.input(|i| i.time);
        let mut reveal = ui
            .data(|d| d.get_temp::<(u64, f64)>(reveal_key))
            .filter(|(_, expires)| *expires >= now);
        if changed {
            reveal = Some((current_id, now + 1.));
        }
        let mut selected = None;
        let mut focus_row = if changed && focused_row.is_some() {
            Some(current_id)
        } else {
            None
        };
        if ui.is_enabled()
            && reason.is_none()
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().text_edit_focused()
            && let Some(mut index) = focused_row
        {
            let mut used = false;
            ui.input_mut(|input| {
                input.events.retain(|event| {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                        && *modifiers == egui::Modifiers::NONE
                    {
                        index = match key {
                            egui::Key::ArrowUp => index.saturating_sub(1),
                            egui::Key::ArrowDown => {
                                (index + 1).min(rows.len() - 1)
                            }
                            egui::Key::Home => 0,
                            egui::Key::End => rows.len() - 1,
                            _ => return true,
                        };
                        used = true;
                        return false;
                    }
                    true
                })
            });
            if used {
                ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                focus_row = Some(rows[index].id);
                if !rows[index].current {
                    selected = Some(rows[index].id);
                }
            }
        }
        if let Some(id) = focus_row {
            reveal = Some((id, now + 1.));
        }
        let mut command = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            for (action, icon) in [(Command::Undo, Icon::Undo), (Command::Redo, Icon::Redo)] {
                let disabled = reason.or_else(|| self.command_disabled_reason(action));
                let button = ui.add_enabled_ui(disabled.is_none(), |ui| {
                    widgets::flat_icon(ui, icon, false, self.keymap.tooltip(action), 24.)
                }).inner;
                if button.clicked() { command = Some(action); }
                if let Some(reason) = disabled { button.on_disabled_hover_text(reason); }
            }
            ui.add(egui::Label::new(format!("{} / {}", current + 1, rows.len().max(1))).truncate())
                .on_hover_text(format!("현재 상태 {} / 총 {}개\n실행 취소 {}개 · 다시 실행 {}개\n기록 행에서 ↑/↓ · Home/End로 이동합니다.\n그림을 다시 열면 작업 내역은 초기화됩니다.",
                    current + 1, rows.len().max(1), current, rows.len().saturating_sub(current + 1)));
        });
        ui.separator();
        let mut row_ids = Vec::with_capacity(rows.len());
        ui.add_enabled_ui(reason.is_none(), |ui| {
            egui::ScrollArea::vertical().id_salt("history_rows")
                .max_height((body_height - 36.).max(24.)).auto_shrink([false, false])
                .show(ui, |ui| {
                    for row in &rows {
                        let label = labels::display(row.label);
                        let state = if row.current { "현재 상태" } else if row.future { "다시 실행할 작업" } else { "이전 상태" };
                        let text = egui::RichText::new(label.as_ref()).color(if row.future {
                            ui.visuals().weak_text_color()
                        } else { ui.visuals().text_color() });
                        let response = ui.push_id(row.id, |ui| ui.add_sized(
                            [ui.available_width(), 22.],
                            egui::Button::selectable(row.current, "").left_text(text).truncate(),
                        )).inner;
                        row_ids.push((row.id, response.id));
                        response.widget_info(|| egui::WidgetInfo::selected(
                            egui::WidgetType::Button, response.enabled(), row.current,
                            format!("{label} · {state}"),
                        ));
                        if response.enabled() && focus_row == Some(row.id) { response.request_focus(); }
                        if reveal.is_some_and(|(id, _)| id == row.id) {
                            if ui.clip_rect().expand(1.).contains_rect(response.rect) { reveal = None; }
                            else if ui.clip_rect().height() >= response.rect.height() {
                                response.scroll_to_me(Some(egui::Align::Center));
                            }
                        }
                        #[cfg(test)]
                        ui.data_mut(|data| {
                            data.insert_temp(egui::Id::new(("history_row", row.id)), response.rect);
                            data.insert_temp(egui::Id::new(("history_row_detail", row.id)),
                                (response.id, response.rect, ui.clip_rect(), label.to_string(), response.enabled()));
                        });
                        if response.clicked() {
                            response.request_focus();
                            if !row.current { selected = Some(row.id); }
                        }
                        response.on_hover_text(format!("{label}\n{state} · 클릭하여 이 상태로 이동\n↑/↓ · Home/End"));
                    }
                    if rows.is_empty() {
                        ui.add_sized([ui.available_width(), 22.],
                            egui::Button::selectable(true, "").left_text("시작 상태").truncate());
                    }
                });
        });
        ui.data_mut(|d| {
            if let Some(reveal) = reveal {
                d.insert_temp(reveal_key, reveal);
            } else {
                d.remove::<(u64, f64)>(reveal_key);
            }
        });
        ui.data_mut(|d| d.insert_temp(focus_key, row_ids));
        if let Some(command) = command {
            self.execute_command(command, ui.ctx());
        } else if let Some(id) = selected {
            self.select_history(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_commands_restore_one_cursor_and_preserve_future_until_new_edit()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(4, 4);
        for label in ["A", "B"] {
            app.edit_named(label, |document| document.add_layer());
        }
        let ids: Vec<_> = app
            .documents
            .active_session
            .history
            .rows()
            .map(|row| row.id)
            .collect();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let frame = |app: &mut Parfait, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 640.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(180.);
                    app.history_palette(ui, 190.);
                },
            );
            output.textures_delta.clear();
        };
        frame(&mut app, vec![]);
        frame(&mut app, vec![]);
        app.execute_command(Command::Undo, &ctx);
        assert!(
            app.documents.active_session.history.rows().last().unwrap().future
        );
        let click = |app: &mut Parfait, id| {
            let rect = ctx
                .data(|data| {
                    data.get_temp::<egui::Rect>(egui::Id::new((
                        "history_row",
                        id,
                    )))
                })
                .unwrap();
            assert!(rect.right() <= 180.1);
            let event = |pressed| egui::Event::PointerButton {
                pos: rect.center(),
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            };
            frame(
                app,
                vec![egui::Event::PointerMoved(rect.center()), event(true)],
            );
            frame(app, vec![event(false)]);
        };
        click(&mut app, ids[2]);
        assert_eq!(app.documents.active_session.document.layers.len(), 4);
        click(&mut app, ids[1]);
        app.execute_command(Command::Undo, &ctx);
        assert_eq!(app.documents.active_session.document.layers.len(), 2);
        assert!(
            app.documents.active_session.history.rows().next().unwrap().current
        );
        app.execute_command(Command::Redo, &ctx);
        app.edit_named("C", |document| document.layers[1].locked = true);
        assert_eq!(
            app.documents.active_session.history.rows().last().unwrap().label,
            "C"
        );
        assert!(!app.documents.active_session.history.can_redo());
        assert!(app.documents.active_session.document.validate());
    }
    #[test]
    fn history_keyboard_scroll_labels_and_focus_stay_local_to_each_viewport() {
        use crate::workspace::Palette;
        type RowDetail = (egui::Id, egui::Rect, egui::Rect, String, bool);
        for viewport in [egui::ViewportId::ROOT, Palette::Color.viewport_id()] {
            let dir = tempfile::tempdir().unwrap();
            let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
            app.documents.active_session.document =
                parfait_core::Document::new(4, 4);
            app.set_layer_selection(3, 1);
            for index in 0..12 {
                let label = match index {
                    0 => "Layer opacity".into(),
                    1 => "My own label".into(),
                    _ => format!("Brush: 내 브러시 {index}"),
                };
                app.edit_named(&label, |d| {
                    d.layers[1].opacity = (index + 1) as f32 / 20.
                });
            }
            let ids: Vec<_> = app
                .documents
                .active_session
                .history
                .rows()
                .map(|r| r.id)
                .collect();
            let originals: Vec<_> = app
                .documents
                .active_session
                .history
                .rows()
                .map(|r| r.label.to_owned())
                .collect();
            let ctx = egui::Context::default();
            ctx.set_embed_viewports(false);
            crate::theme::apply(&ctx);
            let mut slider_value = 40.;
            let time = std::cell::Cell::new(0.);
            let frame = |app: &mut Parfait, slider: &mut f32, events| {
                // Advance virtual time through the real scroll animation;
                // four 1/60 s frames would inspect it before it finishes.
                time.set(time.get() + 0.1);
                let mut raw = egui::RawInput {
                    time: Some(time.get()),
                    viewport_id: viewport,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(640., 360.),
                    )),
                    events,
                    ..Default::default()
                };
                raw.viewports
                    .entry(Palette::Color.viewport_id())
                    .or_default()
                    .parent = Some(egui::ViewportId::ROOT);
                let mut out = ctx.run_ui(raw, |ui| {
                    if viewport == egui::ViewportId::ROOT {
                        app.shortcuts(ui.ctx());
                    } else {
                        app.capture_palette_shortcuts(ui.ctx());
                    }
                    ui.set_width(180.);
                    let other = ui.add(egui::Slider::new(slider, 0.0..=100.0));
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new("history_other_slider"),
                            other.id,
                        )
                    });
                    app.history_palette(ui, 150.);
                });
                out.textures_delta.clear();
                out
            };
            let settle = |app: &mut Parfait, slider: &mut f32| {
                for _ in 0..6 {
                    frame(app, slider, vec![]);
                }
            };
            let detail = |id| {
                ctx.data(|d| {
                    d.get_temp::<RowDetail>(egui::Id::new((
                        "history_row_detail",
                        id,
                    )))
                })
                .unwrap()
            };
            let key = |key, modifiers| {
                [true, false]
                    .map(|pressed| egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers,
                    })
                    .to_vec()
            };
            let current = |app: &Parfait| {
                app.documents
                    .active_session
                    .history
                    .rows()
                    .find(|r| r.current)
                    .unwrap()
                    .id
            };
            settle(&mut app, &mut slider_value);
            assert_eq!(detail(ids[0]).3, "시작 상태");
            assert_eq!(detail(ids[1]).3, "레이어 불투명도");
            assert_eq!(detail(ids[2]).3, "My own label");
            assert_eq!(detail(ids[12]).3, "브러시: 내 브러시 11");
            let last = detail(ids[12]);
            assert!(
                last.2.expand(1.).contains_rect(last.1),
                "last row not revealed: {:?} in {:?}",
                last.1,
                last.2
            );
            for pressed in [true, false] {
                frame(
                    &mut app,
                    &mut slider_value,
                    vec![
                        egui::Event::PointerMoved(last.1.center()),
                        egui::Event::PointerButton {
                            pos: last.1.center(),
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            for (button, expected) in [
                (egui::Key::Home, 0),
                (egui::Key::ArrowUp, 0),
                (egui::Key::End, 12),
                (egui::Key::ArrowUp, 11),
                (egui::Key::ArrowDown, 12),
            ] {
                frame(
                    &mut app,
                    &mut slider_value,
                    key(button, egui::Modifiers::NONE),
                );
                settle(&mut app, &mut slider_value);
                assert_eq!(
                    current(&app),
                    ids[expected],
                    "{viewport:?}/{button:?}"
                );
                let row = detail(ids[expected]);
                assert!(
                    row.2.expand(1.).contains_rect(row.1),
                    "target row is clipped"
                );
                assert_eq!(ctx.memory(|m| m.focused()), Some(row.0));
                assert_eq!(app.selected_layer_mask(), 3);
            }
            app.undo();
            settle(&mut app, &mut slider_value);
            assert_eq!(ctx.memory(|m| m.focused()), Some(detail(ids[11]).0));
            let state = app.documents.active_session.history.state_id();
            frame(
                &mut app,
                &mut slider_value,
                key(
                    egui::Key::Home,
                    egui::Modifiers { alt: true, ..Default::default() },
                ),
            );
            assert_eq!(app.documents.active_session.history.state_id(), state);
            let other = ctx
                .data(|d| {
                    d.get_temp::<egui::Id>(egui::Id::new(
                        "history_other_slider",
                    ))
                })
                .unwrap();
            ctx.memory_mut(|m| m.request_focus(other));
            frame(
                &mut app,
                &mut slider_value,
                key(egui::Key::ArrowRight, egui::Modifiers::NONE),
            );
            assert!(slider_value > 40.);
            assert_eq!(app.documents.active_session.history.state_id(), state);
            let focus = ctx.memory(|m| m.focused());
            assert!(
                focus.is_some()
                    && !ids.iter().any(|id| focus == Some(detail(*id).0))
            );
            // Direct row requests and UI keys both respect busy states.
            for modal in [false, true] {
                app.settings.about_open = modal;
                app.workspace.resizing = !modal;
                let focus = detail(ids[11]).0;
                ctx.memory_mut(|m| m.request_focus(focus));
                app.select_history(ids[0]);
                frame(
                    &mut app,
                    &mut slider_value,
                    key(egui::Key::Home, egui::Modifiers::NONE),
                );
                assert_eq!(
                    app.documents.active_session.history.state_id(),
                    state
                );
                assert!(!detail(ids[0]).4);
            }
            app.settings.about_open = false;
            app.workspace.resizing = false;
            let labels: Vec<_> = app
                .documents
                .active_session
                .history
                .rows()
                .map(|r| r.label.to_owned())
                .collect();
            assert_eq!(labels, originals);
            assert!(app.documents.active_session.document.validate());
            assert!(app.documents.active_session.history.can_redo());
        }
    }
}
