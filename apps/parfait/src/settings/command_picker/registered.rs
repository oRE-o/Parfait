//! Selection and edits live only as long as the settings draft.
use super::{Command, action, egui};
use egui::{Key, PointerButton, Rect, Ui};

#[derive(Default)]
pub(in crate::settings) struct Registered {
    selected: Option<Command>,
    focus: bool,
    reveal: bool,
    dragging: Option<Command>,
    previous: Option<(Vec<Command>, Option<Command>)>,
}

enum Edit {
    Move(usize, usize),
    Remove(usize),
}

impl Registered {
    pub(super) fn select(&mut self, command: Command, focus: bool) {
        self.selected = Some(command);
        self.focus = focus;
        self.reveal = true;
    }

    pub(super) fn remember(&mut self, items: &[Command]) {
        self.previous = Some((items.to_vec(), self.selected));
    }

    fn edit(&mut self, items: &mut Vec<Command>, edit: Edit, tools: bool) {
        match edit {
            Edit::Move(from, to) if from != to => {
                self.remember(items);
                let moved = items.remove(from);
                items.insert(to, moved);
                self.select(moved, true);
            }
            Edit::Remove(index) if !tools || items.len() > 1 => {
                self.remember(items);
                items.remove(index);
                self.selected = items.get(index).or(items.last()).copied();
                self.reveal = self.selected.is_some();
                self.focus = self.reveal;
            }
            _ => {}
        }
    }

    fn header(
        &mut self,
        ui: &mut Ui,
        items: &mut Vec<Command>,
        defaults: &[Command],
    ) {
        ui.horizontal(|ui| {
            ui.strong("등록한 명령");
            ui.weak(format!("{} / 16", items.len()));
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let reset = ui
                        .add_enabled(
                            items != defaults,
                            egui::Button::new("기본값"),
                        )
                        .on_hover_text("이 목록만 기본 순서로 복원");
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
                        self.remember(items);
                        *items = defaults.to_vec();
                        self.select(items[0], false);
                    } else if undo.clicked()
                        && let Some((old, selected)) = self.previous.take()
                    {
                        *items = old;
                        self.selected =
                            selected.or_else(|| items.first().copied());
                        self.reveal = self.selected.is_some();
                        self.focus = false;
                    }
                },
            );
        });
        ui.add(egui::Label::new(egui::RichText::new(
            "드래그 또는 Shift + ↑ ↓로 이동 · Delete로 등록 해제"
        ).weak()).truncate()).on_hover_text("↑ ↓로 선택 · Home / End로 처음과 끝 선택 · Shift와 함께 누르면 명령 이동");
    }

    fn keyboard(&mut self, ui: &mut Ui, items: &mut Vec<Command>, tools: bool) {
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
        if let Some((target, shift)) = nav {
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            match target {
                Some(to) if shift => {
                    self.edit(items, Edit::Move(from, to), tools)
                }
                Some(to) => self.select(items[to], true),
                None => self.edit(items, Edit::Remove(from), tools),
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        items: &mut Vec<Command>,
        defaults: &[Command],
        tools: bool,
        row: f32,
        height: f32,
    ) {
        self.header(ui, items, defaults);
        egui::Frame::group(ui.style()).inner_margin(4.).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("registered_commands")
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    self.rows(ui, items, tools, row);
                });
        });
    }
    fn rows(
        &mut self,
        ui: &mut Ui,
        items: &mut Vec<Command>,
        tools: bool,
        row: f32,
    ) {
        self.keyboard(ui, items, tools);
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
                    let row_ui = ui.horizontal(|ui| {
                        self.row(ui, id, index, items, tools, row)
                    });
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
            self.edit(items, edit, tools);
            ui.ctx().request_repaint();
        }
    }
    fn row(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        index: usize,
        items: &[Command],
        tools: bool,
        row: f32,
    ) -> Option<Edit> {
        let command = items[index];
        let count = items.len();
        let mut edit = None;
        ui.spacing_mut().item_spacing.x = 3.;
        let button_width =
            (ui.text_style_height(&egui::TextStyle::Button) + 6.).max(25.);
        let width = (ui.available_width()
            - 3. * (button_width + ui.spacing().item_spacing.x))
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
        draw_name(ui, name, command, selected);
        if action(ui, command, "↑", "위로 이동", index > 0, row) {
            edit = Some(Edit::Move(index, index - 1));
        }
        if action(ui, command, "↓", "아래로 이동", index + 1 < count, row)
        {
            edit = Some(Edit::Move(index, index + 1));
        }
        if action(ui, command, "×", "등록 해제", !tools || count > 1, row)
        {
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
        let color = crate::theme::ACCENT;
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
    command: Command,
    selected: bool,
) {
    let label = crate::menus::menu_label(command);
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
        let mut job = egui::text::LayoutJob::simple_singleline(
            label.into(),
            egui::TextStyle::Body.resolve(ui.style()),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (rect.width() - 22.).max(1.),
        );
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(
            rect.left_center() + egui::vec2(18., -galley.size().y / 2.),
            galley,
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text(format!("{label} · 드래그로 순서 변경"));
}
