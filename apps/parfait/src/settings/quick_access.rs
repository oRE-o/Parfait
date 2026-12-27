//! A dockable view of the quick menu. Its order and preset references belong
//! to the existing editor. Actions wait until the workspace is back on the app.
use super::{Command, Parfait, command_bar::command_icon, egui};
use crate::{
    widgets::{self, Icon},
    workspace::Workspace,
};
use egui::{Rect, Ui, vec2};

impl Parfait {
    pub(crate) fn quick_access_ui(
        &mut self,
        ui: &mut Ui,
        height: f32,
        owner: Option<&Workspace>,
    ) {
        let workspace = owner.unwrap_or(&self.workspace);
        let count = self.options.quick.len();
        let font = egui::TextStyle::Button.resolve(ui.style());
        let row =
            (ui.text_style_height(&egui::TextStyle::Button) + 10.).max(27.);
        let top = ui.cursor().top();
        ui.spacing_mut().item_spacing.y = 3.;
        let mut run = None;
        ui.push_id(("quick_access", self.documents.active_key()), |ui| {
            let edit = Command::EditQuickSettings;
            let disabled = self.command_disabled_reason(edit);
            let settings = ui.add_enabled_ui(disabled.is_none(), |ui| {
                ui.add_sized([ui.available_width(),row],egui::Button::new(
                    ("퀵 메뉴 설정…", egui::Atom::grow(), egui::RichText::new(format!("{count} / 16")).small().weak())
                ).truncate())
            }).inner.on_hover_text("퀵 메뉴와 같은 명령을 사용합니다. 명령과 브러시를 추가하거나 순서를 바꿉니다.");
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new("quick_access_edit"),settings.rect));
            if settings.clicked() { run = Some(edit); }
            if let Some(reason) = disabled {
                settings.on_disabled_hover_text(reason);
            }
            let available = (height - (ui.cursor().top() - top)).max(16.);
            egui::ScrollArea::vertical()
                .id_salt("quick_access_rows")
                .max_height(available).min_scrolled_height(16.)
                .auto_shrink([false,true])
                .show(ui, |ui| {
                    if count == 0 {
                        ui.add(egui::Label::new("퀵 메뉴 설정에서 자주 쓰는 명령과 브러시를 추가하세요.").wrap());
                        return;
                    }
                    let width = ui.available_width();
                    let columns = ((width / (font.size * 12.).max(168.)).floor() as usize).clamp(1,4);
                    let gap = 3.;
                    let cell = ((width - gap * (columns-1) as f32)/columns as f32).max(1.);
                    for commands in self.options.quick.chunks(columns) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &cmd in commands {
                                let selected = if let Some(panel) = cmd.palette() {
                                    workspace.panels.iter().any(|p| p.palette == panel && p.visible)
                                } else {
                                    self.command_selected(cmd)
                                };
                                if self.quick_access_button(ui,cmd,selected,vec2(cell,row)) {
                                    run = Some(cmd);
                                }
                            }
                        });
                    }
                });
        });
        if let Some(command) = run {
            self.enqueue_palette_command(command, ui.ctx());
        }
    }

    fn quick_access_button(
        &self,
        ui: &mut Ui,
        cmd: Command,
        selected: bool,
        size: egui::Vec2,
    ) -> bool {
        let disabled = self.command_disabled_reason(cmd);
        let label = self.keymap.button_label(cmd);
        let shortcut = self.keymap.hint(cmd);
        let response = ui
            .push_id(cmd, |ui| {
                ui.add_enabled_ui(disabled.is_none(), |ui| {
                    let r = ui.add_sized(
                        size,
                        egui::Button::new("").selected(selected),
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            ui.is_enabled(),
                            selected,
                            label,
                        )
                    });
                    if ui.is_rect_visible(r.rect) {
                        paint_button(
                            ui, r.rect, cmd, selected, label, shortcut,
                        );
                    }
                    r
                })
                .inner
            })
            .inner;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("quick_access", cmd)),
                (response.rect, response.enabled(), selected),
            )
        });
        if let Some(reason) = disabled {
            response.on_disabled_hover_text(format!(
                "{}\n{reason}",
                self.keymap.label(cmd)
            ));
            false
        } else {
            response.on_hover_text(self.command_tooltip(cmd).as_ref()).clicked()
        }
    }
}

fn paint_button(
    ui: &Ui,
    rect: Rect,
    cmd: Command,
    selected: bool,
    label: &str,
    shortcut: &str,
) {
    let p = ui.painter_at(rect);
    let v = ui.visuals();
    let color =
        if selected { v.selection.stroke.color } else { v.text_color() };
    let icon = match cmd {
        Command::BrushPreset(_) => Some(Icon::Brush),
        _ => command_icon(cmd),
    };
    let mut left = rect.left() + 8.;
    if let Some(icon) = icon {
        let r = Rect::from_center_size(
            rect.left_center() + vec2(15., 0.),
            vec2(22., 22.),
        );
        widgets::paint_flat_icon(ui, r, icon, selected, 22.);
        left += 21.;
    }
    let mut right = rect.right() - 7.;
    let font = egui::TextStyle::Button.resolve(ui.style());
    if !shortcut.is_empty() {
        let key = p.layout_no_wrap(
            shortcut.to_owned(),
            egui::TextStyle::Small.resolve(ui.style()),
            v.weak_text_color(),
        );
        if right - left - key.size().x > font.size * 6. {
            right -= key.size().x;
            p.galley(
                egui::pos2(right, rect.center().y - key.size().y * 0.5),
                key,
                color,
            );
            right -= 8.;
        }
    }
    let mut job =
        egui::text::LayoutJob::simple_singleline(label.into(), font, color);
    job.wrap =
        egui::text::TextWrapping::truncate_at_width((right - left).max(1.));
    let text = p.layout_job(job);
    p.galley(
        egui::pos2(left, rect.center().y - text.size().y * 0.5),
        text,
        color,
    );
    if selected {
        p.vline(
            rect.left() + 2.,
            rect.shrink(4.).y_range(),
            egui::Stroke::new(2., color),
        );
    }
}

#[cfg(test)]
mod tests;
