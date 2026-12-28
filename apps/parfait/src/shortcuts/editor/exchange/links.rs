//! Ask for a destination for each missing name, keeping all its aliases together.
use super::{Command, Import, Keymap, Preset, egui, widgets};

pub(super) fn show(
    ui: &mut egui::Ui,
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
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(21., 21.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(ui, rect, widgets::Icon::Brush, true, 20.);
            let name = egui::RichText::new(&row.name).strong();
            ui.add(egui::Label::new(name).truncate()).on_hover_text(&row.name);
        });
        let label = old.map_or("브러시 선택…", |slot| {
            draft.button_label(Command::BrushPreset(slot))
        });
        let width = ui.available_width();
        ui.horizontal(|ui| {
            let limit = if width > 480. { 162. } else { width * 0.38 };
            ui.add_sized([limit, 24.], egui::Label::new(&row.keys).truncate())
                .on_hover_text(&row.keys);
            let w = (width - limit - ui.spacing().item_spacing.x).max(96.);
            let response = egui::ComboBox::from_id_salt(("brush-destination", index))
                .width(w)
                .height((ui.ctx().content_rect().height() * 0.4).min(310.))
                .truncate()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .selected_text(label)
                .show_ui(ui, |ui| {
                    ui.set_max_width(w - 10.);
                    let clear = ui.selectable_value(&mut next, None, "연결 해제");
                    if clear.clicked() {
                        ui.close();
                    }
                    #[cfg(test)]
                    ui.data_mut(|d| d.insert_temp(egui::Id::new(("unlink",index)), clear.rect));
                    for slot in 0..brushes.len().min(64) as u8 {
                        let free = source.available(index, slot);
                        let unique = source.unique(slot);
                        let name = draft.button_label(Command::BrushPreset(slot));
                        let reason = if !free {
                            "다른 브러시에 연결됨 · Already linked"
                        } else {
                            "이름을 구별할 수 없습니다. · Rename duplicate brushes first."
                        };
                        let choice = ui.add_enabled(
                            free && unique,
                            egui::Button::selectable(next == Some(slot), name).truncate(),
                        ).on_hover_text(name).on_disabled_hover_text(reason);
                        #[cfg(test)]
                        ui.data_mut(|d| d.insert_temp(egui::Id::new(("link",index,slot)), choice.rect));
                        if choice.clicked() {
                            next = Some(slot);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(format!("{} → {label} · Link brush shortcuts", row.name));
            response.widget_info(|| egui::WidgetInfo::labeled(
                egui::WidgetType::ComboBox,
                response.enabled(),
                format!("{} · {} → {label}", row.name, row.keys),
            ));
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(("link_to",index)),response.rect));
        });
        if old != next {
            source.choose(index, next);
            changed = true;
        }
        ui.separator();
    }
    changed
}
