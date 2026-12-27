//! Tool shift for keyboard input owned by the main drawing window.
use super::{Command, Key, Parfait, egui};
use crate::{
    brush_details::PropertyLayout,
    brushes::BrushGroup,
    preferences::Preferences,
    tools::{NativeOptions, ToolCategory, ToolSettings},
};
use parfait_core::Brush;
use std::time::Duration;

// Save only tool selection and live settings. A temporary eyedropper may
// change ink slots, and the temporary brush may edit the drawing itself.
pub(crate) struct SpringTool {
    key: Key,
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
    fn capture(app: &Parfait, key: Key, deadline: f64) -> Self {
        Self {
            key,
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

    pub(super) fn tool_shortcut(
        &mut self,
        command: Command,
        key: Key,
        ctx: &egui::Context,
    ) {
        if self.tool_in_use() {
            return;
        }
        let (now, down) = ctx.input(|i| (i.time, i.focused && i.key_down(key)));
        if !down
            || !self.options.spring_tools
            || self.command_disabled_reason(command).is_some()
        {
            self.execute_command(command, ctx);
            return;
        }
        // A second held shortcut replaces a temporary tool. Releasing an
        // older key later must never undo a deliberate, newer selection.
        if self.spring_tool.as_ref().is_some_and(|t| now >= t.deadline) {
            self.restore_spring_tool();
        }
        let delay = Duration::from_millis(self.options.spring_delay_ms.into());
        let original =
            Box::new(SpringTool::capture(self, key, now + delay.as_secs_f64()));
        self.execute_command(command, ctx);
        if original.category != self.tools.category
            || original.active_id != self.tools.active_id
            || original.tip != self.tip_name
            || original.navigation != self.navigation_tool
            || BrushGroup::of(&original.brush) != BrushGroup::of(&self.brush)
        {
            self.spring_tool = Some(original);
            ctx.request_repaint_after(delay);
        }
    }

    pub(crate) fn update_spring_tool(&mut self, ctx: &egui::Context) {
        let Some(held) = self.spring_tool.as_ref() else { return };
        let (now, down, cancel) = ctx.input(|i| {
            (
                i.time,
                i.key_down(held.key),
                !i.focused
                    || i.key_pressed(Key::Escape)
                    || i.events.iter().any(|e| {
                        matches!(e, egui::Event::WindowFocused(false))
                    }),
            )
        });
        let cancel = cancel
            || held.released
            || self.dialog_open()
            || ctx.text_edit_focused()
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

    pub(crate) fn spring_hint(&self, ctx: &egui::Context) -> Option<String> {
        let held = self.spring_tool.as_ref()?;
        if held.released || ctx.input(|i| i.time) < held.deadline {
            return None;
        }
        Some(format!(
            "{} 키를 떼면 {} 복귀",
            held.key.name(),
            held.category.label()
        ))
    }
}

#[cfg(test)]
mod tests;
