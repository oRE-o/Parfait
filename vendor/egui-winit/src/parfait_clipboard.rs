//! Parfait's native key preservation; see ../PARFAIT-PATCH.md.
use egui::{Event, Key, Modifiers};

/// Return whether the key is a clipboard command (suppress text side effects).
pub(super) fn append_key(
    events: &mut Vec<Event>,
    key: Key,
    physical_key: Option<Key>,
    pressed: bool,
    modifiers: Modifiers,
    paste: impl FnOnce() -> Option<String>,
) -> bool {
    let clipboard = pressed
        && if super::is_cut_command(modifiers, key) {
            events.push(Event::Cut);
            true
        } else if super::is_copy_command(modifiers, key) {
            events.push(Event::Copy);
            true
        } else if super::is_paste_command(modifiers, key) {
            if let Some(contents) = paste() {
                let contents = contents.replace("\r\n", "\n");
                if !contents.is_empty() {
                    events.push(Event::Paste(contents));
                }
            }
            true
        } else {
            false
        };
    events.push(Event::Key {
        key,
        physical_key,
        pressed,
        repeat: false, // egui fills this in, as in upstream.
        modifiers,
    });
    clipboard
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parfait_clipboard_preserves_key_payload_order_and_empty_paste() {
        let modifiers = Modifiers {
            command: true,
            shift: true,
            alt: true,
            ..Modifiers::NONE
        };
        for (key, semantic) in [(Key::C, Event::Copy), (Key::X, Event::Cut)] {
            let mut events = vec![];
            assert!(append_key(
                &mut events,
                key,
                Some(Key::F8),
                true,
                modifiers,
                || panic!("no clipboard read")
            ));
            assert_eq!(
                events,
                vec![
                    semantic,
                    Event::Key {
                        key,
                        physical_key: Some(Key::F8),
                        pressed: true,
                        repeat: false,
                        modifiers
                    }
                ]
            );
        }
        for payload in [None, Some(""), Some("a\r\nb")] {
            let mut events = vec![];
            assert!(append_key(
                &mut events,
                Key::V,
                Some(Key::V),
                true,
                modifiers,
                || payload.map(str::to_owned)
            ));
            let raw = events.pop().unwrap();
            assert_eq!(
                raw,
                Event::Key {
                    key: Key::V,
                    physical_key: Some(Key::V),
                    pressed: true,
                    repeat: false,
                    modifiers
                }
            );
            assert_eq!(
                events,
                if payload == Some("a\r\nb") {
                    vec![Event::Paste("a\nb".into())]
                } else {
                    vec![]
                }
            );
        }
        for (key, pressed) in [(Key::V, false), (Key::F8, true)] {
            let mut events = vec![];
            assert!(!append_key(
                &mut events,
                key,
                None,
                pressed,
                modifiers,
                || panic!("no clipboard read")
            ));
            assert_eq!(
                events,
                vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers
                }]
            );
        }
    }
}
