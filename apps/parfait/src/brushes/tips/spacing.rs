//! Snapshot the checked results so unrelated selections never change.
use super::{Item, Review, Source, edit, egui, widgets};
use crate::brushes::preview::Preview;
use egui::{Key, Modifiers, Ui, vec2};
use widgets::Icon;

pub(super) fn button(
    ui: &mut Ui,
    visible: &[usize],
    items: &[Item],
    composing: bool,
) -> bool {
    let count = visible.iter().filter(|&&i| items[i].selected).count();
    let response = ui.add_enabled_ui(count > 0, |ui| {
        widgets::icon(ui, Icon::Ruler, false, &format!(
            "결과 중 선택한 {count}개 간격 편집 · Spacing for checked results · Shift+F2"
        ))
    }).inner.on_disabled_hover_text("먼저 결과에서 브러시를 선택하세요. · Check tips first.");
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("tip-filter", "spacing")), response.rect)
    });
    let key = !composing
        && !egui::Popup::is_any_open(ui.ctx())
        && ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F2));
    count > 0 && (response.clicked() || key)
}

pub(super) struct Draft {
    checked: Vec<usize>,
    hidden: usize,
    presets: usize,
    include_presets: bool,
    restore: bool,
    value: f32,
    cursor: usize,
    sample: Option<(usize, f32, Preview)>,
    keys: widgets::dialog_keys::DialogKeys,
}

impl Review {
    pub(super) fn edit_spacing(&mut self, visible: &[usize]) {
        if self.library_export()
            || self.canvas.is_some()
            || self.items.len() < 2
        {
            return;
        }
        let checked: Vec<_> = visible
            .iter()
            .copied()
            .filter(|&i| self.items[i].selected)
            .collect();
        let Some(&first) = checked.first() else { return };
        let ordinary = checked
            .iter()
            .copied()
            .filter(|&i| self.items[i].source != Source::Preset);
        let index = ordinary.clone().next().unwrap_or(first);
        let value = self.items[index].preset.brush.spacing;
        // When the initial values differ, show an affected sample first.
        let cursor = ordinary
            .clone()
            .position(|i| self.items[i].preset.brush.spacing != value)
            .unwrap_or(0);
        self.spacing = Some(Draft {
            hidden: self.items.iter().filter(|i| i.selected).count()
                - checked.len(),
            presets: checked.len() - ordinary.count(),
            checked,
            include_presets: false,
            restore: false,
            value,
            cursor,
            sample: None,
            keys: Default::default(),
        });
    }

    pub(super) fn spacing_ui(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.spacing.take() else { return };
        let modal = egui::Modal::new(egui::Id::new("batch-import-spacing"));
        let result = modal.show(ctx, |ui| draft.show(ui, &self.items));
        match result.inner {
            Some(true) => {
                for &index in &draft.checked {
                    let item = &mut self.items[index];
                    if draft.includes(item) {
                        item.set_spacing(draft.target(item));
                    }
                }
                self.strokes = true;
            }
            None if !result.should_close() => {
                self.spacing = Some(draft);
                return;
            }
            _ => {}
        }
        ctx.memory_mut(|m| m.stop_text_input());
        ctx.request_repaint();
    }
}

impl Draft {
    fn includes(&self, item: &Item) -> bool {
        self.include_presets || item.source != Source::Preset
    }

    fn target(&self, item: &Item) -> f32 {
        if self.restore { item.original_spacing() } else { self.value }
    }

