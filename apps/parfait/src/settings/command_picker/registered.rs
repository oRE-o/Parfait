//! Selection and edits live only as long as the settings draft.
use super::{Command, List, Options, action, egui};
use egui::{Key, PointerButton, Rect, Ui};

#[derive(Default)]
pub(in crate::settings) struct Registered {
    selected: Option<Command>,
    focus: bool,
    reveal: bool,
    dragging: Option<Command>,
    previous: Option<Snapshot>,
}

struct Snapshot {
    items: Vec<Command>,
    selected: Option<Command>,
    groups: Option<Vec<Vec<Command>>>,
    dividers: Option<Vec<Command>>,
}

enum Edit {
    Move(usize, usize),
    Remove(usize),
    Divider(Command),
    Group(usize),
}

impl Registered {
    pub(super) fn select(&mut self, command: Command, focus: bool) {
        self.selected = Some(command);
        self.focus = focus;
        self.reveal = true;
    }

    pub(super) fn remember(&mut self, list: &List<'_>) {
        self.previous = Some(Snapshot {
            items: list.items.clone(),
            selected: self.selected,
            groups: list.groups.as_deref().cloned(),
            dividers: list.dividers.as_deref().cloned(),
        });
    }

    fn edit(&mut self, list: &mut List<'_>, edit: Edit) {
        match edit {
            Edit::Move(from, to) if from != to => {
                self.remember(list);
                let moved = list.items.remove(from);
                list.items.insert(to, moved);
                self.select(moved, true);
            }
            Edit::Remove(index) if !list.tools || list.items.len() > 1 => {
                self.remember(list);
                let removed = list.items.remove(index);
                if let Some(dividers) = list.dividers.as_deref_mut() {
                    dividers.retain(|&c| c != removed);
                }
                self.selected =
                    list.items.get(index).or(list.items.last()).copied();
                self.reveal = self.selected.is_some();
                self.focus = self.reveal;
            }
            Edit::Group(index) if index > 0 && list.groups.is_some() => {
                self.remember(list);
                self.select(list.items[index], true);
            }
            Edit::Divider(command) if list.dividers.is_some() => {
                self.remember(list);
                let dividers = list.dividers.as_deref_mut().unwrap();
                if dividers.contains(&command) {
                    dividers.retain(|&c| c != command);
                } else {
                    dividers.retain(|c| list.items.contains(c));
                    dividers.push(command);
                    dividers.sort();
                }
                self.select(command, true);
            }
            _ => return,
        }
        if let Some(groups) = list.groups.as_deref_mut() {
            // Keep links only between surviving neighbors. A move within
            // a group retains membership. Crossing a gap splits the run.
            let mut runs: Vec<Vec<Command>> = Vec::new();
            for (i, pair) in list.items.windows(2).enumerate() {
                let linked = groups
                    .iter()
                    .any(|g| g.contains(&pair[0]) && g.contains(&pair[1]));
                if linked ^ matches!(edit, Edit::Group(index) if index == i + 1)
                {
                    if let Some(run) = runs
                        .last_mut()
                        .filter(|run| run.last() == Some(&pair[0]))
                    {
                        run.push(pair[1]);
                    } else {
                        runs.push(pair.to_vec());
                    }
                }
            }
            *groups = runs;
        }
    }

