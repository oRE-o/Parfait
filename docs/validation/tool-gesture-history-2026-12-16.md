# Rejected tool gestures preserve history — 2026-12-16

Known non-edits are rejected before `reserve_pixel_headroom`. That reservation can reclaim old undo snapshots when it can then satisfy a real allocation request; its existing protection for redo and pending/current images remains intact.

Covered cases: missing reference layers for auto-select/fill; movement rounding to zero for Object/MoveLayer; locked MoveLayer/FillLayer; hidden gradient target; fewer than three lasso points; painting with Uniform(0) selection; zero-opacity line drawing; and near-zero linear/radial gradients. Raster eligibility reuses the existing guard. Actual edit reservations remain in place.

One targeted regression test passed with twelve 32×32 synthetic fixtures. Each has five distinct pixel edits and one undo, retaining both past and future entries. The test finds the actual buffer-census floor, sets a budget one byte short of the old temporary reservation, and dispatches pointer-up. It checks the full document, history row IDs/current/future markers, edit-state ID, cleared gesture and reservation, plus actual undo/redo. Finally it invokes the same reservation directly and confirms that old undo rows really are removed: this establishes that the fixture exercises the reclamation condition. This is not a separately executed pre-patch binary comparison.

The existing rectangle-selection gesture test also passed. App all-target Clippy with warnings denied passed. The first attempt had a test-only missing semicolon for a bool-returning setter; it was fixed before the passing run. No full suite or separate native UI check was run for this dispatch-only change. Rendering algorithms and artwork/settings formats are unchanged; no speedup or general no-op detection claim is made.

The gradient follow-up now rejects non-finite coordinates and squared distances below 0.01 before reservation, matching the core guard. Its two extra fixtures passed with the same test and app all-target Clippy. No-ops discoverable only after computing a result remain follow-up work. These guards cover the listed cheap eligibility checks, not all possible no-change images.
