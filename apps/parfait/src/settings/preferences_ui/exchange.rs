//! Small, portable UI presets. Never deserialize general preferences here.
use super::*;
use crate::theme::{Accent, Skin};
use anyhow::{Context, Result, ensure};
use std::{fs::File, io::Read, path::Path};

const LIMIT: u64 = 4096;
const VERSION: u32 = 1;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkinFile {
    version: u32,
    skin: Skin,
    accent: Accent,
}

impl SkinFile {
    fn from_draft(options: &Options) -> Self {
        Self { version: VERSION, skin: options.skin, accent: options.accent }
    }

    fn check_extension(path: &Path) -> Result<()> {
        ensure!(
            path.extension().is_some_and(|s| s.eq_ignore_ascii_case("pskin")),
            "확장자가 .pskin인 파일을 선택하세요."
        );
        Ok(())
    }

    fn read(path: &Path) -> Result<Self> {
        Self::check_extension(path)?;
        let metadata =
            path.metadata().context("스킨 파일을 찾거나 열 수 없습니다.")?;
        ensure!(metadata.is_file(), "일반 파일을 선택하세요.");
        let mut bytes = Vec::new();
        File::open(path)
            .context("스킨 파일을 열 수 없습니다.")?
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .context("스킨 파일을 읽지 못했습니다.")?;
        ensure!(
            bytes.len() as u64 <= LIMIT,
            "4 KiB 이하의 스킨 파일만 열 수 있습니다."
        );
        let preset: Self = serde_json::from_slice(&bytes)
            .context("스킨 또는 강조색 형식이 잘못되었습니다.")?;
        ensure!(
            preset.version == VERSION,
            "지원하지 않는 스킨 버전입니다 (v{}).",
            preset.version
        );
        Ok(preset)
    }

    fn save(&self, mut path: PathBuf) -> Result<()> {
        if path.extension().is_none() {
            path.set_extension("pskin");
        }
        Self::check_extension(&path)?;
        ensure!(
            !path.try_exists()?,
            "이미 있는 파일입니다. 새 이름으로 저장하세요."
        );
        let bytes = serde_json::to_vec_pretty(self)?;
        crate::file_exports::write_small_export(&path, &bytes, false)
            .context("스킨 저장에 실패했습니다. 위치와 파일 이름을 확인하세요.")
    }
}

#[derive(Default)]
pub(in crate::settings) struct SkinExchange {
    previous: Option<(SkinFile, Option<String>)>,
    message: Option<Result<&'static str>>,
}

impl SkinExchange {
    pub(super) fn feedback(&self, ui: &mut egui::Ui) {
        match &self.message {
            Some(Err(error)) => {
                ui.colored_label(egui::Color32::LIGHT_RED, error.to_string());
            }
            Some(Ok(text)) => {
                ui.weak(*text);
            }
            None => {}
        }
    }
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Parfait UI 스킨", &["pskin"])
}

