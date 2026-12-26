//! Names belong to the copy operation. The source and descendant names
//! remain untouched, including names imported from other applications.
use crate::Document;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(
    Clone, Copy, Default, Debug, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum CopyNaming {
    #[default]
    Copy,
    Korean,
    Number,
    Keep,
}

fn suffixed(name: &str, suffix: &str) -> String {
    let available = 128 - suffix.chars().count();
    let end = name.char_indices().nth(available).map_or(name.len(), |(i, _)| i);
    format!("{}{suffix}", &name[..end])
}

impl Document {
    /// Plan names once per selected root in stack order. The storage
    /// preflight uses the same plan, including UTF-8 lengths and collisions.
    pub fn layer_copy_names(
        &self,
        roots: u64,
        naming: CopyNaming,
    ) -> Vec<(usize, Cow<'_, str>)> {
        let mut result: Vec<(usize, Cow<'_, str>)> = Vec::new();
        for (index, layer) in self.layers.iter().take(64).enumerate() {
            if roots & (1 << index) == 0 {
                continue;
            }
            let name = layer.name.as_str();
            let next = match naming {
                CopyNaming::Keep => Cow::Borrowed(name),
                CopyNaming::Copy => Cow::Owned(suffixed(name, " copy")),
                CopyNaming::Korean => Cow::Owned(suffixed(name, " 복사")),
                CopyNaming::Number => {
                    // Increment a space-separated serial. Leave zero-padded
                    // identifiers and names without a space intact.
                    let (base, mut number) = name
                        .rsplit_once(' ')
                        .and_then(|(base, tail)| {
                            if base.is_empty()
                                || tail.starts_with('0')
                                || !tail.bytes().all(|b| b.is_ascii_digit())
                            {
                                return None;
                            }
                            let n = tail.parse::<u32>().ok()?;
                            Some((base, u64::from(n) + 1))
                        })
                        .unwrap_or((name, 2));
                    loop {
                        let candidate = suffixed(base, &format!(" {number}"));
                        if !self.layers.iter().any(|l| {
                            l.parent == layer.parent && l.name == candidate
                        }) && !result.iter().any(|(i, n)| {
                            self.layers[*i].parent == layer.parent
                                && *n == candidate
                        }) {
                            break Cow::Owned(candidate);
                        }
                        number += 1;
                    }
                }
            };
            result.push((index, next));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{CopyNaming::*, *};
    #[test]
    fn copy_naming_numbering_checks_siblings_and_preserves_originals() {
        let mut d = Document::new(2, 2);
        d.layers[0].name = "Cloud 2".into();
        d.layers[1].name = "Cloud".into();
        d.add_layer();
        d.layers[2].name = "Cloud 4".into();
        let plan = d.layer_copy_names(7, Number);
        assert_eq!(
            plan.iter().map(|(_, s)| s.as_ref()).collect::<Vec<_>>(),
            ["Cloud 3", "Cloud 5", "Cloud 6"]
        );
        d.group_layers_in_folder(2, "Folder".into()).unwrap();
        assert_eq!(d.layer_copy_names(2, Number)[0].1, "Cloud 2");
        d.layers[1].name = "Cut 003".into();
        assert_eq!(d.layer_copy_names(2, Number)[0].1, "Cut 003 2");
        d.layers[1].name = "달🌙".repeat(68);
        for mode in [Copy, Korean, Number] {
            let mut copy = d.clone();
            copy.duplicate_layer_subtrees_named(2, mode).unwrap();
            assert_eq!(copy.layers[2].name.chars().count(), 128);
            assert_eq!(copy.layers[1].name, d.layers[1].name);
        }
        assert_eq!(d.layer_copy_names(2, Keep)[0].1, d.layers[1].name);
    }
}
