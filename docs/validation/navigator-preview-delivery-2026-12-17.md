# Navigator preview delivery — 2026-12-17

The preceding native session showed a white canvas restored after closing a small project, while the Navigator image remained absent until restart. The production order drew palettes before `canvas` polled its ready background composite. The worker's repaint could therefore update the main picture in that delivery frame while leaving the already-recorded Navigator empty until another input event.

`workspace_ui` now validates the current session and polls ready composites before recording palette images, including immediate native palettes. A first synchronous canvas texture requests one follow-up frame so the earlier placeholder can become an image without input. Existing owner/size/overlay and rendered-revision checks remain in the shared publication path. Existing pixels, worker calculation, reservations, storage/recovery format and brush algorithms are unchanged; this is a UI delivery/layout correction, not a rendering-algorithm performance claim.

The Navigator always reserves a host-sized preview area, including while waiting. The drawing fits inside it without distortion; its aspect ratio no longer moves the zoom/rotation controls. The area follows the palette's available body height instead of a fixed 180-pixel cap. Pending state has a small loading label and an accessible image description. Ready images reuse the canonical canvas/local-preview/transform texture rather than allocating another RGBA image. Viewport-frame display, clicking to recenter and dragging that frame remain separate follow-ups.

The [official public Navigator explanation](https://tips.clip-studio.com/en-us/articles/684) supplies the comparison workflow: a whole-drawing preview, palette sizing, lower display controls and distinct canvas navigation. Its internal implementation or assets are not used. The current change does not claim all of those interactions are complete.

## Checks

```text
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait -- canvas_render::tests canvas::tests::texture_updates_are_partial_for_strokes_and_full_for_external_edits --test-threads=1
```

The initial three checks passed (compile 1m11s, run 0.36 s). The final version adds fixed placement across different document aspect ratios; the same three checks passed (compile 1m11s, run 0.32 s):

- Actual draw_ui, real tab activation, a controlled ready result through the production receiver and a single egui pass. The delivery frame contains both Navigator and main image meshes using the exact same texture ID. Uploaded opaque pixels match an independently specified solid color, dimensions/owner are correct, and document/history remain unchanged.
- A late result for another document is rejected. The small current drawing renders its own correct pixels, requests a zero-delay follow-up and displays its Navigator on that next input-free frame. That frame reuses the texture without another main-image upload. The controlled queue isolates delivery order; it is not a physical asynchronous-latency measurement.
- Pending/ready images at two palette widths and three document aspects retain identical preview/control rectangles. The contained image preserves the original aspect ratio. Existing full/partial updates also match the full artwork/checkerboard oracle for flat, Normal-folder and Through-folder drawings, including folder opacity/masks.

Final app all-target Clippy with `-D warnings` passed in 7.28 s. Completed, non-running own test executables were removed before rebuilding to reserve local temporary disk space; sources, artwork, profiles, installed QA bundles and unrelated jobs were preserved. Heavy commands were serialized through `ondo`, Cargo `-j1`, test threads 1. No release pen-latency, UI frame-time, idle-CPU or competitive-parity measurement is claimed; a core-only benchmark would not measure the changed UI publication order and was not presented as one.

## Native macOS check

Native build passed in 42.43 s. The stopped cache-only QA app was updated after a live-process-path check, SHA256 `72f6f4b57cb0da9def8ca99d799ba2007651f78a35c7f4c90d27dbdc402bbabc`; `ondo wait` preceded launches. The original Documents-permission QA app stayed running and unchanged.

Starting from the 1024×768 a document, the actual OS picker opened the saved 512×320 selection-layer project. Its current colored coverage and hole appeared in both the main view and the contained Navigator image. Closing that trial returned to the larger a document. Read-only AX/screenshot observations, with no further pointer or keyboard input, showed the white Navigator automatically return together with the completed large canvas. Both aspect ratios kept the zoom row at approximately screenshot y=543 and the rotation row at y=600; the image was letterboxed within the same preview area instead of moving the controls.

The trial was closed without edits or source saves. A normal exit/restart restored only the a tab, its three original layers, Layer 2 selected, 12 px Round pen, saved/recovery-saved status, disabled Undo/Redo and a ready Navigator image. All eight baseline source hashes and QA preferences are unchanged; cache QA panic count remains zero, and the original permission-wait QA preferences still equal their earlier baseline. No permission prompt was bypassed and no unrelated job/app was stopped. The app is left open in that clean state. Native undocked Navigator, Windows/Linux, physical pen/touch and cross-monitor behavior remain unverified for this change.
