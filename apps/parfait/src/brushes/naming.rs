//! Preset slots are stable for shortcuts. Tool categories still use raw names.
use super::{
    Parfait, Preset, brush_label, finder, library_preview_image, widgets,
};
use crate::{settings::search, ui_text};
use eframe::egui;

pub(super) struct Draft {
    index: Option<usize>,
    original: String,
    text: String,
    input: search::SearchInput,
    focus: bool,
    preview: Option<egui::TextureHandle>,
}

impl Parfait {
    pub(crate) fn brush_name_open(&self) -> bool {
        self.brush_library.naming.is_some()
    }

    pub(super) fn brush_name_taken(
        &self,
        name: &str,
        except: Option<usize>,
    ) -> bool {
        let key = ui_text::search_text(name);
        self.presets.iter().enumerate().any(|(i, p)| {
            let (ko, en) = finder::names(&p.name);
            Some(i) != except
                && [ko, en].iter().any(|s| ui_text::search_text(s) == key)
        }) || self
            .tools
            .subtools
            .iter()
            .any(|t| ui_text::search_text(&t.name) == key)
    }

    pub(super) fn brush_copy_name(&self, source: &str) -> String {
        let base = finder::names(source)
            .0
            .chars()
            .filter(|c| !c.is_control())
            .take(28)
            .collect::<String>();
        for n in 2.. {
            let name = format!("{} {n}", base.trim());
            if !self.brush_name_taken(&name, None) {
                return name;
            }
        }
        unreachable!()
    }

