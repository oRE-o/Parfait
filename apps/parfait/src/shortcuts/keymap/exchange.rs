//! Portable shortcuts contain no library indices, brush data or machine paths.
use super::{Binding, Chord, Command, Keymap, deserialize_key, serialize_key};
use crate::{brushes::Preset, settings_file::Format, ui_text};
use anyhow::{Context, Result, ensure};
use eframe::egui::Key;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const FORMAT: Format = Format { extension: "pkeys", limit_kib: 512 };
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::shortcuts) struct ShortcutFile {
    version: u32,
    bindings: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Target {
    Action(Command),
    Brush(String),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    target: Target,
    #[serde(
        serialize_with = "serialize_key",
        deserialize_with = "deserialize_key"
    )]
    key: Key,
    primary: bool,
    control: bool,
    shift: bool,
    alt: bool,
}

fn brush_name(name: &str) -> Result<String> {
    ensure!(
        name.len() <= 128
            && !name.trim().is_empty()
            && !name.chars().any(char::is_control),
        "브러시 이름을 확인하세요."
    );
    Ok(ui_text::display_name(name))
}

fn brush_index(name: &str, presets: &[Preset]) -> Result<u8> {
    let label = brush_name(name)?;
    let mut matches = presets
        .iter()
        .enumerate()
        .filter(|(_, preset)| ui_text::display_name(&preset.name) == label);
    let (slot, _) = matches.next().with_context(|| {
        format!("‘{label}’ 브러시가 없습니다. 브러시를 먼저 가져오세요.")
    })?;
    ensure!(
        slot < 64 && matches.next().is_none(),
        "‘{label}’ 브러시를 구별할 수 없습니다. 이름을 확인하세요."
    );
    Ok(slot as u8)
}

impl Entry {
    fn encode(binding: &Binding, presets: &[Preset]) -> Result<Self> {
        let target = match binding.command {
            Command::BrushPreset(slot) => {
                let name = &presets
                    .get(usize::from(slot))
                    .context("연결된 브러시를 찾지 못했습니다.")?
                    .name;
                brush_index(name, presets)?;
                Target::Brush(name.clone())
            }
            action => Target::Action(action),
        };
        let Chord { key, primary, control, shift, alt } = binding.chord;
        // Command+Tab belongs to macOS. Always transport Ctrl+Tab as Control.
        let tab = key == Key::Tab && primary && !control;
        Ok(Self {
            target,
            key,
            primary: primary && !tab,
            control: control || tab,
            shift,
            alt,
        })
    }

    fn chord(&self, mac: bool) -> Result<Chord> {
        let mut chord = Chord {
            key: self.key,
            primary: self.primary,
            control: self.control,
            shift: self.shift,
            alt: self.alt,
        };
        if chord.key == Key::Tab {
            if chord.primary {
                ensure!(
                    mac && chord.control,
                    "이 기기에서 사용할 수 없는 Tab 조합입니다."
                );
                return Ok(chord);
            }
            if chord.control && !mac {
                chord.primary = true;
                chord.control = false;
            }
        } else {
            ensure!(
                mac || !chord.control,
                "Mac의 별도 Control 키 조합은 이 기기에서 구별할 수 없습니다."
            );
        }
        Ok(chord)
    }

    fn binding(&self, links: &mut Vec<Link>) -> Result<Binding> {
        let command = match &self.target {
            Target::Brush(name) => {
                let label = brush_name(name)?;
                let index = links
                    .iter()
                    .position(|row| row.name == label)
                    .unwrap_or_else(|| {
                        links.push(Link {
                            name: label,
                            keys: String::new(),
                            slot: None,
                            automatic: false,
                        });
                        links.len() - 1
                    });
                ensure!(index < 64, "연결할 브러시가 너무 많습니다.");
                Command::BrushPreset(index as u8)
            }
            Target::Action(cmd) => {
                ensure!(
                    Command::ALL.contains(cmd),
                    "지원하지 않는 명령입니다. 브러시는 이름으로 연결해야 합니다."
                );
                *cmd
            }
        };
        let chord = self.chord(cfg!(target_os = "macos"))?;
        ensure!(
            chord.validate(),
            "‘{}’은 예약 키이거나 지원하지 않는 조합입니다.",
            chord.label()
        );
        Ok(Binding { command, chord })
    }
}

impl Keymap {
    pub(in crate::shortcuts) fn export_file(
        &self,
        path: PathBuf,
        presets: &[Preset],
    ) -> Result<()> {
        FORMAT.save(path, &self.portable(presets)?)
    }

    pub(in crate::shortcuts) fn portable(
        &self,
        presets: &[Preset],
    ) -> Result<ShortcutFile> {
        ensure!(self.validate(), "충돌하는 키 지정을 먼저 확인하세요.");
        let bindings = self
            .bindings
            .iter()
            .map(|b| Entry::encode(b, presets))
            .collect::<Result<_>>()?;
        Ok(ShortcutFile { version: VERSION, bindings })
    }
    #[cfg(test)]
    pub(in crate::shortcuts) fn import_file(
        path: &Path,
        presets: &[Preset],
    ) -> Result<Self> {
        Import::read(path, presets)?
            .resolve(presets)?
            .context("브러시 연결을 확인하세요.")
    }
}

