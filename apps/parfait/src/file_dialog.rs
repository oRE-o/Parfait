//! Input boundary for synchronous native pickers. Startup recovery prompts,
//! before egui exists, intentionally do not use this editor-frame boundary.
use eframe::egui::{self, Context, Id, ViewportId};
use std::path::PathBuf;

#[derive(Clone, Copy, Default)]
struct Boundary {
    frame: Option<u64>,
    generation: u64,
}
fn id() -> Id {
    Id::new("native_file_dialog_boundary")
}
fn boundary(ctx: &Context) -> Boundary {
    ctx.data(|d| d.get_temp(id())).unwrap_or_default()
}
pub(crate) fn generation(ctx: &Context) -> u64 {
    boundary(ctx).generation
}

pub(crate) fn input_blocked(ctx: &Context) -> bool {
    let frame = ctx.cumulative_frame_nr_for(ViewportId::ROOT);
    boundary(ctx).frame.is_some_and(|opened| frame <= opened.saturating_add(1))
}

/// Drop the old editor input and the first returning frame, including semantic
/// clipboard aliases and held modifiers. Preserve OS focus/viewport metadata.
pub(crate) fn clear_input(ctx: &Context) {
    ctx.input_mut(|i| {
        i.events.clear();
        i.raw.events.clear();
        i.keys_down.clear();
        i.modifiers = egui::Modifiers::NONE;
        i.pointer = Default::default();
        i.smooth_scroll_delta = egui::Vec2::ZERO;
        i.raw.dropped_files.clear();
        i.raw.hovered_files.clear();
    });
    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
}
pub(crate) fn drain_return_input(ctx: &Context) {
    if input_blocked(ctx) {
        clear_input(ctx);
        ctx.request_repaint();
        ctx.request_repaint_of(ViewportId::ROOT);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    Files,
    Save,
}

fn choose(
    ctx: &Context,
    kind: Kind,
    picker: impl FnOnce() -> Option<Vec<PathBuf>>,
) -> Option<Vec<PathBuf>> {
    if input_blocked(ctx) {
        return None;
    }
    let before = boundary(ctx);
    let frame = ctx.cumulative_frame_nr_for(ViewportId::ROOT);
    ctx.data_mut(|d| {
        d.insert_temp(
            id(),
            Boundary {
                frame: Some(frame),
                generation: before.generation.saturating_add(1),
            },
        )
    });
    clear_input(ctx);
    #[cfg(not(test))]
    let selected = {
        let _ = kind;
        picker()
    };
    #[cfg(test)]
    let selected = {
        let _ = picker;
        tests::answer(ctx, kind)
    };
    clear_input(ctx);
    ctx.request_repaint();
    ctx.request_repaint_of(ViewportId::ROOT);
    selected
}

pub(crate) trait GuardedDialog {
    fn guarded(self, ctx: &Context) -> Picker<'_>;
}
impl GuardedDialog for rfd::FileDialog {
    fn guarded(self, ctx: &Context) -> Picker<'_> {
        Picker { dialog: self, ctx }
    }
}
pub(crate) struct Picker<'a> {
    dialog: rfd::FileDialog,
    ctx: &'a Context,
}
impl Picker<'_> {
    pub(crate) fn pick_file(self) -> Option<PathBuf> {
        choose(self.ctx, Kind::File, || {
            self.dialog.pick_file().map(|p| vec![p])
        })
        .and_then(|mut paths| paths.pop())
    }
    pub(crate) fn pick_files(self) -> Option<Vec<PathBuf>> {
        choose(self.ctx, Kind::Files, || self.dialog.pick_files())
    }
    pub(crate) fn save_file(self) -> Option<PathBuf> {
        choose(self.ctx, Kind::Save, || {
            self.dialog.save_file().map(|p| vec![p])
        })
        .and_then(|mut paths| paths.pop())
    }
}

#[cfg(test)]
pub(crate) mod tests;
