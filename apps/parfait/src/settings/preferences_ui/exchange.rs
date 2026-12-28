//! Small, portable UI presets. Never deserialize general preferences here.
use super::*;
use crate::settings_file::{self, Format};
use crate::theme::{Accent, Brightness, Skin};
use crate::widgets::{self, Icon};
use anyhow::{Result, ensure};
use std::path::Path;

const FORMAT: Format = Format { extension: "pskin", limit_kib: 4 };
const VERSION: u32 = 2;

// Distinguish the omitted v1 field from an explicit null in invalid files.
fn present<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Brightness>, D::Error> {
    Brightness::deserialize(d).map(Some)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkinFile {
    version: u32,
    skin: Skin,
    accent: Accent,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    brightness: Option<Brightness>,
}

impl SkinFile {
    fn from_draft(options: &Options) -> Self {
        // Keep the original format when no extra information is needed.
        let brightness = (options.brightness != Brightness::Normal)
            .then_some(options.brightness);
        Self {
            version: if brightness.is_none() { 1 } else { VERSION },
            skin: options.skin,
            accent: options.accent,
            brightness,
        }
    }

    fn read(path: &Path) -> Result<Self> {
        let preset: Self = FORMAT.read(path)?;
        ensure!(
            matches!(
                (preset.version, preset.brightness),
                (1, None) | (VERSION, Some(_))
            ),
            "스킨 버전과 밝기 설정을 확인하세요 (v{}).",
            preset.version
        );
        Ok(preset)
    }

    fn save(&self, path: PathBuf) -> Result<()> {
        FORMAT.save(path, self)
    }
}

struct Comparison {
    name: String,
    before: SkinFile,
    hex: Option<String>,
    imported: SkinFile,
}

#[derive(Default)]
pub(in crate::settings) struct SkinExchange {
    comparison: Option<Comparison>,
    message: Option<Result<&'static str>>,
}

impl Parfait {
    pub(crate) fn open_skin_settings(&mut self, ctx: &egui::Context) {
        self.execute_command(Command::EditPreferences, ctx);
        if let Some(dialog) = &mut self.settings.dialog {
            dialog.page_search.reveal = Some(Section::Skin);
            dialog.page = Page::Interface;
        }
    }

    pub(crate) fn skin_drop_reason(
        &self,
        ctx: &egui::Context,
    ) -> Option<&'static str> {
        if self.file_opens.waiting()
            || !self.tabs.pending.is_empty()
            || self.tabs.in_flight.is_some()
        {
            return Some("파일 열기가 끝나면 스킨을 놓아 주세요.");
        }
        if egui::Popup::is_any_open(ctx) {
            return Some("열린 메뉴를 먼저 닫아 주세요.");
        }
        if self.error.is_none()
            && let Some(dialog) = &self.settings.dialog
            && dialog.command == Command::EditPreferences
            && dialog.profiles.is_none()
        {
            if dialog.page_search.input.composing || ctx.text_edit_focused() {
                return Some("입력을 마친 뒤 스킨을 놓아 주세요.");
            }
            if !dialog.valid_accent() {
                return Some("강조색을 여섯 자리 HEX로 입력하세요.");
            }
            return None;
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 먼저 닫아 주세요.");
        }
        if self.documents.is_empty() {
            return Some("그림을 연 뒤 스킨을 놓아 주세요.");
        }
        self.command_disabled_reason(Command::EditPreferences)
    }

    pub(crate) fn preview_skin_drop(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if let Some(reason) = self.skin_drop_reason(ctx) {
            self.notice = Some(reason.into());
            return;
        }
        if self.settings.dialog.is_none() {
            self.execute_command(Command::EditPreferences, ctx);
        }
        if let Some(dialog) = &mut self.settings.dialog {
            // A drop happens before settings_ui captures the old appearance.
            // Install only the validated preview and ignore the release frame.
            crate::file_dialog::clear_input(ctx);
            if dialog.read_skin(path) {
                dialog.candidate.appearance().install(ctx);
            }
            ctx.request_repaint();
        }
    }
}

impl SettingsDialog {
    fn read_skin(&mut self, path: &Path) -> bool {
        self.page_search.clear();
        self.page_search.reveal = Some(Section::Skin);
        self.page = Page::Interface;
        match SkinFile::read(path) {
            Ok(imported) => {
                self.skin_exchange.comparison = Some(Comparison {
                    name: settings_file::display_filename(path),
                    before: SkinFile::from_draft(&self.candidate),
                    hex: self.accent_hex.take(),
                    imported,
                });
                self.show_skin(imported, None);
                true
            }
            Err(e) => {
                self.skin_exchange.message = Some(Err(e));
                false
            }
        }
    }

    fn show_skin(&mut self, skin: SkinFile, hex: Option<String>) {
        self.candidate.skin = skin.skin;
        self.candidate.accent = skin.accent;
        self.candidate.brightness = skin.brightness.unwrap_or_default();
        self.accent_hex = hex;
        self.skin_exchange.message = None;
    }
}

impl SkinFile {
    fn comparison_button(
        &self,
        ui: &mut egui::Ui,
        title: &str,
        active: bool,
    ) -> bool {
        let brightness = if self.skin == Skin::Classic {
            "고정"
        } else {
            self.brightness.unwrap_or_default().label()
        };
        let accent = match self.accent {
            Accent::Custom(rgb) => crate::color_settings::hex(rgb),
            other => other.label().to_owned(),
        };
        let tip = format!("{} · {brightness} · {accent}", self.skin.name());
        let (ink, _) = self.accent.colors(self.skin);
        let id = egui::Id::new(("skin_chip", title));
        let dot = egui::Atom::custom(id, egui::Vec2::splat(12.));
        let button =
            egui::Button::new((dot, title)).selected(active).atom_ui(ui);
        if let Some(rect) = button.rect(id) {
            ui.painter().circle_filled(rect.center(), 4.5, ink);
        }
        let response = button.response.on_hover_text(tip);
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("skin_compare", title)), response.rect)
        });
        response.clicked()
    }

    fn matches(&self, options: &Options) -> bool {
        self.skin == options.skin
            && self.accent == options.accent
            && self.brightness.unwrap_or_default() == options.brightness
    }
}

