//! Compact command registration shared by the command bar, quick menu and cycle.
use super::{Command, Options, SettingsDialog, egui};
mod registered;
pub(super) use registered::Registered;

use crate::shortcuts::Keymap;

struct List<'a> {
    items: &'a mut Vec<Command>,
    defaults: &'static [Command],
    dividers: Option<&'a mut Vec<Command>>,
    tools: bool,
}

mod available;
pub(super) use available::{Available, search_id};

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

pub(super) fn command_list(
    ui: &mut egui::Ui,
    dialog: &mut SettingsDialog,
    map: &Keymap,
) {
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
    let mut list = List {
        items,
        defaults,
        tools,
        dividers: matches!(
            dialog.command,
            Command::EditCommandBarSettings | Command::EditPreferences
        )
        .then_some(&mut dialog.candidate.toolbar_dividers),
    };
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
        registered.show(ui, &mut list, row_height, height * 0.48);
        ui.add_space(4.);
        let search =
            dialog.available.search(ui, filter, dialog.command, row_height);
        let add = dialog.available.results(
            ui,
            map,
            list.items,
            tools,
            search,
            row_height,
            height * 0.52,
        );
        if let Some(command) = add {
            registered.remember(&list);
            list.items.push(command);
            registered.select(command, false);
            ui.ctx().request_repaint();
        }
    });
}

#[cfg(test)]
mod tests;
