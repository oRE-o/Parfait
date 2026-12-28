//! Per-tip edits stay in the import review until the batch is registered.
use super::{Item, Parfait, Review, duplicates, egui, ui_text, widgets};
use crate::{
    brushes::{PREVIEW_SIZE, preview::Preview},
    settings::search,
};
use egui::{Key, Modifiers, Ui, vec2};

#[derive(Clone)]
pub(super) struct Values {
    pub(super) name: String,
    pub(super) size: f32,
    spacing: f32,
}

impl Item {
    pub(super) fn original_spacing(&self) -> f32 {
        self.initial.as_ref().map_or(self.preset.brush.spacing, |v| v.spacing)
    }

    pub(super) fn set_spacing(&mut self, spacing: f32) {
        if self.preset.brush.spacing != spacing {
            self.remember_initial();
            self.preset.brush.spacing = spacing;
            self.stroke = None;
        }
    }

    fn remember_initial(&mut self) {
        if self.initial.is_none() {
            self.initial = Some(self.values());
        }
    }

    fn values(&self) -> Values {
        Values {
            name: self.preset.name.clone(),
            size: self.preset.brush.size,
            spacing: self.preset.brush.spacing,
        }
    }
}

pub(super) struct Draft {
    index: usize,
    values: Values,
    field: search::SearchInput,
    focus: bool,
    preview: Preview,
    keys: widgets::dialog_keys::DialogKeys,
}

impl Review {
    pub(super) fn edit_tip(&mut self, index: usize) {
        if self.library_export() || self.canvas.is_some() {
            return;
        }
        self.edit = Some(Draft {
            index,
            values: self.items[index].values(),
            field: Default::default(),
            focus: true,
            preview: Default::default(),
            keys: Default::default(),
        });
    }

    pub(super) fn edit_ui(&mut self, app: &Parfait, ctx: &egui::Context) {
        let Some(mut draft) = self.edit.take() else { return };
        let index = draft.index;
        let modal = egui::Modal::new(egui::Id::new("edit-import-tip"));
        let result =
            modal.show(ctx, |ui| draft.show(ui, app, &self.items, self.pack));
        match result.inner {
            Some(true) => {
                let item = &mut self.items[index];
                item.remember_initial();
                item.preset.name =
                    ui_text::display_name(draft.values.name.trim());
                item.set_spacing(draft.values.spacing);
                if item.preset.brush.size != draft.values.size {
                    item.preset.brush.size = draft.values.size;
                    item.stroke = None;
                }
                self.repeats = duplicates::annotate(&mut self.items);
            }
            None if !result.should_close() => {
                self.edit = Some(draft);
                return;
            }
            _ => {}
        }
        self.filter.reveal_after_edit(index);
        ctx.memory_mut(|m| m.stop_text_input());
        ctx.request_repaint();
    }
}