pub(super) fn feedback(ui: &mut egui::Ui, dialog: &mut SettingsDialog) {
    if let Some(c) = &dialog.skin_exchange.comparison {
        let (old, new) = ui
            .horizontal_wrapped(|ui| {
                let after = c.imported.matches(&dialog.candidate);
                let before = c.before.matches(&dialog.candidate);
                let old =
                    c.before.comparison_button(ui, "이전", before && !after);
                let new = c.imported.comparison_button(ui, "파일", after);
                if !before && !after {
                    ui.weak("직접 수정");
                }
                let label = format!("{} · {}", c.imported.skin.name(), c.name);
                ui.add(egui::Label::new(&label).truncate())
                    .on_hover_text(label);
                (old, new)
            })
            .inner;
        if old {
            dialog.show_skin(c.before, c.hex.clone());
        } else if new {
            dialog.show_skin(c.imported, None);
        }
    }
    match &dialog.skin_exchange.message {
        Some(Err(error)) => {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        Some(Ok(text)) => {
            ui.label(*text);
        }
        None => {}
    }
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Parfait UI 스킨", &[FORMAT.extension])
}

pub(super) fn buttons(ui: &mut egui::Ui, dialog: &mut SettingsDialog) {
    // Keep the brightness controls in reach on compact displays.
    let compact = ui.available_size_before_wrap().x
        < ui.text_style_height(&egui::TextStyle::Button) * 15. + 84.;
    let action = |ui: &mut egui::Ui, icon, label: &str, tip: &str, enabled| {
        if compact {
            ui.add_enabled_ui(enabled, |ui| widgets::icon(ui, icon, false, tip))
                .inner
        } else {
            widgets::labeled_action(ui, icon, label, tip, false, enabled)
        }
    };
    let import = action(
        ui,
        Icon::Import,
        "가져오기…",
        "스킨 가져오기 · .pskin · Preview skin",
        true,
    );
    if import.clicked()
        && let Some(path) =
            picker().set_title("UI 스킨 가져오기").guarded(ui.ctx()).pick_file()
    {
        dialog.read_skin(&path);
    }
    let export = action(
        ui,
        Icon::SaveAs,
        "내보내기…",
        "스킨·밝기·강조색 내보내기 · .pskin · Export skin",
        dialog.valid_accent(),
    )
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
                .map(|_| "스킨·밝기·강조색을 파일에 저장했습니다."),
        );
    }
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new("skin_import"), import.rect);
        d.insert_temp(egui::Id::new("skin_export"), export.rect);
    });
    if dialog.skin_exchange.comparison.is_some() {
        let undo_tip =
            "가져오기 취소 · 파일을 열기 직전으로 복원 · Undo import";
        let undo = if ui.available_size_before_wrap().x
            < ui.text_style_height(&egui::TextStyle::Button) * 7. + 32.
        {
            widgets::icon(ui, Icon::Undo, false, undo_tip)
        } else {
            action(ui, Icon::Undo, "가져오기 취소", undo_tip, true)
        };
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::new("skin_undo"), undo.rect));
        if undo.clicked()
            && let Some(previous) = dialog.skin_exchange.comparison.take()
        {
            dialog.show_skin(previous.before, previous.hex);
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
                let file = SkinFile::from_draft(&Options {
                    skin,
                    accent,
                    ..Default::default()
                });
                assert_eq!(file.version, 1);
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
    fn skin_file_nondefault_brightness_uses_v2_and_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        for brightness in [Brightness::Bright, Brightness::Dim] {
            let file = SkinFile::from_draft(&Options {
                brightness,
                skin: Skin::Plum,
                accent: Accent::Custom([1, 9, 50]),
                ..Default::default()
            });
            assert_eq!(file.version, 2);
            assert_eq!(file.brightness, Some(brightness));
            let path = dir.path().join(format!("{brightness:?}.pskin"));
            file.save(path.clone()).unwrap();
            assert_eq!(SkinFile::read(&path).unwrap(), file);
        }
    }

    #[test]
    fn skin_file_rejects_unknown_extra_invalid_missing_and_large() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("skin.PSKIN");
        assert!(SkinFile::read(&path).is_err());
        for bad in [
            "[]",
            r#"{"version":1,"skin":"plum","accent":"auto","brightness":null}"#,
            r#"{"version":1,"skin":"plum","accent":"auto","brightness":"dim"}"#,
            r#"{"version":2,"skin":"plum","accent":"auto","brightness":"glare"}"#,
            r#"{"version":3,"skin":"plum","accent":"auto","brightness":"dim"}"#,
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
        bytes.resize(FORMAT.limit_kib * 1024, b' ');
        fs::write(&path, &bytes).unwrap();
        assert!(SkinFile::read(&path).is_ok());
        fs::write(path.with_extension("json"), &bytes).unwrap();
        assert!(SkinFile::read(&path.with_extension("json")).is_err());
        bytes.push(b' ');
        fs::write(&path, &bytes).unwrap();
        assert!(SkinFile::read(&path).is_err());
    }
}
