//! Modal shortcuts use the same command guards and names as the menu bar.
use super::{Command, Parfait, egui};
use crate::widgets;
use egui::{Event, Id, Key};

#[derive(Clone, Copy)]
struct Entry {
    command: Option<Command>,
    disabled: Option<&'static str>,
}

fn navigate(
    index: usize,
    entries: &[Entry],
    columns: usize,
    key: Key,
    shift: bool,
) -> usize {
    let count = entries.len();
    let step = match key {
        Key::Home => {
            return entries
                .iter()
                .position(|e| e.disabled.is_none())
                .unwrap_or(index);
        }
        Key::End => return count - 1,
        Key::ArrowUp => -(columns as isize),
        Key::ArrowDown => columns as isize,
        Key::ArrowLeft => -1,
        Key::Tab if shift => -1,
        _ => 1,
    };
    let mut pos = index;
    while let Some(next) = pos.checked_add_signed(step).filter(|&n| n < count) {
        if entries[next].disabled.is_none() {
            return next;
        }
        pos = next;
    }
    // A short final row or a disabled column must not strand the selection.
    if step < 0 {
        (0..index)
            .rev()
            .find(|&i| entries[i].disabled.is_none())
            .or_else(|| (key == Key::Tab).then_some(count - 1))
    } else {
        (index + 1..count).find(|&i| entries[i].disabled.is_none()).or_else(
            || {
                (key == Key::Tab).then(|| {
                    navigate(index, entries, columns, Key::Home, false)
                })
            },
        )
    }
    .unwrap_or(index)
}

