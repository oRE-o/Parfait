# Independent size/opacity pressure — 2026-12-16

## Scope

Size, opacity and fixed-spacing responses can be edited separately. Opacity has a 0–100% minimum, applied only when its pressure option is enabled. Global device calibration remains separate. This is independently authored behavior based on the public [brush customization workflow](https://help.clip-studio.com/en-us/manual_en/240_brushes/Customizing_brush_tools.htm); it is not a claim about CSP internals or identical output.

Missing `opacity_curve` retains the former shared response. Editing size first freezes that inherited opacity response; editing opacity leaves size/spacing unchanged. Opening the editor is a no-op. Preferences v29 and portable brush v9 carry the new values and read all earlier supported versions. The artwork format is unchanged. Older applications may reject the new settings/brush versions rather than silently dropping the new response.

## Core and legacy rendering

Two targeted core tests passed: independent diameter/strength/cap behavior, unchanged legacy versus explicitly detached response pixels across five operations and two opacity modes, invalid minimum rejection, and the floor/cap in actual layer-mask painting.

[Raw release results](independent-pressure-release-2026-12-16.json) compare a retained executable built with the 6e551a7 core and the added pressure workload against the new core. Source and executable SHA-256 values identify the exact code. Both use the same extended benchmark. There are three fresh processes per executable per pressure mode, alternating order, with 25 strokes per operation/mode per process. A 512×512 synthetic RGBA layer uses a fixed 0/128 selection, five brush operations and PerDab/PerStroke modes. The pressure case varies pressure over a five-point legacy response. Document cloning and pixel hashing are outside the timed stroke loop.

All 20 case digests and scratch capacities match in every run. Median-of-run-medians CPU time ranges from 0.765× to 1.056× the former time without pressure and 0.795× to 1.012× with legacy pressure. Median-of-run-p95 ratios are 0.765×–1.056× without pressure and 0.785×–1.083× with legacy pressure (nearest-rank sample 24 of 25). This small tail sample does not establish a stable p99. These data establish no material regression in this small workload; they do not measure the extra curve cost of a newly configured independent response, app frame time, GPU uploads, pen hardware latency, memory working set or CSP/SAI parity. Other Mac work can affect timings. Hash equality here supplements the direct byte comparisons in core tests.

Command:

```sh
~/.local/bin/ondo run /Users/oreo/Documents/ChatGPT/parfait-research/cargo-run \
  run --offline --locked --release -p parfait-core --example selection_bench -j 1 \
  -- --selected --pressure
```

Omit `--pressure` for the pressure-disabled case. Raw results include all output, case timings, checksums, scratch capacities and environment details. Hardware: Apple M1, macOS 15.7.5. The comparison driver ran the already-built executables sequentially under one `ondo run`.

## App verification

Four targeted app checks passed: actual opacity-graph pointer input preserves size/spacing and survives save/restore/restart; adding a curve point keeps Close visible at 960×640; Escape dismisses the child before the details window and preserves saved responses; legacy five-sample preferences migrate while independent opacity/floor and arbitrary size handles survive group switching, portable v9 serialization, preset restore and restart. The latter also replaces a stale hardcoded preference-version assertion with the current version constant.

App/core all-target Clippy with warnings denied passed. The native development build completed and the isolated RecentQA app was normally quit/relaunched after `ondo wait`; four synthetic document tabs, the 128×96 active fixture and its selection were recovered. Undo/Redo stacks are session-only and were not claimed to survive relaunch.

Native macOS checks:

- Opening the opacity editor showed pressure disabled, minimum 0%, and the original two-point response.
- Enabled opacity pressure, selected Soft, and entered 20 through the actual number editor. An AX `setValue` attempt alone did not update the number; ordinary click/keyboard entry did. The final screen and AX state showed 20% and five points.
- Opened Size: its original two-point response and 5% minimum remained. Changed only Size to Hard; reopening Opacity still displayed the Soft curve above the diagonal and minimum 20%.
- Restored the saved brush through the palette. Opacity returned to disabled / minimum 0% / two points. Merely reopening and closing did not enable the Modified/Restore state.
- The detail Pressure category exposed separate Size / Opacity / Spacing tabs; Opacity and Spacing switched normally. Close/Escape remained available. Finished with Round pen size 12, the saved preset restored, all modals closed and all four test tabs intact. No artwork was painted or exported during this check.

Actual tablet pressure, Windows/Linux and native vector-pen input were not verified. No full suite was requested or run.
