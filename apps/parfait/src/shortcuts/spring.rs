//! Tool shift follows the viewport that received the shortcut.
use super::{Command, Key, Parfait, egui};
use crate::{
    brush_details::PropertyLayout,
    brushes::BrushGroup,
    preferences::Preferences,
    tools::{NativeOptions, ToolCategory, ToolSettings},
};
use parfait_core::Brush;
use std::time::Duration;

// All native viewports use the same eframe clock. A delayed root frame
// should never turn a quick palette tap into a sustained press.
#[derive(Clone, Copy)]
pub(super) struct ToolPress {
    pub(super) viewport: egui::ViewportId,
    key: Key,
    time: f64,
}

impl ToolPress {
    pub(super) fn new(ctx: &egui::Context, key: Key) -> Self {
        Self { viewport: ctx.viewport_id(), key, time: ctx.input(|i| i.time) }
    }

    fn state(self, ctx: &egui::Context) -> (f64, bool, bool) {
        ctx.input_for(self.viewport, |i| {
            (
                i.time,
                i.key_down(self.key),
                !i.focused
                    || i.key_pressed(Key::Escape)
                    || i.events.iter().any(|e| {
                        matches!(e, egui::Event::WindowFocused(false))
                    }),
            )
        })
    }
}

// Save only tool selection and live settings. A temporary eyedropper may
// change ink slots, and the temporary brush may edit the drawing itself.
pub(crate) struct SpringTool {
    press: ToolPress,
    deadline: f64,
    released: bool,
    category: ToolCategory,
    active_id: Option<u64>,
    native: NativeOptions,
    navigation: u8,
    brush: Brush,
    tip: String,
    properties: PropertyLayout,
    group: Option<BrushGroup>,
    favorites: bool,
    query: String,
}

impl SpringTool {
    fn capture(app: &Parfait, press: ToolPress, deadline: f64) -> Self {
        Self {
            press,
            deadline,
            released: false,
            category: app.tools.category,
            active_id: app.tools.active_id,
            native: app.tools.native_options(),
            navigation: app.navigation_tool,
            brush: app.brush.clone(),
            tip: app.tip_name.clone(),
            properties: app.brush_details.properties,
            group: app.brush_library.group,
            favorites: app.brush_library.favorites_only,
            query: app.brush_library.query.clone(),
        }
    }

    fn select(&self, tools: &mut ToolSettings) {
        tools.category = self.category;
        tools.active_id = self.active_id;
        tools.apply_native_options(self.native);
    }

    // Forced saves (e.g. exit while a key is down) keep the permanent tool.
    pub(crate) fn restore_preferences(&self, prefs: &mut Preferences) {
        self.select(&mut prefs.tools);
        let color = prefs.brush.color;
        prefs.brush = self.brush.clone();
        prefs.brush.color = color;
        prefs.tip_name.clone_from(&self.tip);
        prefs.property_layout = self.properties;
        prefs.brush_library.group = self.group;
        prefs.brush_library.favorites_only = self.favorites;
    }
}

impl Parfait {
    fn tool_in_use(&self) -> bool {
        self.tools.drag.is_some()
            || (!self.documents.is_empty()
                && (self.documents.active_session.editing.stroke.is_some()
                    || self
                        .documents
                        .active_session
                        .view
                        .canvas_gesture_active()))
    }

    pub(super) fn tool_source_open(
        &self,
        ctx: &egui::Context,
        id: egui::ViewportId,
    ) -> bool {
        id == egui::ViewportId::ROOT
            || (self.native_palettes_visible()
                && self.workspace.panels.iter().any(|p| {
                    p.visible
                        && p.location == crate::workspace::Location::Window
                        && p.palette.viewport_id() == id
                })
                && ctx.input(|i| {
                    i.raw.viewports.get(&id).is_some_and(|v| {
                        !v.close_requested()
                            && v.minimized != Some(true)
                            && v.focused != Some(false)
                    })
                }))
    }

