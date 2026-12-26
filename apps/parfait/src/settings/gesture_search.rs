use super::Gesture;
use crate::ui_text::search_text;

pub(crate) fn normalized(text: &str) -> String {
    search_text(text)
        .replace(['+', '-', '·'], "")
        .replace("option", "alt")
        .replace("control", "ctrl")
        .replace("command", "cmd")
        .replace("spacebar", "space")
        .replace("스페이스바", "space")
        .replace("스페이스", "space")
        .replace("컨트롤", "ctrl")
        .replace("커맨드", "cmd")
        .replace("옵션키", "alt")
        .replace("⌃", "ctrl")
        .replace("시프트", "shift")
        .replace("클릭", "click")
        .replace("드래그", "drag")
        .replace("⌥", "alt")
        .replace("⌘", "cmd")
        .replace("⇧", "shift")
}

#[derive(PartialEq)]
pub(crate) enum Match {
    Exact,
    Partial,
}

pub(crate) fn rank(gesture: Gesture, term: &str) -> Option<Match> {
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
            "스포이드",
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
