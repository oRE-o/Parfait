//! Small, profile-local collections. Names are display text, never paths.
//! Load only when the user opens the manager, outside the drawing path.
use crate::{settings::search::SearchInput, ui_text, widgets};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_SETS: usize = 24;
const NAME_LEN: usize = 32;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry<T> {
    name: String,
    value: T,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File<T> {
    version: u32,
    items: Vec<Entry<T>>,
}

struct Collection<T> {
    path: PathBuf,
    original: Option<Vec<u8>>,
    file: File<T>,
}

fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
        Ok(metadata) => {
            ensure!(metadata.is_file(), "프리셋 저장 위치를 확인하세요.")
        }
    }
    let mut data = Vec::new();
    fs::File::open(path)?.take(MAX_BYTES as u64 + 1).read_to_end(&mut data)?;
    ensure!(data.len() <= MAX_BYTES, "프리셋 파일이 2 MiB를 초과합니다.");
    Ok(Some(data))
}

fn checked_name(name: &str) -> Result<String> {
    let name = ui_text::display_name(name.trim());
    ensure!(
        !name.is_empty()
            && name.chars().count() <= NAME_LEN
            && !name.chars().any(char::is_control),
        "프리셋 이름을 1~32자로 입력하세요."
    );
    Ok(name)
}

impl<T: Serialize + DeserializeOwned> Collection<T> {
    fn open(path: PathBuf) -> Result<Self> {
        let original =
            read(&path).context("프리셋 목록을 읽을 수 없습니다.")?;
        let file: File<T> = match &original {
            Some(bytes) => serde_json::from_slice(bytes).context(
                "프리셋 목록의 형식이 잘못되었습니다. 원본은 유지됩니다.",
            )?,
            None => File { version: 1, items: Vec::new() },
        };
        ensure!(
            file.version == 1 && file.items.len() <= MAX_SETS,
            "지원하지 않는 프리셋 목록입니다."
        );
        let mut seen = std::collections::HashSet::new();
        for entry in &file.items {
            ensure!(
                checked_name(&entry.name)? == entry.name
                    && seen.insert(ui_text::search_text(&entry.name)),
                "프리셋 이름이 올바르지 않거나 중복됩니다."
            );
        }
        Ok(Self { path, original, file })
    }

    fn names(&self) -> impl Iterator<Item = &str> {
        self.file.items.iter().map(|entry| entry.name.as_str())
    }

    fn get(&self, index: usize) -> Option<(&str, &T)> {
        self.file
            .items
            .get(index)
            .map(|entry| (entry.name.as_str(), &entry.value))
    }

    fn commit(&mut self) -> Result<()> {
        let bytes = serde_json::to_vec(&self.file)?;
        ensure!(bytes.len() <= MAX_BYTES, "프리셋 목록이 2 MiB를 초과합니다.");
        ensure!(
            read(&self.path)? == self.original,
            "목록이 외부에서 변경되었습니다. 창을 다시 열어 주세요."
        );
        crate::file_exports::write_small_export(
            &self.path,
            &bytes,
            self.original.is_some(),
        )
        .context("프리셋을 저장하지 못했습니다. 기존 목록을 유지합니다.")?;
        self.original = Some(bytes);
        Ok(())
    }

    fn add(&mut self, name: &str, value: T) -> Result<usize> {
        let name = checked_name(name)?;
        let key = ui_text::search_text(&name);
        ensure!(
            !self.names().any(|n| ui_text::search_text(n) == key),
            "이미 같은 이름이 있습니다. 다른 이름으로 저장하세요."
        );
        let index = self.file.items.len();
        ensure!(
            index < MAX_SETS,
            "프리셋은 최대 {MAX_SETS}개까지 저장할 수 있습니다."
        );
        self.file.items.push(Entry { name, value });
        if let Err(e) = self.commit() {
            self.file.items.pop();
            return Err(e);
        }
        Ok(index)
    }

    fn remove(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.file.items.len(), "프리셋을 찾지 못했습니다.");
        let entry = self.file.items.remove(index);
        if let Err(e) = self.commit() {
            self.file.items.insert(index, entry);
            return Err(e);
        }
        Ok(())
    }
}

pub(crate) enum Change<'a, T> {
    None,
    Clear,
    Preview(&'a T),
    Saved,
    Deleted,
    Failed(anyhow::Error),
}

pub(crate) struct Manager<T> {
    sets: Result<Collection<T>>,
    selected: Option<usize>,
    name: String,
    input: SearchInput,
    confirm: bool,
}

