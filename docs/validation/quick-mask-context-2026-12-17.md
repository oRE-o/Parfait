# Contextual Quick Mask guidance — 2026-12-17

The native round-62 exercise showed the entry instruction remained as a global notice after applying/canceling a mask or changing tabs. This correction follows the user's preference for quiet, compact, accurate UI guidance.

Entry no longer writes a global notification. When no notification is pending, the existing 20-point status slot derives guidance from the active document: mask editing, another layer selected, region calculation pending, locked mask/ancestor or hidden mask/ancestor. Hover text explains painting/erasing, apply/cancel/save and returning to the temporary layer. The palette's mode-label tooltip carries the same workflow. Real notices keep their existing priority, detail/copy and dismissal behavior.

No runtime hint state, timer or persistence field is added. Undo/Redo, apply/cancel, deletion, saves and document changes naturally change the hint by changing the document. Drawing, storage and history algorithms are unchanged. This is not a performance benchmark or a claim about physical pen responsiveness.

## Verification

- No new tests were added for this small UI correction. The two existing status-notice scenarios passed (compile 1m10s, run 0.24s), covering canvas rectangle/status height/zoom/pan preservation at 1440×920 and 960×640 in tabbed and legacy modes; long-message copy/close over editable artwork preserves pixels, history/Redo and subsequent selection shortcuts.
- Workspace/all-target Clippy with `-D warnings` passed in 7.09s. Serial offline native build passed in 41.64s. Final-crate local `-C strip=none -C link-arg=-Wl,-S` avoids the extra objcopy output under disk pressure; repository profiles are unchanged.
- Native macOS SHA-256: `2c8667cfb2a4a751a323fb468fa285817f0a6cf7051aa06962abdddbdd0e1774`.
- In the owned saved 512×320 fixture, entering Quick Mask showed the contextual footer without a dismissible notice. Switching to the other a document restored its ordinary navigation hint; returning restored mask guidance. Selecting the artwork showed “다른 레이어 편집 중”; the palette's return control restored mask-edit guidance.
- Locking the temporary layer showed “잠금 상태”; Undo restored normal mask guidance. Its eye icon showed “표시 꺼짐”; Undo restored normal guidance. Cancel removed it, Undo restored it and Redo removed it again. These changes retained the same main drawing extent/100% view rather than adding a new notice row.
- A real selection-layer restore notice remained visible when entering Quick Mask. Dismissing that notice exposed live mask guidance. Thus mode entry no longer replaces an existing notice; an actual storage-error injection was not required or performed for this UI check.
- Returned the fixture to its saved history state, closed its tab and normally quit the isolated QA. Normally quit the clean original QA, installed the identical verified build and reopened its original a tab: three layers, 12 px pen, 77.9%/0°, no flips/fitting, saved/recovery saved and Undo/Redo disabled. Ten owned source hashes and both original QA preference baselines remained unchanged; relevant logs have zero panics. The permission-blocked RecentQA remained untouched.

Native accessibility snapshots can lag frame changes and some custom AX clicks only hovered. Only subsequently observed states count as native verification. Pending-calculation guidance, ancestor-only lock/visibility, extremely narrow native layouts, floating palettes, other OSes and physical pen/touch were not separately exercised in this pass.
