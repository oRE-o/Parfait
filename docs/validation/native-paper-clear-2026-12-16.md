# Raster clear with native paper — 2026-12-16

Native launcher QA exposed an existing restriction: Clear editing target was disabled for an editable raster layer whenever any native paper/fill layer existed elsewhere in the document. Clear uses selected raster pixels and does not require flattening the unrelated layers.

The Clear preflight now permits raster targets among folders/native paper, rejects selected non-raster/native targets, and checks ancestor locks. The existing fractional-selection pixel operation is unchanged. Combining/merging still keeps its former restrictions.

A targeted core test passed with a native paper background and coverage 0/64/128/255. Raster alpha becomes 255/191/127/0, the paper/native content and selection remain identical, and trying to clear the paper is rejected. Grouping the raster in a folder remains eligible; locking its parent rejects the operation and preserves the full document. The actual launcher Clear/Undo test also passed on a native-paper document with opaque pixels and a dense rectangular selection.

This is an eligibility fix, not a rendering algorithm or measured speed improvement. After rebuilding/restarting RecentQA, the Clear icon was enabled and erased the selected synthetic raster region; Undo restored its original red shape/hole and selection. General folder-subtree clearing and clearing editable vector/text content are not added.
