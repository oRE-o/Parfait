//! Direct command bar reordering. Only a completed drop changes preferences.
use super::command_row::{CommandRow, command_icon};
use super::{Command, Parfait, SettingsState, egui};
use crate::widgets::{self, Icon};
use egui::{Event, Key, PointerButton, Pos2, Rect, Ui};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct BarState {
    drag: Option<Drag>,
    owns_pointer: bool,
    cancelled: bool,
}

struct Drag {
    command: Command,
    start: Pos2,
    moved: bool,
}

impl SettingsState {
    pub(crate) fn reordering_bar(&self) -> bool {
        self.bar.drag.is_some() || self.bar.cancelled
    }

    pub(crate) fn bar_owns_pointer(&self) -> bool {
        self.bar.owns_pointer
    }

    pub(crate) fn cancel_bar_drag(&mut self) {
        self.bar = BarState::default();
    }
}

const MOVE_HINT: &str = if cfg!(target_os = "macos") {
    "⌘를 누른 채 드래그하여 순서 변경"
} else {
    "Ctrl을 누른 채 드래그하여 순서 변경"
};

// The visible positions used by hit testing, drag and drop are blocks,
// while the preferences editor still operates on individual commands.
fn blocks(options: &super::Options) -> impl Iterator<Item = &[Command]> {
    let mut remaining = options.toolbar.as_slice();
    std::iter::from_fn(move || {
        let first = remaining.first()?;
        let len = options
            .toolbar_groups
            .iter()
            .find(|g| g.first() == Some(first) && remaining.starts_with(g))
            .map_or(1, Vec::len);
        let (block, rest) = remaining.split_at(len);
        remaining = rest;
        Some(block)
    })
}

