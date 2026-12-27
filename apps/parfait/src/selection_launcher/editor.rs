//! The editor holds only a local draft. Closing the window discards the draft,
//! including a pending reset of the canvas position.
use super::{COUNT, ITEMS, Options, item_icon};
use crate::{
    app::Parfait,
    settings::CommandRow,
    shortcuts::Keymap,
    widgets::{self, Icon, dialog_keys},
};
use eframe::egui::{self, Context, Ui, Vec2};

pub(super) struct Editor {
    draft: Options,
    reset_position: bool,
    reveal: Option<u8>,
    keys: dialog_keys::DialogKeys,
}

impl Editor {
    fn preview(&self, ui: &mut Ui, keys: &Keymap) {
        let v = ui.visuals();
        egui::Frame::NONE
            .fill(v.extreme_bg_color)
            .corner_radius(v.menu_corner_radius)
            .inner_margin(5)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.);
                    for command in self.draft.commands() {
                        let (rect, r) = ui.allocate_exact_size(
                            Vec2::splat(21.),
                            egui::Sense::hover(),
                        );
                        widgets::paint_flat_icon(
                            ui,
                            rect,
                            item_icon(command),
                            false,
                            21.,
                        );
                        r.on_hover_text(keys.tooltip(command));
                    }
                    if self.draft.commands().next().is_none() {
                        ui.weak("표시할 명령을 아래에서 선택하세요.");
                    }
                });
            });
    }

    fn rows(&mut self, ui: &mut Ui, keys: &Keymap) {
        let mut swap = None;
        ui.spacing_mut().item_spacing = Vec2::splat(2.);
        let height =
            (egui::TextStyle::Button.resolve(ui.style()).size + 10.).max(24.);
        for (slot, index) in self.draft.order.into_iter().enumerate() {
            let cmd = ITEMS[index as usize];
            let label = keys.label(cmd);
            let enabled = &mut self.draft.enabled[index as usize];
            ui.push_id(cmd, |ui| {
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 52.).max(100.);
                    let (rect, r) = ui.allocate_exact_size(
                        egui::vec2(width, height),
                        egui::Sense::click(),
                    );
                    if r.clicked() {
                        *enabled = !*enabled;
                    }
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Checkbox,
                            ui.is_enabled(),
                            *enabled,
                            label,
                        )
                    });
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("launcher_choice", cmd)),
                            rect,
                        )
                    });
                    if ui.is_rect_visible(rect) {
                        let v = ui.visuals();
                        let style =
                            ui.style().interact_selectable(&r, *enabled);
                        let fill = if *enabled {
                            v.selection.bg_fill
                        } else if r.hovered() {
                            style.weak_bg_fill
                        } else {
                            v.extreme_bg_color
                        };
                        ui.painter().rect_filled(
                            rect,
                            style.corner_radius,
                            fill,
                        );
                        if r.has_focus() || r.hovered() {
                            ui.painter().rect_stroke(
                                rect,
                                style.corner_radius,
                                v.selection.stroke,
                                egui::StrokeKind::Inside,
                            );
                        }
                        let mut content = rect;
                        content.min.x += 23.;
                        if *enabled {
                            let cell = egui::Rect::from_center_size(
                                egui::pos2(rect.left() + 12., rect.center().y),
                                Vec2::splat(20.),
                            );
                            widgets::paint_flat_icon(
                                ui,
                                cell,
                                Icon::Check,
                                true,
                                18.,
                            );
                        }
                        CommandRow::new(keys, cmd, *enabled).paint(ui, content);
                    }
                    r.on_hover_text(keys.tooltip(cmd));
                    for (target, icon, direction) in [
                        (slot.checked_sub(1), Icon::Up, "위로 · Move up"),
                        (
                            (slot + 1 < COUNT).then_some(slot + 1),
                            Icon::Down,
                            "아래로 · Move down",
                        ),
                    ] {
                        let response = ui
                            .add_enabled_ui(target.is_some(), |ui| {
                                widgets::flat_icon(
                                    ui,
                                    icon,
                                    false,
                                    &format!("{label} {direction}"),
                                    24.,
                                )
                            })
                            .inner;
                        if self.reveal == Some(index) {
                            response.scroll_to_me(None);
                        }
                        if response.clicked()
                            && let Some(next) = target
                        {
                            swap = Some((slot, next, index));
                        }
                    }
                });
            });
        }
        self.reveal = None;
        if let Some((from, to, index)) = swap {
            self.draft.order.swap(from, to);
            self.reveal = Some(index);
            ui.ctx().request_repaint();
        }
    }
}

impl Parfait {
    pub(crate) fn selection_launcher_settings_ui(&mut self, ctx: &Context) {
        if !self.selection_launcher.settings_open {
            return;
        }
        let mut editor =
            self.selection_launcher.editor.take().unwrap_or_else(|| Editor {
                draft: self.display.selection_launcher,
                reset_position: false,
                reveal: None,
                keys: Default::default(),
            });
        let mut open = true;
        let mut cancel = ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        });
        let mut apply = editor.keys.apply_shortcut(ctx);
        let screen = ctx.content_rect();
        let width = (screen.width() - 52.).clamp(260., 446.);
        let height = (screen.height() - 206.).clamp(90., 418.);
        egui::Window::new("선택 범위 런처 설정")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(
                screen.center() - egui::vec2(width + 16., height + 166.) * 0.5,
            )
            .constrain_to(screen.shrink(6.))
            .default_width(width)
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut editor.draft.visible,
                        "선택 범위 런처 표시",
                    );
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.weak(format!(
                                "{} / {COUNT}",
                                editor.draft.commands().count()
                            ));
                        },
                    );
                });
                editor.preview(ui, &self.keymap);
                ui.label("표시할 명령을 선택하고 화살표로 순서를 바꾸세요.");
                egui::ScrollArea::vertical()
                    .id_salt("selection_launcher_commands")
                    .max_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| editor.rows(ui, &self.keymap));
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if widgets::action_button(ui, "기본 구성", 76.).clicked()
                    {
                        editor.draft = Default::default();
                    }
                    ui.checkbox(&mut editor.reset_position, "위치 초기화");
                });
                widgets::action_row(ui, |ui| {
                    apply |= widgets::primary_button(ui, "확인", 84.)
                        .on_hover_text(dialog_keys::APPLY)
                        .clicked();
                    cancel |= widgets::action_button(ui, "취소", 84.)
                        .on_hover_text("Esc")
                        .clicked();
                });
            });
        if !open || cancel {
            self.selection_launcher.settings_open = false;
        } else if apply {
            self.display.selection_launcher = editor.draft;
            if editor.reset_position {
                self.reset_selection_launcher_position();
            }
            self.selection_launcher.settings_open = false;
        } else {
            self.selection_launcher.editor = Some(editor);
        }
    }
}
