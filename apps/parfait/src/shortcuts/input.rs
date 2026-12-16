//! Preserve native clipboard key ownership without replaying text operations.
use eframe::egui::{self, Event, Key, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Clipboard {
    Copy,
    Cut,
    Paste,
}

impl Clipboard {
    fn from_event(event: &Event) -> Option<Self> {
        match event {
            Event::Copy => Some(Self::Copy),
            Event::Cut => Some(Self::Cut),
            Event::Paste(_) => Some(Self::Paste),
            _ => None,
        }
    }

    // Semantic events identify the OS action, including Windows Insert aliases.
    fn matches(self, key: Press) -> bool {
        match self {
            Self::Copy => {
                key.key == Key::Copy
                    || (key.key == Key::C
                        && (key.modifiers.command || key.modifiers.ctrl))
                    || (key.key == Key::Insert && key.modifiers.ctrl)
            }
            Self::Cut => {
                key.key == Key::Cut
                    || (key.key == Key::X
                        && (key.modifiers.command || key.modifiers.ctrl))
                    || (key.key == Key::Delete && key.modifiers.shift)
            }
            Self::Paste => {
                key.key == Key::Paste
                    || (key.key == Key::V
                        && (key.modifiers.command || key.modifiers.ctrl))
                    || (key.key == Key::Insert && key.modifiers.shift)
            }
        }
    }

    pub(super) fn canonical_key(self) -> Key {
        match self {
            Self::Copy => Key::C,
            Self::Cut => Key::X,
            Self::Paste => Key::V,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Press {
    pub key: Key,
    pub modifiers: Modifiers,
    pub repeat: bool,
}
impl Press {
    fn from_event(event: &Event) -> Option<Self> {
        if let Event::Key { key, modifiers, repeat, pressed: true, .. } = event
        {
            Some(Self { key: *key, modifiers: *modifiers, repeat: *repeat })
        } else {
            None
        }
    }

    pub(super) fn widget_owned(self, focused: bool) -> bool {
        focused
            && (!(self.modifiers.command || self.modifiers.ctrl)
                || matches!(
                    self.key,
                    Key::ArrowLeft
                        | Key::ArrowRight
                        | Key::ArrowUp
                        | Key::ArrowDown
                        | Key::Home
                        | Key::End
                        | Key::PageUp
                        | Key::PageDown
                        | Key::Space
                        | Key::Enter
                        | Key::Escape
                        | Key::Delete
                        | Key::Backspace
                ))
    }

    // Mirror the pinned bridge's Paste shortcut, even with no text payload.
    pub(super) fn empty_paste(self) -> bool {
        self.key == Key::Paste
            || (self.modifiers.command && self.key == Key::V)
            || (cfg!(target_os = "windows")
                && self.key == Key::Insert
                && self.modifiers.shift
                && !self.modifiers.ctrl)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShortcutInput {
    Key(Press),
    Clipboard(Clipboard, Option<Press>),
}

/// Copy only key metadata, never the potentially large/sensitive paste payload.
pub(super) fn ordered(events: &[Event]) -> Vec<ShortcutInput> {
    let mut result = Vec::new();
    let mut events = events.iter().peekable();
    while let Some(event) = events.next() {
        if let Some(clipboard) = Clipboard::from_event(event) {
            let key = events
                .peek()
                .and_then(|event| Press::from_event(event))
                .filter(|key| clipboard.matches(*key));
            if key.is_some() {
                events.next();
            }
            result.push(ShortcutInput::Clipboard(clipboard, key));
        } else if let Some(key) = Press::from_event(event) {
            result.push(ShortcutInput::Key(key));
        }
    }
    result
}

pub(super) fn consume_clipboard(ctx: &egui::Context, clipboard: Clipboard) {
    ctx.input_mut(|input| {
        if let Some(index) = input
            .events
            .iter()
            .position(|event| Clipboard::from_event(event) == Some(clipboard))
        {
            input.events.remove(index);
            // Consume its paired raw alias even if the binding is unassigned
            // or owned by a non-text widget. Dispatch uses copied metadata.
            if input
                .events
                .get(index)
                .and_then(Press::from_event)
                .is_some_and(|key| clipboard.matches(key))
            {
                input.events.remove(index);
            }
        }
    });
}

/// TextEdit owns the semantic action; its adjacent raw alias must not also
/// delete/move text (notably Windows Shift+Delete). Key-up stays untouched.
pub(super) fn strip_paired_keys(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        let mut previous = None;
        input.events.retain(|event| {
            let paired = previous.take().is_some_and(|clipboard: Clipboard| {
                Press::from_event(event)
                    .is_some_and(|key| clipboard.matches(key))
            });
            previous = Clipboard::from_event(event);
            !paired
        });
    });
}

pub(super) fn discard_clipboard(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        input.events.retain(|event| Clipboard::from_event(event).is_none())
    });
}

#[cfg(test)]
mod tests;
