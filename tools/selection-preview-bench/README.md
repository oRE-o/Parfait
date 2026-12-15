# Selection preview CPU workload

This standalone package includes the application's actual selection-image
preparation source and its byte-exact reference for the `0075b92` path.
It uses the workspace's release settings (thin LTO, stripped), with no window.

```sh
cargo test --manifest-path tools/selection-preview-bench/Cargo.toml --release --lib selection_preview_release_workload -- --ignored --nocapture --test-threads=1
```

Each fixture runs 27 samples (nine rounds of expand, shrink and feather).
Old, cold-cache and warm-cache paths alternate order. The interval encloses
coverage editing and CPU image preparation; model clones are made before it.
Byte equality and checksums are checked outside the interval. The old UI pixel
preparation phase is also measured separately. Reported arrays are median,
nearest-rank p95 and maximum of the 27 observations, not stable tail estimates.

Fixtures have eight raster layers, partial alpha, a mask, clipping, Multiply
and a hidden layer. The complex case adds a folder, vector and embedded-font
Korean/Latin text. Artwork is generated locally; no user files are read.

This is a CPU pipeline comparison, not native frame delivery, GPU upload,
physical pen latency or CSP/Photoshop parity. The warm path retains four bytes
per source pixel in an immutable background, charged to the app's pixel budget.

Before the first release measurement, acceptance for this increment is:
byte-exact old/cold/warm images, charged cache capacity, lower warm medians in
all three fixtures, and cold medians no more than 25% above the paired old path.
Three fresh-process runs will be reported, including any failure of these
criteria; these are diagnostic CPU criteria, not a drawing-frame guarantee.
