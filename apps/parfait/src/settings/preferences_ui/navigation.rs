//! Page selection and local jumps. No setting values are written here.
use super::{Page, Section, egui};
use crate::widgets::{self, Icon};
use egui::{RichText, Ui, vec2};

impl Page {
    fn icon(self) -> Icon {
        match self {
            Self::Tools => Icon::Tools,
            Self::Tablet => Icon::Pen,
            Self::Command => Icon::Bar,
            Self::Interface => Icon::Palette,
            Self::Performance => Icon::Quick,
            Self::Cursor => Icon::Sizes,
            Self::Layers => Icon::Layers,
            Self::Canvas => Icon::Display,
            Self::File => Icon::Save,
            Self::Fonts => Icon::Text,
            Self::Privacy => Icon::Shield,
        }
    }

    pub(super) fn row(
        self,
        ui: &mut Ui,
        label: &str,
        selected: bool,
        changed: bool,
    ) -> egui::Response {
        let size = ui.text_style_height(&egui::TextStyle::Button);
        let slot = ui.make_persistent_id(("page_mark", self));
        let icon = egui::Atom::custom(slot, vec2(22., size.clamp(18., 26.)));
        let dot =
            egui::Atom::custom(ui.make_persistent_id("changed"), vec2(8., 8.));
        let button = egui::Button::selectable(
            selected,
            (icon, label, egui::Atom::grow(), dot),
        )
        .min_size(vec2(ui.available_width(), (size + 8.).max(29.)))
        .truncate()
        .atom_ui(ui);
        let rect = button.response.rect;
        let accent = ui.visuals().selection.stroke.color;
        if let Some(mark) = button.rect(slot) {
            widgets::paint_flat_icon(
                ui,
                mark,
                self.icon(),
                selected || button.response.has_focus(),
                18.,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("preference_icon", label)), mark)
            });
        }
        if selected {
            ui.painter().vline(
                rect.left() + 1.5,
                rect.shrink(6.).y_range(),
                egui::Stroke::new(2., accent),
            );
        }
        if changed {
            ui.painter().circle_filled(
                rect.right_center() - vec2(8., 0.),
                3.,
                accent,
            );
        }
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("preference_page", label)), rect)
        });
        let response = button.response;
        if changed {
            response.on_hover_text(format!(
                "{label} · 저장 전 변경 사항이 있습니다."
            ))
        } else {
            response.on_hover_text(label)
        }
    }
}

pub(super) fn jumps(
    ui: &mut Ui,
    sections: &[Section],
    filtered: bool,
) -> Option<Section> {
    if sections.len() < 2 && !filtered {
        return None;
    }
    ui.add_space(6.);
    ui.separator();
    let size = egui::TextStyle::Body.resolve(ui.style()).size.clamp(11., 16.);
    ui.label(
        RichText::new(if filtered {
            "전체 분류에서 보기"
        } else {
            "이 분류에서 이동"
        })
        .size(size)
        .color(ui.visuals().selection.stroke.color),
    );
    let mut jump = None;
    for &section in sections {
        let title = section.title();
        let button = ui.add_sized(
            [ui.available_width(), (size + 12.).max(24.)],
            egui::Button::new((
                RichText::new(title).size(size),
                egui::Atom::grow(),
                "›",
            ))
            .frame(false)
            .truncate(),
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("section_link", section)), button.rect)
        });
        if button.gained_focus() {
            button.scroll_to_me(None);
        }
        let tip = if filtered {
            format!("검색을 지우고 {title} 보기")
        } else {
            format!("{title} 위치로 이동")
        };
        if button.on_hover_text(tip).clicked() {
            jump = Some(section);
        }
    }
    jump
}

pub(super) fn search_caption(ui: &mut Ui, query: &str, count: usize) {
    let find = if cfg!(target_os = "macos") { "Cmd+F" } else { "Ctrl+F" };
    let hint = if query.is_empty() {
        format!("분류  ·  {find} 검색")
    } else {
        format!("검색 결과 {count}개  ·  ↑ ↓ 이동")
    };
    let size = egui::TextStyle::Body.resolve(ui.style()).size.clamp(11., 15.);
    ui.add(egui::Label::new(RichText::new(hint).weak().size(size)).truncate());
}

pub(super) fn highlight(
    ui: &Ui,
    section: Section,
    rect: egui::Rect,
    reveal: bool,
) {
    let id = ui.make_persistent_id(("preference_target", section));
    let now = ui.input(|i| i.time);
    let start = ui.data_mut(|d| {
        if reveal {
            d.insert_temp(id, now);
        }
        d.get_temp::<f64>(id)
    });
    let Some(start) = start else { return };
    let alpha = ((start + 0.85 - now) / 0.55).clamp(0., 1.) as f32;
    if alpha <= 0. {
        ui.data_mut(|d| d.remove::<f64>(id));
        return;
    }
    ui.painter().rect_stroke(
        rect,
        ui.visuals().widgets.inactive.corner_radius,
        egui::Stroke::new(
            1.5,
            ui.visuals().selection.stroke.color.gamma_multiply(alpha),
        ),
        egui::StrokeKind::Inside,
    );
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(17));
}
