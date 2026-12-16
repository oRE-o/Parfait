# Selection launcher — 2026-12-16

The launcher places eleven existing commands near the transformed selection bounds: deselect, crop, invert, expand, shrink, clear inside/outside, cut, copy, scale/rotate and fill. Each uses the normal command dispatcher and disabled reason. Settings choose visibility and a flat order; native brush/color tools, tone creation, hierarchical groups and custom icon images are outside this implementation. Cut and Copy remain individual commands, not the combined cut/paste and copy/paste functions described in the [public CSP guide](https://help.clip-studio.com/en-us/manual_en/330_selection/Selection_Launcher.htm).

A grip moves the bar within the canvas. Settings reset its position. Escape during grip drag restores the default anchor. Manual position survives edits of an existing selection; a new replacement-selection gesture, Select All, deselection, document change or dimensions change resets it. Position is session-only. Empty but active selections retain access to Deselect. The bar hides while drawing, selecting, manipulating palettes or editing dialogs. The input admission runs before raw canvas events and retains ownership through release; precise button hit checks prevent nearby canvas presses from activating commands.

Bounds are cached by document/session, dimensions and selection identity. A Weak reference identifies dense coverage without holding its pixel buffer alive. The transformed bounding box and anchor account for pan, rotation, flipping and zoom; wrapping and viewport constraints bound the bar. Preferences v30 stores visibility, eleven enable flags and a validated permutation of item indices. Older settings default to the enabled standard configuration; artwork format is unchanged.

Verification so far:

- Targeted real-canvas PointerButton events for Copy/Deselect, original pixels/no stroke, Deselect/Undo, repeat-frame bounds reuse, settings persistence/restart and invalid ordering rejection passed.
- A follow-up added a compact-width assertion and passed with the same input test.
- Twelve gesture-history cases, menu catalog validity and legacy/invalid display preference checks passed.
- A stale menu-count assertion also covering earlier selection-menu additions failed first. It was replaced with a navigation-size budget; duplicate labels, unsupported command references, depth and action/plan separation checks remain.
- The dense, nonuniform rectangular-coverage identity variant also passed, including cache reuse, compact width, Copy/Deselect and restart. The initial variant used Uniform(255). Final app all-target Clippy passed with warnings denied. Native layout/drag/command-dialog evidence is recorded below.

No rendering algorithm, release-speed, physical tablet or cross-platform parity claim is made by these checks. Native QA and the resulting input/eligibility/layout fixes are recorded below.

## First native review and follow-up

The own RecentQA app was normally restarted with the new binary after `ondo wait`. Four synthetic tabs and the original 128×96 selection recovered. The compact bar appeared directly below it. Copy left the image/Undo unchanged; Expand opened the existing selection editor and Cancel returned to the bar; Deselect removed it and Cmd+Z restored the selection and bar. Settings hid Crop, moved Deselect down and restored the default configuration successfully.

Two issues were found: Clear was disabled by an existing core restriction on unrelated native paper, and native automated grip drag did not visibly move the bar. Settings also opened at the upper-left with uneven arrow columns. The core clear eligibility and fractional pixels/paper/ancestor-lock checks were fixed and passed. A follow-up actual-canvas test now includes native paper, opaque pixels, Clear/Undo, and a complete grip press/move/release in one input batch; it passed after fixing an input-lock reentry error in the draft implementation. The handler reuses the canvas event slice instead of duplicating input data. Settings now have a centered initial position and aligned columns. Final app/core all-target Clippy passed. Native verification of these follow-ups remains pending; the first failed drag attempt is not counted as a pass.

## Follow-up native result

After the follow-up build and normal restart, Clear was enabled on the synthetic native-paper document, removed only the selected raster region, and Undo visibly restored the red fixture/hole and selection. A repeated native grip drag now moved the bar down/right while leaving the document and Undo/Redo unchanged. Position Reset returned it under the selection. Settings opened near the center with aligned arrow columns. The final visual pass confirmed left-aligned checkbox labels and fixed arrow columns in the centered settings window. View-menu hide/show and opening Settings also worked. Finished with the default configuration, original selection, Round pen size 12 and all four synthetic tabs intact.

No actual tablet, Windows/Linux, multi-monitor edge case, Escape-during-native-drag, or all eleven commands was exhaustively verified. The earlier native Copy/Expand/Cancel/Deselect/Undo/settings-hide/reorder/reset checks and automated settings restart test remain the supporting evidence for those routes.

The last label-only adjustment was rebuilt and visually checked without adding mirror tests. Final app/core all-target Clippy also passed after that adjustment. No pending build or test remains for this implementation. The runtime app is left open with all dialogs closed and the saved default launcher composition visible; native undo history remains session-only.
