# Color gamut selection — 2026-12-17

## Scope and public reference

The [public CSP selection manual](https://help.clip-studio.com/en-us/manual_en/330_selection/Advanced_Selection_Functions.htm) describes a canvas-picked color range with tolerance, new/add/delete modes and multiple reference targets. Parfait's previously disabled Select → 색역 선택… now opens an independently authored local editor. It samples the original document, including disconnected matching areas, through the existing bounded/cancellable RGBA region calculation. It does not claim CSP's internal color-distance formula or pixel-identical results.

The separate Quick Mask and selection-layer entries remain unimplemented. A temporary layer, ordinary drawing tools, conversion on save and persistent selection-layer storage are separate requirements; selection pen is not described as fulfilling them.

## Behavior

- Click the actual transformed drawing to set the seed; clicks outside the drawing do nothing. A small marker shows the seed. The movable settings window stays above the canvas picking surface.
- Tolerance 0–100; Replace, Add and Subtract. Each preview combines with the original selection, so changing the seed or tolerance does not accumulate intermediate previews. Subtract requires a pre-existing selection.
- All layers, active layer, reference layers, selected subtrees and the active folder's subtree. Composite sources retain source visibility, folder ancestry, masks and compositing semantics. Active-layer sampling retains the existing raw-layer behavior. Invalid or missing reference targets show an actionable message.
- The original drawing and selection remain intact until Confirm. Blue preview and selection boundary refer to the current exact options; stale options cannot be confirmed. Preview off still prepares asynchronously for Confirm. Cancel/Esc leaves history and Redo intact.
- The existing single image-edit worker handles cancellation/replacement, owner/revision checks, immutable background reuse and retained memory accounting. Color gamut reserves 24 bytes per pixel plus 32 MiB, less an already charged background; selection morphology retains its existing reservation. Accepted results pass document, snapshot and open-document budget checks and create one history step. Layer buffers remain shared.
- No persistent format, drawing compositor, save worker or PSD representation changes. Existing selection serialization/recovery is used.

## Verification

The first targeted run compiled in 1m24s and ran 18 scenarios in 1.15s. Seventeen passed; the actual UI scenario reached Confirm, then its assertion compared Arc identity across two independently computed equal masks. The fixture now checks mask values across calculations and separately checks exact cache reuse on Confirm. No product protection was weakened. A small stale-error correction also clears an old target error when options return to an already cached valid operation.

Final targeted command:

```text
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait -- image_edit::color_gamut::tests image_edit::local_preview::tests::selection_ region_tools::tests --test-threads=1
```

All 18 scenarios passed (compile 1m11s; run 1.23s). Three new scenarios cover actual draw_ui canvas/button input, disconnected matching pixels, locked layers, preview-off confirmation, cancellation, one Undo/Redo, saved coverage/reopen with exact original composite/layers, tolerance and add/subtract, transparent RGBA, selected/reference folder subtrees and visibility, invalid source masks, cancellation, superseded requests, stale revision, memory refusal and preserved Redo. The remaining 15 are existing selection-preview and region-tool regressions. Across two calculations, mask values match; Confirm reuses the second calculation's exact buffer identity.

Core, storage and app all-target Clippy with `-D warnings` passed in 13.65s. Native build passed in 43.91s. The stopped cache-only QA app was updated to SHA256 `64cff950593aa7fcc42072559240773366d03c3e4c30610e794d4e9df3151c90` after a process check prevented replacement of a running executable.

On macOS, an independently generated 512×320 PNG showed two disconnected red blocks, a green block and a blue background. Select → 색역 선택… was enabled with no initial selection. Clicking one red block produced both red selection boundaries/blue tint and a seed coordinate marker. Original Compare restored the untinted drawing; Esc closed the editor with empty Undo/Redo. A fresh operation was confirmed; one Cmd+Z removed both boundaries and Cmd+Shift+Z restored both. The source PNG was never a save target.

The fixture was closed without saving. During cleanup, delayed AX/screenshot state prompted an extra coordinate click that landed on the original QA canvas after its close prompt had already completed, leaving one dot in its recovery state. This is not counted as an untouched cleanup. File → Revert restored the unchanged saved QA source, removed the dot and showed file-saved status. A further normal exit and restart restored exactly one a tab, three layers, Layer 2 selected, Layer 1 draft flag, locked Paper, file/recovery saved and disabled Undo/Redo. The app is left open in that restored state. The original six source files remained byte-identical; QA preferences differ only in recent_files, and the earlier Documents-permission QA profile remains exactly equal to its existing baseline. Native panic counts remain cache QA 0 and original QA 2 old entries. Final post-restart hash/preference checks passed as above. The earlier Documents permission wait/QA trial tab remains a separate pre-existing cleanup item; it was not bypassed or claimed complete. Windows/Linux, physical pen/touch and full CSP color-distance equivalence are not verified.