// Validate against distinct source names before asking the user to choose
// destinations. No temporary source index is exposed to the active keymap.
pub(in crate::shortcuts) struct Import {
    source: Keymap,
    links: Vec<Link>,
    unique: Vec<bool>,
}

pub(in crate::shortcuts) struct Link {
    pub name: String,
    pub keys: String,
    pub slot: Option<u8>,
    pub automatic: bool,
}

impl Import {
    pub(in crate::shortcuts) fn read(
        path: &Path,
        presets: &[Preset],
    ) -> Result<Self> {
        Self::prepare(&FORMAT.read(path)?, presets)
    }

    pub(in crate::shortcuts) fn prepare(
        file: &ShortcutFile,
        presets: &[Preset],
    ) -> Result<Self> {
        ensure!(
            file.version == VERSION,
            "지원하지 않는 단축키 파일 버전입니다 (v{}).",
            file.version
        );
        ensure!(
            file.bindings.len() <= (Command::ALL.len() + 64) * 4,
            "키 지정이 너무 많습니다."
        );
        let mut links = Vec::new();
        let bindings = file
            .bindings
            .iter()
            .map(|e| e.binding(&mut links))
            .collect::<Result<_>>()?;
        let map = Keymap {
            bindings,
            hints: Default::default(),
            preset_labels: Vec::new(),
        };
        ensure!(
            map.validate(),
            "중복 또는 충돌하는 키나 한 명령에 4개를 초과한 키 지정이 있습니다."
        );
        for (i, row) in links.iter_mut().enumerate() {
            row.keys = map
                .chords(Command::BrushPreset(i as u8))
                .map(Chord::label)
                .collect::<Vec<_>>()
                .join(" / ");
            row.slot = brush_index(&row.name, presets).ok();
            row.automatic = row.slot.is_some();
        }
        let unique = if links.iter().any(|link| !link.automatic) {
            presets
                .iter()
                .take(64)
                .enumerate()
                .map(|(i, p)| {
                    brush_index(&p.name, presets).ok() == Some(i as u8)
                })
                .collect()
        } else {
            Vec::new()
        };
        Ok(Self { source: map, links, unique })
    }

    pub(in crate::shortcuts) fn links(&self) -> &[Link] {
        &self.links
    }

    pub(in crate::shortcuts) fn available(&self, row: usize, slot: u8) -> bool {
        !self
            .links
            .iter()
            .enumerate()
            .any(|(i, link)| i != row && link.slot == Some(slot))
    }

    pub(in crate::shortcuts) fn unique(&self, slot: u8) -> bool {
        self.unique.get(usize::from(slot)).copied().unwrap_or(false)
    }

    pub(in crate::shortcuts) fn choose(
        &mut self,
        row: usize,
        slot: Option<u8>,
    ) {
        if !self.links[row].automatic {
            self.links[row].slot = slot;
        }
    }

    pub(in crate::shortcuts) fn resolve(
        &self,
        presets: &[Preset],
    ) -> Result<Option<Keymap>> {
        if self.links.iter().any(|row| row.slot.is_none()) {
            return Ok(None);
        }
        for (i, row) in self.links.iter().enumerate() {
            let slot = row.slot.unwrap();
            let brush = presets
                .get(usize::from(slot))
                .context("연결할 브러시가 없습니다.")?;
            ensure!(
                self.available(i, slot)
                    && brush_index(&brush.name, presets)? == slot,
                "서로 다른 브러시를 선택하세요."
            );
            ensure!(
                !row.automatic || row.name == brush_name(&brush.name)?,
                "브러시가 변경되었습니다. 다시 불러오세요."
            );
        }
        let mut map = self.source.clone();
        for binding in &mut map.bindings {
            if let Command::BrushPreset(index) = binding.command {
                binding.command = Command::BrushPreset(
                    self.links[usize::from(index)].slot.unwrap(),
                );
            }
        }
        ensure!(map.validate(), "연결된 키가 충돌합니다.");
        map.set_presets(presets);
        Ok(Some(map))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    #[test]
    fn portable_keys_follow_names_and_keep_tab_tools_and_unassigned_commands() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("내 단축키.pkeys");
        let mut brushes = crate::brushes::defaults();
        let mut map = Keymap::default();
        map.set_presets(&brushes);
        let f8 = Chord::new(Key::F8, false, false, false);
        map.assign(Command::BrushPreset(0), None, f8, false).unwrap();
        map.remove(Command::Undo, Chord::new(Key::Z, true, false, false));
        map.export_file(path.with_extension(""), &brushes).unwrap();
        let bytes = fs::read(&path).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(
            text.contains("Round pen")
                && !text.contains("brush_preset")
                && !text.contains("Soft airbrush")
                && !text.contains("pixels")
        );
        assert!(Keymap::import_file(&path, &brushes).unwrap() == map);
        assert!(map.export_file(path.clone(), &brushes).is_err());
        assert!(map.export_file(path.with_extension("png"), &brushes).is_err());
        assert!(fs::read(&path).unwrap() == bytes);
        brushes.swap(0, 3);
        let next = Keymap::import_file(&path, &brushes).unwrap();
        assert_eq!(next.resolve(f8, None), Some(Command::BrushPreset(3)));
        assert_eq!(
            next.resolve(Chord::control(Key::Tab, false, false), None),
            Some(Command::NextCanvas)
        );
        assert!(next.chords(Command::Undo).next().is_none());
        brushes.push(brushes[3].clone());
        assert!(Keymap::import_file(&path, &brushes).is_err());
        assert!(
            next.export_file(path.with_extension("PKEYS"), &brushes).is_err()
        );
        brushes.retain(|p| p.name != "Round pen");
        assert!(Keymap::import_file(&path, &brushes).is_err());
    }