    fn show(&mut self, ui: &mut Ui, items: &[Item]) -> Option<bool> {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(234., 424.));
        ui.spacing_mut().item_spacing = vec2(6., 7.);
        let apply = self.keys.apply_shortcut(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(24., 24.), egui::Sense::hover());
            widgets::paint_flat_icon(ui, rect, Icon::Ruler, true, 22.);
            ui.strong("브러시 간격 일괄 변경");
            ui.weak(format!("{}개 선택", self.checked.len()));
        });
        if self.hidden > 0 {
            ui.weak(format!("검색으로 숨긴 선택 {}개 제외", self.hidden));
        }
        ui.separator();
        let room = (screen.y - ui.min_rect().height() - 118.).max(82.);
        let changed = egui::ScrollArea::vertical()
            .max_height(room)
            .show(ui, |ui| self.controls(ui, items))
            .inner;
        ui.separator();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "취소", 72.)
                .on_hover_text("Esc · Cancel")
                .clicked()
            {
                return Some(false);
            }
            let confirm = ui
                .add_enabled_ui(changed > 0, |ui| {
                    widgets::primary_button(
                        ui,
                        &format!("{changed}개 변경"),
                        128.,
                    )
                })
                .inner
                .on_hover_text(format!(
                    "검토 목록에 반영 · Apply to review · {}",
                    widgets::dialog_keys::APPLY
                ))
                .on_disabled_hover_text(
                    "바뀌는 간격이 없습니다. · No spacing changes.",
                );
            (changed > 0 && (apply || confirm.clicked())).then_some(true)
        })
        .inner
    }

    fn controls(&mut self, ui: &mut Ui, items: &[Item]) -> usize {
        if self.presets > 0 {
            let option = ui
                .checkbox(
                    &mut self.include_presets,
                    format!("PBRUSH {}개 포함", self.presets),
                )
                .on_hover_text(
                    "프리셋의 간격도 변경 · Include saved preset spacing",
                );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("batch-spacing", "presets")),
                    option.rect,
                )
            });
            if option.changed() {
                self.cursor = 0;
            }
        }
        let indices: Vec<_> = self
            .checked
            .iter()
            .copied()
            .filter(|&i| self.includes(&items[i]))
            .collect();
        if indices.is_empty() {
            ui.label("간격을 바꾸려면 PBRUSH 포함을 선택하세요.");
            return 0;
        }
        let _restore = ui
            .checkbox(&mut self.restore, "각각 처음 간격으로 복원")
            .on_hover_text(
                "이름 유지 · Restore each original spacing, keep names",
            );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("batch-spacing", "restore")),
                _restore.rect,
            )
        });
        ui.add_enabled_ui(!self.restore, |ui| {
            edit::spacing_controls(ui, &mut self.value);
        });
        self.preview(ui, items, &indices);
        indices
            .iter()
            .filter(|&&i| {
                self.target(&items[i]) != items[i].preset.brush.spacing
            })
            .count()
    }

    fn preview(&mut self, ui: &mut Ui, items: &[Item], indices: &[usize]) {
        let len = indices.len();
        ui.horizontal_wrapped(|ui| {
            if len > 1 {
                for (icon, delta, key, help) in [
                    (
                        Icon::Up,
                        len - 1,
                        Key::PageUp,
                        "이전 브러시 · Previous · PgUp",
                    ),
                    (Icon::Down, 1, Key::PageDown, "다음 브러시 · Next · PgDn"),
                ] {
                    if widgets::icon(ui, icon, false, help).clicked()
                        || (!ui.ctx().text_edit_focused()
                            && ui.input_mut(|i| {
                                i.consume_key(Modifiers::NONE, key)
                            }))
                    {
                        self.cursor = (self.cursor + delta) % len;
                    }
                }
            }
            ui.weak(format!("{} / {len}", self.cursor + 1));
            let item = &items[indices[self.cursor]];
            ui.label(format!("{:.1}%  →", item.preset.brush.spacing * 100.));
            let target = self.target(item);
            let color = if target != item.preset.brush.spacing {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().text_color()
            };
            ui.colored_label(color, format!("{:.1}%", target * 100.))
                .on_hover_text("변경 전 → 변경 후 · Before → After");
        });
        let index = indices[self.cursor];
        let item = &items[index];
        let spacing = self.target(item);
        let title = format!("{}  ·  {}", item.source.label(), item.preset.name);
        ui.add(egui::Label::new(&title).truncate()).on_hover_text(title);
        let (last, value, preview) = self
            .sample
            .get_or_insert_with(|| (index, spacing, Preview::default()));
        if *last != index || *value != spacing {
            *last = index;
            *value = spacing;
            *preview = Default::default();
        }
        let mut brush = item.preset.brush.clone();
        brush.spacing = spacing;
        preview.show(ui, &brush, false);
    }
}
