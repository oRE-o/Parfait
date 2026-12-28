# PSD interoperability

Parfait uses independently authored Rust code based on the [Adobe public file format](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/). PSD exchange does not run Photoshop, embedded scripts, plug-ins or network services. Keep the original PSD and save editing work as `.parfait`.

## Opening

Use **파일 → 열기…**, Command/Ctrl+O, recent files or the bounded file-drop queue. PSD is decoded by one cancellable background worker. A review shows the actual selected result over a transparency checker, original dimensions, layer count, warnings and two choices when available:

- **레이어 유지** retains supported raster layers, folders, Unicode names, visibility, opacity, locks, clipping, label colors, supported blend modes and pixel masks. Text with cached pixels can be imported as raster appearance only when the stored merged image confirms the result; it does not become editable text.
- **통합 이미지** opens the PSD's stored compatibility composite at its original size. The original separate layers are unavailable; the merged raster remains paintable. This is the offered path for unsupported effects, adjustment/fill layers, vector masks, smart objects, special blend settings or layer limits, when a real compatibility image is available.

Both paths create an unbound, recoverable working document. Neither writes to the source PSD nor marks it as the current native save target. Cancel, failure and refusal to admit a new document leave existing drawings intact. Successful acceptance records the source in recent files; submitting or cancelling a review does not.

The reader compares supported layers with the stored composite in cancellable strips. If they differ beyond the small rounding tolerance, the review warns and initially selects the stored composite. Missing or unsupported original edit data is never claimed to be preserved as native objects.

### Using a PSD as a brush tip

Choose **보조 도구 → 가져오기** or drop the PSD on the Sub tools palette. [Brush review](images/psd-tips-2026-12-28.png) reads the saved compatibility composite at the original canvas size. Choose transparency or light/dark coverage and confirm to store a local mask up to 256 × 256. The reader skips layer pixels and stored selections. It applies no ICC conversion. A missing or explicitly invalid composite requires another export with compatibility enabled or an image such as PNG.

The brush path accepts RGB/8 PSD files up to 4096 pixels per side and 128 MiB total input per batch. A PSD inside a brush ZIP has a 16 MiB entry limit. Decoding charges the larger of the RGBA buffer and all inflated channel bytes, up to 64 MiB per PSD and 256 MiB across PSDs per import. Archived PSDs also count toward the archive’s decoded image budget. These limits are separate from opening a document.

### Canvas extents

The current raster model stores full-canvas buffers. For layers or masks extending outside the source canvas, the layered choice expands the working canvas to retain all supported pixels. The preview outlines the original canvas. The merged choice retains original dimensions and only the stored visible composite. This explicit choice avoids silently cropping off-canvas content. Restoring a separate original viewport without changing document size is not yet supported.

### Current limits

- PSD version 1, RGB, 8 bits/channel, 1–4096 pixels per side. Raw, PackBits RLE, ZIP and ZIP with 8-bit prediction.
- Input at most 512 MiB. Editable decoded layer/mask buffers at most 256 MiB, at most 64 real layers; all retained extents must fit 4096×4096. The caller reserves 512 MiB for reading/review and observes existing document/history budgets. These are bounded pixel budgets, not measured process-memory limits.
- PSD opacity is stored as an 8-bit value; exporting an arbitrary floating-point opacity can introduce a one-step rounding difference. Native `.parfait` values are unaffected.
- Supported blends: Normal, Multiply, Screen, Overlay, Darken, Lighten, Color Dodge/Burn, Hard/Soft Light, Difference, Exclusion, Add, Subtract, and folder Through.
- ICC presence is reported; stored RGB values are used without profile conversion. CMYK, grayscale/indexed modes, 16/32-bit depth and PSB are rejected with an explanation.
- Additional alpha channels restore as hidden, root-level saved selection layers in both choices, with Unicode/Pascal names and raw coverage. Composite transparency is distinguished by the negative layer count, merged-transparency tag or zero alpha identifier; named stored regions are not used as artwork opacity. Expanded canvases offset saved regions to the original canvas and leave the outside unselected. A 384 MiB retained-pixel ceiling leaves space inside the caller reservation for previews/scratch. Channel restoration that would exceed memory or the 64-layer limit is skipped with a warning; the artwork and source remain available. Spot-channel coverage can be retained as a saved region, but spot inks, display color/inversion and application-specific channel metadata are not supported. Unsupported effects may require a real merged image; a file with neither supported layer data nor that image is rejected.
- The stored compatibility image is whatever the producer saved; it cannot be guaranteed to be current if the producer wrote a stale preview.

## Exporting

The two PSD export commands write layered RGB/8 or a single merged layer with a compatibility composite. Masks, folders, Unicode names, visibility, opacity, locks, clipping and supported blend modes are written. Native text, vectors, fill and paper layers are exported as raster appearance; `.parfait` retains their native editing data. By default, drafts are excluded from the composite. **Layered files still contain draft pixels as hidden layers**, along with other hidden layers. Enabling 밑그림 포함 respects each draft's visibility. For a single composite without hidden artwork, choose 통합 이미지 and leave drafts unchecked. Both modes also carry saved selection channels by default. Clear **저장 선택 …개 포함** to omit them from this export. This leaves the image transparency, masks and native saved selections unchanged.

The two commands start the same dialog with different modes selected. Use the layer stack or image icon to change the mode before picking a destination. 초기화 restores the initial command's mode and excludes drafts from the composite. The dialog reports how many native layers will be rasterized and whether draft pixels or saved channels will travel with the file. Reset also re-enables selection export. See [PSD review and output checks](ui-development-2026-12-27.md#psd-열기-선택).

With the default setting, both modes export saved selection layers as named additional alpha channels, including hidden saved regions. Their coverage does not change the artwork composite or its separate transparency channel. Names/regions are retained; native selection display colors, editing flags and folder placement remain in `.parfait`. Up to 52 selection channels fit the current four-channel RGB/transparency output within PSD's 56-channel limit; the count and 512 MiB file-size cap are checked before writing. Selection-only documents retain a transparent merged layer. See the [export record](validation/psd-selection-channels-2026-12-17.md) and [import checks](validation/psd-alpha-import-2026-12-17.md), including independent channel decoding and native review/recovery scope.

Exports use an immutable snapshot, one cancellable worker and a same-directory temporary file. A changed target, cancelled job or failed write preserves the previous destination. Export never rebinds the current project or changes its saved state.

## Evidence and remaining checks

See the [dated validation record](validation/ui-file-workflow-2026-12-15.md) for the checks actually run. Small independently produced fixtures distinguish interoperability from a writer/reader self-roundtrip. No claim of full Photoshop/CSP fidelity or cross-platform native validation follows from those fixtures. Larger real editor-produced documents, complex blend/folder combinations, color management and editable advanced objects remain follow-up work.
