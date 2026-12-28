//! Color libraries belong to the local profile. No document or history IDs.
use super::Swatches;
use crate::ui_text::display_name;
use serde::{Deserialize, Serialize};

pub(super) const MAX_SETS: usize = 16;
pub(super) const NAME_LEN: usize = 40;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Set {
    name: String,
    colors: Swatches,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ColorSets {
    active: usize,
    entries: Vec<Set>,
}

// Through v61 the pinned_colors field held a single array of RGB triples.
pub(crate) fn read_sets<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<ColorSets, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Library(ColorSets),
        Legacy(Swatches),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Library(sets) => sets,
        Saved::Legacy(colors) => ColorSets::single(colors),
    })
}

impl Default for ColorSets {
    fn default() -> Self {
        Self::single(Swatches::default())
    }
}

impl ColorSets {
    fn single(colors: Swatches) -> Self {
        Self { active: 0, entries: vec![Set { name: "기본".into(), colors }] }
    }
    pub(crate) fn valid(&self) -> bool {
        self.active < self.len()
            && self.len() <= MAX_SETS
            && self.entries.iter().enumerate().all(|(i, set)| {
                set.colors.valid()
                    && self.name_for(i, &set.name).as_ref() == Ok(&set.name)
            })
    }
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
    pub(super) fn same_contents(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
    pub(super) fn index(&self) -> usize {
        self.active
    }
    pub(super) fn name(&self) -> &str {
        &self.entries[self.active].name
    }
    pub(super) fn pins(&self) -> &Swatches {
        &self.entries[self.active].colors
    }
    pub(super) fn pins_mut(&mut self) -> &mut Swatches {
        &mut self.entries[self.active].colors
    }
    pub(super) fn labels(&self) -> impl Iterator<Item = (&str, usize)> {
        self.entries.iter().map(|s| (s.name.as_str(), s.colors.0.len()))
    }
    pub(super) fn name_for(
        &self,
        index: usize,
        value: &str,
    ) -> Result<String, &'static str> {
        let name = display_name(value.trim());
        if name.is_empty() {
            return Err("세트 이름을 입력하세요.");
        }
        if name.chars().count() > NAME_LEN || name.chars().any(char::is_control)
        {
            return Err("줄바꿈 없이 40자까지 입력하세요.");
        }
        let key = name.to_lowercase();
        if self
            .entries
            .iter()
            .enumerate()
            .any(|(i, s)| i != index && s.name.to_lowercase() == key)
        {
            return Err("같은 이름의 세트가 있습니다.");
        }
        Ok(name)
    }
    pub(super) fn rename(&mut self, name: &str) -> Result<(), &'static str> {
        self.entries[self.active].name = self.name_for(self.active, name)?;
        Ok(())
    }
    pub(super) fn select(&mut self, index: usize) {
        if index < self.len() {
            self.active = index;
        }
    }
    pub(super) fn add(&mut self, copy: bool) {
        if self.len() >= MAX_SETS {
            return;
        }
        let prefix = if copy {
            format!(
                "{} 복사",
                self.name().chars().take(NAME_LEN - 6).collect::<String>()
            )
        } else {
            "새 세트".into()
        };
        let name = (1..=MAX_SETS)
            .find_map(|i| {
                let candidate = if i == 1 {
                    prefix.clone()
                } else {
                    format!("{prefix} {i}")
                };
                self.name_for(self.len(), &candidate).ok()
            })
            .expect("more distinct names than existing sets");
        let colors =
            if copy { self.pins().clone() } else { Swatches::default() };
        self.active = self.len();
        self.entries.push(Set { name, colors });
    }
    pub(super) fn remove(&mut self) {
        if self.len() > 1 {
            self.entries.remove(self.active);
            self.active = self.active.min(self.len() - 1);
        }
    }
}