    pub(crate) fn begin_brush_name(
        &mut self,
        index: Option<usize>,
        ctx: &egui::Context,
    ) {
        if self.dialog_open()
            || self.settings.reordering_bar()
            || self.spring_tool.is_some()
        {
            return;
        }
        let (original, text) = if let Some(i) = index {
            let Some(p) = self.presets.get(i) else {
                return;
            };
            (p.name.clone(), p.name.clone())
        } else {
            if self.navigation_tool != 0 {
                return;
            }
            (self.tip_name.clone(), self.brush_copy_name(&self.tip_name))
        };
        self.brush_library.naming = Some(Draft {
            index,
            original,
            text,
            input: Default::default(),
            focus: true,
            preview: None,
        });
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    fn checked_brush_name(
        &self,
        draft: &Draft,
    ) -> Result<String, &'static str> {
        if self.preferences_read_failed {
            return Err("설정을 읽지 못해 이름을 저장할 수 없습니다.");
        }
        if let Some(i) = draft.index {
            if self.presets.get(i).is_none_or(|p| p.name != draft.original) {
                return Err("브러시가 바뀌었습니다. 다시 열어 주세요.");
            }
        } else if self.presets.len() >= 64 {
            return Err(
                "최대 64개입니다. 사용하지 않는 브러시를 먼저 삭제하세요.",
            );
        } else if self.tip_name != draft.original || self.navigation_tool != 0 {
            return Err("현재 도구가 바뀌었습니다. 다시 열어 주세요.");
        }
        let name = ui_text::display_name(draft.text.trim());
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err("사용할 이름을 입력하세요.");
        }
        if name.len() > 128 || name.chars().count() > 32 {
            return Err("이름을 32자 이내로 줄여 주세요.");
        }
        if name == draft.original {
            return Err("새 이름을 입력하세요.");
        }
        if self.brush_name_taken(&name, draft.index)
            || (draft.index.is_some()
                && self.tip_name != draft.original
                && name == self.tip_name)
        {
            return Err("같은 이름의 도구가 있습니다.");
        }
        Ok(name)
    }

    fn apply_brush_name(&mut self, draft: &Draft) -> bool {
        let Ok(name) = self.checked_brush_name(draft) else {
            return false;
        };
        let assignments = self.tools.assignments.clone();
        let remembered = self.tools.remembered.clone();
        let tip = self.tip_name.clone();
        let old = &draft.original;
        if let Some(i) = draft.index {
            let category = self.tools.preset_category(&self.presets[i]);
            self.presets[i].name.clone_from(&name);
            for (n, _) in &mut self.tools.assignments {
                if n == old {
                    n.clone_from(&name);
                }
            }
            for (c, n) in &mut self.tools.remembered {
                if *c == category && n == old {
                    n.clone_from(&name);
                }
            }
            if self.tip_name == *old {
                self.tip_name.clone_from(&name);
            }
        } else {
            self.presets.push(Preset {
                name: name.clone(),
                brush: self.brush.clone(),
                properties: self.brush_details.properties,
                favorite: false,
            });
            self.tools.assign(name.clone(), self.tools.category);
            self.remember_tool(name.clone());
            self.tip_name.clone_from(&name);
        }
        self.keymap.set_presets(&self.presets);
        self.persist_preferences(true);
        if !self
            .preferences_saved
            .as_ref()
            .is_some_and(|saved| saved.matches(self))
        {
            if let Some(i) = draft.index {
                self.presets[i].name.clone_from(old);
            } else {
                self.presets.pop();
            }
            self.tip_name = tip;
            self.tools.assignments = assignments;
            self.tools.remembered = remembered;
            self.keymap.set_presets(&self.presets);
            self.error.get_or_insert_with(|| {
                "브러시를 저장하지 못해 변경을 되돌렸습니다.".into()
            });
            return false;
        }
        if draft.index.is_some() {
            for (_, _, n, _) in &mut self.brush_library.remembered {
                if n == old {
                    n.clone_from(&name);
                }
            }
        } else {
            self.brush_library.favorites_only = false;
            self.brush_library.query.clear();
        }
        true
    }

    pub(crate) fn brush_name_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.brush_library.naming.take() else {
            return;
        };
        let rename = draft.index.is_some();
        let mut accept = false;
        let mut cancel = false;
        let field_id = egui::Id::new("brush_name_field");
        let help = if rename {
            "즐겨찾기와 단축키, 메뉴 등록은 그대로 유지됩니다."
        } else {
            concat!(
                "현재 설정으로 새 브러시를 만듭니다. ",
                "원본과 단축키는 그대로 유지됩니다."
            )
        };
        let modal = egui::Modal::new(egui::Id::new("brush_name_modal"));
        modal.show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 52.).clamp(210., 362.));
            ui.spacing_mut().item_spacing.y = 7.;
            ui.heading(if rename {
                "브러시 이름 변경"
            } else {
                "다른 이름으로 저장"
            });
            let preset = draft.index.and_then(|i| self.presets.get(i));
            let category = preset
                .map_or(self.tools.category, |p| self.tools.preset_category(p));
            let brush = preset.map_or(&self.brush, |p| &p.brush);
            let preview = draft.preview.get_or_insert_with(|| {
                ctx.load_texture(
                    "brush-name-sample",
                    library_preview_image(brush),
                    egui::TextureOptions::LINEAR,
                )
            });
            egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .corner_radius(4.)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::new(&*preview)
                                .max_width(ui.available_width()),
                        );
                    });
                });
            ui.add(
                egui::Label::new(format!(
                    "{}   /   {}",
                    category.label(),
                    brush_label(&draft.original)
                ))
                .truncate(),
            )
            .on_hover_text(&draft.original);
            ui.separator();
            let nav = draft.input.read_popup(ui, field_id, &mut draft.text);
            cancel |= ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
            let field = ui.add(
                egui::TextEdit::singleline(&mut draft.text)
                    .id(field_id)
                    .desired_width(f32::INFINITY)
                    .hint_text("브러시 이름")
                    .char_limit(128),
            );
            if std::mem::take(&mut draft.focus) {
                search::select_all(&field, &draft.text);
            }
            let result = self.checked_brush_name(&draft);
            let ready = result.is_ok() && !draft.input.composing;
            let count =
                ui_text::display_name(draft.text.trim()).chars().count();
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!("{count} / 32"));
                if let Err(message) = &result {
                    if rename && draft.text == draft.original {
                        ui.weak(*message);
                    } else {
                        ui.colored_label(ui.visuals().warn_fg_color, *message);
                    }
                }
            });
            ui.add(egui::Label::new(help).wrap());
            ui.separator();
            widgets::action_row(ui, |ui| {
                cancel |= widgets::action_button(ui, "취소", 80.).clicked();
                accept = ui
                    .add_enabled_ui(ready, |ui| {
                        widgets::primary_button(
                            ui,
                            if rename { "이름 변경" } else { "저장" },
                            100.,
                        )
                    })
                    .inner
                    .clicked()
                    || (ready && nav.enter);
            });
        });
        if cancel || (accept && self.apply_brush_name(&draft)) {
            ctx.memory_mut(|m| m.surrender_focus(field_id));
            ctx.request_repaint();
        } else {
            self.brush_library.naming = Some(draft);
        }
    }
}

#[cfg(test)]
mod tests;
