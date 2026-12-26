use eframe::egui::{self, Event, ImeEvent, Key};

pub(crate) const APPLY: &str =
    if cfg!(target_os = "macos") { "Cmd+Enter" } else { "Ctrl+Enter" };

#[derive(Default)]
pub(crate) struct DialogKeys {
    composing: Option<egui::Id>,
}

impl DialogKeys {
    // Inspect input before a focused button or single-line editor handles Enter.
    pub(crate) fn apply_shortcut(&mut self, ctx: &egui::Context) -> bool {
        let focused = ctx.memory(|m| m.focused());
        let popup = egui::Popup::is_any_open(ctx);
        if self.composing != focused {
            self.composing = None;
        }
        let mut ime = self.composing.is_some();
        let mut apply = false;
        ctx.input_mut(|input| {
            for event in &input.events {
                match event {
                    Event::Ime(ImeEvent::Preedit { text, .. }) => {
                        ime = true;
                        self.composing = focused.filter(|_| !text.is_empty());
                    }
                    Event::Ime(ImeEvent::Commit(_)) => {
                        ime = true;
                        self.composing = None;
                    }
                    _ => {}
                }
            }
            if popup || ime {
                return;
            }
            input.events.retain(|event| {
                if let Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    modifiers,
                    repeat,
                    ..
                } = event
                    && modifiers.command_only()
                {
                    apply |= !repeat;
                    return false;
                }
                true
            });
        });
        if apply && ctx.text_edit_focused() {
            // Commit numeric fields that only parse their value on focus loss.
            ctx.memory_mut(|m| m.stop_text_input());
        }
        apply
    }
}
