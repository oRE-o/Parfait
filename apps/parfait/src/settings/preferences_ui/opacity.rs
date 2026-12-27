use super::super::{Command, SettingsState};
use crate::{
    widgets,
    workspace::{Location, Placement, Workspace},
};
use eframe::egui;

impl SettingsState {
    // Preview the draft without touching the workspace the autosaver sees.
    pub(crate) fn preview_opacity(&self, panel: &Placement) -> f32 {
        self.dialog
            .as_ref()
            .filter(|d| d.command == Command::EditPreferences)
            .map_or(panel.inactive_opacity, |d| d.workspace.opacity_for(panel))
    }
}

pub(super) fn controls(
    ui: &mut egui::Ui,
    draft: &mut Workspace,
    applied: &Workspace,
) {
    let h = ui.text_style_height(&egui::TextStyle::Button);
    let icon = h.clamp(22., 30.);
    ui.horizontal_wrapped(|ui| {
        ui.label("마우스 밖 불투명도 · 올리면 100%로 복원");
        let modified = draft
            .panels
            .iter()
            .any(|p| p.inactive_opacity != applied.opacity_for(p));
        if ui
            .add_enabled(modified, egui::Button::new("불투명도 되돌리기"))
            .on_hover_text("불투명도만 설정 창을 열기 전 값으로 되돌립니다.")
            .clicked()
        {
            draft.copy_opacities_from(applied);
        }
        let any_dimmed = draft.panels.iter().any(|p| p.inactive_opacity != 1.);
        if ui
            .add_enabled(any_dimmed, egui::Button::new("모두 100%"))
            .on_hover_text("모든 팔레트의 불투명도를 기본값으로 되돌립니다.")
            .clicked()
        {
            for panel in &mut draft.panels {
                panel.inactive_opacity = 1.;
            }
        }
    });
    ui.separator();
    ui.spacing_mut().item_spacing.y = 1.;
    let mut copy = None;
    // Keep reading and tab order stable when panels are rearranged.
    let gap = 12.;
    let width = ui.available_width();
    let compact = h <= 16. && width >= 600.;
    let cell = if compact { (width - gap) * 0.5 } else { width };
    for pair in
        crate::workspace::Palette::ALL.chunks(if compact { 2 } else { 1 })
    {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &palette in pair {
                if let Some(panel) =
                    draft.panels.iter_mut().find(|p| p.palette == palette)
                {
                    ui.vertical(|ui| {
                        ui.set_width(cell);
                        row(ui, panel, icon, h, compact, &mut copy);
                    });
                }
            }
        });
    }
    if let Some(opacity) = copy {
        for panel in &mut draft.panels {
            panel.inactive_opacity = opacity;
        }
    }
}

fn row(
    ui: &mut egui::Ui,
    panel: &mut Placement,
    icon: f32,
    h: f32,
    compact: bool,
    copy: &mut Option<f32>,
) {
    ui.push_id(panel.palette, |ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let title = panel.palette.title();
        let state = match (panel.visible, panel.location) {
            (false, _) => "숨김",
            (_, Location::Window) => "독립 창",
            (_, Location::Floating) => "앱 안",
            _ => "도킹",
        };
        let label_width = if compact { 76. } else { (h * 5.1).max(94.) };
        let state_width = if compact { 39. } else { (h * 3.3).max(54.) };
        let room = ui.available_width() - (h * 2.9).max(58.) - 2. * icon - 34.;
        let stacked = room < label_width + state_width + 42.;
        let labels = |ui: &mut egui::Ui| {
            ui.add_sized(
                [label_width, icon],
                egui::Label::new(title).truncate(),
            )
            .on_hover_text(title);
            ui.add_sized(
                [state_width, icon],
                egui::Label::new(egui::RichText::new(state).weak()).truncate(),
            )
            .on_hover_text("도킹 또는 숨김 상태에서는 분리한 뒤 적용됩니다.");
        };
        if stacked {
            ui.horizontal(labels);
        }
        ui.horizontal(|ui| {
            let track = if stacked {
                room
            } else {
                labels(ui);
                room - label_width - state_width
            }
            .clamp(42., 200.);
            panel.opacity_controls(ui, track);
            if widgets::flat_icon(
                ui,
                widgets::Icon::Copy,
                false,
                &format!("{title} 불투명도를 모든 팔레트에 적용"),
                icon,
            )
            .clicked()
            {
                *copy = Some(panel.inactive_opacity);
            }
            ui.add_enabled_ui(panel.inactive_opacity != 1., |ui| {
                if widgets::flat_icon(
                    ui,
                    widgets::Icon::Undo,
                    false,
                    &format!("{title} 불투명도를 100%로 복원"),
                    icon,
                )
                .clicked()
                {
                    panel.inactive_opacity = 1.;
                }
            });
        });
    });
}
