//! Application-owned window chrome; native viewport commands keep OS window behavior.
use crate::{
    app::Parfait,
    shortcuts::Command,
    widgets::{self, Icon},
    workspace::Location,
};
use eframe::egui::{self, Pos2, Rect, ResizeDirection, Vec2, ViewportCommand};

#[cfg(any(target_os = "macos", test))]
mod mac_resize;
pub(crate) mod mark;

#[cfg(test)]
mod tests;

const PENDING_PALETTE_FOCUS: &str = "parfait_pending_palette_focus";
pub(crate) const MAIN_MIN_SIZE: Vec2 = egui::vec2(960., 640.);

impl Parfait {
    pub(crate) fn native_palettes_visible(&self) -> bool {
        !self.hide_panels
            && self.screen_picker.as_ref().is_none_or(|picker| !picker.hidden)
    }

    pub(crate) fn execute_window_command(
        &self,
        command: Command,
        ctx: &egui::Context,
    ) {
        let root = egui::ViewportId::ROOT;
        match command {
            Command::MinimizeWindow => {
                ctx.send_viewport_cmd_to(
                    root,
                    ViewportCommand::Minimized(true),
                );
            }
            Command::ToggleMaximizeWindow => {
                let maximized = ctx
                    .input(|input| {
                        input
                            .raw
                            .viewports
                            .get(&root)
                            .and_then(|info| info.maximized)
                    })
                    .unwrap_or(false);
                ctx.send_viewport_cmd_to(
                    root,
                    ViewportCommand::Maximized(!maximized),
                );
            }
            Command::BringAllWindowsForward => {
                ctx.send_viewport_cmd_to(
                    root,
                    ViewportCommand::Minimized(false),
                );
                ctx.send_viewport_cmd_to(root, ViewportCommand::Focus);
                // Immediate children apply their output before the parent's.
                // Raise them on the following frame, after root focus lands.
                let frame = ctx.cumulative_frame_nr_for(root);
                ctx.data_mut(|data| {
                    data.insert_temp(
                        egui::Id::new(PENDING_PALETTE_FOCUS),
                        frame,
                    )
                });
                ctx.request_repaint_of(root);
            }
            _ => {}
        }
    }

    pub(crate) fn process_pending_window_focus(&self, ctx: &egui::Context) {
        let id = egui::Id::new(PENDING_PALETTE_FOCUS);
        let frame = ctx.cumulative_frame_nr_for(egui::ViewportId::ROOT);
        let pending = ctx.data(|data| data.get_temp::<u64>(id));
        if !pending.is_some_and(|requested| requested < frame) {
            return;
        }
        ctx.data_mut(|data| data.remove::<u64>(id));
        if self.documents.is_empty()
            || !self.native_palettes_visible()
            || self
                .command_disabled_reason(Command::BringAllWindowsForward)
                .is_some()
            || ctx.input(|input| input.pointer.any_down())
        {
            return;
        }
        for placement in &self.workspace.panels {
            if placement.visible && placement.location == Location::Window {
                let viewport = placement.palette.viewport_id();
                if ctx
                    .input(|input| input.raw.viewports.contains_key(&viewport))
                {
                    ctx.send_viewport_cmd_to(
                        viewport,
                        ViewportCommand::Minimized(false),
                    );
                    ctx.send_viewport_cmd_to(viewport, ViewportCommand::Focus);
                }
            }
        }
    }

