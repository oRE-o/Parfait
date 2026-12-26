//! Compose display text without changing document content or native file paths.
use unicode_normalization::UnicodeNormalization;
pub(crate) fn display_name(text: &str) -> String {
    text.nfc().collect()
}

pub(crate) fn search_text(value: &str) -> String {
    value
        .nfc()
        .filter(|ch| !ch.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}
