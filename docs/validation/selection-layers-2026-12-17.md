# Persistent selection layers — 2026-12-17

## Public reference and behavior

The [public CSP selection-layer manual](https://help.clip-studio.com/en-us/manual_en/330_selection/Selection_Layers.htm) describes storing a selection in the layer palette, editing it with drawing tools and loading it repeatedly. The installed, already-running CSP also displayed its compact palette layout and the Selection menu entries 선택 범위 스톡 / 스톡에서 선택 범위 복구 with no drawing open; no CSP document, preferences or authentication were changed. Parfait independently implements this workflow; no proprietary code, artwork or implementation details are used.

- Select → 선택 범위를 레이어로 저장 creates a named coverage-only layer above the active layer or inside the active folder. The current selection remains present. A selection icon and a single coverage thumbnail identify the layer without a textual type prefix.
- A regular pen, eraser or the supported fill tools edit the stored channel independently of the current selection. Existing brush pressure, tip, spacing and opacity behavior is reused. Color blending and other unsupported mask tools remain explicitly refused.
- Double-clicking the thumbnail, its context menu or Select → 선택 레이어에서 선택 범위 복구 restores the coverage without removing the saved layer. The drawing layer must then be selected for artwork painting. Save, edits and restore participate in ordinary Undo/Redo.
- The active visible selection layer uses a forward coverage tint, green by default or its palette label color. Hidden ancestors hide the automatic tint; locking prevents edits without hiding the tint. Only the active selection layer is shown as this overlay. It never changes the artwork RGBA.
- Coverage occupies one channel with uniform compression and shared copy-on-write dense buffers. It counts toward logical/open-document/retained/snapshot limits. Required coverage, fixed Normal/100% opacity and incompatible role/mask changes are validated. Refusal must preserve the drawing and Redo.
- Parfait files containing selection layers use snapshot/database version 13. Documents without them retain their existing v10/v11/v12 encoding. Readers reject future v14, and a corrupt latest v13 snapshot can fall back to an earlier valid generation. PNG/JPEG/PSD artwork excludes selection layers; the export dialog explains the native-file requirement. PSD alpha-channel exchange is not implemented.

Quick Mask remains separate and unimplemented: a temporary layer, conversion on exit and conversion on save are not fulfilled by a persistent layer or by selection pen alone.

## Correctness and storage checks

An initial broad Cargo test invocation also built unrelated debug examples and failed before test execution with LLVM `No space left on device`. Only regenerable, non-running Parfait debug binaries/examples were removed after checking live process paths. No user files, sources, profiles or other jobs were removed or stopped. Tests were then restricted to the relevant library/binary targets and run sequentially through `ondo`, Cargo `-j1`, test threads 1. A newly unused helper warning in the example was corrected by routing its normal-mask path through the shared tint entry point; its independent pixel oracle remains intact.

- Core: 9 passed, compile 21.27 s, run <0.01 s. Three new scenarios cover fourteen blend modes, flat/Through folders, a selection node between a base and clipped layer, full/export/partial pixels, stable-ID picking, shared coverage identity, repeated load/history, pen/erase/fill/cancellation, canvas rotation and a 4096² logical limit without large allocations. Six existing normal-mask brush regressions also passed.
- Storage: 6 passed, compile 19.31 s, run 0.24 s. Uniform/dense v13 round-trip, exact serialized budget, read-only load, corrupt-latest fallback, native v10/v11/v12 preservation, v14 refusal and layered/flat PSD artwork equivalence.
- App: 10 passed, compile 2m42s, run 0.40 s. Real command/draw_ui/thumbnail preparation, pen and asynchronous fill publication into coverage, restore/history, memory denial with preserved Redo, partial forward tint/custom color/alpha and relevant color-gamut/region regressions. A subsequent focused check covers ancestor visibility, shared-buffer history reservations and one-channel brush reservations separately.
- Core/storage/app all-target Clippy with `-D warnings` passed in 13.92 s before the final app-only ancestor-visibility adjustment. Final focused/Clippy/native checks are recorded below when complete.

The added folder-visibility scenario initially failed (focused run: 1 passed, 1 failed; compile 1m24s): the new traversal incorrectly checked the ancestor folder's optional mask when reaching the root. It now checks the active selection layer's required channel after verifying the entire visible path. This was a product correction, not an assertion relaxation. Selection-layer brush history also uses its one-channel reservation and Korean display label; save/Replace restore reserve no additional pixels because they share already charged coverage buffers.

The final focused run passed all 4 scenarios (compile 1m11s, run 0.27s): both selection-layer scenarios, including the visible locked parent and hidden parent/own-layer cases, and two existing history-palette cursor/keyboard/label regressions. The drawing scenario also asserts that the stroke reserves one channel rather than a full-document edit buffer.

```text
ondo run cargo-run test --offline --locked -j1 -p parfait-core --lib -- selection_layers::tests layer_mask::paint::tests --test-threads=1
ondo run cargo-run test --offline --locked -j1 -p parfait-storage --lib -- selection_layer_tests native_tests migration_tests::unsupported_database --test-threads=1
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait -- selection_layers::tests mask_area::tests image_edit::color_gamut::tests region_tools::tests::async_regions_publish --test-threads=1
ondo run cargo-run run --release --offline --locked -j1 -p parfait-core --example selection_layer_bench
```

## Release CPU composition workload

M1 MacBook Air, macOS 15.7.5, Rust 1.99.1, release build, local CPU only. Other work was present on the machine; high-load commands were serialized and thermally gated with `ondo`. The workload alternates nine full compositions with and without eight saved coverage layers and checks every result byte against the artwork-only oracle. Both variants are from the same tree, not a temporal before/after performance comparison. Partial output is a centered 64×64 region. Build took 9.52 s. Listed p95 is the nearest-rank ninth (maximum) sample; nine samples do not characterize production tails.

| Size/folder | Art full median/p95 ms | With selection layers median/p95 ms | Art 64² median/p95 ms | With selection layers 64² median/p95 ms |
| --- | ---: | ---: | ---: | ---: |
| 512, flat | 4.1555 / 6.9939 | 4.5548 / 8.1816 | 0.0703 / 0.1473 | 0.0709 / 0.1326 |
| 512, Through | 6.1346 / 6.3894 | 6.1066 / 6.4328 | 0.1043 / 0.1082 | 0.1001 / 0.1043 |
| 2048, flat | 54.3428 / 55.7807 | 54.2421 / 55.8333 | 0.0654 / 0.0699 | 0.0548 / 0.0578 |
| 2048, Through | 97.9057 / 100.1847 | 97.4745 / 100.3768 | 0.1153 / 0.1201 | 0.0995 / 0.1033 |

Checksums, in the same order: `96351087072032`, `109535632060208`, `24666056393327637`, `28041236791555714`. Removing coverage-only nodes shares the original artwork buffers and preserves clipping order. This does not measure texture upload, GUI frame time, physical pen latency or comparative CSP/Photoshop speed. Full large-canvas composition remains a cost.

## Native check and remaining scope

Final all-target Clippy passed in 7.01 s; native build passed in 42.39 s. The stopped cache-only QA app was updated after checking its process path, SHA256 `c511f8caf28f594d3de469c59bdc44d185066ac5312bb3a778e54857d1933c1a`. `ondo wait` preceded each launch. The unrelated original Documents-permission QA app was neither stopped nor updated.

On macOS the generated 512×320 color-block PNG was opened in a separate tab. Cmd+A and Select → Save created a single coverage thumbnail and selection icon; invalid opacity/blend/role/mask controls were disabled. After Cmd+D, a 30 px hard eraser produced an untinted blue hole while the original artwork remained visible. One Undo restored the tint; one Redo restored the hole. Double-clicking the coverage thumbnail restored the outer and hole selection boundaries and displayed Korean guidance to choose an artwork layer. The palette color control changed the tint to orange `#DC9853`; selecting the artwork thumbnail showed the original untinted red/green/blue artwork and retained the hole boundary. Pen was restored to its original 12 px profile.

Save As wrote only a new cache-local `round52-selection.parfait`. A separately observed selection-target change was followed by Cmd+S before normal exit. SQLite inspection confirmed user_version 13 and latest revision 22 with the SNAP13 header (983,341 uncompressed bytes). Normal restart restored the three-layer trial, orange coverage display, erased hole and exact selection boundary, with file/recovery saved and empty Undo/Redo. The saved trial was closed normally; a further normal exit/restart restored only the original a tab, three original layers, Layer 2 selected, Layer 1 draft and locked Paper, 12 px Round pen, saved status and empty Undo/Redo. The app is left open in that state. Native fill/parent-hide checks were covered by targeted tests rather than counted as manual GUI observations.

All seven original source-file hashes are unchanged. Cache QA preference differences are limited to recent_files, and the original permission-wait QA preferences still equal their earlier baseline. Cache QA native panic count remains zero. No permission prompt was bypassed, original artwork saved over, live executable replaced or unrelated job stopped. The pre-existing Documents-permission cleanup item remains separate. Windows/Linux, physical pen/touch, multiple simultaneously tinted selection layers, PSD alpha-channel exchange and Quick Mask are not verified or claimed complete.