    #[test]
    fn portable_keys_reject_bad_targets_conflicts_reserved_and_oversize() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.PKEYS");
        let brushes = crate::brushes::defaults();
        let row = json!({"target":{"action":"undo"},"key":"Z","primary":true,"shift":false,"alt":false,"control":false});
        let valid = json!({"version":1,"bindings":[row.clone()]});
        let load = |value: &serde_json::Value| {
            fs::write(&path, serde_json::to_vec(value).unwrap()).unwrap();
            Keymap::import_file(&path, &brushes)
        };
        assert!(load(&valid).is_ok());
        for (field, bad) in [
            ("key", json!("Escape")),
            ("key", json!("Q")),
            ("key", json!("NotAKey")),
            ("target", json!({"action":{"brush_preset":0}})),
            ("target", json!({"brush":"unknown"})),
            ("ignored", json!(true)),
        ] {
            let mut file = valid.clone();
            file["bindings"][0][field] = bad;
            assert!(load(&file).is_err(), "{file}");
        }
        assert!(load(&json!({"version":2,"bindings":[]})).is_err());
        assert!(load(&json!({"version":1,"bindings":[],"extra":0})).is_err());
        let mut redo = row.clone();
        redo["target"] = json!({"action":"redo"});
        assert!(
            load(&json!({"version":1,"bindings":[row.clone(),redo]})).is_err()
        );
        assert!(
            load(&json!({"version":1,"bindings":[row.clone(),row]})).is_err()
        );
        let mut bytes = serde_json::to_vec(&valid).unwrap();
        bytes.resize(FORMAT.limit_kib * 1024 + 1, b' ');
        fs::write(&path, bytes).unwrap();
        assert!(Keymap::import_file(&path, &brushes).is_err());
    }

    #[test]
    fn relinking_checks_conflicts_before_and_after_picking_destinations() {
        let presets = crate::brushes::defaults();
        let row = |name: &str, key: &str| json!({"target":{"brush":name},"key":key,"primary":false,"shift":false,"alt":false,"control":false});
        let load = |bindings: Vec<serde_json::Value>| {
            let file = serde_json::from_value(
                json!({"version":1,"bindings":bindings}),
            )
            .unwrap();
            Import::prepare(&file, &presets)
        };
        assert!(load(vec![row("", "F8")]).is_err());
        assert!(load(vec![row("Old", "Escape")]).is_err());
        assert!(load(vec![row("Old", "F8"), row("Old", "F8")]).is_err());
        let mut pending = load(vec![
            row("Old", "F8"),
            row("Round pen", "F9"),
            row("Other", "F10"),
        ])
        .unwrap();
        assert!(pending.resolve(&presets).unwrap().is_none());
        assert!(!pending.available(0, 0));
        pending.choose(0, Some(1));
        assert!(!pending.available(2, 1));
        pending.choose(2, Some(1));
        assert!(pending.resolve(&presets).is_err());
        pending.choose(2, Some(2));
        let map = pending.resolve(&presets).unwrap().unwrap();
        assert_eq!(map.hint(Command::BrushPreset(0)), "F9");
        assert_eq!(map.hint(Command::BrushPreset(1)), "F8");
        assert_eq!(map.hint(Command::BrushPreset(2)), "F10");
    }

    #[test]
    fn physical_control_stays_distinct_except_portable_tab() {
        let mut entry = Entry {
            target: Target::Action(Command::NextCanvas),
            key: Key::Tab,
            primary: false,
            control: true,
            shift: false,
            alt: false,
        };
        let m = entry.chord(true).unwrap();
        let pc = entry.chord(false).unwrap();
        assert!(m.control && !m.primary && pc.primary && !pc.control);
        entry.primary = true;
        assert!(entry.chord(false).is_err());
        assert!(entry.chord(true).unwrap().primary);
        entry.primary = false;
        entry.key = Key::A;
        assert!(entry.chord(false).is_err());
        assert!(entry.chord(true).unwrap().control);
        entry.primary = true;
        entry.control = false;
        assert_eq!(entry.chord(false).unwrap(), entry.chord(true).unwrap());
    }
}