impl Parfait {
    pub fn top_panel(&mut self, ui: &mut Ui) {
        if !self.options.show_command_bar {
            self.settings.cancel_bar_drag();
            return;
        }
        egui::Panel::top("command_bar").show(ui, |ui| {
            // Register the background first so even an empty bar has a menu.
            let bar = ui.scope_builder(
                egui::UiBuilder::new().sense(egui::Sense::click()),
                |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| self.bar_contents(ui)).inner
                },
            );
            let (buttons, click) = bar.inner;
            let bounds = bar.response.rect.intersect(ui.clip_rect());
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("command_bar_background"),
                    bounds,
                )
            });
            let enabled = ui.is_enabled()
                && !self.tab_switch_blocked()
                && !self.workspace.has_drag()
                && !self.workspace.resizing
                && self.documents.active_session.editing.stroke.is_none()
                && self.documents.active_session.editing.layer_edit.is_none()
                && !self.documents.active_session.view.canvas_gesture_active()
                && !self.documents.active_session.layer_ui.list.owns_pointer()
                && (self.tools.drag.is_none() || self.has_polyline_selection())
                && !egui::Popup::is_any_open(ui.ctx());
            if let Some((from, to)) =
                self.settings.bar.update(ui, bounds, &buttons, enabled)
            {
                self.reorder_bar(from, to);
                ui.ctx().request_repaint();
            } else if !self.settings.bar_owns_pointer()
                && let Some(command) = click
            {
                self.execute_command(command, ui.ctx());
            }
            bar.response.context_menu(|ui| self.bar_context_menu(ui));
        });
    }

    fn bar_context_menu(&mut self, ui: &mut Ui) {
        self.command_menu_item_named(
            ui,
            Command::EditCommandBarSettings,
            "커맨드 바 설정…",
        );
        self.command_menu_item_named(
            ui,
            Command::ShowCommandBar,
            "커맨드 바 숨기기",
        );
        ui.weak(MOVE_HINT);
    }

    fn bar_contents(
        &mut self,
        ui: &mut Ui,
    ) -> (Vec<(Command, Rect)>, Option<Command>) {
        let mut buttons: Vec<(Command, Rect)> =
            Vec::with_capacity(self.options.toolbar.len());
        let mut click = None;
        ui.spacing_mut().item_spacing.x = 6.;
        let max_label_width = (ui.max_rect().width() * 0.38)
            .clamp(75., 170.)
            .min(ui.max_rect().width().max(1.));
        let mut previous_end = None;
        for block in blocks(&self.options) {
            let command = block[0];
            let grouped = block.len() > 1;
            let reason = if grouped {
                None
            } else {
                self.command_disabled_reason(command)
            };
            let selected = block.iter().any(|&c| self.command_selected(c));
            let response = if grouped {
                let (response, choice) =
                    self.group_button(ui, block, selected, max_label_width);
                click = choice.or(click);
                response
            } else if let Some(icon) = command_icon(command) {
                ui.add_enabled_ui(reason.is_none(), |ui| {
                    widgets::icon(
                        ui,
                        icon,
                        selected,
                        &self.command_tooltip(command),
                    )
                })
                .inner
            } else {
                let label = self.keymap.button_label(command);
                let font = egui::TextStyle::Button.resolve(ui.style());
                let size = ui
                    .painter()
                    .layout_no_wrap(
                        label.into(),
                        font,
                        ui.visuals().text_color(),
                    )
                    .size()
                    + ui.spacing().button_padding * 2.;
                let size = egui::vec2(
                    size.x.ceil().min(max_label_width),
                    size.y.ceil().max(25.),
                );
                ui.allocate_ui_with_layout(
                    size,
                    egui::Layout::centered_and_justified(
                        egui::Direction::LeftToRight,
                    ),
                    |ui| {
                        ui.add_enabled(
                            reason.is_none(),
                            egui::Button::new(label)
                                .selected(selected)
                                .truncate(),
                        )
                    },
                )
                .inner
                .on_hover_text(self.command_tooltip(command).as_ref())
            };
            if selected {
                let rect = response.rect.shrink(3.);
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom(),
                    egui::Stroke::new(1.5, ui.visuals().selection.stroke.color),
                );
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("bar_selected", command)),
                    selected,
                )
            });
            // A row break already separates commands. Paint in the gap only
            // when both neighbors are on the same row, never as a wrap item.
            if let Some(&(_, rect)) = buttons.last()
                && let Some(previous) = previous_end
                && self.options.toolbar_dividers.contains(&previous)
                && rect.right() < response.rect.left()
                && rect.y_range().intersects(response.rect.y_range())
            {
                let x = (rect.right() + response.rect.left()) * 0.5;
                let range = rect.shrink(3.).y_range();
                ui.painter().vline(
                    x,
                    range,
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new(("bar_divider", previous)), x)
                });
            }
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("command_icon", command)),
                    response.rect,
                )
            });
            previous_end = block.last().copied();
            buttons.push((command, response.rect));
            if !grouped && response.clicked() {
                click = Some(command);
            }
            if let Some(reason) = reason {
                response.on_disabled_hover_ui(|ui| {
                    ui.strong(self.command_tooltip(command).as_ref());
                    ui.label(reason);
                    ui.weak(MOVE_HINT);
                });
            } else {
                response.on_hover_text(MOVE_HINT);
            }
        }
        ui.separator();
        let settings = Command::EditCommandBarSettings;
        let response = ui
            .add_enabled_ui(
                self.command_disabled_reason(settings).is_none(),
                |ui| {
                    widgets::icon(
                        ui,
                        Icon::Settings,
                        false,
                        &self.command_tooltip(settings),
                    )
                },
            )
            .inner;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("command_bar_settings"), response.rect)
        });
        if response.clicked() {
            click = Some(settings);
        }
        self.canvas_size_menu(ui);
        (buttons, click)
    }

    // This is a document readout, not an extra reorderable command. Never
    // create another row solely to display it in a narrow drawing area.
    fn canvas_size_menu(&mut self, ui: &mut Ui) {
        let room = ui.available_size_before_wrap().x.floor();
        if room < 39. || self.documents.is_empty() {
            return;
        }
        let doc = &self.documents.active_session.document;
        let dimensions = format!("{} × {} px", doc.width, doc.height);
        let mut font = egui::TextStyle::Button.resolve(ui.style());
        font.size = font.size.min(16.);
        let text = ui.painter().layout_no_wrap(
            dimensions.clone(),
            font,
            ui.visuals().text_color(),
        );
        let full = text.size().x.ceil() + 48.;
        let width = if room > full { full } else { 38. };
        ui.add_space((room - width - 1.).max(0.));
        let (rect, response) = ui
            .allocate_exact_size(egui::vec2(width, 25.), egui::Sense::click());
        let hint = format!(
            "{dimensions} · 캔버스 크기 및 이미지 해상도 · Canvas & image size"
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                &hint,
            )
        });
        let open =
            egui::Popup::is_id_open(ui.ctx(), response.id.with("canvas_size"));
        let visuals = ui.style().interact_selectable(&response, open);
        ui.painter().rect(
            rect.shrink(1.),
            visuals.corner_radius,
            visuals.weak_bg_fill,
            if response.has_focus() {
                ui.visuals().selection.stroke
            } else {
                visuals.bg_stroke
            },
            egui::StrokeKind::Inside,
        );
        widgets::paint_flat_icon(
            ui,
            Rect::from_min_size(rect.min, egui::Vec2::splat(25.)),
            Icon::MatchCanvas,
            open,
            20.,
        );
        if width == full {
            ui.painter().galley(
                rect.left_center() + egui::vec2(26., -text.size().y * 0.5),
                text,
                visuals.fg_stroke.color,
            );
        }
        widgets::dropdown_mark(
            ui,
            rect.right_center() - egui::vec2(10., 0.),
            visuals.fg_stroke.color,
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("canvas_size_menu"), rect));
        response.context_menu(|ui| self.bar_context_menu(ui));
        egui::Popup::menu(&response).id(response.id.with("canvas_size")).show(
            |ui| {
                ui.set_min_width(192.);
                ui.strong(dimensions);
                ui.separator();
                self.command_menu_item(ui, Command::EditCanvasSize);
                ui.weak("그림 크기 유지 · Resize canvas");
                ui.separator();
                self.command_menu_item(ui, Command::EditResolution);
                ui.weak("그림도 함께 조정 · Resize image");
            },
        );
        response.on_hover_text(hint);
    }

    fn group_button(
        &self,
        ui: &mut Ui,
        block: &[Command],
        selected: bool,
        max_width: f32,
    ) -> (egui::Response, Option<Command>) {
        // Anchor the label and popup to the first entry, even as tools change.
        let label = self.keymap.button_label(block[0]);
        let hint = format!("{label} · 명령 {}개", block.len());
        let response = if let Some(icon) = command_icon(block[0]) {
            widgets::icon_button(ui, icon, selected, &hint, true)
        } else {
            let font = egui::TextStyle::Button.resolve(ui.style());
            let galley = ui.painter().layout_no_wrap(
                label.into(),
                font,
                ui.visuals().text_color(),
            );
            let size = egui::vec2(
                (galley.size().x + 32.).min(max_width),
                (galley.size().y + 6.).max(25.),
            );
            ui.allocate_ui_with_layout(
                size,
                egui::Layout::centered_and_justified(
                    egui::Direction::LeftToRight,
                ),
                |ui| {
                    ui.spacing_mut().button_padding.x = 6.;
                    ui.add(
                        egui::Button::new(label)
                            .shortcut_text(
                                egui::RichText::new("\u{f0d7}").family(
                                    egui::FontFamily::Name("icons".into()),
                                ),
                            )
                            .selected(selected)
                            .truncate(),
                    )
                },
            )
            .inner
            .on_hover_text(hint)
        };
        let mut choice = None;
        let screen = ui.ctx().content_rect();
        let width = (screen.width() - 32.).clamp(100., 284.);
        let mut popup = egui::Popup::menu(&response)
            .id(ui.id().with(("bar_group", block[0])))
            .width(width)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        // The drag recognizer runs after layout. A pen may send both edges
        // in one frame, with the modifier already released on pointer-up.
        if self.settings.reordering_bar() || !ui.is_enabled() ||
            (response.clicked() && ui.input(|i| i.events.iter().any(|event| matches!(event,
                Event::PointerButton { button: PointerButton::Primary, pressed: true, modifiers, .. }
                    if modifiers.command || modifiers.ctrl)))) {
            popup = popup.open_memory(None);
        }
        popup.show(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 3.;
            egui::ScrollArea::vertical()
                .max_height((screen.height() - 96.).max(60.))
                .show(ui, |ui| {
                    for (i, &command) in block.iter().enumerate() {
                        let reason = self.command_disabled_reason(command);
                        let item = ui
                            .add_enabled_ui(reason.is_none(), |ui| {
                                let height = (ui.text_style_height(
                                    &egui::TextStyle::Button,
                                ) + 6.)
                                    .max(25.);
                                CommandRow::new(
                                    &self.keymap,
                                    command,
                                    self.command_selected(command),
                                )
                                .button(
                                    ui,
                                    egui::vec2(ui.available_width(), height),
                                )
                            })
                            .inner
                            .on_hover_text(
                                self.command_tooltip(command).as_ref(),
                            );
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new(("bar_group_item", command)),
                                (item.rect, item.enabled()),
                            )
                        });
                        if let Some(reason) = reason {
                            item.on_disabled_hover_text(reason);
                        } else if item.clicked() {
                            choice = Some(command);
                            ui.close();
                        }
                        if i + 1 < block.len()
                            && self.options.toolbar_dividers.contains(&command)
                        {
                            ui.separator();
                        }
                    }
                });
        });
        (response, choice)
    }

    fn reorder_bar(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        if self.preferences_read_failed {
            self.error = Some(
                "기존 설정 파일을 읽지 못해 커맨드 바 순서를 유지했습니다."
                    .into(),
            );
            return;
        }
        let mut order: Vec<_> = blocks(&self.options).collect();
        let moved = order.remove(from);
        order.insert(to, moved);
        let updated = order.concat();
        let before = std::mem::replace(&mut self.options.toolbar, updated);
        self.persist_preferences(true);
        if !self
            .preferences_saved
            .as_ref()
            .is_some_and(|saved| saved.matches(self))
        {
            self.options.toolbar = before;
            self.error.get_or_insert_with(|| {
                "커맨드 바 순서를 저장하지 못해 원래 순서로 복원했습니다."
                    .into()
            });
        }
    }
}

