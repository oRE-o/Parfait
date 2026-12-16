# Native palette accessibility — 2026-12-16

## Observed before the change

On macOS 15.7.5 / Apple M1, ParfaitRecentQA's independent color wheel window was drawn normally. Its accessibility tree contained only the native window and app menu; the wheel, color selectors, header buttons and context menu were absent. The root window exposed its controls normally. This was checked after opening the window and again after focusing it; it was not just its first frame.

The native palette visibly used 40% inactive opacity and returned to full opacity with the pointer in its header. The context menu could dock it back left using screenshot coordinates. The QA preference was restored to 100%. This does not establish hover-versus-keyboard-focus separation, OS window-to-window drag docking, multiple monitors or tablet behavior.

## Change and provenance

The pinned eframe 0.36.2 Glow integration initialized AccessKit only for its root viewport. Its existing event dispatcher already routed accessibility events by window ID. The patch retains the event-loop proxy and initializes an adapter on each secondary viewport's winit state if none exists; repeated window updates reuse the adapter. Secondary windows stay hidden during creation/configuration until the adapter is attached, then honor the original requested visibility. Root initialization and rendering/compositing are unchanged.

The vendored archive SHA-256 was verified against the existing Cargo.lock. The working registry sources were byte-for-byte equal to that archive. Only one vendored Rust file changes; the complete [patch](../../vendor/eframe/PARFAIT-PATCH.diff), [provenance](../../vendor/eframe/PARFAIT-PATCH.md) and exact upstream commit's MIT/Apache licenses are included. The app also embeds the MIT notice. No registry cache is modified; clean builds use the checked-in Cargo patch. No dependency versions are upgraded.

## Verification

- Corrected native development build passed (44.41 s); an earlier 44.24 s draft build and 38.80 s notice follow-up preceded the lifecycle correction. The final binary includes the preceding raster-combine eligibility fix 22a338a and embedded MIT notice.
- Existing header context-menu test passed for brush and tool palettes (56.15 s compile; 0.18 s execution). This covers the app command route, not the native adapter.
- Final app/core all-target Clippy passed with `-D warnings` after the lifecycle correction (10.33 s), one build job. The earlier draft had also passed (10.14 s), which did not prove native correctness. Formatting/whitespace checks passed.
- Corrected native color window exposes its header/buttons, wheel and three color selectors. Actual transparent-color selection and main-color restoration passed. Its context menu and opacity slider are exposed; changing 100% → 40% and back worked.
- Color palette → dock left → independent again passed. Closing its native × and restoring it through Window → Color wheel also passed with controls exposed (three color-window generations).
- Native Tools window exposes all tool/color buttons. Eraser → pen switch and returning to the tool rail passed. Round pen 12 and main color were restored; all four synthetic document tabs and 128×96 active fixture remained.
- Native merge follow-up: create an empty raster above the synthetic fixture, observe Merge Down enabled beside native Paper, merge through the actual layer-palette button, Undo merge, Undo new layer. The original two layers and selection remained; Undo was then empty and Redo contained the two QA edits. This is a native command/layout check, while exact pixels/recovery are covered by the preceding focused tests.
- Help → third-party notices exposes the eframe disclosure; expanding it displays the embedded MIT notice. Escape closes the notice.
- QA log stayed at the one deliberately captured draft panic (4,809 bytes) throughout the corrected checks; no new panic was logged. Normal exit with an independent color palette at 40%, followed by restart, restored the independent native window and its exposed controls. Cmd+grave switched to that window and its slider still read 40%. It was restored to 100% and docked left. All four tabs, Round pen 12, selection and original layer structure remained; Undo/Redo were both empty after normal restart and there was no unexpected-exit notice. History remains session-only.
- No full test suite or release performance workload is needed for this initialization-only fix. No rendering/pen latency improvement is claimed. Windows/Linux and the unused WGPU backend are unverified; the WGPU backend was not changed.

## Native failure caught before commit

The first draft attached the secondary adapter after applying the visible builder. Native opening exited with the AccessKit panic that the adapter must be created before a window is first shown. A second run captured the panic and stack in the QA-only log; no user artwork was used. A unit/header test and Clippy had passed and did not establish native correctness. The draft was never committed or pushed. The fix now applies an initially hidden builder and restores requested visibility only after attachment. The corrected build and native open/close/reopen checks above pass; final static checks and normal restart/persistence also pass. The later exact manifest-version pin was checked with offline locked Cargo metadata; it does not change the compiled dependency version.