    // A child may be rendered after the root input pass. Leave restoration
    // to the root with its actual workspace and post-canvas stroke guards.
    pub(super) fn observe_palette_release(&mut self, ctx: &egui::Context) {
        let Some(held) = &mut self.spring_tool else {
            return;
        };
        if held.press.viewport != ctx.viewport_id() {
            return;
        }
        let (time, down, cancel) = held.press.state(ctx);
        let cancel =
            cancel || ctx.text_edit_focused() || egui::Popup::is_any_open(ctx);
        if cancel || !down {
            if !cancel && !held.released && time < held.deadline {
                self.spring_tool = None;
            } else {
                held.released = true;
            }
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(super) fn tool_shortcut(
        &mut self,
        command: Command,
        press: ToolPress,
        ctx: &egui::Context,
    ) {
        if self.tool_in_use() {
            return;
        }
        let (time, down, cancel) = press.state(ctx);
        let deadline =
            press.time + f64::from(self.options.spring_delay_ms) / 1000.;
        // A deferred hold that already ended has nothing left to activate.
        if press.viewport != egui::ViewportId::ROOT
            && (cancel
                || (!down && time >= deadline && self.options.spring_tools))
        {
            return;
        }
        if !down
            || !self.options.spring_tools
            || self.command_disabled_reason(command).is_some()
        {
            self.execute_command(command, ctx);
            return;
        }
        // A second held shortcut replaces a temporary tool. Releasing an
        // older key later must never undo a deliberate, newer selection.
        if self.spring_tool.as_ref().is_some_and(|t| {
            press.time >= t.deadline || t.press.viewport != press.viewport
        }) {
            self.restore_spring_tool();
        }
        let original = Box::new(SpringTool::capture(self, press, deadline));
        self.execute_command(command, ctx);
        if original.category != self.tools.category
            || original.active_id != self.tools.active_id
            || original.tip != self.tip_name
            || original.navigation != self.navigation_tool
            || BrushGroup::of(&original.brush) != BrushGroup::of(&self.brush)
        {
            self.spring_tool = Some(original);
            let remaining = (deadline - ctx.input(|i| i.time)).max(0.);
            ctx.request_repaint_after(Duration::from_secs_f64(remaining));
        }
    }

    pub(crate) fn update_spring_tool(&mut self, ctx: &egui::Context) {
        let Some(held) = self.spring_tool.as_ref() else { return };
        let (now, down, cancel) = held.press.state(ctx);
        let cancel = cancel
            || !self.tool_source_open(ctx, held.press.viewport)
            || held.released
            || self.dialog_open()
            || (ctx.input(|i| i.focused) && ctx.text_edit_focused())
            || crate::file_dialog::input_blocked(ctx);
        if !cancel {
            if down {
                return;
            }
            if now < held.deadline {
                self.spring_tool = None;
                return;
            }
        }
        if self.tool_in_use() {
            // Keep the owner of an in-flight stroke, sample or pan through
            // pointer-up. The post-canvas pass finishes the return.
            if let Some(held) = &mut self.spring_tool {
                held.released = true;
            }
        } else {
            self.restore_spring_tool();
            ctx.request_repaint();
        }
    }

    pub(crate) fn restore_spring_tool(&mut self) {
        let Some(held) = self.spring_tool.take() else { return };
        self.remember_native_options();
        if self.navigation_tool == 0
            && BrushGroup::of(&self.brush) != BrushGroup::of(&held.brush)
        {
            self.remember_brush();
        }
        held.select(&mut self.tools);
        self.navigation_tool = held.navigation;
        let color = self.brush.color;
        self.brush = held.brush;
        self.brush.color = color;
        self.tip_name = held.tip;
        self.brush_details.properties = held.properties;
        self.brush_details.clear_help();
        self.brush_library.group = held.group;
        self.brush_library.favorites_only = held.favorites;
        self.brush_library.query = held.query;
    }

    pub(crate) fn temporary_tool_active(&self, ctx: &egui::Context) -> bool {
        self.spring_tool.as_ref().is_some_and(|held| {
            !held.released && ctx.input(|i| i.time) >= held.deadline
        })
    }

    pub(crate) fn spring_hint(&self, ctx: &egui::Context) -> Option<String> {
        if !self.temporary_tool_active(ctx) {
            return None;
        }
        let held = self.spring_tool.as_ref()?;
        Some(format!(
            "{} 키를 떼면 {} 복귀",
            held.press.key.name(),
            held.category.label()
        ))
    }
}

#[cfg(test)]
mod tests;