    fn header(&mut self, ui: &mut Ui, list: &mut List<'_>, compact: bool) {
        let modified = list.items != list.defaults
            || list.groups.as_deref().is_some_and(|g| !g.is_empty())
            || list.dividers.as_deref().is_some_and(|d| d != Options::DIVIDERS);
        ui.horizontal(|ui| {
            if ui.available_width()
                >= ui.text_style_height(&egui::TextStyle::Button) * 16.
            {
                ui.strong("등록한 명령");
                ui.weak(format!("{} / 16", list.items.len()));
            } else {
                ui.strong(format!("등록 {}/16", list.items.len()));
            }
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let reset = ui
                        .add_enabled(modified, egui::Button::new("기본값"))
                        .on_hover_text(if list.dividers.is_some() {
                            "명령과 구분선을 기본값으로 복원하고 묶음 해제"
                        } else {
                            "이 목록만 기본 순서로 복원"
                        });
                    let undo = ui
                        .add_enabled(
                            self.previous.is_some(),
                            egui::Button::new("되돌리기"),
                        )
                        .on_hover_text("이 목록의 마지막 변경 취소");
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new("registered_reset"),
                            reset.rect,
                        );
                        d.insert_temp(
                            egui::Id::new("registered_undo"),
                            undo.rect,
                        );
                    });
                    if reset.clicked() {
                        self.remember(list);
                        *list.items = list.defaults.to_vec();
                        if let Some(d) = list.dividers.as_deref_mut() {
                            *d = Options::DIVIDERS.to_vec();
                        }
                        if let Some(g) = list.groups.as_deref_mut() {
                            g.clear();
                        }
                        self.select(list.items[0], false);
                    } else if undo.clicked()
                        && let Some(old) = self.previous.take()
                    {
                        *list.items = old.items;
                        if let Some(d) = list.dividers.as_deref_mut()
                            && let Some(saved) = old.dividers
                        {
                            *d = saved;
                        }
                        if let (Some(g), Some(saved)) =
                            (list.groups.as_deref_mut(), old.groups)
                        {
                            *g = saved;
                        }
                        self.selected = old
                            .selected
                            .or_else(|| list.items.first().copied());
                        self.reveal = self.selected.is_some();
                        self.focus = false;
                    }
                },
            );
        });
        if compact {
            return;
        }
        ui.add(egui::Label::new(egui::RichText::new(
            if list.groups.is_some() {
                "Shift + Space로 위와 묶기 · 드래그로 이동"
            } else {
                "드래그 또는 Shift + ↑ ↓로 이동 · Delete로 등록 해제"
            }
        ).weak()).truncate()).on_hover_text("↑ ↓로 선택 · Home / End로 처음과 끝 선택 · Shift와 함께 누르면 명령 이동");
    }

    fn keyboard(&mut self, ui: &mut Ui, list: &mut List<'_>) {
        let items = &*list.items;
        let focused = ui.memory(|m| m.focused());
        let Some(from) =
            items.iter().position(|&c| focused == Some(ui.id().with(c)))
        else {
            return;
        };
        if self.focus
            || self.dragging.is_some()
            || !ui.is_enabled()
            || egui::Popup::is_any_open(ui.ctx())
        {
            return;
        }
        self.selected = Some(items[from]);
        let mut nav = None;
        let mut toggle_group = false;
        let mut divider = false;
        ui.input_mut(|i| {
            i.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    repeat,
                    ..
                } = event
                else {
                    return true;
                };
                if !modifiers.is_none() && !modifiers.shift_only() {
                    return true;
                }
                if *key == Key::Space
                    && modifiers.shift_only()
                    && list.groups.is_some()
                {
                    toggle_group |= !repeat;
                    return false;
                }
                if *key == Key::Space
                    && modifiers.is_none()
                    && list.dividers.is_some()
                {
                    divider |= !repeat;
                    return false;
                }
                let target = match key {
                    Key::Home => Some(0),
                    Key::End => Some(items.len() - 1),
                    Key::ArrowUp => Some(from.saturating_sub(1)),
                    Key::ArrowDown => Some((from + 1).min(items.len() - 1)),
                    Key::Delete | Key::Backspace if modifiers.is_none() => None,
                    _ => return true,
                };
                if !repeat || target.is_some() {
                    nav = Some((target, modifiers.shift));
                }
                false
            });
        });
        if toggle_group {
            self.edit(list, Edit::Group(from));
        } else if divider {
            self.edit(list, Edit::Divider(list.items[from]));
        } else if let Some((target, shift)) = nav {
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            match target {
                Some(to) if shift => self.edit(list, Edit::Move(from, to)),
                Some(to) => self.select(items[to], true),
                None => self.edit(list, Edit::Remove(from)),
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        list: &mut List<'_>,
        row: f32,
        height: f32,
        compact: bool,
    ) {
        self.header(ui, list, compact);
        egui::Frame::group(ui.style()).inner_margin(4.).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("registered_commands")
                .min_scrolled_height(row)
                .max_height(height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.rows(ui, list, row);
                });
        });
    }
    fn rows(&mut self, ui: &mut Ui, list: &mut List<'_>, row: f32) {
        self.keyboard(ui, list);
        let items = &*list.items;
        if items.is_empty() {
            ui.weak("등록된 명령이 없습니다.");
            return;
        }
        let mut edit = None;
        let mut bounds = Vec::with_capacity(items.len());
        for (index, &command) in items.iter().enumerate() {
            // Keep the focus ID stable as the row changes position and
            // passes through the horizontal layout's nested UI.
            let id = ui.id().with(command);
            let (rect, action) = ui
                .push_id(command, |ui| {
                    let row_ui =
                        ui.horizontal(|ui| self.row(ui, id, index, list, row));
                    (row_ui.response.rect, row_ui.inner)
                })
                .inner;
            edit = action.or(edit);
            bounds.push(rect);
        }
        if let Some(source) = self.dragging {
            edit = self.drag(ui, items, source, &bounds);
        }
        if let Some(edit) = edit {
            self.edit(list, edit);
            ui.ctx().request_repaint();
        }
    }
    fn row(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        index: usize,
        list: &List<'_>,
        row: f32,
    ) -> Option<Edit> {
        let command = list.items[index];
        let count = list.items.len();
        let mut edit = None;
        ui.spacing_mut().item_spacing.x = 3.;
        let button_width =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(25.);
        let actions = if list.dividers.is_some() { 5. } else { 3. };
        let width = (ui.available_width()
            - actions * (button_width + ui.spacing().item_spacing.x))
            .max(1.);
        let (_, rect) = ui.allocate_space(egui::vec2(width, row));
        let name = ui.interact(rect, id, egui::Sense::click_and_drag());
        let started = name.drag_started_by(PointerButton::Primary);
        if started {
            self.dragging = Some(command);
            self.reveal = false;
        }
        if name.clicked() || started {
            self.selected = Some(command);
            name.request_focus();
        }
        if name.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
        }
        let selected = self.selected == Some(command);
        if selected && self.focus {
            name.request_focus();
            self.focus = false;
        }
        if selected && self.reveal {
            name.scroll_to_me_animation(
                None,
                egui::style::ScrollAnimation::none(),
            );
            self.reveal = false;
        }
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("registered", command)),
                (rect, name.enabled(), ui.clip_rect()),
            )
        });
        let label = list.map.button_label(command);
        let joined = list.groups.as_deref().is_some_and(|groups| {
            groups.iter().any(|g| g.iter().skip(1).any(|&c| c == command))
        });
        draw_name(ui, name, label, selected, joined);
        if list.groups.is_some() {
            let hint = if joined {
                "여기서 묶음 나누기"
            } else {
                "바로 위 명령과 묶기"
            };
            let hint = format!("{label} · {hint} · Shift + Space");
            let response = ui
                .add_enabled(
                    index > 0,
                    egui::Button::new("")
                        .min_size(egui::vec2(button_width, row))
                        .selected(joined),
                )
                .on_hover_text(&hint)
                .on_disabled_hover_text(
                    "두 번째 명령부터 위 명령과 묶을 수 있습니다.",
                );
            let center = response.rect.center();
            let color = ui
                .style()
                .interact_selectable(&response, joined)
                .fg_stroke
                .color;
            let color =
                if index == 0 { color.gamma_multiply(0.36) } else { color };
            let stroke = egui::Stroke::new(1.4, color);
            for dy in [-4., 4.] {
                let item = Rect::from_center_size(
                    center + egui::vec2(2., dy),
                    egui::vec2(9., 5.),
                );
                ui.painter().rect_stroke(
                    item,
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                ui.painter().hline(
                    center.x - 7. ..=center.x - 4.,
                    center.y + dy,
                    stroke,
                );
            }
            ui.painter().vline(
                center.x - 7.,
                center.y - 4. ..=center.y + 4.,
                stroke,
            );
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    response.enabled(),
                    joined,
                    &hint,
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("registered_group", command)),
                    (response.rect, joined, ui.clip_rect()),
                )
            });
            if response.clicked() {
                edit = Some(Edit::Group(index));
            }
        }
        if let Some(dividers) = list.dividers.as_deref() {
            let active = dividers.contains(&command);
            let hint = format!("{} 뒤 구분선 · Space", label);
            let response = ui
                .add_sized(
                    [button_width, row],
                    egui::Button::new("").selected(active),
                )
                .on_hover_text(&hint);
            let center = response.rect.center();
            let color = ui
                .style()
                .interact_selectable(&response, active)
                .fg_stroke
                .color;
            let painter = ui.painter();
            for dy in [-4., 4.] {
                painter.hline(
                    center.x - 4. ..=center.x + 4.,
                    center.y + dy,
                    egui::Stroke::new(1., color.gamma_multiply(0.55)),
                );
            }
            painter.hline(
                center.x - 7. ..=center.x + 7.,
                center.y,
                egui::Stroke::new(1.6, color),
            );
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    active,
                    &hint,
                )
            });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("registered_divider", command)),
                    (response.rect, active, ui.clip_rect()),
                )
            });
            if response.clicked() {
                edit = Some(Edit::Divider(command));
            }
            if active && index + 1 < count {
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() + 1.,
                    egui::Stroke::new(1., ui.visuals().selection.stroke.color),
                );
            }
        }
        if action(ui, command, list.map, "↑", "위로 이동", index > 0, row)
        {
            edit = Some(Edit::Move(index, index - 1));
        }
        if action(
            ui,
            command,
            list.map,
            "↓",
            "아래로 이동",
            index + 1 < count,
            row,
        ) {
            edit = Some(Edit::Move(index, index + 1));
        }
        if action(
            ui,
            command,
            list.map,
            "×",
            "등록 해제",
            !list.tools || count > 1,
            row,
        ) {
            edit = Some(Edit::Remove(index));
        }
        edit
    }

    fn drag(
        &mut self,
        ui: &mut Ui,
        items: &[Command],
        source: Command,
        rows: &[Rect],
    ) -> Option<Edit> {
        let (cancel, down, released, position) = ui.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::Escape)
                    || !i.focused
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::PointerGone
                                | egui::Event::WindowFocused(false)
                        )
                    }),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.pointer.interact_pos(),
            )
        });
        if cancel || !down {
            self.dragging = None;
        }
        if cancel || (!down && !released) {
            return None;
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let pointer = position?;
        let content = rows.first()?.union(*rows.last()?);
        let visible = ui.clip_rect().intersect(content.expand(2.));
        if !visible.contains(pointer) {
            return None;
        }
        let from = items.iter().position(|&c| c == source)?;
        let slot = rows.partition_point(|r| r.center().y < pointer.y);
        let to = slot - usize::from(slot > from);
        if released {
            return Some(Edit::Move(from, to));
        }
        // Scroll only the inner list while hovering its upper or lower edge.
        let edge = (visible.height() / 4.).min(16.);
        let direction = if pointer.y < visible.top() + edge
            && content.top() < visible.top()
        {
            -1.
        } else if pointer.y > visible.bottom() - edge
            && content.bottom() > visible.bottom()
        {
            1.
        } else {
            0.
        };
        if direction != 0. {
            let delta = ui.input(|i| i.stable_dt.min(0.05)) * 230.;
            ui.scroll_with_delta_animation(
                egui::vec2(0., -direction * delta),
                egui::style::ScrollAnimation::none(),
            );
            ui.ctx().request_repaint();
        }
        let y = rows
            .get(slot)
            .map_or(content.bottom(), |r| r.top() - 1.)
            .clamp(visible.top(), visible.bottom());
        let color = ui.visuals().selection.stroke.color;
        ui.painter().hline(visible.x_range(), y, egui::Stroke::new(2., color));
        ui.painter().circle_filled(
            egui::pos2(content.left() + 3., y),
            3.,
            color,
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("registered_drop"), (from, to, y))
        });
        None
    }
}

