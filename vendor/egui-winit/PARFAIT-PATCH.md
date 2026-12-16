# Parfait’s egui-winit patch

Upstream: egui-winit 0.36.2, https://github.com/emilk/egui at `49682f8baa058bf49e011035cfbd6e825f88a5ef` (`crates/egui-winit`).
Crates.io archive SHA-256: `98466000559d66ba4db786a30448b01483946add4188e7f10f522a27b4fb89cc`, checked against Cargo.lock before extraction.
The upstream license is MIT OR Apache-2.0; both original license texts are included. Upstream authorship is preserved. This is open-source framework code, not proprietary application material.

The published crate is copied here except its nested Cargo.lock and packaging VCS metadata. Both manifests are retained. The workspace path override pins this version without editing the shared registry or upgrading dependencies.

Parfait change: preserve the original key-down beside each native semantic Copy/Cut/Paste event, including when Paste has no text payload. Preserve physical/logical keys, modifiers, key-up and egui repeat detection. Clipboard recognition, platform aliases, precedence, CRLF normalization and suppression of printable text side effects retain upstream behavior. `src/lib.rs` delegates the existing key block to the small `src/parfait_clipboard.rs` helper. Its pure test uses mock text, never an OS clipboard or window.

The application pairs adjacent semantic/raw events, dispatches the exact configured chord once in input order, and retains semantic-only fallback. Focused TextEdit removes the paired raw alias before widget handling so Shift+Delete cannot delete twice. Shortcut capture removes the semantic action and keeps the key. Image-only/empty Paste can reach the existing guarded image command through its raw key. The app changes are required alongside this patch; raw forwarding alone is unsafe for text editing.

[Complete source diff](PARFAIT-PATCH.diff). Remove this override when upstream supports equivalent raw clipboard key preservation and the application’s capture, ordered dispatch and focused-text checks pass with it. Native Windows/Linux and physical keyboard/IME validation remain separate from portable metadata tests and macOS QA.
