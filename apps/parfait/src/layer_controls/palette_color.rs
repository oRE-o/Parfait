use crate::app::Parfait;
use eframe::egui::{self, Color32};
use parfait_core::{Document, LayerId};

const SNAPSHOT_LIMIT: u64 = 512 * 1024 * 1024;
pub(crate) const COLORS: [(&str, Option<[u8; 3]>); 8] = [
    ("없음", None),
    ("빨강", Some([216, 96, 96])),
    ("주황", Some([220, 152, 83])),
    ("노랑", Some([211, 195, 102])),
    ("초록", Some([111, 177, 125])),
    ("파랑", Some([105, 152, 211])),
    ("보라", Some([168, 130, 201])),
    ("회색", Some([154, 154, 154])),
];
struct Change {
    ids: Vec<LayerId>,
    color: Option<[u8; 3]>,
}
fn plan(
    document: &Document,
    selected: u64,
    color: Option<[u8; 3]>,
    limit: u64,
) -> Result<Option<Change>, &'static str> {
    let ids: Vec<_> = document
        .layers
        .iter()
        .enumerate()
        .filter(|(i, layer)| {
            selected & (1 << i) != 0 && document.layer_color(layer.id) != color
        })
        .map(|(_, layer)| layer.id)
        .collect();
    if ids.is_empty() {
        return Ok(None);
    }
    // Only the small metadata vectors are copied; all artwork buffers stay shared.
    let mut draft = document.clone();
    for &id in &ids {
        draft.set_layer_color(id, color);
    }
    if parfait_storage::snapshot_size(&draft).is_none_or(|n| n > limit) {
        return Err("레이어 구분 색상이 작업 파일의 저장 한도를 초과합니다.");
    }
    Ok(Some(Change { ids, color }))
}
fn hex(color: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}
fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let text = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&text[0..2], 16).ok()?,
        u8::from_str_radix(&text[2..4], 16).ok()?,
        u8::from_str_radix(&text[4..6], 16).ok()?,
    ])
}
impl Parfait {
    fn layer_palette_color_reason(&self) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("열린 그림이 없습니다.");
        }
        if self.dialog_open() {
            return Some("현재 편집 창을 마쳐 주세요.");
        }
        if self.documents.active_session.editing.stroke.is_some()
            || self.documents.active_session.layer_ui.list.owns_pointer()
            || self.documents.active_session.layer_ui.list.has_name_editor()
            || self.workspace.has_drag()
            || self.workspace.resizing
        {
            return Some("현재 그리기·레이어·팔레트 이동을 마쳐 주세요.");
        }
        None
    }
    fn apply_layer_palette_color(
        &mut self,
        color: Option<[u8; 3]>,
    ) -> Result<bool, &'static str> {
        if let Some(reason) = self.layer_palette_color_reason() {
            return Err(reason);
        }
        let Some(change) = plan(
            &self.documents.active_session.document,
            self.selected_layer_mask(),
            color,
            SNAPSHOT_LIMIT,
        )?
        else {
            return Ok(false);
        };
        let before =
            self.documents.active_session.document.layer_colors.clone();
        self.edit_named("레이어 구분 색상", |d| {
            for id in change.ids {
                d.set_layer_color(id, change.color);
            }
        });
        Ok(self.documents.active_session.document.layer_colors != before)
    }
    fn palette_color_state(
        &self,
        active: usize,
    ) -> (u64, Option<Option<[u8; 3]>>) {
        let doc = &self.documents.active_session.document;
        let selected = self.selected_layer_mask();
        let color = doc.layer_color(doc.layers[active].id);
        let common = doc
            .layers
            .iter()
            .enumerate()
            .filter(|(i, _)| selected & (1 << i) != 0)
            .all(|(_, l)| doc.layer_color(l.id) == color)
            .then_some(color);
        (selected, common)
    }
    pub(crate) fn layer_color_menu(
        &mut self,
        ui: &mut egui::Ui,
        active: usize,
    ) {
        let (selected, common) = self.palette_color_state(active);
        let label =
            egui::RichText::new(if common.is_none() { "≠" } else { "■" })
                .color(
                    common
                        .flatten()
                        .map_or(Color32::from_gray(155), |[r, g, b]| {
                            Color32::from_rgb(r, g, b)
                        }),
                );
        let reason = self.layer_palette_color_reason();
        let response = ui
            .add_enabled_ui(reason.is_none(), |ui| {
                ui.push_id(self.documents.active_session.key, |ui| {
                    egui::containers::menu::MenuButton::new(label)
                        .config(
                            egui::containers::menu::MenuConfig::new()
                                .close_behavior(
                                egui::PopupCloseBehavior::CloseOnClickOutside,
                            ),
                        )
                        .ui(ui, |ui| self.layer_palette_color_choices(ui))
                        .0
                })
                .inner
            })
            .inner;
        let state = match common {
            None => "혼합".into(),
            Some(None) => "없음".into(),
            Some(Some(color)) => hex(color),
        };
        let title = format!(
            "레이어 구분 색상: {state} · {}개 선택",
            selected.count_ones()
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled() && reason.is_none(),
                &title,
            )
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("layer_palette_button"), response.rect)
        });
        response.on_hover_text(reason.unwrap_or("선택한 레이어의 구분 색상을 함께 변경합니다. 그림 색은 바뀌지 않습니다."));
    }
    pub(crate) fn layer_palette_color_choices(&mut self, ui: &mut egui::Ui) {
        let active = self.documents.active_session.document.active;
        let (selected, common) = self.palette_color_state(active);
        ui.set_min_width(192.);
        ui.label(format!(
            "레이어 구분 색상 · {}개 선택",
            selected.count_ones()
        ));
        if let Some(reason) = self.layer_palette_color_reason() {
            ui.weak(reason);
            ui.disable();
        }
        for (name, color) in COLORS {
            let text = egui::RichText::new(format!("■  {name}")).color(
                color.map_or(Color32::from_gray(195), |[r, g, b]| {
                    Color32::from_rgb(r, g, b)
                }),
            );
            let response = ui.selectable_label(common == Some(color), text);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("layer_palette_choice", name)),
                    response.rect,
                )
            });
            if response.clicked() {
                if let Err(reason) = self.apply_layer_palette_color(color) {
                    self.notice = Some(reason.into());
                }
                ui.close();
            }
        }
        ui.separator();
        let label = ui.label("사용자 색상 (#RRGGBB)");
        let doc = &self.documents.active_session.document;
        let key = ui.id().with((
            "layer_palette_hex",
            self.documents.active_session.key,
            doc.layers
                .iter()
                .enumerate()
                .filter(|(i, _)| selected & (1 << i) != 0)
                .map(|(_, l)| (l.id, doc.layer_color(l.id)))
                .collect::<Vec<_>>(),
        ));
        let initial = common
            .flatten()
            .or_else(|| doc.layer_color(doc.layers[active].id))
            .unwrap_or([105, 152, 211]);
        let mut text = ui
            .data(|d| d.get_temp::<String>(key))
            .unwrap_or_else(|| hex(initial));
        ui.horizontal(|ui| {
            let mut rgb = parse_hex(&text).unwrap_or(initial);
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                text = hex(rgb);
            }
            let response = ui
                .add_sized(
                    [88., 22.],
                    egui::TextEdit::singleline(&mut text)
                        .char_limit(7)
                        .hint_text("#RRGGBB"),
                )
                .labelled_by(label.id);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("layer_palette_hex_field"),
                    response.rect,
                )
            });
            #[cfg(not(test))]
            let _ = response;
            let parsed = parse_hex(&text);
            let apply =
                ui.add_enabled(parsed.is_some(), egui::Button::new("적용"));
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("layer_palette_hex_apply"),
                    apply.rect,
                )
            });
            if apply.clicked() {
                if let Err(reason) = self.apply_layer_palette_color(parsed) {
                    self.notice = Some(reason.into());
                }
                ui.close();
            }
        });
        if parse_hex(&text).is_none() {
            ui.colored_label(
                Color32::LIGHT_RED,
                "RRGGBB 형식의 6자리 색상값을 입력해 주세요.",
            );
        }
        ui.data_mut(|d| d.insert_temp(key, text));
        ui.weak("그림 색은 바뀌지 않습니다.");
    }
}

#[cfg(test)]
mod tests;
