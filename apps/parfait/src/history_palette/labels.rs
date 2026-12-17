//! Translate built-in display labels without changing history or brush names.
use crate::shortcuts::Command;
use std::{borrow::Cow, collections::HashMap, sync::OnceLock};

pub(super) fn display(text: &str) -> Cow<'_, str> {
    for (prefix, title) in [
        ("Selection layer brush: ", "선택 레이어 브러시"),
        ("Mask brush: ", "마스크 브러시"),
        ("Selection brush: ", "선택 브러시"),
        ("Brush: ", "브러시"),
    ] {
        if let Some(name) = text.strip_prefix(prefix) {
            return Cow::Owned(format!(
                "{title}: {}",
                crate::ui_text::display_name(name)
            ));
        }
    }
    static LABELS: OnceLock<HashMap<&'static str, &'static str>> =
        OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        let mut labels: HashMap<_, _> = Command::ALL
            .iter()
            .map(|&c| (c.label(), crate::menus::menu_label(c)))
            .collect();
        labels.extend([
            ("Initial state", "시작 상태"),
            ("Earlier state", "이전 기록"),
            ("Edit", "편집"),
            ("New layer", "새 래스터 레이어"),
            ("Duplicate layer", "레이어 복제"),
            ("Duplicate layers", "레이어 복제"),
            ("Delete layers", "레이어 삭제"),
            ("Layer opacity", "레이어 불투명도"),
            ("Layer blend mode", "레이어 합성 모드"),
            ("Rename layer", "레이어 이름 변경"),
            ("Layer details", "레이어 기본 설정"),
            ("New solid layer", "새 채우기 / 용지 레이어"),
            ("Restore layer visibility", "레이어 표시 복원"),
            ("Solo layer", "선택 레이어만 표시"),
            ("Import image layer", "이미지를 레이어로 가져오기"),
            ("Move layer subtrees", "레이어 / 폴더 이동"),
            ("Reorder layers", "레이어 순서 변경"),
        ]);
        labels
    });
    Cow::Borrowed(labels.get(text).copied().unwrap_or(text))
}
