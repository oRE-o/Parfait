//! Compact command registration shared by the command bar, quick menu and cycle.
use super::{Command, Options, SettingsDialog, egui};
mod registered;
pub(super) use registered::Registered;

use crate::shortcuts::Keymap;

struct List<'a> {
    map: &'a Keymap,
    items: &'a mut Vec<Command>,
    defaults: &'static [Command],
    groups: Option<&'a mut Vec<Vec<Command>>>,
    dividers: Option<&'a mut Vec<Command>>,
    tools: bool,
}

mod available;
pub(super) use available::{Available, search_id};

fn action(
    ui: &mut egui::Ui,
    command: Command,
    map: &Keymap,
    icon: crate::widgets::Icon,
    label: &str,
    enabled: bool,
    height: f32,
) -> bool {
    let hint = format!("{} {label}", map.button_label(command));
    let response = ui
        .add_enabled(
            enabled,
            egui::Button::new(egui::RichText::new(icon.glyph()).font(
                egui::FontId::new(12., egui::FontFamily::Name("icons".into())),
            ))
            .min_size(egui::vec2(height, height)),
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

fn command_items<'a>(
    command: Command,
    candidate: &'a mut Options,
    map: &'a Keymap,
) -> List<'a> {
    let (items, defaults) = match command {
        Command::EditQuickSettings => (&mut candidate.quick, Options::QUICK),
        Command::EditToolCycleSettings => {
            (&mut candidate.cycle, Options::CYCLE)
        }
        _ => (&mut candidate.toolbar, Options::TOOLBAR),
    };
    let tools = command == Command::EditToolCycleSettings;
    let toolbar = matches!(
        command,
        Command::EditCommandBarSettings | Command::EditPreferences
    );
    List {
        map,
        items,
        defaults,
        tools,
        groups: toolbar.then_some(&mut candidate.toolbar_groups),
        dividers: toolbar.then_some(&mut candidate.toolbar_dividers),
    }
}

impl SettingsDialog {
    pub(super) fn preselect_brush(&mut self, command: Command, map: &Keymap) {
        let list = command_items(self.command, &mut self.candidate, map);
        if list.items.contains(&command) {
            self.registered.select(command, true);
        } else if list.items.len() < 16 {
            self.registered.remember(&list);
            list.items.push(command);
            self.registered.select(command, false);
        }
        // Keep the brush easy to find even if a full list needs a free slot.
        self.filter = map.label(command).to_owned();
    }
}

pub(super) fn command_list(
    ui: &mut egui::Ui,
    dialog: &mut SettingsDialog,
    map: &Keymap,
    height: f32,
) {
    let height = if matches!(
        dialog.command,
        Command::EditCommandBarSettings | Command::EditPreferences
    ) {
        let start = ui.cursor().top();
        let toggle = ui
            .checkbox(&mut dialog.candidate.show_command_bar, "커맨드 바 표시")
            .on_hover_text(concat!(
                "숨겨도 등록한 명령과 순서는 유지됩니다. ",
                "창 메뉴에서 다시 켤 수 있습니다."
            ));
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("command_bar_visible"), toggle.rect)
        });
        let _ = toggle;
        height - (ui.cursor().top() - start)
    } else {
        height
    };
    let mut list = command_items(dialog.command, &mut dialog.candidate, map);
    let tools = list.tools;
    let filter = &mut dialog.filter;
    let registered = &mut dialog.registered;
    let trigger = match dialog.command {
        Command::EditQuickSettings => Some(("열기", Command::ShowQuickMenu)),
        Command::EditToolCycleSettings => Some(("순환", Command::CycleTools)),
        _ => None,
    };
    let area = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.;
        let row = (ui
            .text_style_height(&egui::TextStyle::Body)
            .max(ui.text_style_height(&egui::TextStyle::Button))
            + 6.)
            .max(25.);
        // The list editor is embedded in two different scrolling windows.
        // Keep its viewport independent of the parent's scroll position.
        let compact =
            height < row * 10. + 48. || ui.available_width() < row * 12.;
        let labels = if compact { 3. } else { 4. }
            + if trigger.is_some() { 1. } else { 0. };
        let space = (height - labels * row - 44.).clamp(2. * row + 4., 520.);
        let registered_height = (space * 0.5).floor();
        registered.show(ui, &mut list, row, registered_height, compact);
        ui.add_space(4.);
        let search = dialog.available.search(ui, filter, dialog.command, row);
        let result = dialog.available.results(
            ui,
            map,
            list.items,
            tools,
            search,
            row,
            space - registered_height,
        );
        if let Some(command) = result {
            let exists = list.items.contains(&command);
            if !exists {
                registered.remember(&list);
                list.items.push(command);
            }
            registered.select(command, exists);
            ui.ctx().request_repaint();
        }
        if let Some((label, command)) = trigger {
            let hint = map.hint(command);
            let keys = if hint.is_empty() { "미지정" } else { hint };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("{label} 단축키 · {keys}"))
                        .weak(),
                )
                .truncate(),
            )
            .on_hover_text(map.tooltip(command));
        }
    });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(
            egui::Id::new("command_picker_view"),
            (area.response.rect, ui.clip_rect()),
        )
    });
    let _ = area;
}

#[cfg(test)]
mod tests;
