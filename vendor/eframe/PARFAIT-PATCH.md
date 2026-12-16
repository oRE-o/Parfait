# Parfait's eframe patch

Upstream: eframe 0.36.2, https://github.com/emilk/egui at `49682f8baa058bf49e011035cfbd6e825f88a5ef`.
Crates.io archive SHA-256: `55ad41fac6e3149abb4866e93df37dbd33baa95db525c3368c944584e95a5dc2` (checked against the project lockfile before extraction).
The crate uses MIT OR Apache-2.0; both upstream license files are included. Original authorship remains upstream. This is open-source framework code, not CSP implementation material.

The published crate is copied here, excluding its nested Cargo.lock and packaging VCS metadata. The application pins this exact version and Cargo uses it through the workspace patch, so clean/offline builds receive the same fix without modifying any shared registry cache. The normalized manifest and original manifest are retained.

Parfait modification: initialize an AccessKit adapter for each newly created native Glow viewport, using the existing event-loop proxy and per-window event handling. The original code initialized an adapter only for the root window, leaving independent palette windows absent from macOS accessibility. New secondary windows are created and configured while hidden, then shown according to the original builder only after adapter initialization. This respects AccessKit’s requirement to attach before the window is ever shown. Root initialization remains unchanged; repeated window updates do not recreate an existing adapter. The WGPU backend is unchanged and is not used by Parfait.

Only `src/native/glow_integration.rs` is changed from the published Rust sources. [The compact diff](PARFAIT-PATCH.diff) contains the complete source change (zero-context unified diff). The affected sections carry modification comments. App rendering, document/storage code and dependency versions are unchanged. Remove this override once an upstream release contains an equivalent fix and the native palette checks pass without it.
