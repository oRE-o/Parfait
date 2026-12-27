//! Native palettes collect input here; commands run with the real workspace
//! and root context on the next root frame, never inside a child callback.
use super::{Command, Parfait, spring::ToolPress};
use crate::document_session::SessionKey;
use eframe::egui;
use std::collections::VecDeque;

const MAX_PENDING: usize = 32;

#[derive(Default)]
pub(crate) struct PaletteShortcuts {
    pending: VecDeque<Pending>,
}

struct Pending {
    owner: SessionKey,
    command: Command,
    tool: Option<ToolPress>,
}

impl PaletteShortcuts {
    // A pending slot can point to a different brush once the list shrinks.
    pub(crate) fn forget_pending_presets(&mut self) {
        self.pending.retain(|request| {
            !matches!(request.command, Command::BrushPreset(_))
        });
    }
}

impl Parfait {
    pub(crate) fn capture_palette_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.viewport_id() == egui::ViewportId::ROOT {
            return;
        }
        self.observe_palette_release(ctx);
        if crate::file_dialog::input_blocked(ctx) {
            crate::file_dialog::drain_return_input(ctx);
            return;
        }
        if self.dialog_open() {
            super::input::strip_paired_keys(ctx);
            return;
        }
        // A discarded layout pass must not enqueue the same native key twice.
        let id = egui::Id::new(("palette_shortcut_frame", ctx.viewport_id()));
        let frame = (
            ctx.cumulative_frame_nr_for(egui::ViewportId::ROOT),
            ctx.cumulative_frame_nr(),
        );
        if ctx.data(|data| data.get_temp::<(u64, u64)>(id)) == Some(frame) {
            return;
        }
        ctx.data_mut(|data| data.insert_temp(id, frame));
        self.handle_shortcuts(ctx, true);
    }

    /// Palette callbacks temporarily lend out the workspace, including when
    /// docked. Recheck ownership and all command guards on the root frame.
    pub(crate) fn enqueue_palette_command(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        self.dispatch_shortcut(command, ctx, true, None);
    }

    pub(super) fn dispatch_shortcut(
        &mut self,
        command: Command,
        ctx: &egui::Context,
        deferred: bool,
        tool_key: Option<egui::Key>,
    ) {
        let tool = tool_key.map(|key| ToolPress::new(ctx, key));
        if !deferred {
            if let Some(press) = tool {
                self.tool_shortcut(command, press, ctx);
            } else {
                self.execute_command(command, ctx);
            }
            return;
        }
        if self.palette_shortcuts.pending.len() < MAX_PENDING
            && let Some(owner) = self.documents.active_key()
        {
            self.palette_shortcuts.pending.push_back(Pending {
                owner,
                command,
                tool,
            });
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }

    pub(crate) fn process_palette_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.viewport_id() != egui::ViewportId::ROOT {
            return;
        }
        let pending = std::mem::take(&mut self.palette_shortcuts.pending);
        if pending.is_empty() {
            return;
        }
        if self.dialog_open()
            || self.settings.reordering_bar()
            || crate::file_dialog::input_blocked(ctx)
            || (ctx.input(|input| input.raw.focused) && ctx.text_edit_focused())
            || egui::Popup::is_any_open(ctx)
            || self.workspace.has_drag()
            || self.workspace.resizing
            || (!self.documents.is_empty()
                && (self.documents.active_session.editing.stroke.is_some()
                    || self
                        .documents
                        .active_session
                        .layer_ui
                        .list
                        .owns_pointer()))
        {
            return;
        }
        let picker_generation = crate::file_dialog::generation(ctx);
        for request in pending {
            // Closing/switching a drawing must never retarget a queued edit.
            if let Some(press) = request.tool {
                if self.documents.active_key() == Some(request.owner)
                    && self.tool_source_open(ctx, press.viewport)
                {
                    self.tool_shortcut(request.command, press, ctx);
                }
            } else {
                self.execute_command_for(request.owner, request.command, ctx);
            }
            if self.dialog_open()
                || crate::file_dialog::generation(ctx) != picker_generation
            {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests;
