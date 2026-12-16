# Selection launcher — 2026-12-16

The launcher places eleven existing commands near the transformed selection bounds: deselect, crop, invert, expand, shrink, clear inside/outside, cut, copy, scale/rotate and fill. Each uses the normal command dispatcher and disabled reason. Settings choose visibility and a flat order; native brush/color tools, tone creation, hierarchical groups and custom icon images are outside this implementation. Cut and Copy remain individual commands, not the combined cut/paste and copy/paste functions described in the [public CSP guide](https://help.clip-studio.com/en-us/manual_en/330_selection/Selection_Launcher.htm).

A grip moves the bar within the canvas. Settings reset its position. Escape during grip drag restores the default anchor. Manual position survives edits of an existing selection; a new replacement-selection gesture, Select All, deselection, document change or dimensions change resets it. Position is session-only. Empty but active selections retain access to Deselect. The bar hides while drawing, selecting, manipulating palettes or editing dialogs. The input admission runs before raw canvas events and retains ownership through release; precise button hit checks prevent nearby canvas presses from activating commands.

Bounds are cached by document/session, dimensions and selection identity. A Weak reference identifies dense coverage without holding its pixel buffer alive. The transformed bounding box and anchor account for pan, rotation, flipping and zoom; wrapping and viewport constraints bound the bar. Preferences v30 stores visibility, eleven enable flags and a validated permutation of item indices. Older settings default to the enabled standard configuration; artwork format is unchanged.

Verification so far:

- Targeted real-canvas PointerButton events for Copy/Deselect, original pixels/no stroke, Deselect/Undo, repeat-frame bounds reuse, settings persistence/restart and invalid ordering rejection passed.
- A follow-up added a compact-width assertion and passed with the same input test.
- Twelve gesture-history cases, menu catalog validity and legacy/invalid display preference checks passed.
- A stale menu-count assertion also covering earlier selection-menu additions failed first. It was replaced with a navigation-size budget; duplicate labels, unsupported command references, depth and action/plan separation checks remain.
- The dense, nonuniform rectangular-coverage identity variant also passed, including cache reuse, compact width, Copy/Deselect and restart. The initial variant used Uniform(255). Final app all-target Clippy passed with warnings denied. Actual native layout/drag/command-dialog review remains pending.

No rendering algorithm, release-speed, physical tablet or cross-platform parity claim is made by these checks. Native QA and any resulting fixes will be recorded before considering the UI review complete.
