# Compact Navigator controls — 2026-12-17

The [public Navigator guide](https://tips.clip-studio.com/en-us/articles/684) provides the comparison for lower display controls and an upright preview. Following the viewport work, Parfait's footer now offers editable percent zoom, stepped zoom, 100% and Fit, signed angle entry, rotation steps/reset and independent horizontal/vertical display flips. The two compact rows retain visible controls in narrow palettes; their preview reservation also fits a short native host. Independently drawn 1:1/flip symbols distinguish the actions, and Korean accessible names/tooltips describe their scope. Active flips stay highlighted. Preview artwork remains upright.

Zoom edits and buttons use the existing center-preserving view request path instead of assigning scale while retaining an unrelated screen-space pan. View-only commands share menu/shortcut behavior and do not create document history. Pointer ownership covers the controls' release over the canvas, including while a polyline draft is suspended. Drawing, layer movement, other tool drags, dialogs and palette move/resize states keep conflicting input disabled. The shared Rust artwork/storage formats and compositing algorithms are unchanged.

## Validation

An initial test build exhausted temporary disk space while stripping the executable. No test ran; the resulting nonexecutable stub was removed rather than executed. Completed, nonrunning own QA binaries, the failed generated test artifact and obsolete generated library archives were removed. The latter were checked against current app/test dependency fingerprints; active dependencies were preserved. The cache QA was normally closed before its replaceable binary was removed; profiles, sources, artwork and the separate permission-wait app were preserved. High-load steps remain serialized through `ondo` and Cargo/test parallelism 1.

The first executable run passed eight targeted checks (compile 1m10s, execution 0.35 s). The final command additionally checks the longest numeric display at minimum width/height and the existing compositing oracle:

```text
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait -- navigator palette_contents_fit_narrow_widths_without_changing_artwork canvas::tests::texture_updates_are_partial_for_strokes_and_full_for_external_edits --test-threads=1
ondo run cargo-run clippy --offline --locked -j1 -p parfait --all-targets -- -D warnings
```

The maximum-value layout exposed a real 3.5-point overflow at 156×60. The zoom row now reserves more width for long percent values and the rotation row uses 18-point icons in narrow content. The test clears egui texture deltas before assertions so a geometry failure does not trigger a second cleanup panic. The initial geometry assertion failed; it is not reported as a product/native crash or a passing run.

Nine checks initially passed after that geometry correction (compile 1m09s, execution 0.56 s), as did app all-target Clippy with warnings denied in 6.60 s. Native use then exposed a pre-existing interaction with the main bottom bar: rotation commands store a positive equivalent such as 355°, which the bottom bar's ±180° controls clamped to 180°. Both angle editors now read a shared signed representation without changing accumulated turns. The regression now checks the exact configured negative rotation step and the near-zero return, rather than a sine sign that could accept 180°. It also checks that displaying 355°, 397°, −355°, −397° and 540° does not mutate the stored angle.

The actual drawing UI checks commands, center-preserving slider edits and release over editable canvas with an unchanged suspended polyline, document, history state and Redo. Layout checks include 1200%/−179.9° at 156-point content width and 60-point body height as well as wider/taller hosts. Existing Navigator delivery/mapping checks and the full/partial compositing oracle are included. After the native angle finding, all nine strengthened checks passed (compile 1m10s, execution 0.58 s), app all-target Clippy passed in 7.28 s and the final native build passed in 41.72 s. These are correctness/geometry checks, not measured physical latency or rendering-performance claims.

## Native macOS

Final binary SHA256: `d8db3541e3b41d62a3e2e8cd31cd85be24815d07122ca431e593a479c4f23bf9`. Native checks used the preceding round's isolated profile and owned samples. The actual percent editor accepted `125.5`, updated both palette and main footer and resized the colored picture. Vertical flip moved the blue coverage hole to the bottom of the main view while the preview retained it at the top; horizontal and vertical buttons independently reported active state. Those observations preceded the subsequent shared-angle correction; that code does not change the flip/zoom paths.

On the final binary, the original a document's left rotation showed −5° in both editors and a five-degree tilted canvas, followed by right rotation returning to 0°. The 1:1 action changed both values to 100% and highlighted its button. Fit restored 77.9%. Saved/recovery-saved indicators remained present, both flips were off and Undo/Redo stayed disabled. The trial document was closed without saving before the correction; final QA made only view changes and normally exited.

All eight source hashes, original cache QA preferences and the separate permission-wait QA preferences match their baselines. The isolated native log has zero panics. The original cache QA was updated only while stopped and normally reopened on the final binary: one a tab, three original layers, Layer 2 active, 12 px Round pen, ready Navigator, saved/recovery-saved status and disabled Undo/Redo. It is left open. No live profile rewrite, source saves, permission changes, external AI processing or unrelated app/job cancellation occurred. Minimum geometry is headless-verified; this round does not claim physical native resize/drag, touch, multi-monitor, Windows or Linux validation.

This does not implement customizable zoom stops, Fit-to-Navigator resize tracking, a rotation slider, frame-visibility preferences or touch-specific navigation. Native physical dragging and multi-monitor behavior retain the preceding round's unverified status.