    pub(crate) fn window_drag(&self, ui: &mut egui::Ui, width: f32) {
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(width.max(1.), 24.),
            egui::Sense::click_and_drag(),
        );
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(egui::Id::new("window_drag"), rect)
        });
        if rect.width() > 84. && !self.documents.is_empty() {
            let title = format!(
                "{}{}",
                self.documents
                    .active_session
                    .title()
                    .replace(['\r', '\n'], " "),
                if self.project_is_modified() { " *" } else { "" }
            );
            let ink = crate::theme::tone(ui, 205, ui.visuals().text_color());
            let galley = crate::ui_text::fit_name(
                ui,
                &title,
                rect.width() - 16.,
                egui::FontId::proportional(crate::theme::title_size(ui, 13.)),
                ink,
            );
            let truncated = galley.text() != title;
            let text_rect =
                Rect::from_center_size(rect.center(), galley.size());
            let painter = ui.painter_at(rect);
            painter.galley(text_rect.min, galley, ink);
            // Keep the draggable area visible even with a short title.
            for (left, right) in [
                (rect.left() + 8., text_rect.left() - 14.),
                (text_rect.right() + 14., rect.right() - 8.),
            ] {
                if right - left > 24. {
                    let rule = if left < text_rect.left() {
                        left.max(right - 56.)..=right
                    } else {
                        left..=right.min(left + 56.)
                    };
                    painter.hline(
                        rule,
                        rect.center().y,
                        ui.visuals().widgets.noninteractive.bg_stroke,
                    );
                }
            }
            if truncated {
                response.clone().on_hover_text(title);
            }
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.shrink(1.),
                4.,
                ui.visuals().selection.stroke,
                egui::StrokeKind::Inside,
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                "창 이동 · 두 번 클릭하여 최대화 / 복원",
            )
        });
        if response.double_clicked() {
            self.execute_window_command(
                Command::ToggleMaximizeWindow,
                ui.ctx(),
            );
        } else if response.is_pointer_button_down_on()
            && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
        {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }
    pub(crate) fn window_controls(&mut self, ui: &mut egui::Ui) {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        if widgets::icon(ui, Icon::Close, false, "Parfait 닫기").clicked() {
            self.request_close(ui.ctx());
        }
        if widgets::icon(
            ui,
            if maximized { Icon::Restore } else { Icon::Maximize },
            false,
            self.keymap.tooltip(Command::ToggleMaximizeWindow),
        )
        .clicked()
        {
            self.execute_window_command(
                Command::ToggleMaximizeWindow,
                ui.ctx(),
            );
        }
        if widgets::icon(
            ui,
            Icon::Minus,
            false,
            self.keymap.tooltip(Command::MinimizeWindow),
        )
        .clicked()
        {
            self.execute_window_command(Command::MinimizeWindow, ui.ctx());
        }
    }
}
pub fn resize_edges(ui: &mut egui::Ui) {
    resize_edges_with_limits(ui, MAIN_MIN_SIZE, Vec2::INFINITY);
}

pub(crate) fn resize_edges_with_limits(
    ui: &mut egui::Ui,
    minimum: Vec2,
    maximum: Vec2,
) {
    if ui.ctx().input(|i| {
        i.viewport().maximized.unwrap_or(false)
            || i.viewport().fullscreen.unwrap_or(false)
    }) {
        #[cfg(target_os = "macos")]
        mac_resize::cancel(ui.ctx());
        return;
    }
    let r = ui.ctx().content_rect();
    let t = 4.;
    let c = 10.;
    let edges = [
        (
            Rect::from_min_max(r.min, Pos2::new(r.left() + c, r.top() + c)),
            ResizeDirection::NorthWest,
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.right() - c, r.top()),
                Pos2::new(r.right(), r.top() + c),
            ),
            ResizeDirection::NorthEast,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.left(), r.bottom() - c),
                Pos2::new(r.left() + c, r.bottom()),
            ),
            ResizeDirection::SouthWest,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(Pos2::new(r.right() - c, r.bottom() - c), r.max),
            ResizeDirection::SouthEast,
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.left() + c, r.top()),
                Pos2::new(r.right() - c, r.top() + t),
            ),
            ResizeDirection::North,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.left() + c, r.bottom() - t),
                Pos2::new(r.right() - c, r.bottom()),
            ),
            ResizeDirection::South,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.left(), r.top() + c),
                Pos2::new(r.left() + t, r.bottom() - c),
            ),
            ResizeDirection::West,
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                Pos2::new(r.right() - t, r.top() + c),
                Pos2::new(r.right(), r.bottom() - c),
            ),
            ResizeDirection::East,
            egui::CursorIcon::ResizeHorizontal,
        ),
    ];
    for (i, &(rect, dir, cursor)) in edges.iter().enumerate() {
        let response = ui
            .interact(
                rect,
                egui::Id::new(("window_edge", i)),
                egui::Sense::drag(),
            )
            .on_hover_cursor(cursor);
        if !cfg!(target_os = "macos") && response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(dir));
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(rect) = mac_resize::track(ui, &edges, minimum, maximum) {
        ui.ctx().send_viewport_cmd(ViewportCommand::OuterPosition(rect.min));
        ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(rect.size()));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (minimum, maximum);
}
