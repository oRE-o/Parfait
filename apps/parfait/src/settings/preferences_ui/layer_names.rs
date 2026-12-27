use super::Page;
use crate::{app::Parfait, shortcuts::Command, ui_text::display_name, widgets};
use eframe::egui;
use parfait_core::{CopyNaming, Document};

impl Parfait {
    pub(crate) fn layer_preferences_menu_item(&mut self, ui: &mut egui::Ui) {
        self.layer_settings_link(
            ui,
            "레이어 환경설정…",
            "목록 크기, 레이어 복제 이름, 새 폴더 합성 모드와 마스크 표시 설정",
            false,
        );
    }

    pub(crate) fn mask_preferences_menu_item(&mut self, ui: &mut egui::Ui) {
        self.layer_settings_link(
            ui,
            "마스크 표시 설정…",
            "마스크 영역 색상과 불투명도 설정",
            true,
        );
    }

    fn layer_settings_link(
        &mut self,
        ui: &mut egui::Ui,
        title: &str,
        hint: &str,
        mask: bool,
    ) {
        let reason = self.layer_palette_color_reason();
        let response = ui
            .add_enabled_ui(reason.is_none(), |ui| {
                widgets::menu_item(ui, title, "")
            })
            .inner;
        if response.clicked() {
            self.execute_command(Command::EditPreferences, ui.ctx());
            if let Some(draft) = self.settings.dialog.as_mut() {
                draft.page = Page::Layers;
                if mask {
                    draft.page_search.query = "마스크".into();
                }
            }
            ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            ui.close();
        }
        if let Some(reason) = reason {
            response.on_disabled_hover_text(reason);
        } else {
            response.on_hover_text(hint);
        }
    }

    pub(super) fn copy_name_controls(
        &self,
        ui: &mut egui::Ui,
        naming: &mut CopyNaming,
    ) {
        use CopyNaming::*;
        for (mode, label) in [
            (Copy, "끝에 ‘copy’ 붙이기"),
            (Korean, "끝에 ‘복사’ 붙이기"),
            (Number, "번호 붙이기"),
            (Keep, "원래 이름 유지"),
        ] {
            let response = ui.radio_value(naming, mode, label);
            #[cfg(test)]
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new(("copy_name", mode)),
                    response.rect,
                )
            });
            #[cfg(not(test))]
            let _ = response;
        }
        ui.add_space(4.);
        let reset = ui
            .add_enabled(*naming != Copy, egui::Button::new("기본값으로 복원"));
        #[cfg(test)]
        ui.data_mut(|data| {
            data.insert_temp(egui::Id::new("copy_name_reset"), reset.rect)
        });
        if reset.clicked() {
            *naming = Copy;
        }
        ui.separator();
        let sample;
        let (doc, roots) = if self.documents.is_empty() {
            sample = {
                let mut d = Document::new(1, 1);
                d.layers[1].name = "선화".into();
                d
            };
            (&sample, 2)
        } else {
            let d = &self.documents.active_session.document;
            let mask = self.selected_layer_mask();
            (d, d.layer_selection_roots(mask).unwrap_or(mask))
        };
        let names = doc.layer_copy_names(roots, *naming);
        ui.strong(if self.documents.is_empty() {
            "미리 보기 · 예시"
        } else {
            "미리 보기 · 현재 선택"
        });
        // Bound text shaping even for imported layers with unusually long names.
        for (index, name) in names.iter().rev().take(3) {
            let old = short_name(&doc.layers[*index].name);
            let new = short_name(name);
            let line =
                format!("{}  →  {}", compact_name(&old), compact_name(&new));
            ui.add(egui::Label::new(line).truncate())
                .on_hover_text(format!("{old}\n→ {new}"));
        }
        if names.len() > 3 {
            ui.weak(format!("외 {}개", names.len() - 3));
        }
        if *naming == Number {
            ui.weak("같은 폴더에 있는 번호를 건너뜁니다. 예를 들어 ‘선화 2’가 있으면 ‘선화’의 복사본은 ‘선화 3’이 됩니다.");
        }
        ui.weak("앞으로 복제할 레이어와 폴더에 적용합니다. 폴더 안의 이름은 유지합니다.");
    }
}

fn compact_name(s: &str) -> String {
    let len = s.chars().count();
    if len <= 18 {
        return s.to_owned();
    }
    format!(
        "{}…{}",
        s.chars().take(7).collect::<String>(),
        s.chars().skip(len - 9).collect::<String>()
    )
}

fn short_name(s: &str) -> String {
    let mut text = display_name(
        &s.chars()
            .take(132)
            .map(|ch| if ch.is_control() { ' ' } else { ch })
            .collect::<String>(),
    );
    if s.chars().nth(132).is_some() {
        text.push('…');
    }
    text
}
