use crate::{settings::Gesture, ui_text::search_text};
use eframe::egui;

pub(super) fn normalized(text: &str) -> String {
    search_text(text)
        .replace(['+', '-', '·'], "")
        .replace("option", "alt")
        .replace("control", "ctrl")
        .replace("command", "cmd")
        .replace("spacebar", "space")
        .replace("스페이스바", "space")
        .replace("스페이스", "space")
        .replace("시프트", "shift")
        .replace("클릭", "click")
        .replace("드래그", "drag")
        .replace("⌥", "alt")
        .replace("⌘", "cmd")
        .replace("⇧", "shift")
}

#[derive(PartialEq)]
pub(super) enum Match {
    Exact,
    Partial,
}

pub(super) fn rank(gesture: Gesture, term: &str) -> Option<Match> {
    if term.is_empty() || (term.is_ascii() && term.len() == 1) {
        return None;
    }
    let (name, keys) = gesture.labels();
    let aliases: &[&str] = match gesture {
        Gesture::Pan => &[
            "pan",
            "panning",
            "handtool",
            "손바닥",
            "손도구",
            "패닝",
            "화면이동",
        ],
        Gesture::Rotate => &[
            "rotateview",
            "viewrotation",
            "rotatecanvas",
            "캔버스회전",
            "화면회전",
            "spaceshift",
        ],
        Gesture::Zoom => &[
            "zoom",
            "scrubbyzoom",
            "줌",
            "ctrlspacedrag",
            "cmdspacedrag",
            "spacectrl",
            "spacecmd",
        ],
        Gesture::Pick => &[
            "eyedropper",
            "색상추출",
            "컬러피커",
            "스포이트",
            "colorpicker",
            "samplecolor",
            "altclick",
        ],
        Gesture::Layer => &[
            "selectlayer",
            "layerpicker",
            "autoselectlayer",
            "레이어자동선택",
            "레이어선택",
            "shiftctrlclick",
            "shiftcmdclick",
            "ctrlshiftclick",
            "cmdshiftclick",
        ],
        Gesture::Middle => &[
            "middlemousebutton",
            "middleclick",
            "mmb",
            "가운데버튼",
            "휠버튼",
            "마우스이동",
        ],
    };
    let name = normalized(name);
    let keys = normalized(keys);
    if ["보조키", "수식키", "modifierkeys", "캔버스조작"].contains(&term)
    {
        return Some(Match::Exact);
    }
    if name.contains(term)
        || keys.contains(term)
        || aliases.iter().any(|alias| alias.contains(term))
    {
        let exact = name == term
            || keys == term
            || aliases.contains(&term)
            || [
                "space",
                "cmdspace",
                "ctrlspace",
                "shiftspace",
                "alt",
                "색추출",
            ]
            .contains(&term);
        return Some(if exact { Match::Exact } else { Match::Partial });
    }
    None
}

pub(super) fn row(
    ui: &mut egui::Ui,
    gesture: Gesture,
    enabled: bool,
    selected: bool,
) -> egui::Response {
    let (name, keys) = gesture.labels();
    let width = ui.available_width();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let line = ui.text_style_height(&egui::TextStyle::Button);
    let compact = width < line * 18.;
    let height = if compact { line * 2. + 8. } else { (line + 6.).max(22.) };
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let state = if enabled { "켬" } else { "끔" };
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            true,
            selected,
            format!("{name} · {keys} · {state}"),
        )
    });
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("guide_gesture", gesture)), rect)
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        let style = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.has_focus() {
            p.rect_filled(rect, 3., style.weak_bg_fill);
        }
        let color = style.fg_stroke.color;
        let weak = ui.visuals().weak_text_color();
        let y = if compact {
            rect.top() + line * 0.5 + 3.
        } else {
            rect.center().y
        };
        p.text(
            egui::pos2(rect.left() + 6., y),
            egui::Align2::LEFT_CENTER,
            name,
            font.clone(),
            color,
        );
        p.text(
            egui::pos2(rect.right() - 6., y),
            egui::Align2::RIGHT_CENTER,
            state,
            font.clone(),
            if enabled { crate::theme::ACCENT } else { weak },
        );
        let pos = if compact {
            egui::pos2(rect.left() + 14., y + line + 2.)
        } else {
            egui::pos2(rect.left() + width * 0.39, y)
        };
        p.text(
            pos,
            egui::Align2::LEFT_CENTER,
            keys,
            font,
            if enabled { color } else { weak },
        );
    }
    response.on_hover_text(format!(
        "{name} · {keys} · {state}\n보조키 설정에서 변경"
    ))
}