pub(super) fn buttons(ui: &mut egui::Ui, dialog: &mut SettingsDialog) {
    let import = ui.button("가져오기…").on_hover_text(
        "스킨과 강조색만 미리 봅니다 (.pskin). 확인을 눌러 적용하세요.",
    );
    if import.clicked()
        && let Some(path) =
            picker().set_title("UI 스킨 가져오기").guarded(ui.ctx()).pick_file()
    {
        dialog.skin_exchange.message =
            Some(SkinFile::read(&path).map(|preset| {
                dialog.skin_exchange.previous = Some((
                    SkinFile::from_draft(&dialog.candidate),
                    dialog.accent_hex.take(),
                ));
                dialog.candidate.skin = preset.skin;
                dialog.candidate.accent = preset.accent;
                dialog.page_search.clear();
                dialog.page_search.reveal = Some(Section::Skin);
                "스킨과 강조색을 불러왔습니다. 확인을 눌러 적용하세요."
            }));
    }
    let export = ui
        .add_enabled(dialog.valid_accent(), egui::Button::new("내보내기…"))
        .on_hover_text("미리 보는 스킨과 강조색을 새 .pskin 파일로 저장합니다.")
        .on_disabled_hover_text("강조색을 여섯 자리 HEX로 입력하세요.");
    if export.clicked()
        && let Some(path) = picker()
            .set_title("UI 스킨 내보내기")
            .set_file_name(format!(
                "Parfait-{}.pskin",
                dialog.candidate.skin.name()
            ))
            .guarded(ui.ctx())
            .save_file()
    {
        dialog.skin_exchange.message = Some(
            SkinFile::from_draft(&dialog.candidate)
                .save(path)
                .map(|_| "스킨과 강조색을 파일에 저장했습니다."),
        );
    }
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new("skin_import"), import.rect);
        d.insert_temp(egui::Id::new("skin_export"), export.rect);
    });
    if dialog.skin_exchange.previous.is_some() {
        let undo = ui.button("가져오기 취소").on_hover_text(
            "마지막으로 파일을 열기 직전의 스킨과 강조색으로 돌아갑니다.",
        );
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("skin_undo"), undo.rect));
        if undo.clicked()
            && let Some((old, hex)) = dialog.skin_exchange.previous.take()
        {
            dialog.candidate.skin = old.skin;
            dialog.candidate.accent = old.accent;
            dialog.accent_hex = hex;
            dialog.skin_exchange.message = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn skin_file_only_exports_appearance_and_never_replaces() {
        let dir = tempfile::tempdir().unwrap();
        for skin in Skin::ALL {
            for accent in
                Accent::ALL.into_iter().chain([Accent::Custom([12, 24, 48])])
            {
                let file = SkinFile { version: VERSION, skin, accent };
                let path = dir.path().join("테스트.pskin");
                file.save(path.with_extension("")).unwrap();
                assert_eq!(SkinFile::read(&path).unwrap(), file);
                let json = fs::read(&path).unwrap();
                let value: serde_json::Value =
                    serde_json::from_slice(&json).unwrap();
                assert_eq!(value.as_object().unwrap().len(), 3);
                if let Accent::Custom(rgb) = accent {
                    assert_eq!(
                        value["accent"]["custom"],
                        serde_json::json!(rgb)
                    );
                }
                assert!(file.save(path.clone()).is_err());
                assert!(file.save(path.with_extension("")).is_err());
                assert!(file.save(path.with_extension("png")).is_err());
                assert_eq!(fs::read(&path).unwrap(), json);
                fs::remove_file(path).unwrap();
            }
        }
    }

    #[test]
    fn skin_file_rejects_unknown_extra_invalid_missing_and_large() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("skin.PSKIN");
        assert!(SkinFile::read(&path).is_err());
        for bad in [
            "[]",
            r#"{"version":2,"skin":"lagoon","accent":"auto"}"#,
            r#"{"version":1,"skin":"plum","accent":"mint","font_path":"font.ttf"}"#,
            r#"{"version":1,"skin":"plum","accent":{"custom":[256,0,3]}}"#,
            r#"{"version":1,"skin":"unknown","accent":"auto"}"#,
            r#"{"version":1,"skin":"lagoon","accent":"blue","accent":"auto"}"#,
        ] {
            fs::write(&path, bad).unwrap();
            assert!(SkinFile::read(&path).is_err(), "{bad}");
        }
        let mut bytes =
            br#"{"version":1,"skin":"lagoon","accent":"auto"}"#.to_vec();
        bytes.resize(LIMIT as usize, b' ');
        fs::write(&path, &bytes).unwrap();
        assert!(SkinFile::read(&path).is_ok());
        fs::write(path.with_extension("json"), &bytes).unwrap();
        assert!(SkinFile::read(&path.with_extension("json")).is_err());
        bytes.push(b' ');
        fs::write(&path, &bytes).unwrap();
        assert!(SkinFile::read(&path).is_err());
    }
}