impl Draft {
    fn validate(
        &self,
        app: &Parfait,
        items: &[Item],
    ) -> Result<(), &'static str> {
        let name = ui_text::display_name(self.values.name.trim());
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err("브러시 이름을 입력하세요.");
        }
        // Older PBRUSH files allow names up to 128 bytes. Keep them intact
        // when only size or spacing changes, and permit restoring their initial value.
        let current = &items[self.index];
        let original =
            current.initial.as_ref().map_or(&current.preset.name, |v| &v.name);
        if (name != *original && name.chars().count() > 32) || name.len() > 128
        {
            return Err("이름은 최대 32자입니다.");
        }
        let key = ui_text::search_text(&name);
        if key == ui_text::search_text(&app.tip_name)
            || app.brush_name_taken(&name, None)
        {
            return Err("같은 이름의 도구가 있습니다.");
        }
        if items.iter().enumerate().any(|(i, other)| {
            i != self.index && ui_text::search_text(&other.preset.name) == key
        }) {
            return Err("목록에서 이미 사용 중인 이름입니다.");
        }
        Ok(())
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        app: &Parfait,
        items: &[Item],
        output: Option<super::pack::Output>,
    ) -> Option<bool> {
        let item = &items[self.index];
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(234., 424.));
        ui.spacing_mut().item_spacing = vec2(6., 7.);
        let apply = self.keys.apply_shortcut(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(24., 24.), egui::Sense::hover());
            widgets::paint_flat_icon(
                ui,
                rect,
                widgets::Icon::Rename,
                true,
                22.,
            );
            ui.strong("브러시 이름·크기·간격");
            ui.weak(format!("{} / {}", self.index + 1, items.len()));
        });
        let source = format!("{}  ·  {}", item.source.label(), item.filename);
        let origin = item.bundle.as_ref().map_or_else(
            || source.clone(),
            |bundle| format!("{bundle}\n{source}"),
        );
        ui.add(egui::Label::new(&source).truncate()).on_hover_text(origin);
        ui.separator();
        let room = (screen.y - ui.min_rect().height() - 120.).max(88.);
        let (enter, valid) = egui::ScrollArea::vertical()
            .max_height(room)
            .show(ui, |ui| {
                let id = egui::Id::new(("import-tip-name", self.index));
                let nav = self.field.read_popup(ui, id, &mut self.values.name);
                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.values.name)
                        .id(id)
                        .hint_text("브러시 이름 · Brush name")
                        .char_limit(128)
                        .desired_width(f32::INFINITY),
                );
                field.widget_info(|| egui::WidgetInfo::labeled(
                    egui::WidgetType::TextEdit, true, "브러시 이름 · Brush name",
                ));
                if std::mem::take(&mut self.focus) {
                    search::select_all(&field, &self.values.name);
                }
                let count = ui_text::display_name(self.values.name.trim()).chars().count();
                let validation = self.validate(app, items);
                ui.horizontal_wrapped(|ui| {
                    ui.weak(format!("{count} / 32"));
                    if let Err(message) = validation {
                        ui.colored_label(ui.visuals().warn_fg_color, message);
                    }
                });
                let initial = item.initial.as_ref().map_or(item.preset.brush.size, |v| v.size);
                let before = self.values.size.min(PREVIEW_SIZE);
                size_controls(ui, &mut self.values.size, initial);
                if spacing_controls(ui, &mut self.values.spacing)
                    || before != self.values.size.min(PREVIEW_SIZE)
                {
                    self.preview = Default::default();
                }
                let mut brush = item.preset.brush.clone();
                brush.spacing = self.values.spacing;
                brush.size = self.values.size;
                self.preview.show(ui, &brush, false);
                if brush.size > PREVIEW_SIZE {
                    ui.weak(format!("획 미리보기는 최대 {} px", PREVIEW_SIZE))
                        .on_hover_text("Scaled stroke preview · 저장 크기는 바뀌지 않습니다.");
                }
                if let Some(info) = &item.source_info {
                    ui.collapsing("원본 정보 · Source", |ui| {
                        ui.label(info.as_ref());
                    });
                }
                ui.weak(output.map_or("선택한 브러시를 추가할 때 저장됩니다.", |f| f.hint()));
                (nav.enter, validation.is_ok() && !self.field.composing)
            }).inner;
        ui.separator();
        let mut reset = false;
        let action = widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "취소", 72.)
                .on_hover_text("Esc · Cancel")
                .clicked()
            {
                return Some(false);
            }
            let accept = ui
                .add_enabled_ui(valid, |ui| {
                    widgets::primary_button(ui, "적용", 82.)
                })
                .inner
                .on_hover_text("목록에 반영 · Apply to review · Enter");
            let restore = widgets::icon(
                ui,
                widgets::Icon::Undo,
                false,
                "가져올 때의 이름·크기·간격 복원 · Reset name, size and spacing",
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("tip-edit", "reset")),
                    restore.rect,
                )
            });
            reset = restore.clicked();
            if valid && (accept.clicked() || enter || apply) {
                return Some(true);
            }
            None
        })
        .inner;
        if reset {
            self.values = item.initial.clone().unwrap_or_else(|| item.values());
            self.preview = Default::default();
            self.focus = true;
        }
        action
    }
}

fn size_controls(ui: &mut Ui, size: &mut f32, initial: f32) {
    ui.horizontal_wrapped(|ui| {
        let label = ui.label("크기");
        let mut px = *size;
        if ui
            .add(
                egui::DragValue::new(&mut px)
                    .range(1.0..=512.)
                    .speed(0.25)
                    .max_decimals(2)
                    .suffix(" px"),
            )
            .labelled_by(label.id)
            .on_hover_text("등록할 브러시 크기 · Brush size in pixels")
            .changed()
            && px.is_finite()
        {
            *size = px.clamp(1., 512.);
        }
        for (name, target, hint) in [
            ("÷2", (*size * 0.5).max(1.), "절반 · Half size"),
            ("×2", (*size * 2.).min(512.), "두 배 · Double size"),
            ("처음", initial, "크기만 복원 · Original size"),
        ] {
            let tip = format!("{hint} · {target:.2} px");
            let button = ui
                .add_enabled(*size != target, egui::Button::new(name))
                .on_disabled_hover_text(&tip)
                .on_hover_text(tip);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("tip-size", name)), button.rect)
            });
            if button.clicked() {
                *size = target;
            }
        }
    });
}

pub(super) fn spacing_controls(ui: &mut Ui, spacing: &mut f32) -> bool {
    let before = *spacing;
    ui.horizontal_wrapped(|ui| {
        let label = ui.label("간격");
        let mut percent = *spacing * 100.;
        if ui
            .add(
                egui::DragValue::new(&mut percent)
                    .range(1.0..=1000.)
                    .speed(0.5)
                    .suffix("%")
                    .max_decimals(1),
            )
            .labelled_by(label.id)
            .on_hover_text("브러시 지름 기준 · Spacing")
            .changed()
            && percent.is_finite()
        {
            *spacing = (percent / 100.).clamp(0.01, 10.);
        }
        for (label, value) in [("연속", 0.1), ("도장", 1.), ("넓게", 1.5)]
        {
            let _button = ui
                .selectable_value(spacing, value, label)
                .on_hover_text(format!("{}%", (value * 100.) as u32));
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("tip-spacing", label)),
                    _button.rect,
                )
            });
        }
    });
    *spacing != before
}

pub(super) fn f2(ui: &Ui) -> bool {
    !egui::Popup::is_any_open(ui.ctx())
        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
}
