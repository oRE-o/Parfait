//! Match the final dimensions and exact coverage, never filenames or brush settings.
use super::{Arc, AtomicBool, BrushTip, Item, Ordering, Result, ensure};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub(super) struct Shape {
    id: usize,
    saved: Option<Arc<str>>,
}

// Preserve identities for every channel of pending tips, including channels
// that are not active. Clone shared handles only. Hash on the worker.
pub(super) type Pending = Vec<((u32, u32, Arc<Vec<u8>>), Shape)>;
pub(super) fn pending(items: &[Item]) -> Pending {
    let mut keys = Vec::new();
    for item in items {
        let BrushTip::Image { width, height, mask } = &item.preset.brush.tip
        else {
            continue;
        };
        for (i, shape) in item.shapes.iter().enumerate() {
            let Some(shape) = shape else { continue };
            let pixels = if i == item.channel() {
                mask
            } else {
                item.masks.as_ref().unwrap().other[i].as_ref().unwrap()
            };
            keys.push(((*width, *height, pixels.clone()), shape.clone()));
        }
    }
    keys
}

// Compare even the alternate image masks here. Switching modes on the UI
// thread then needs only the integer identity, not a repeated pixel scan.
pub(super) fn index(
    items: &mut [Item],
    library: Vec<(String, BrushTip)>,
    pending: Pending,
    stop: &AtomicBool,
) -> Result<()> {
    let mut groups = HashMap::new();
    for (name, tip) in library {
        if let BrushTip::Image { width, height, mask } = tip {
            let id = groups.len();
            groups
                .entry((width, height, mask))
                .or_insert(Shape { id, saved: Some(Arc::from(name)) });
        }
    }
    for (key, shape) in pending {
        ensure!(!stop.load(Ordering::Relaxed), "가져오기 취소");
        groups.insert(key, shape);
    }
    for item in items {
        ensure!(!stop.load(Ordering::Relaxed), "가져오기 취소");
        let BrushTip::Image { width, height, mask } = &item.preset.brush.tip
        else {
            continue;
        };
        let mut identify = |pixels: &Arc<Vec<u8>>| {
            let id = groups.len();
            groups
                .entry((*width, *height, pixels.clone()))
                .or_insert(Shape { id, saved: None })
                .clone()
        };
        item.shapes[item.channel()] = Some(identify(mask));
        if let Some(masks) = &item.masks {
            for (i, other) in masks.other.iter().enumerate() {
                if let Some(other) = other {
                    item.shapes[i] = Some(identify(other));
                }
            }
        }
    }
    Ok(())
}

impl Item {
    fn channel(&self) -> usize {
        self.masks.as_ref().map_or(0, |m| m.active)
    }
    fn shape(&self) -> Option<&Shape> {
        self.shapes[self.channel()].as_ref()
    }
    pub(super) fn already_saved(&self) -> bool {
        self.shape().is_some_and(|s| s.saved.is_some())
    }
}

// Mark only redundant entries. Preserve the earlier item's final display name.
pub(super) fn annotate(items: &mut [Item]) -> usize {
    let mut first = HashMap::new();
    let mut redundant = 0;
    for item in items {
        item.duplicate = match item.shape() {
            None => None,
            Some(Shape { saved: Some(name), .. }) => {
                Some(format!("저장됨 · {name}"))
            }
            Some(shape) => match first.entry(shape.id) {
                std::collections::hash_map::Entry::Occupied(entry) => {
                    Some(format!("목록 · {}", entry.get()))
                }
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(item.preset.name.clone());
                    None
                }
            },
        };
        redundant += usize::from(item.duplicate.is_some());
    }
    redundant
}

// Replace the visible selection only. Hidden selections count toward both
// the slot limit and duplicate detection. Prefer a variant the user picked.
pub(super) fn select_new(
    items: &mut [Item],
    visible: &[usize],
    slots: usize,
) -> usize {
    let mut used = HashSet::new();
    let mut count = 0;
    let mut shown = vec![false; items.len()];
    for &i in visible {
        shown[i] = true;
    }
    for (item, show) in items.iter().zip(shown) {
        if item.selected && !show {
            count += 1;
            if let Some(shape) = item.shape() {
                used.insert(shape.id);
            }
        }
    }
    let (mut chosen, other): (Vec<_>, Vec<_>) =
        visible.iter().copied().partition(|&i| items[i].selected);
    chosen.extend(other);
    for i in chosen {
        let item = &mut items[i];
        item.selected = count < slots
            && item
                .shape()
                .is_none_or(|s| s.saved.is_none() && used.insert(s.id));
        count += usize::from(item.selected);
    }
    count
}
