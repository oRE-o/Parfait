//! Cancellable scanline flood and independently authored gap assistance.
use crate::{MaskCoverage, SelectionEdit, SelectionShape};
use std::sync::Arc;

pub(super) mod antialias;

pub(super) fn flood_values(
    width: usize,
    height: usize,
    seed: usize,
    contiguous: bool,
    matches: impl Fn(usize) -> bool,
    cancelled: &impl Fn() -> bool,
) -> Option<Vec<u8>> {
    let count = width * height;
    let mut values = vec![0; count];
    if contiguous {
        // Document validation caps the canvas at 4096²: u32 is sufficient.
        let mut stack = vec![seed as u32];
        values[seed] = 1; // queued, distinct from the final coverage 255
        while let Some(i) = stack.pop() {
            if cancelled() {
                return None;
            }
            let i = i as usize;
            if values[i] == 255 || !matches(i) {
                continue;
            }
            let row = i / width;
            let (mut left, mut right) = (i, i);
            while left > row * width
                && values[left - 1] != 255
                && matches(left - 1)
            {
                left -= 1;
            }
            while right + 1 < (row + 1) * width
                && values[right + 1] != 255
                && matches(right + 1)
            {
                right += 1;
            }
            values[left..=right].fill(255);
            for next_row in
                [row.checked_sub(1), (row + 1 < height).then_some(row + 1)]
                    .into_iter()
                    .flatten()
            {
                let mut run = false;
                for x in left % width..=right % width {
                    let next = next_row * width + x;
                    let open = values[next] == 0 && matches(next);
                    if open && !run {
                        values[next] = 1;
                        stack.push(next as u32);
                    }
                    run = open;
                }
            }
        }
    } else {
        for (i, value) in values.iter_mut().enumerate() {
            if i.is_multiple_of(4096) && cancelled() {
                return None;
            }
            if matches(i) {
                *value = 255;
            }
        }
    }
    Some(values)
}

pub(super) fn coverage(
    values: Vec<u8>,
    cancelled: &impl Fn() -> bool,
) -> Option<MaskCoverage> {
    // All callers have a matching seed/core. Preserve the ordinary flood's
    // cheap full-canvas check instead of scanning long zero runs for uniformity.
    let mut full = true;
    for chunk in values.chunks(4096) {
        if cancelled() {
            return None;
        }
        full &= chunk.iter().all(|v| *v == 255);
    }
    Some(if full {
        MaskCoverage::Uniform(255)
    } else {
        MaskCoverage::Dense(Arc::new(values))
    })
}

fn neighbors(
    i: usize,
    width: usize,
    count: usize,
) -> impl Iterator<Item = usize> {
    [
        (!i.is_multiple_of(width)).then(|| i - 1),
        (i % width + 1 < width).then_some(i + 1),
        (i >= width).then(|| i - width),
        (i + width < count).then_some(i + width),
    ]
    .into_iter()
    .flatten()
}

// A narrow region without a reliable core may be filled only if its ordinary
// component is enclosed. Never silently fall back to an open canvas flood.
fn enclosed_region(
    [width, height]: [u32; 2],
    seed: usize,
    matching: &MaskCoverage,
    cancelled: &impl Fn() -> bool,
) -> Option<MaskCoverage> {
    let (w, h) = (width as usize, height as usize);
    let values =
        flood_values(w, h, seed, true, |i| matching.value(i) != 0, cancelled)?;
    for x in 0..w {
        if values[x] != 0 || values[(h - 1) * w + x] != 0 {
            return None;
        }
    }
    for y in 0..h {
        if cancelled() {
            return None;
        }
        if values[y * w] != 0 || values[y * w + w - 1] != 0 {
            return None;
        }
    }
    coverage(values, cancelled)
}

