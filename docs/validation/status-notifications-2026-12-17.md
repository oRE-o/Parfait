# Stable canvas notifications — 2026-12-17

The preceding selection-layer native exercise exposed a usability problem: a restore/save notification inserted an extra row above document tabs, reducing the canvas viewport and moving the visible drawing and rulers. The fix follows the user's fixed main-toolbar/canvas/bottom-adjustment-bar direction. It is independently authored and does not claim to reproduce CSP's internal notification system.

Notifications now share the existing bottom adjustment bar. The message stays on one truncated line, with a Korean close control and an “알림” menu for the complete selectable text, bounded-height scrolling, exact text copying and dismissal. Opening or closing a notice does not insert a row above the tabs. The legacy single-document strip uses the same status presentation; the empty-document screen retains its existing informational label. Notices remain manually dismissible and are not automatically cleared by a timer. Zoom/rotation controls and their keyboard behavior remain available.

## Targeted checks

An initial app-only test build failed before running tests when rust-objcopy/fingerprint output ran out of local disk space. After confirming live process paths, only regenerable, non-running Parfait debug binaries, obsolete own-crate libraries and old failed object files were removed (17 paths, 77 MiB logical; approximately 54 MiB additional filesystem free space). Original files, profiles, running apps and unrelated work were preserved. The same target was retried rather than launching duplicate builds.

The first completed run passed the expanded-message case and failed a narrow-layout status-slot assertion: an empty slot with no hint content collapsed to zero height. The slot now explicitly reserves 20 logical pixels, keeping its size stable when messages arrive or disappear. The input scenario was also strengthened to put popup buttons over actual editable artwork at 12× zoom, rather than only over the surrounding canvas board.

Final command:

```text
ondo run cargo-run test --offline --locked -j1 -p parfait --bin parfait -- status_notice::tests --test-threads=1
```

Both scenarios passed, compile 1m09s, run 0.25 s:

- Actual draw_ui at 1440×920 and 960×640, for tabbed and legacy modes: short/multiline-long notices and actual dismissal preserve the canvas rectangle, status slot height, zoom, pan and document pixels/state.
- A bounded popup with a long Korean message copies the entire original text exactly; copy and close occur over editable artwork without painting or changing the history cursor/Redo. The popup and controls fit the viewport and closing restores the same canvas rectangle.

A follow-up added an actual primary Select All key after popup dismissal, then Undo back to the original document. Its first rebuild again exhausted temporary disk space during stripping and produced a non-executable output; no tests ran. The stopped generated native build copies, the failed test output and two completed library-test executables were removed, while the installed QA bundle was preserved. The same two scenarios then passed with the added shortcut check (compile 1m09s, run 0.24 s). Final all-target app Clippy passed in 5.01 s. No product code changed after the verified native build.

This is a UI layout/input correction. No drawing compositor, storage format or brush algorithm changed, and no pen-latency/frame-time performance claim is made. Native Windows/Linux, physical pen/touch and arbitrary extreme window sizes remain unverified.

## Native macOS check

App all-target Clippy passed in 6.65 s and the native build passed in 41.14 s. The stopped cache QA bundle was updated only after a live-process-path check, SHA256 `46cf1aa58261b286cf8e85fd071948fa3619171f95d5625e4551764a49e32a63`. The original permission-wait QA app stayed running and unchanged. Launches were thermally gated with `ondo wait`.

The saved round52 v13 project was opened through the actual file picker, preserving its coverage layer, display color and selection hole. Before and after thumbnail double-click restoration, the drawing stayed at the same visible 990,684 screenshot-pixel origin with the same 1024×640 displayed extent; tabs and rulers did not move. The message appeared in the existing footer. “알림” opened a readable menu with full text, copy and close controls; dismissing it restored the navigation hint without moving the picture. Copy was verified through egui output rather than altering the native system clipboard.

One Cmd+W immediately after dismissing the popup did not visibly close the trial; the explicit tab-close control did. This is not counted as a successful native keyboard check. A focused follow-up checks that primary shortcuts return after popup dismissal. During cleanup the original canvas rendered correctly once its asynchronous result arrived, but the navigator preview remained absent after the tab switch; its controls stayed at the top of the palette. This separate preview/layout issue is a follow-up, not claimed fixed by the notification change.

All eight baseline source files remain byte-identical, QA preferences have no changes and cache QA panic count remains zero. The original Documents-permission QA preferences still equal their earlier baseline. No original save, permission bypass, unrelated app termination or active executable replacement occurred. A final normal exit/restart restored only the original a tab, all three layers and saved/empty Undo/Redo status, the 12 px Round pen and navigation hint. The navigator image was present again after restart; the tab-switch preview issue remains a follow-up. The app is left open in this clean state.
