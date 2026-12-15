//! Compose display text without changing document content or native file paths.
use unicode_normalization::UnicodeNormalization;
pub(crate) fn display_name(text: &str) -> String {
    text.nfc().collect()
}