fn draw_name(
    ui: &Ui,
    response: egui::Response,
    label: &str,
    selected: bool,
    joined: bool,
) {
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    let rect = response.rect;
    if ui.is_rect_visible(rect) {
        let style = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.has_focus() {
            ui.painter().rect_filled(rect, 2., style.weak_bg_fill);
        }
        let color = style.fg_stroke.color;
        for x in [7., 10.] {
            for y in [-4., 0., 4.] {
                ui.painter().circle_filled(
                    egui::pos2(rect.left() + x, rect.center().y + y),
                    1.,
                    color,
                );
            }
        }
        let indent = if joined {
            let point = rect.left_center() + egui::vec2(18., 0.);
            let stroke =
                egui::Stroke::new(1.5, ui.visuals().selection.stroke.color);
            ui.painter().vline(point.x, rect.top()..=point.y, stroke);
            ui.painter().hline(point.x..=point.x + 5., point.y, stroke);
            10.
        } else {
            0.
        };
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.into(),
            egui::TextStyle::Body.resolve(ui.style()),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (rect.width() - 22. - indent).max(1.),
        );
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(
            rect.left_center()
                + egui::vec2(18. + indent, -galley.size().y / 2.),
            galley,
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text(format!("{label} · 드래그로 순서 변경"));
}