impl BarState {
    fn update(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        buttons: &[(Command, Rect)],
        enabled: bool,
    ) -> Option<(usize, usize)> {
        self.owns_pointer = self.drag.is_some() || self.cancelled;
        self.cancelled &= ui.input(|i| i.pointer.primary_down());
        if self.cancelled {
            return None;
        }
        if !enabled || !ui.input(|i| i.focused) {
            self.cancelled = self.drag.take().is_some()
                && ui.input(|i| i.pointer.primary_down());
            return None;
        }
        // The ordinary drawing path never scans tablet motion packets here.
        if self.drag.is_none() && !ui.input(|i| i.pointer.primary_pressed()) {
            if ui.input(|i| i.modifiers.command || i.modifiers.ctrl)
                && let Some(pos) = ui.input(|i| i.pointer.hover_pos())
                && buttons.iter().any(|(_, rect)| rect.contains(pos))
                && ui
                    .ctx()
                    .layer_id_at(pos)
                    .is_none_or(|id| id == ui.layer_id())
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            return None;
        }
        let origin = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    ..
                } => Some(*pos),
                _ => None,
            })
        });
        let hit_layer = origin
            .and_then(|p| ui.ctx().layer_id_at(p))
            .is_none_or(|id| id == ui.layer_id());
        let mut released = None;
        // Read the press modifiers, not the release modifiers. A short pen
        // gesture can send press, motion and release in one frame.
        ui.input(|input| {
            for event in &input.events {
                match *event {
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers,
                    } if (modifiers.command || modifiers.ctrl)
                        && bounds.contains(pos) =>
                    {
                        if let Some(&(command, _)) =
                            buttons.iter().find(|(_, rect)| rect.contains(pos))
                            && hit_layer
                        {
                            self.drag = Some(Drag {
                                command,
                                start: pos,
                                moved: false,
                            });
                            self.owns_pointer = true;
                        }
                    }
                    Event::PointerMoved(pos) => {
                        if let Some(drag) = &mut self.drag {
                            drag.moved |= drag.start.distance(pos) >= 5.;
                        }
                    }
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: false,
                        ..
                    } => {
                        if let Some(drag) = self.drag.take()
                            && (drag.moved || drag.start.distance(pos) >= 5.)
                        {
                            released = Some((drag.command, pos));
                        }
                    }
                    Event::PointerGone
                    | Event::WindowFocused(false)
                    | Event::Key { key: Key::Escape, pressed: true, .. } => {
                        self.cancelled |=
                            self.drag.is_some() && input.pointer.primary_down();
                        self.drag = None;
                        released = None;
                    }
                    _ => {}
                }
            }
        });
        if self.owns_pointer {
            ui.input_mut(|i| {
                i.events.retain(|e| {
                    !matches!(e, Event::Key { key: Key::Escape, .. })
                })
            });
        }
        if let Some((command, pos)) = released {
            let from = buttons.iter().position(|&(c, _)| c == command)?;
            if ui.ctx().layer_id_at(pos).is_some_and(|id| id != ui.layer_id()) {
                return None;
            }
            let (slot, _, _) = drop_slot(bounds, buttons, pos)?;
            return Some((from, slot - usize::from(slot > from)));
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.drag = None;
        }
        let pos = ui.input(|i| i.pointer.interact_pos())?;
        if let Some(drag) = &self.drag {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if drag.moved
                && ui
                    .ctx()
                    .layer_id_at(pos)
                    .is_none_or(|id| id == ui.layer_id())
                && let Some((_slot, x, rect)) = drop_slot(bounds, buttons, pos)
            {
                let painter = ui.painter();
                let accent = ui.visuals().selection.stroke.color;
                painter.vline(x, rect.y_range(), egui::Stroke::new(3., accent));
                painter.circle_filled(
                    egui::pos2(x, rect.top() + 2.),
                    3.,
                    accent,
                );
                if let Some((_, source)) =
                    buttons.iter().find(|(c, _)| *c == drag.command)
                {
                    painter.rect_stroke(
                        *source,
                        2.,
                        egui::Stroke::new(1.5, accent),
                        egui::StrokeKind::Inside,
                    );
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("bar_slot"), (_slot, x, rect))
                });
            }
        }
        None
    }
}

// Pick the nearest visual row before using x. A wrapped row can be much
// shorter than the preceding row, especially with mixed icon/text buttons.
fn drop_slot(
    bounds: Rect,
    buttons: &[(Command, Rect)],
    pos: Pos2,
) -> Option<(usize, f32, Rect)> {
    if bounds.width() < 2. || !bounds.contains(pos) {
        return None;
    }
    let (index, (_, rect)) =
        buttons.iter().enumerate().min_by(|(_, (_, a)), (_, (_, b))| {
            let distance = |r: &Rect| {
                let nearest = r.clamp(pos);
                ((nearest.y - pos.y).abs(), (nearest.x - pos.x).abs())
            };
            distance(a)
                .partial_cmp(&distance(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
    let right = pos.x >= rect.center().x;
    let x = if right { rect.right() + 1. } else { rect.left() - 1. };
    Some((
        index + usize::from(right),
        x.clamp(bounds.left() + 1., bounds.right() - 1.),
        *rect,
    ))
}