impl Parfait {
    pub(super) fn quick_menu_ui(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 52.).clamp(120., 540.);
        let row = (egui::TextStyle::Button
            .resolve(&ctx.style_of(egui::Theme::Dark))
            .size
            * 1.35
            + 10.)
            .max(32.);
        let columns = ((width / (row * 4.5)).floor() as usize).clamp(1, 3);
        let count = self.options.quick.len();
        let mut entries = Vec::with_capacity(count + 2);
        // Evaluate as if this modal has just closed. Leave any other guards active.
        self.settings.quick_open = false;
        for command in self
            .options
            .quick
            .iter()
            .copied()
            .chain([Command::EditQuickSettings])
        {
            let disabled = if command == Command::ShowQuickMenu {
                Some("이미 퀵 메뉴가 열려 있습니다.")
            } else {
                self.command_disabled_reason(command)
            };
            entries.push(Entry { command: Some(command), disabled });
        }
        self.settings.quick_open = true;
        entries.push(Entry { command: None, disabled: None });
        let initial = self.settings.quick_focus.is_none();
        let mut current = self
            .settings
            .quick_focus
            .filter(|&i| entries.get(i).is_some_and(|e| e.disabled.is_none()))
            .unwrap_or_else(|| {
                navigate(0, &entries, columns, Key::Home, false)
            });
        let mut reveal = self.settings.quick_focus != Some(current);
        let mut activate = None;
        let mut close = false;
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key {
                    key, pressed: true, repeat, modifiers, ..
                } = event
                else {
                    return true;
                };
                if !modifiers.is_none()
                    && !(*key == Key::Tab && modifiers.shift_only())
                {
                    return true;
                }
                match key {
                    Key::Escape => close = true,
                    Key::Enter | Key::Space => {
                        if !initial && !repeat && activate.is_none() {
                            activate = Some(current);
                        }
                    }
                    Key::ArrowLeft
                    | Key::ArrowRight
                    | Key::ArrowUp
                    | Key::ArrowDown
                    | Key::Tab
                    | Key::Home
                    | Key::End => {
                        current = navigate(
                            current,
                            &entries,
                            columns,
                            *key,
                            modifiers.shift,
                        );
                        reveal = true;
                    }
                    _ => return true,
                }
                false
            });
        });
        if reveal {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        let modal = egui::Modal::new(Id::new("quick_menu")).show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.heading("퀵 메뉴");
                if width > row * 9. {
                    ui.weak("방향키 이동 · Enter 실행");
                }
            });
            ui.separator();
            let gap = ui.spacing().item_spacing.x;
            let mut handle = |index: usize, response: egui::Response| {
                if current == index && reveal {
                    response.request_focus();
                }
                #[cfg(test)]
                ctx.data_mut(|d| {
                    d.insert_temp(
                        Id::new(("quick_action", index)),
                        (response.rect, response.enabled()),
                    )
                });
                if response.clicked_by(egui::PointerButton::Primary)
                    && entries[index].disabled.is_none()
                {
                    activate = Some(index);
                }
            };
            if count == 0 {
                ui.weak("등록한 명령이 없습니다. 퀵 메뉴 설정에서 추가하세요.");
            } else {
                let height = (screen.height() - 3. * row - 84.).max(row + 4.);
                let mut scroll = egui::ScrollArea::vertical()
                    .max_height(height)
                    .min_scrolled_height(row)
                    .auto_shrink([false, true]);
                if reveal && current < count {
                    let pitch = row + ui.spacing().item_spacing.y;
                    let top = (current / columns) as f32 * pitch;
                    let offset = self
                        .settings
                        .quick_offset
                        .clamp((top + row - height).clamp(0., top), top);
                    scroll = scroll.vertical_scroll_offset(offset);
                }
                let grid = scroll.show(ui, |ui| {
                    let w = (ui.available_width() - gap * (columns - 1) as f32)
                        / columns as f32;
                    for first in (0..count).step_by(columns) {
                        ui.horizontal(|ui| {
                            for i in first..(first + columns).min(count) {
                                let command = self.options.quick[i];
                                let reason = entries[i].disabled;
                                let response = ui
                                    .add_enabled_ui(reason.is_none(), |ui| {
                                        ui.add_sized(
                                            [w, row],
                                            egui::Button::new(
                                                self.keymap
                                                    .button_label(command),
                                            )
                                            .selected(current == i)
                                            .truncate(),
                                        )
                                    })
                                    .inner
                                    .on_hover_text(
                                        self.command_tooltip(command).as_ref(),
                                    );
                                let response = if let Some(reason) = reason {
                                    response.on_disabled_hover_text(format!(
                                        "{}\n{reason}",
                                        self.keymap.label(command)
                                    ))
                                } else {
                                    response
                                };
                                handle(i, response);
                            }
                        });
                    }
                });
                #[cfg(test)]
                ctx.data_mut(|d| {
                    d.insert_temp(
                        Id::new("quick_grid"),
                        (grid.inner_rect, grid.content_size, columns),
                    )
                });
                self.settings.quick_offset = grid.state.offset.y;
                let description = entries[current]
                    .command
                    .map(|command| {
                        let name = self.keymap.label(command);
                        let key = self.keymap.summary(command);
                        if key.is_empty() {
                            name.to_owned()
                        } else {
                            format!("{name} · {key}")
                        }
                    })
                    .unwrap_or_else(|| "닫기 · Esc".into());
                ui.add(egui::Label::new(description.as_str()).truncate())
                    .on_hover_text(description);
            }
            ui.separator();
            widgets::action_row(ui, |ui| {
                let close_width = (width * 0.34).min(90.);
                let close = ui
                    .add_sized(
                        [close_width, row],
                        egui::Button::new("닫기")
                            .selected(current == count + 1),
                    )
                    .on_hover_text("Esc");
                handle(count + 1, close);
                let settings = ui.add_enabled(
                    entries[count].disabled.is_none(),
                    egui::Button::new("퀵 메뉴 설정…")
                        .selected(current == count)
                        .truncate()
                        .min_size(egui::vec2(
                            ui.available_width().min(176.),
                            row,
                        )),
                );
                handle(count, settings);
            });
        });
        #[cfg(test)]
        ctx.data_mut(|d| {
            d.insert_temp(Id::new("quick_bounds"), modal.response.rect)
        });
        if close || modal.should_close() || activate.is_some() {
            self.settings.quick_open = false;
            self.settings.quick_focus = None;
            if !close
                && let Some(index) = activate
                && let Some(command) = entries[index].command
            {
                self.execute_command(command, ctx);
            }
        } else {
            self.settings.quick_focus = Some(current);
        }
    }
}

#[cfg(test)]
mod tests;
