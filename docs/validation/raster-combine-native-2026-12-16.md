# Raster combining beside editable native layers — 2026-12-16

## Problem and scope

A flat document with a paper layer could not merge or transfer two unrelated raster layers. Eligibility rejected any document containing native content before finding the actual participants.

The fix computes the actual combine mask first for Merge Down, Merge Selected and Transfer Down, then requires raster-only participants. Downward actions include the lower layer even if it is not selected. Unrelated paper/fill/text/vector layers retain their editable representation. Existing folder, visibility, locking, clipping, blend-mode and transfer-mask restrictions remain. Merge Visible and Flatten have not gained native-layer support.

The public [CSP basic layer operations guide](https://help.clip-studio.com/en-us/manual_en/180_layers/Basic_operations.htm) describes transfer to the immediately lower layer and merging below or selected layers. It is a workflow reference, not a claim of matching every supported layer combination or proprietary implementation.

## Focused verification

- Core target: `layer_ops::tests`. The new regression uses translucent raster pixels, merge masks, a native paper and hidden native fill. It compares output byte-for-byte with the established path after explicitly rasterizing unrelated native layers in a reference document. It checks raster buffers, full composite, unchanged native layers/shared buffers, selection preservation, native lower-layer rejection and unchanged folder rejection.
- App target: `raster_combines_beside_native_paper_keep_undo_and_recovery`. It executes all three actual commands and checks Undo/Redo, unchanged paper/selection and save/reopen pixels.
- Existing fractional-coverage raster Clear test remains relevant because it shares eligibility checking.
- Core results: all four `layer_ops::tests` passed (12.70 s compile; test execution below 0.01 s).
- App results: the focused three-command Undo/Redo and recovery test passed (1 min 04 s compile; 0.26 s execution).
- Static checks: app/core all-target Clippy passed with `-D warnings` (13.36 s), using one build job. Formatting and whitespace checks are clean. No full test suite was run.

No compositing algorithm or storage format changes. No latency/performance improvement claimed. Follow-up native check during the palette-accessibility round: creating an empty raster above the 128×96 synthetic fixture enabled the actual Merge Down button despite the unrelated native paper. Merge removed the extra layer; Undo merge and Undo new layer restored the original two layers. Exact pixels/recovery remain covered by the focused tests. Windows/Linux/hardware pen input are unverified.
