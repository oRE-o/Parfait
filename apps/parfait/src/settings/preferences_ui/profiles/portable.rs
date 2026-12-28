//! One allowlisted settings snapshot. No local preset names, paths or library.
use super::*;
use crate::settings_file::Format;
use std::path::Path;

const FORMAT: Format = Format { extension: "pprefs", limit_kib: 16 };

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Portable {
    version: u32,
    profile: Profile,
}

impl Portable {
    fn read(path: &Path) -> Result<Profile> {
        let file: Self = FORMAT.read(path)?;
        ensure!(
            file.version == 1,
            "지원하지 않는 환경 설정 파일 버전입니다 (v{}).",
            file.version
        );
        file.profile.validate()?;
        Ok(file.profile)
    }
    fn save(path: PathBuf, draft: &Profile) -> Result<()> {
        draft.validate()?;
        FORMAT.save(path, &Self { version: 1, profile: draft.clone() })
    }
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new()
        .add_filter("Parfait 환경 설정 · Preferences", &[FORMAT.extension])
}

impl Parfait {
    pub(crate) fn profile_drop_reason(&self) -> Option<&'static str> {
        if self.file_opens.waiting()
            || !self.tabs.pending.is_empty()
            || self.tabs.in_flight.is_some()
        {
            return Some("파일 열기가 끝나면 환경 설정 파일을 놓아 주세요.");
        }
        if self.error.is_none()
            && let Some(profiles) =
                self.settings.dialog.as_ref().and_then(|d| d.profiles.as_ref())
        {
            return profiles
                .manager
                .confirming()
                .then_some("프리셋 삭제 확인을 마쳐 주세요.");
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 먼저 닫아 주세요.");
        }
        if self.documents.is_empty() {
            return Some("그림을 연 뒤 환경 설정 파일을 놓아 주세요.");
        }
        self.command_disabled_reason(Command::PreferencePresets)
    }

    pub(crate) fn preview_preference_file(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            return;
        }
        if let Some(reason) = self.profile_drop_reason() {
            self.notice = Some(reason.into());
            return;
        }
        if self.settings.dialog.is_none() {
            self.execute_command(Command::PreferencePresets, ctx);
        }
        if let Some(profiles) =
            self.settings.dialog.as_mut().and_then(|d| d.profiles.as_mut())
        {
            profiles.read_file(path);
            ctx.memory_mut(|m| m.stop_text_input());
            ctx.request_repaint();
        }
    }
}

impl Profiles {
    fn read_file(&mut self, path: &Path) {
        self.reset_scroll = true;
        self.message = match Portable::read(path) {
            Ok(profile) => {
                self.manager.clear();
                let mut preview = Preview::new(&self.current, &profile);
                let leaf =
                    path.file_name().unwrap_or_default().to_string_lossy();
                preview.filename = Some(
                    crate::ui_text::display_name(&leaf)
                        .chars()
                        .filter(|ch| !ch.is_control())
                        .collect(),
                );
                self.preview = Some(preview);
                None
            }
            // Do not leave an enabled Apply button for a different file after a failed read.
            Err(e) => {
                self.manager.clear();
                self.preview = None;
                Some(Err(e))
            }
        };
    }

