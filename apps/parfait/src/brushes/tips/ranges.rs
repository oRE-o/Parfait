//! Replace only the visible checks. Search results keep their original order.
//! The current page is derived from checks so appending, undoing and changing
//! formats or search terms cannot leave a stale page pointing at other tips.
use super::{Review, egui, filter, pack::Output, widgets};
use std::ops::Range;

struct Pages {
    size: usize,
    len: usize,
    current: Option<usize>,
}

impl Pages {
    fn from_selection(visible: &[usize], review: &Review, size: usize) -> Self {
        let checked = |i: &usize| review.items[*i].selected;
        let current =
            visible.iter().position(checked).map(|p| p / size).filter(|page| {
                visible
                    .iter()
                    .enumerate()
                    .all(|(p, i)| checked(i) == (p / size == *page))
            });
        Self { size, len: visible.len(), current }
    }

    fn range(&self, next: bool) -> Range<usize> {
        let n = self.len.div_ceil(self.size);
        let page = match (self.current, next) {
            (None, true) => 0,
            (None, false) => n - 1,
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
        };
        let start = page * self.size;
        start..(start + self.size).min(self.len)
    }
}

impl Review {
    pub(super) fn remember_checks(&mut self) {
        let saved = self.previous_selection.get_or_insert_with(Vec::new);
        saved
            .extend(self.items[saved.len()..].iter().map(|item| item.selected));
    }

    pub(super) fn page_controls(
        &mut self,
        ui: &mut egui::Ui,
        visible: &[usize],
        slots: usize,
        keys: bool,
    ) -> bool {
        if self.filter.checked_only() || visible.is_empty() {
            return false;
        }
        let single = self.pack.is_some_and(Output::single);
        let total = self.items.iter().filter(|i| i.selected).count();
        let marked =
            visible.iter().filter(|&&i| self.items[i].selected).count();
        let hidden = total - marked;
        let size = slots.saturating_sub(hidden);
        if size == 0 || visible.len() <= size {
            return false;
        }
        let pages = Pages::from_selection(visible, self, size);
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            let caption = if single {
                "한 개씩".to_owned()
            } else {
                format!("{size}개씩")
            };
            let note = concat!(
                "검색 결과 순서로 선택합니다. 숨긴 선택은 유지합니다.\n",
                "Select by result order. Hidden checks stay selected."
            );
            ui.label(caption).on_hover_text(note);
            for (next, icon, label, shortcut) in [
                (false, widgets::Icon::Up, "이전", "Shift+F5"),
                (true, widgets::Icon::Down, "다음", "F5"),
            ] {
                let range = pages.range(next);
                let hotkey = keys && filter::pressed(ui, egui::Key::F5, !next);
                if hotkey {
                    picked = Some(range.clone());
                }
                // With two pages, both directions can lead to the same range.
                if !next && range == pages.range(true) {
                    continue;
                }
                let first = range.start + 1;
                let last = range.end;
                let text = if first == last {
                    format!("{label} {first}")
                } else {
                    format!("{first}–{last}")
                };
                let hint = format!(
                    "{label} · 결과 {text} 선택 · {shortcut}\n\
                    Select results {text}. Shift+F8 restores checks."
                );
                let button = widgets::labeled_action(
                    ui, icon, &text, &hint, false, true,
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("tip-range", label)),
                        button.rect,
                    )
                });
                if button.clicked() {
                    picked = Some(range);
                }
            }
        });
        let Some(range) = picked else {
            return false;
        };
        self.remember_checks();
        for (p, &idx) in visible.iter().enumerate() {
            self.items[idx].selected = range.contains(&p);
        }
        self.converted = None;
        self.filter.refocus();
        self.filter.reveal_after_edit(visible[range.start]);
        ui.ctx().request_repaint();
        true
    }
}