impl<T: Serialize + DeserializeOwned> Manager<T> {
    pub(crate) fn open(path: PathBuf) -> Self {
        Self {
            sets: Collection::open(path),
            selected: None,
            name: String::new(),
            input: Default::default(),
            confirm: false,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.selected = None;
        self.confirm = false;
    }

    pub(crate) fn confirming(&self) -> bool {
        self.confirm
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        value: impl FnOnce() -> Result<T>,
    ) -> Change<'_, T> {
        let sets = match &mut self.sets {
            Ok(sets) => sets,
            Err(e) => {
                ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                return Change::None;
            }
        };
        let width = ui.available_width();
        let selected = self.selected.and_then(|i| sets.get(i));
        if self.confirm
            && let (Some(index), Some((name, _))) = (self.selected, selected)
        {
            ui.add(
                egui::Label::new(format!("‘{name}’ 프리셋을 삭제할까요?"))
                    .truncate(),
            )
            .on_hover_text(name);
            let (delete, cancel) = ui
                .horizontal(|ui| {
                    let w = (width - ui.spacing().item_spacing.x) / 2.;
                    (
                        widgets::action_button(ui, "삭제 확인", w).clicked(),
                        widgets::action_button(ui, "삭제 취소", w).clicked(),
                    )
                })
                .inner;
            if cancel
                || ui.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                })
            {
                self.confirm = false;
            } else if delete {
                self.confirm = false;
                if let Err(e) = sets.remove(index) {
                    return Change::Failed(e);
                }
                self.selected = None;
                return Change::Deleted;
            }
            return Change::None;
        }
        let before = self.selected;
        let empty = sets.names().next().is_none();
        ui.horizontal(|ui| {
            let gap = ui.spacing().item_spacing.x;
            let caption = selected.map_or(
                if empty {
                    "저장된 프리셋 없음"
                } else {
                    "프리셋 선택…"
                },
                |(name, _)| name,
            );
            let _response = ui
                .add_enabled_ui(!empty, |ui| {
                    egui::ComboBox::from_id_salt("named_sets")
                        .width(width - 25. - gap)
                        .truncate()
                        .selected_text(caption)
                        .show_ui(ui, |ui| {
                            ui.set_max_width(width - 36.);
                            ui.selectable_value(
                                &mut self.selected,
                                None,
                                "현재 초안",
                            );
                            for (index, name) in sets.names().enumerate() {
                                let row = ui
                                    .add(
                                        egui::Button::selectable(
                                            self.selected == Some(index),
                                            name,
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(name);
                                #[cfg(test)]
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new(("named_set", index)),
                                        row.rect,
                                    )
                                });
                                if row.clicked() {
                                    self.selected = Some(index);
                                    ui.close();
                                }
                            }
                        })
                        .response
                        .on_hover_text(
                            "저장한 프리셋 미리보기 · Preview preset",
                        )
                })
                .inner;
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("named_sets"), _response.rect)
            });
            self.confirm = ui
                .add_enabled_ui(selected.is_some(), |ui| {
                    let button = widgets::icon(
                        ui,
                        widgets::Icon::Trash,
                        false,
                        "프리셋 삭제… · Delete preset",
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(egui::Id::new("remove_set"), button.rect)
                    });
                    button.clicked()
                })
                .inner;
        });
        let save = ui.horizontal(|ui| {
            let id = ui.id().with("preset_name");
            let nav = self.input.read(ui, id, &mut self.name, false);
            let action = (ui.text_style_height(&egui::TextStyle::Button) * 5. + 12.)
                .max(96.).min(width * 0.48);
            let input = egui::TextEdit::singleline(&mut self.name)
                .id(id)
                .char_limit(NAME_LEN)
                .hint_text("새 프리셋 이름");
            let field = ui.add_sized(
                [width - action - ui.spacing().item_spacing.x, 25.], input,
            );
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new("new_set_name"), field.rect));
            field.on_hover_text("1~32자 · Preset name");
            let enabled = !self.input.composing && !self.name.trim().is_empty();
            let save = ui.add_enabled_ui(enabled, |ui| {
                widgets::action_button(ui, "초안 저장", action)
            }).inner;
            save.on_hover_text("편집 중인 초안을 이 기기에 새 프리셋으로 저장합니다. · Save draft as a new local preset")
                .clicked() || (enabled && nav.enter)
        }).inner;
        if save {
            return match value().and_then(|v| sets.add(&self.name, v)) {
                Ok(index) => {
                    self.name.clear();
                    self.selected = Some(index);
                    Change::Saved
                }
                Err(e) => Change::Failed(e),
            };
        }
        if before != self.selected {
            return match self.selected.and_then(|i| sets.get(i)) {
                Some((_, v)) => Change::Preview(v),
                None => Change::Clear,
            };
        }
        Change::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_presets_check_names_size_external_changes_and_failed_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sets.json");
        let mut sets = Collection::<String>::open(path.clone()).unwrap();
        assert!(!path.exists());
        sets.add("  펜 Keys ", "a".into()).unwrap();
        assert!(sets.add("펜keys", "b".into()).is_err());
        assert!(sets.add("   ", "b".into()).is_err());
        assert!(sets.add("x", "x".repeat(MAX_BYTES)).is_err());
        assert_eq!(sets.names().collect::<Vec<_>>(), ["펜 Keys"]);
        sets.add("../test", "c".into()).unwrap();
        let mut other = Collection::<String>::open(path.clone()).unwrap();
        other.remove(0).unwrap();
        let original = fs::read(&path).unwrap();
        assert!(sets.remove(0).is_err());
        assert!(sets.add("새로", "d".into()).is_err());
        assert_eq!(sets.names().count(), 2);
        assert_eq!(fs::read(&path).unwrap(), original);
        fs::write(&path, b"truncated").unwrap();
        assert!(Collection::<String>::open(path.clone()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"truncated");
    }
}
