//! Choose a replacement without changing either the saved or draft bindings.
use super::{Command, Import, Keymap, Preset, egui, widgets};
use crate::{brushes, settings::search::SearchInput, ui_text::search_text};
use egui::{Button, Id, Key, Ui, vec2};

#[derive(Default)]
pub(super) struct Picker {
    query: String,
    input: SearchInput,
    cursor: usize,
    // The preset list is immutable during exchange. Only visible rows need textures.
    tips: std::collections::BTreeMap<u8, egui::TextureHandle>,
}

impl Picker {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        source: &mut Import,
        brushes: &[Preset],
        draft: &Keymap,
    ) -> bool {
        let mut changed = false;
        for index in 0..source.links().len() {
            let row = &source.links()[index];
            if row.automatic {
                continue;
            }
            let old = row.slot;
            let mut next = old;
            ui.horizontal(|ui| {
                let (rect, _) = ui
                    .allocate_exact_size(vec2(21., 21.), egui::Sense::hover());
                widgets::paint_flat_icon(
                    ui,
                    rect,
                    widgets::Icon::Brush,
                    true,
                    20.,
                );
                let name = egui::RichText::new(&row.name).strong();
                ui.add(egui::Label::new(name).truncate())
                    .on_hover_text(&row.name);
            });
            let label = old.map_or("브러시 선택…", |slot| {
                draft.button_label(Command::BrushPreset(slot))
            });
            let width = ui.available_width();
            ui.horizontal(|ui| {
                let limit = if width > 480. { 162. } else { width * 0.38 };
                ui.add_sized(
                    [limit, 24.],
                    egui::Label::new(&row.keys).truncate(),
                )
                .on_hover_text(&row.keys);
                let w = (width - limit - ui.spacing().item_spacing.x).max(96.);
                let response = row_button(ui, w, label, false, Mark::Search)
                    .on_hover_text(format!(
                        "{} → {label} · Link brush shortcuts",
                        row.name
                    ));
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        response.enabled(),
                        format!("{} · {} → {label}", row.name, row.keys),
                    )
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(Id::new(("link_to", index)), response.rect)
                });
                let screen = ui.ctx().content_rect();
                let width = (screen.width() - 36.).clamp(132., w.max(340.));
                let mut popup =
                    egui::Popup::menu(&response).width(width).close_behavior(
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                    );
                if screen.height() < 700. || screen.width() < 500. {
                    popup = popup
                        .at_position(screen.center())
                        .align(egui::RectAlign {
                            parent: egui::Align2::CENTER_CENTER,
                            child: egui::Align2::CENTER_CENTER,
                        })
                        .align_alternatives(&[]);
                }
                let capture = ui.data_mut(|d| {
                    d.remove_temp::<String>(Id::new("capture-link-search"))
                });
                let opening = response.clicked() || capture.is_some();
                if capture.is_some() {
                    egui::Popup::open_id(
                        ui.ctx(),
                        egui::Popup::default_response_id(&response),
                    );
                }
                if opening {
                    self.input = Default::default();
                    self.query = capture.unwrap_or_default();
                    self.cursor = 0;
                }
                popup.show(|ui| {
                    ui.set_width(width);
                    if let Some(choice) =
                        self.search(ui, index, source, brushes, draft, opening)
                    {
                        next = choice;
                        ui.close();
                    }
                });
            });
            if old != next {
                source.choose(index, next);
                changed = true;
            }
            ui.separator();
        }
        changed
    }

    // None keeps the popup open. Some(None) explicitly clears an existing link.
    fn search(
        &mut self,
        ui: &mut Ui,
        index: usize,
        source: &Import,
        brushes: &[Preset],
        draft: &Keymap,
        opening: bool,
    ) -> Option<Option<u8>> {
        let old = source.links()[index].slot;
        let field = ui.make_persistent_id(("link-query", index));
        let nav = self.input.read_popup(ui, field, &mut self.query);
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            ui.memory_mut(|m| m.surrender_focus(field));
            ui.close();
            return None;
        }
        ui.spacing_mut().item_spacing = vec2(4., 4.);
        let reset = ui
            .horizontal(|ui| {
                let edit = ui.add_sized(
                    [(ui.available_width() - 30.).max(32.), 26.],
                    egui::TextEdit::singleline(&mut self.query)
                        .id(field)
                        .char_limit(80)
                        .hint_text("브러시 검색 · Search"),
                );
                let clear = ui
                    .add_enabled_ui(
                        !self.query.is_empty() && !self.input.composing,
                        |ui| {
                            widgets::icon(
                                ui,
                                widgets::Icon::Close,
                                false,
                                "검색어 지우기 · Clear search",
                            )
                        },
                    )
                    .inner
                    .clicked();
                if clear {
                    self.query.clear();
                }
                if opening || clear || nav.enter {
                    edit.request_focus();
                }
                edit.changed() || clear
            })
            .inner;
        let needle = search_text(&self.query);
        let name = |slot| draft.button_label(Command::BrushPreset(slot));
        let enabled =
            |slot| source.available(index, slot) && source.unique(slot);
        let results: Vec<_> = (0..brushes.len().min(64) as u8)
            .filter(|&slot| {
                needle.is_empty() || search_text(name(slot)).contains(&needle)
            })
            .collect();
        let choices: Vec<_> =
            results.iter().copied().filter(|&slot| enabled(slot)).collect();
        if reset || opening {
            self.cursor =
                choices.iter().position(|&slot| Some(slot) == old).unwrap_or(0);
        }
        self.cursor = self
            .cursor
            .saturating_add_signed(nav.direction)
            .min(choices.len().saturating_sub(1));
        let active = choices.get(self.cursor).copied();
        let mut pick = None;
        if nav.enter && active.is_some() && !reset {
            pick = Some(active);
        }
        let hint =
            format!("{}개  ·  ↑ ↓ 이동   Enter 선택   Esc 취소", choices.len());
        let hint_size = (ui.text_style_height(&egui::TextStyle::Button) * 0.7)
            .clamp(13., 18.);
        ui.add(
            egui::Label::new(egui::RichText::new(&hint).size(hint_size))
                .truncate(),
        )
        .on_hover_text(hint);
        ui.separator();
        let available = ui.ctx().content_rect().height() - 186.;
        let height = (available / 40.).floor().clamp(1., 7.) * 40. - 4.;
        // Keep the search field still while a query or IME preedit changes the row count.
        let mut list = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(height);
        if opening || reset {
            list = list.vertical_scroll_offset(0.);
        }
        let mut loaded = false;
        let mut visible = Vec::new();
        list.show(ui, |ui| {
            if results.is_empty() {
                ui.weak("일치하는 브러시가 없습니다.");
            }
            for slot in results {
                let selected = active == Some(slot);
                let reason = if !source.available(index, slot) {
                    "다른 브러시에 연결됨 · Already linked"
                } else {
                    "같은 이름이 있습니다 · Rename duplicates first"
                };
                let shown = ui.is_rect_visible(egui::Rect::from_min_size(
                    ui.next_widget_position(),
                    vec2(ui.available_width(), 38.),
                ));
                if shown {
                    visible.push(slot);
                    if !self.tips.contains_key(&slot) {
                        if loaded {
                            ui.ctx().request_repaint();
                        } else {
                            let image = brushes::library_tip_image(
                                &brushes[slot as usize].brush,
                            );
                            let handle = ui.ctx().load_texture(
                                "link-tip",
                                image,
                                egui::TextureOptions::LINEAR,
                            );
                            self.tips.insert(slot, handle);
                            loaded = true;
                        }
                    }
                }
                let choice = ui
                    .add_enabled_ui(enabled(slot), |ui| {
                        row_button(
                            ui,
                            ui.available_width(),
                            name(slot),
                            selected,
                            Mark::Tip(self.tips.get(&slot)),
                        )
                    })
                    .inner
                    .on_hover_text(name(slot))
                    .on_disabled_hover_text(reason);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(Id::new(("link", index, slot)), choice.rect)
                });
                if selected && (opening || reset || nav.direction != 0) {
                    choice.scroll_to_me(None);
                }
                if choice.clicked() {
                    pick = Some(Some(slot));
                }
            }
        });
        self.tips.retain(|slot, _| visible.contains(slot));
        if old.is_some() {
            ui.separator();
            let clear = ui.button("연결 해제");
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(Id::new(("unlink", index)), clear.rect)
            });
            if clear.clicked() {
                pick = Some(None);
            }
        }
        if pick.is_some() {
            ui.memory_mut(|m| m.surrender_focus(field));
        }
        pick
    }
}

