use eframe::egui;
use parfait_core::SelectionAntialias;

pub(super) fn controls(ui: &mut egui::Ui, value: &mut SelectionAntialias) {
    use SelectionAntialias::*;
    let choices =
        [(None, "없음"), (Weak, "약"), (Medium, "중"), (Strong, "강")];
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 2.;
        ui.spacing_mut().button_padding = egui::vec2(3., 2.);
        let font = egui::TextStyle::Small.resolve(ui.style());
        let text_width = |text: &str| ui.fonts_mut(|fonts| {
            fonts.layout_no_wrap(text.into(), font.clone(), ui.visuals().text_color()).size().x
        });
        let label = "안티에일리어싱";
        let width = text_width(label) + 2. + choices.iter()
            .map(|(_, text)| (text_width(text) + 6.).max(22.)).sum::<f32>() + 6.;
        let mut buttons = |ui: &mut egui::Ui| {
            for (choice, text) in choices {
                let selected = *value == choice;
                let response = ui.add(egui::Button::new(egui::RichText::new(text).font(font.clone()))
                    .selected(selected).min_size(egui::vec2(22., 22.)));
                response.widget_info(|| egui::WidgetInfo::selected(
                    egui::WidgetType::SelectableLabel, ui.is_enabled(), selected,
                    format!("안티에일리어싱: {text}"),
                ));
                if response.clicked() { *value = choice; }
                #[cfg(test)]
                ui.data_mut(|data| data.insert_temp(egui::Id::new(("selection_aa", text)), response.rect));
                response.on_hover_text(if choice == None {
                    "픽셀 단위 경계를 사용합니다. 기존 선택 결과를 유지합니다."
                } else {
                    "선택 경계에 부분 선택값을 만듭니다. 약·중·강 순서로 더 세밀하게 계산합니다. 이미 만든 선택에는 적용하지 않습니다."
                });
            }
        };
        if width <= ui.available_width() {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).font(font.clone()));
                buttons(ui);
            });
        } else {
            // Keep the complete four-way choice together with large UI text.
            ui.label(egui::RichText::new(label).font(font.clone()));
            ui.horizontal(buttons);
        }
    });
}

#[cfg(test)]
mod tests;