pub(super) fn close_gaps(
    dimensions: [u32; 2],
    seed: usize,
    matching: MaskCoverage,
    radius: u8,
    fill_narrow: bool,
    cancelled: &impl Fn() -> bool,
) -> Option<MaskCoverage> {
    if cancelled() {
        return None;
    }
    if matches!(matching, MaskCoverage::Uniform(_)) {
        return Some(matching);
    }
    let [width, height] = dimensions;
    let (w, h) = (width as usize, height as usize);
    let count = w * h;
    let eroded = matching.edited_cancellable(
        dimensions,
        SelectionEdit::Shrink {
            radius: u32::from(radius),
            shape: SelectionShape::Round,
            preserve_edges: true,
        },
        cancelled,
    )?;
    let mut labels = vec![0_u32; count];
    // Every core and reconstructed pixel enters once. Exact capacity also avoids
    // reallocation peaks; canvas validation caps indices/labels at 4096².
    let mut queue = Vec::with_capacity(count);
    let mut owner = 0_u32;
    for start in 0..count {
        if start.is_multiple_of(4096) && cancelled() {
            return None;
        }
        if labels[start] != 0 || eroded.value(start) == 0 {
            continue;
        }
        owner += 1;
        let mut head = queue.len();
        labels[start] = owner;
        queue.push(start as u32);
        while head < queue.len() {
            if head.is_multiple_of(4096) && cancelled() {
                return None;
            }
            let i = queue[head] as usize;
            head += 1;
            for next in neighbors(i, w, count) {
                if labels[next] == 0 && eroded.value(next) != 0 {
                    labels[next] = owner;
                    queue.push(next as u32);
                }
            }
        }
    }
    // Simultaneous geodesic growth partitions narrow connections between cores.
    // Row-ordered core labels and neighbor order give deterministic tie handling.
    let mut head = 0;
    while head < queue.len() {
        if head.is_multiple_of(4096) && cancelled() {
            return None;
        }
        let i = queue[head] as usize;
        head += 1;
        for next in neighbors(i, w, count) {
            if labels[next] == 0 && matching.value(next) != 0 {
                labels[next] = labels[i];
                queue.push(next as u32);
            }
        }
    }
    drop(queue);
    let selected = labels[seed];
    if selected == 0 {
        return if fill_narrow {
            enclosed_region(dimensions, seed, &matching, cancelled)
        } else {
            None
        };
    }
    // A seed already inside its eroded core necessarily survives dilation.
    // Narrow-area output uses the owned region, so building and dilating a
    // second core mask would only re-prove that fact and discard its pixels.
    if fill_narrow && eroded.value(seed) != 0 {
        drop(eroded);
        drop(matching);
        let mut values = Vec::with_capacity(count);
        for (i, label) in labels.into_iter().enumerate() {
            if i.is_multiple_of(4096) && cancelled() {
                return None;
            }
            values.push(if label == selected { 255 } else { 0 });
        }
        return coverage(values, cancelled);
    }
    let mut core = Vec::with_capacity(count);
    let mut owned = fill_narrow.then(|| Vec::with_capacity(count));
    for (i, label) in labels.into_iter().enumerate() {
        if i.is_multiple_of(4096) && cancelled() {
            return None;
        }
        core.push(if label == selected && eroded.value(i) != 0 {
            255
        } else {
            0
        });
        if let Some(owned) = &mut owned {
            owned.push(if label == selected { 255 } else { 0 });
        }
    }
    drop(eroded);
    let restored = coverage(core, cancelled)?.edited_cancellable(
        dimensions,
        SelectionEdit::Expand {
            radius: u32::from(radius),
            shape: SelectionShape::Round,
        },
        cancelled,
    )?;
    // A click in an ambiguous cut must not jump through a line to a distant core.
    if restored.value(seed) == 0 {
        return if fill_narrow {
            enclosed_region(dimensions, seed, &matching, cancelled)
        } else {
            None
        };
    }
    if let Some(owned) = owned {
        return coverage(owned, cancelled);
    }
    let mut values = Vec::with_capacity(count);
    for i in 0..count {
        if i.is_multiple_of(4096) && cancelled() {
            return None;
        }
        values.push(if matching.value(i) != 0 { restored.value(i) } else { 0 });
    }
    coverage(values, cancelled)
}

#[cfg(test)]
mod tests;