    pub(super) fn files(&mut self, ui: &mut egui::Ui) {
        let line = ui.text_style_height(&egui::TextStyle::Button);
        let compact = ui.available_width() < line * 13. + 78.;
        let (mut open, export) = ui
            .horizontal(|ui| {
                let import = widgets::labeled_action(
                    ui,
                    widgets::Icon::Import,
                    if compact { "열기…" } else { "파일 열기…" },
                    concat!(
                        ".pprefs 파일의 변경을 먼저 비교합니다.\n",
                        "Preview preferences · Ctrl/Cmd+O"
                    ),
                    false,
                    true,
                );
                let save = widgets::labeled_action(
                    ui,
                    widgets::Icon::SaveAs,
                    if compact {
                        "내보내기…"
                    } else {
                        "초안 내보내기…"
                    },
                    concat!(
                        "현재 초안의 네 분류를 새 .pprefs 파일로 저장합니다.\n",
                        "비교 중인 설정은 초안에 반영한 뒤 내보내세요.\n",
                        "Export current draft"
                    ),
                    false,
                    true,
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("pprefs_import"), import.rect);
                    d.insert_temp(egui::Id::new("pprefs_export"), save.rect);
                });
                if ui.available_width() > (line * 4.).max(90.) {
                    ui.weak(".pprefs");
                }
                (import.clicked(), save.clicked())
            })
            .inner;
        if ui.is_enabled()
            && !egui::Popup::is_any_open(ui.ctx())
            && !ui.ctx().text_edit_focused()
        {
            ui.input_mut(|i| {
                if i.events.iter().any(|e| matches!(e, egui::Event::Ime(_))) {
                    return;
                }
                i.events.retain(|e| {
                    if let egui::Event::Key {
                        key: egui::Key::O,
                        pressed: true,
                        modifiers,
                        repeat,
                        ..
                    } = e
                        && modifiers.command_only()
                    {
                        open |= !repeat;
                        return false;
                    }
                    true
                });
            });
        }
        if open {
            if let Some(path) = picker()
                .set_title("환경 설정 파일 미리보기")
                .guarded(ui.ctx())
                .pick_file()
            {
                self.read_file(&path);
            }
        } else if export
            && let Some(path) = picker()
                .set_title("환경 설정 초안 내보내기")
                .set_file_name("Parfait.pprefs")
                .guarded(ui.ctx())
                .save_file()
        {
            self.message = Some(
                Portable::save(path, &self.current)
                    .map(|_| "현재 초안을 새 .pprefs 파일로 저장했습니다."),
            );
            self.reset_scroll = true;
        }
    }

    pub(super) fn file_header(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(name) =
            self.preview.as_ref().and_then(|p| p.filename.as_ref())
        else {
            return false;
        };
        let clear = ui
            .horizontal(|ui| {
                let close = widgets::icon(
                    ui,
                    widgets::Icon::Close,
                    false,
                    "파일 미리보기 닫기 · Return to local presets",
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("pprefs_clear"), close.rect)
                });
                ui.add(
                    egui::Label::new(egui::RichText::new(name).strong())
                        .truncate(),
                )
                .on_hover_text(name);
                close.clicked()
            })
            .inner;
        if clear {
            self.preview = None;
            self.message = None;
            self.reset_scroll = true;
            ui.ctx().request_repaint();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn portable_preferences_validate_version_size_schema_and_legacy_display_defaults()
     {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("작업.PPREFS");
        let sample =
            include_str!("../../../../../../docs/samples/illustration.pprefs");
        std::fs::write(&path, sample).unwrap();
        let profile = Portable::read(&path).unwrap();
        assert_eq!(profile.skin, Skin::Lagoon);
        assert!(profile.overrides.custom(ToolCategory::Pen));
        let mut old: Value = serde_json::from_str(sample).unwrap();
        old["profile"].as_object_mut().unwrap().remove("brush_samples");
        std::fs::write(&path, old.to_string()).unwrap();
        assert_eq!(
            Portable::read(&path).unwrap().brush_samples,
            BrushSamples::Stroke
        );
        for (key, bad) in [
            ("skin", json!("future")),
            ("font_size", json!(120)),
            ("mask_opacity", json!(150)),
            (
                "overrides",
                json!([
                    ["Pen", [true, true, true, true, true, true]],
                    ["Pen", [true, true, true, true, true, true]]
                ]),
            ),
            ("font_path", json!("private")),
            ("gestures", json!([false])),
        ] {
            let mut invalid = old.clone();
            invalid["profile"][key] = bad;
            std::fs::write(&path, invalid.to_string()).unwrap();
            assert!(Portable::read(&path).is_err(), "{key}");
        }
        old["version"] = json!(2);
        std::fs::write(&path, old.to_string()).unwrap();
        assert!(Portable::read(&path).is_err());
        std::fs::write(&path, format!("{sample}{}", " ".repeat(16 * 1024)))
            .unwrap();
        assert!(Portable::read(&path).is_err());
        let wrong = dir.path().join("private.json");
        std::fs::write(&wrong, sample).unwrap();
        assert!(Portable::read(&wrong).is_err());
        assert!(Portable::save(wrong.clone(), &profile).is_err());
        assert_eq!(std::fs::read_to_string(wrong).unwrap(), sample);
    }
}
