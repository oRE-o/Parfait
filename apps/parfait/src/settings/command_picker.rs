//! Compact command registration shared by the command bar, quick menu and cycle.
use super::{Command, Options, SettingsDialog, egui};
mod registered;
pub(super) use registered::Registered;

use crate::ui_text::search_text;

fn action(
    ui: &mut egui::Ui,
    command: Command,
    text: &str,
    label: &str,
    enabled: bool,
    height: f32,
) -> bool {
    let hint = format!("{} {label}", crate::menus::menu_label(command));
    let response = ui
        .add_enabled(
            enabled,
            egui::Button::new(text).min_size(egui::vec2(25., height)),
        )
        .on_hover_text(&hint)
        .on_disabled_hover_text(match label {
            "위로 이동" => "목록의 첫 명령입니다.",
            "아래로 이동" => "목록의 마지막 명령입니다.",
            _ => "도구 순환에는 도구가 하나 이상 필요합니다.",
        });
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            response.enabled(),
            &hint,
        )
    });
    #[cfg(test)]
    ui.data_mut(|data| {
        data.insert_temp(
            egui::Id::new(("command_picker_action", command, label)),
            (response.rect, response.enabled(), ui.clip_rect()),
        )
    });
    response.clicked()
}

pub(super) fn command_list(ui: &mut egui::Ui, dialog: &mut SettingsDialog) {
    let (items, defaults) = match dialog.command {
        Command::EditQuickSettings => {
            (&mut dialog.candidate.quick, Options::QUICK)
        }
        Command::EditToolCycleSettings => {
            (&mut dialog.candidate.cycle, Options::CYCLE)
        }
        _ => (&mut dialog.candidate.toolbar, Options::TOOLBAR),
    };
    let tools = dialog.command == Command::EditToolCycleSettings;
    let filter = &mut dialog.filter;
    let registered = &mut dialog.registered;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.;
        let row_height =
            (ui.text_style_height(&egui::TextStyle::Body) + 4.).max(25.);
        // The outer settings viewport still owns its fixed Apply/Cancel row.
        // Reserve headers/search/margins here, then scroll each list independently.
        let height =
            (ui.ctx().content_rect().bottom() - ui.cursor().top() - 170.)
                .clamp(144., 360.);
        registered.show(ui, items, defaults, tools, row_height, height * 0.48);
        ui.add_space(4.);
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(filter)
                    .id_salt("command_picker_search")
                    .char_limit(128)
                    .desired_width(
                        (ui.available_width()
                            - 25.
                            - ui.spacing().item_spacing.x)
                            .max(1.),
                    )
                    .hint_text(if tools {
                        "도구 검색 · 예: 손 도구, Eyedropper"
                    } else {
                        "명령 검색 · 예: 곡선, Image Size"
                    }),
            );
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("command_picker_search"),
                    response.rect,
                )
            });
            let clear = ui
                .add_enabled(
                    !filter.is_empty(),
                    egui::Button::new("×")
                        .min_size(egui::vec2(25., row_height)),
                )
                .on_hover_text("명령 검색 지우기");
            clear.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    clear.enabled(),
                    "명령 검색 지우기",
                )
            });
            if clear.clicked() {
                filter.clear();
                response.request_focus();
            }
        });
        let query = search_text(filter);
        let candidates: Vec<_> = Command::ALL
            .iter()
            .copied()
            .filter(|command| {
                (!tools || command.is_tool())
                    && !items.contains(command)
                    && command.matches_search(&query)
            })
            .collect();
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(
                egui::Id::new("command_picker_candidates"),
                candidates.clone(),
            )
        });
        ui.horizontal(|ui| {
            ui.strong("추가할 명령");
            ui.weak(format!("{}개", candidates.len()));
            if items.len() >= 16 {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "최대 16개까지 등록할 수 있습니다.",
                        )
                        .weak(),
                    )
                    .truncate(),
                )
                .on_hover_text(
                    "등록한 명령을 지우면 다른 명령을 추가할 수 있습니다.",
                );
            }
        });
        egui::Frame::group(ui.style()).inner_margin(4.).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("available_commands")
                .max_height(height * 0.52)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if candidates.is_empty() {
                        ui.weak("일치하는 미등록 명령이 없습니다.");
                    }
                    for command in candidates {
                        ui.push_id(command, |ui| {
                            let label = crate::menus::menu_label(command);
                            let enabled = items.len() < 16;
                            let response = ui
                                .add_enabled(
                                    enabled,
                                    egui::Button::new(format!("＋ {label}"))
                                        .truncate()
                                        .min_size(egui::vec2(
                                            ui.available_width(),
                                            row_height,
                                        )),
                                )
                                .on_hover_text(format!("{label} 추가"));
                            #[cfg(test)]
                            ui.data_mut(|data| {
                                data.insert_temp(
                                    egui::Id::new((
                                        "command_picker_add",
                                        command,
                                    )),
                                    (
                                        response.rect,
                                        response.enabled(),
                                        ui.clip_rect(),
                                    ),
                                )
                            });
                            if response.clicked() {
                                registered.remember(items);
                                items.push(command);
                                registered.select(command, false);
                                ui.ctx().request_repaint();
                            }
                        });
                    }
                });
        });
    });
}

#[cfg(test)]
mod tests;
