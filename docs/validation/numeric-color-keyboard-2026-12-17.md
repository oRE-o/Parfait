# Color-draft keyboard confirmation — 2026-12-17

The [numeric ink draft](numeric-color-settings-2026-12-17.md) initially required the visible apply button after committing a field. A fresh, unmodified Enter now confirms it when no field owns that key; Enter in a numeric/HEX field only commits that field. Escape still cancels. The hint and tooltip explain the two steps.

The dialog captures Enter events before widgets consume them, reads focus/lost-focus from its actual inputs, and gates both default submission and Enter-triggered button activation. Held-key repeats and modified Enter do not submit. Mouse clicks, Space on a focused action and accessibility actions keep the ordinary button path. Invalid HEX still prevents confirmation. No drawing, preference schema, stroke or recovery algorithm changes.

## Verification

The two existing focused color scenarios passed after extending the real UI case with field commit, held Enter, Shift+Enter and a fresh confirmation. They retain both ink slots, minimum-workspace bounds, invalid drafts, typed HEX, original restore, cancellation, local reopening and unchanged artwork/history. Final test compilation took 1m11s; execution took 0.37s. The first repetition fixture released Enter before requesting a repeat. A small independent egui probe confirmed that egui derives repeat from held-key state and converts that sequence into a fresh press; the corrected check keeps Enter down. Earlier failures were not counted as passes.

Workspace/all-target Clippy with warnings denied passed in 20.66s. Format/diff checks passed. Final serial native build passed in 42.28s, SHA-256 `d834e2b6833fc9f359f37bb69a3fca7dc4b576636494021b863e2aef9222174d`. Heavy work was sequential under Ondo, retaining a brief wait for another heavy job; no job was terminated.

In the macOS trial, typed #28AA55 followed by a 700ms held Return kept the draft open with RGB40/170/85. Shift+Return also kept it open; a new Return applied the ink. Reopening, typing #2E2B36 and pressing Return once retained the draft; a second Return restored the exact old ink. Invalid #GGGGGG remained open and unapplied after two Returns, and Escape canceled it. These actions preserved file/recovery-saved status and disabled Undo/Redo.

After normal trial/original shutdown, the identical final build was installed and the original a document reopened at 77.9%/0°, three layers, 12 px pen and original main/HSV selection. Ten source hashes and both preceding preference baselines were unchanged. The independent-window exercise's owned trial-only workspace restoration and alpha observations are recorded [separately](native-palette-ink-and-opacity-2026-12-17.md). Temporary diagnostics and their launch environment are absent from final source/executables. Physical cross-window drops, actual desktop blend appearance, screen readers, IME-specific confirmation and other platforms remain separate verification.
