# Saved selection channels in PSD — 2026-12-17

PSD export now preserves saved selection layers as named additional 8-bit alpha channels. They remain outside the artwork/layer stack and do not affect the merged picture's transparency. Hidden saved regions are included, in palette order. Both layered and flattened output retain them; flattening artwork does not discard these saved regions. Names use Unicode and an ASCII compatibility fallback. Display colors, palette placement and selection-layer editing metadata remain in the native project.

The independently written implementation follows [Adobe's public PSD specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/): image resources carry channel names/identifiers, extra planes follow RGB and merged transparency, and a negative layer count distinguishes composite transparency. Parfait reserves four image channels, leaving up to 52 saved selection channels within the format's 56-channel limit. Excess channels and the existing 512 MiB size limit are checked before writing. Selection-only documents receive a transparent merged layer so their saved region cannot be mistaken for artwork transparency.

Coverage streams one row at a time from existing mask buffers with cancellation checks. No new full-document buffer is allocated per channel. Existing rendering/compositing and native storage/recovery formats are unchanged. This is a file-compatibility improvement, not a rendering/pen-latency performance claim.

## Targeted checks

```text
ondo run cargo-run test --offline --locked -j1 -p parfait-storage --lib psd:: -- --test-threads=1
ondo run cargo-run run --offline --locked -j1 -p parfait-storage --example export_psd_fixture -- OUTPUT_DIRECTORY
PYTHON_WITH_PSD_TOOLS tools/check_psd_selection_channels.py OUTPUT_DIRECTORY
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait file_exports::tests -- --test-threads=1
ondo run cargo-run clippy --offline --locked -j1 --workspace --all-targets -- -D warnings
```

All seven storage PSD checks initially passed (compile 12.42 s; execution below 0.01 s). Two new focused checks cover hidden/soft/uniform coverage, merged alpha, both export modes, size bounds, cancellation inside the final selection plane, source immutability, the 52/53-channel boundary before output and an entirely selection-only transparent document. Final review separated layer-block padding from an odd additional image-plane byte count, preventing a possible one-byte size underestimate. The same seven checks, extended with an odd mask/one odd saved channel, passed in 13.13 s with execution below 0.01 s. Existing raw/RLE/ZIP/predictor decoding, bounds/masks, layered round trip and unsupported-data checks remain passing. An initial test compile needed the existing reader's mutable `Cursor` argument; it was corrected before execution.

The standalone authored 7×5 fixture built in 6.08 s. The independent `psd-tools 1.28.0` decoder (local Python environment, NumPy 2.5.5) read all four ordinary/flattened and selection-preserving files. All RGB-over-white, merged transparency and both saved coverage planes matched the expected bytes exactly. Unicode names `Whole region` and `영역 🖌`, identifiers and the separate transparency index also matched. The checker is optional QA tooling, not a drawing-app runtime/network dependency. No user artwork was used or uploaded.

All five app export checks passed (compile 1m14s; execution 0.37 s), including snapshot ownership, cancellation, changed-target refusal, source/Undo preservation on memory refusal and cancellable PSD/JPEG settings. Workspace all-target Clippy initially passed with warnings denied in 9.21 s and passed after the size-estimate correction in 8.90 s. Completed own test executables were removed to reserve local build scratch; sources, profiles and other running jobs were preserved. High-load work uses `ondo`, Cargo jobs 1 and test threads 1.

## Native macOS

The first ordinary native link failed with disk `errno=28`; no GUI run was counted from it. The same final crate was rebuilt with macOS linker debug stripping applied before the intermediate executable was written, reducing local scratch demand without changing product code, optimization level or library builds:

```text
ondo run cargo-run rustc --offline --locked -j1 -p parfait --bin parfait -- -C link-arg=-Wl,-S
```

That build passed in 42.72 s; the native export/review binary SHA256 was `17d320b7a8b74cd94e911e268f4c98ddb189d2dc54d56782bfddc55e18bc11b9`. These export observations preceded the final size-estimate correction, which does not change written bytes. The final build with that correction passed in 47.10 s (including the storage crate), SHA256 `dc60784097ab0368506b26256635ba89f940cd7a52edd588e1e3b71deae697a8`; it was normally reopened in the original clean QA profile. `ondo wait` preceded QA launches. Native file/menu actions used the isolated cache profile and owned selection-layer project; an AX menu action that did not activate was replaced by a click on the observed menu item, not counted as success on its own.

The actual PSD settings notice explained that names/regions are saved as alpha channels and color/placement remain native. The OS Save dialog wrote a new `native-selection.psd`; the UI reported completion with the project still saved and Undo/Redo empty. Independent reading found 2,130,292 bytes, 512×320, five image channels and the exact Unicode name `선택 범위 1`. The artwork plane remained fully opaque, sampled original blue/red RGB values matched, and the separate selection plane retained its 0-valued erased hole at (245,40) and 255-valued outer region. Output SHA256 is `10f5e5baee9d8bf3f1830204480c7bb98b3b1bcad46ecd1ab5ad6ae7ab2b07dc`. All eight source hashes remained unchanged.

Opening that PSD showed the current additional-alpha-channel warning in the actual preservation review. Cancelling left the original sample active; Cmd+W closed that untouched trial and restored a. Both QA apps were normally closed before updating the original cache QA binary, then that app was normally reopened with its original a tab, three layers, Layer 2 active, 12 px Round pen, ready Navigator, saved/recovery-saved status and disabled Undo/Redo. Native panic count is zero; source hashes and both original QA preference baselines are unchanged. No permission prompt was bypassed or unrelated job/app stopped.

At the end of round 57, importing these additional channels was still a separate follow-up. Round 58 subsequently adds hidden native saved-selection import; see the [separate import evidence](psd-alpha-import-2026-12-17.md). Opening a PSD creates a new work document and does not overwrite its source. Actual Photoshop/CSP application interoperability, non-RGB/8-bit modes, spot channels, touch and other desktop OSes are not claimed here.