enum Mark<'a> {
    Search,
    Tip(Option<&'a egui::TextureHandle>),
}

// Avoid letting long preset names stretch a narrow dialog. Retain numeric suffixes.
fn row_button(
    ui: &mut Ui,
    width: f32,
    name: &str,
    selected: bool,
    mark: Mark<'_>,
) -> egui::Response {
    let height = if matches!(mark, Mark::Tip(_)) { 36. } else { 28. };
    let response =
        ui.add_sized([width, height], Button::selectable(selected, ""));
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            response.enabled(),
            selected,
            name,
        )
    });
    let rect = response.rect;
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let slot = egui::Rect::from_center_size(
        rect.left_center() + vec2(height * 0.5, 0.),
        egui::Vec2::splat(height - 4.),
    );
    if let Mark::Tip(tip) = mark {
        ui.painter().rect_filled(slot, 3., egui::Color32::from_gray(49));
        if let Some(texture) = tip {
            let size = texture.size_vec2();
            egui::Image::new(texture).paint_at(
                ui,
                egui::Rect::from_center_size(
                    slot.center(),
                    size * (28. / size.max_elem()),
                ),
            );
        }
    } else {
        widgets::paint_flat_icon(ui, slot, widgets::Icon::Search, true, 18.);
    }
    let color =
        ui.style().interact_selectable(&response, selected).fg_stroke.color;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text =
        brushes::fit_brush_name(ui, name, width - height - 10., font, color);
    ui.painter().galley(
        egui::pos2(slot.right() + 6., rect.center().y - text.size().y * 0.5),
        text,
        color,
    );
    response
}
