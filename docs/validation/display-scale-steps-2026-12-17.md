# Editable display-scale steps — 2026-12-17

CSP's public [Canvas preferences](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm) describe a scale list with Add, Delete, Change and restoration of defaults. That public workflow is the comparison; Parfait's implementation and defaults are independently authored.

Environment Settings → Canvas and immediate Display Settings share a compact list editor. It sorts 2–32 unique percentages, accepts two decimal places within the existing 0.78%–3200% view range, selects the result and scrolls it into view. Duplicate/invalid changes leave the list intact. Deletion keeps at least two entries, and the list has its own default-reset action. Environment Settings keeps its existing Apply/Cancel draft boundary; Display Settings applies immediately. Reopening the latter resets its editor selection so it cannot point at a different entry after changes through the other dialog.

Menu/shortcut, Navigator/footer zoom buttons and Zoom-tool clicks use the next configured step in the requested direction. Large queued deltas saturate within the list; an explicitly entered value beyond its endpoints never jumps in the opposite direction. Zoom-tool clicks retain their pointer anchor under rotation/reflection. Wheel, pinch, drag zoom and numeric inputs retain continuous scaling. The list does not constrain those controls or automatic fitting.

The default steps include 25, 33.3, 50, 66.7, 100, 150, 200 and 400 percent. They replace the former fixed 1.2 multiplier for stepped actions. Settings version 43 protects custom lists from older applications. Version-42 and older settings retain their other values and receive defaults; invalid, duplicate, undersized or oversized lists are rejected without replacing the original preference file. The bounded fixed-size value stores no unused JSON entries. Artwork, native project format, pixel processing and History are unchanged.

## Checks

Three new focused scenarios and six relevant existing scenarios passed. The new checks cover bounded serde/rounding/atomic edits/directional steps; the 280-point compact editor's Add/Change/Delete/default/error/minimum behavior and selected-row visibility; actual commands and pointer-anchored Zoom tools, local preference reopening, separate document views and unchanged artwork/history. Existing checks cover keyboard zoom without UI scaling, fitting, wheel/pinch anchoring, preferences/migration/refusal and settings cancellation.

The first editor checks exposed horizontal button overflow and then checked the selected row before its scroll animation had rendered. Explicit pane widths/wrapping correct the former. A small standalone copy using the real theme reproduced the scroll sequence, and the test allows its request, animation and rendered frames before checking visibility. Earlier failures are not counted as passes. Final application test compilation took 1m27s; the final nine checks passed serially. Format checking and workspace/all-target Clippy with warnings denied passed (Clippy 26.55s).

The first native link exhausted local scratch space after Clippy recreated a large check-only metadata file. With no compiler running, only that regenerable metadata and this failed build's object files were removed before a serial retry. No artwork, application profile or unrelated build output was removed.

## Native scope

The final serial native build passed in 49.29s after the documented scratch cleanup. SHA-256: `0137a563feb452289f7491e0d14c964d9abec49900001aa3e399e6a8ab0cc179`. `ondo wait` preceded launches.

In the isolated macOS QA, Environment Settings → Canvas showed the compact list and controls. Adding 125 selected and visibly centered it; changing to 133.33 and deleting restored the default list. A separate 125 draft was canceled, and command zoom still moved 100→150. Adding 125 and confirming changed 150→125→100 through shortcuts, then the footer button moved 100→125. Direct Navigator entry accepted 130, and its plus button moved forward to 150. After normal quit/restart, 100→125 still worked. The immediate Display Settings dialog showed the same custom list; its list-only reset removed 125 without changing other display preferences.

Returned the isolated document to 77.9%/0° with no fitting/flips and empty Undo/Redo, normally quit it and the clean original QA, installed the identical verified build and reopened the original a document. It retained three layers, 12 px pen, file/recovery saved and empty Undo/Redo. Ten original source hashes were unchanged. Both tested profiles changed only by schema 43, default zoom levels and serialization of previously absent Navigator visibility fields as their existing default true values; all prior values were preserved. The permission-blocked RecentQA preference baseline was unchanged, and both relevant native logs contain zero panics.

Native AX snapshots sometimes lagged the displayed frame; subsequent observed states establish the results. No end-to-end latency or competitive performance claim follows from these functional checks. Other OSes, floating palettes and physical tablet/touch input require separate execution.
