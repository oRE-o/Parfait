//! F1 edits the quick list without dispatching the selected command.
use super::*;
use crate::shortcuts::Keymap;

pub(super) fn row(
    ui: &mut egui::Ui,
    command: Command,
    map: &Keymap,
    selected: bool,
    height: f32,
    quick: &[Command],
) -> (egui::Response, bool) {
    if matches!(command, Command::BrushPreset(_)) {
        return (
            command_row(
                ui,
                map.label(command),
                map.hint(command),
                selected,
                height,
                ui.available_width(),
            ),
            false,
        );
    }
    let registered = quick.contains(&command);
    let available = registered || command != Command::ShowQuickMenu;
    let side = height.max(26.);
    let width = ui.available_width() - side - ui.spacing().item_spacing.x;
    ui.horizontal(|ui| {
        let name = ui
            .allocate_ui_with_layout(
                egui::vec2(width, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    command_row(
                        ui,
                        map.label(command),
                        map.hint(command),
                        selected,
                        height,
                        width,
                    )
                },
            )
            .inner;
        let hint = if registered {
            "퀵 메뉴에서 해제"
        } else {
            "퀵 메뉴에 추가"
        };
        let icon = if registered { "✓" } else { "＋" };
        let action = ui
            .add_enabled(
                available,
                egui::Button::new(icon)
                    .selected(registered)
                    .min_size(egui::vec2(side, side)),
            )
            .on_hover_text(format!("{hint} · Shift+Enter"))
            .on_disabled_hover_text(
                "퀵 메뉴 열기는 퀵 메뉴에 추가할 수 없습니다.",
            );
        action.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                action.enabled(),
                format!("{} · {hint}", menu_label(command)),
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("guide_quick", command)),
                (name.rect, action.rect, action.enabled(), ui.clip_rect()),
            )
        });
        let requested =
            available && (action.clicked() || name.secondary_clicked());
        (name, requested)
    })
    .inner
}

impl Parfait {
    pub(super) fn quick_registration(
        &mut self,
        ctx: &egui::Context,
        command: Command,
    ) {
        let position =
            self.options.quick.iter().position(|&item| item == command);
        let block = if self.preferences_read_failed {
            Some("기존 설정 파일을 읽을 수 없어 변경할 수 없습니다.")
        } else if position.is_none() && command == Command::ShowQuickMenu {
            Some("퀵 메뉴 열기는 퀵 메뉴에 추가할 수 없습니다.")
        } else if position.is_none() && self.options.quick.len() >= 16 {
            Some("16개가 모두 등록됐습니다. 먼저 다른 명령을 해제하세요.")
        } else {
            None
        };
        let mut enter = false;
        let mut confirm = false;
        let mut cancel = false;
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = event
                {
                    match key {
                        Key::Escape => cancel = true,
                        Key::Enter => enter |= !repeat && modifiers.is_none(),
                        _ => return true,
                    }
                    return false;
                }
                true
            })
        });
        let dialog = egui::Modal::new(egui::Id::new("guide_quick_confirm"))
            .show(ctx, |ui| {
                ui.set_width(
                    (ctx.content_rect().width() - 58.).clamp(180., 390.),
                );
                ui.heading(format!(
                    "퀵 메뉴   {}/16",
                    self.options.quick.len()
                ));
                ui.separator();
                ui.strong(menu_label(command));
                if let Some(reason) = block {
                    ui.label(reason);
                } else if let Some(index) = position {
                    ui.label(format!(
                        "{}번째 명령을 퀵 메뉴에서 해제할까요?",
                        index + 1
                    ));
                } else {
                    ui.label("퀵 메뉴 마지막에 추가할까요?");
                }
                ui.separator();
                widgets::action_row(ui, |ui| {
                    let dismiss = widgets::action_button(
                        ui,
                        if block.is_some() { "닫기" } else { "취소" },
                        82.,
                    )
                    .on_hover_text("Esc");
                    cancel |= dismiss.clicked()
                        || (enter && (dismiss.has_focus() || block.is_some()));
                    confirm |= enter && !cancel;
                    if block.is_none() {
                        confirm |= widgets::action_button(
                            ui,
                            if position.is_some() {
                                "해제"
                            } else {
                                "추가"
                            },
                            92.,
                        )
                        .on_hover_text("Enter")
                        .clicked();
                    }
                });
            });
        if cancel || dialog.should_close() {
            self.guide_search.pending = None;
        } else if confirm && block.is_none() {
            let previous = self.options.quick.clone();
            if let Some(index) = position {
                self.options.quick.remove(index);
            } else {
                self.options.quick.push(command);
            }
            self.persist_preferences(true);
            if self
                .preferences_saved
                .as_ref()
                .is_some_and(|saved| saved.matches(self))
            {
                self.guide_search.pending = None;
            } else {
                self.options.quick = previous;
                self.error.get_or_insert_with(|| {
                    "퀵 메뉴를 저장하지 못했습니다. 다시 시도해 주세요.".into()
                });
            }
        }
        if self.guide_search.pending.is_none() {
            self.guide_search.resume = true;
            ctx.request_repaint();
        }
    }
}
