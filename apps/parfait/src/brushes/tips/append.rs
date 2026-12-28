//! Extend an open import without committing or rereading earlier files.
use super::{
    Batch, BrushTip, Parfait, Review, TipImport, duplicates, egui, filter,
    formats, sheet, widgets,
};

#[derive(Default)]
pub(super) struct Additions {
    pub budget: formats::Budget,
    pub pick: bool,
    undo: Option<Before>,
}

// Only keep one undo point. Older masks are never cloned to undo an addition.
struct Before {
    budget: formats::Budget,
    filter: filter::Filter,
    sheet: Option<sheet::Sheet>,
    files: usize,
    tips: usize,
    warnings: usize,
}

impl Additions {
    pub(super) fn new(budget: formats::Budget) -> Self {
        Self { budget, ..Default::default() }
    }
}

impl TipImport {
    pub(crate) fn reviewing_files(&self) -> bool {
        !self.loading()
            && self.guide.is_none()
            && self.review.as_ref().is_some_and(Review::can_extend)
    }

    pub(crate) fn additional_file_reason(
        &self,
        count: usize,
    ) -> Option<&'static str> {
        self.review.as_ref()?.limit(count)
    }
}

impl Review {
    fn can_extend(&self) -> bool {
        !self.library_export()
            && self.canvas.is_none()
            && self.edit.is_none()
            && self.spacing.is_none()
            && !self.details
            && self.original_sheet.is_none()
            && !self.sheet.as_ref().is_some_and(|s| s.open)
    }
    fn limit(&self, count: usize) -> Option<&'static str> {
        if count > 64usize.saturating_sub(self.files) {
            Some("검토 중인 파일과 합해 64개까지 추가할 수 있습니다.")
        } else if self.items.len() >= formats::MAX_TIPS {
            Some("한 번에 검토할 수 있는 브러시는 128개입니다.")
        } else {
            None
        }
    }
    pub(super) fn retained_bytes(&self) -> u64 {
        let sheet = self
            .sheet
            .as_ref()
            .or_else(|| self.additions.undo.as_ref()?.sheet.as_ref());
        let mut bytes = sheet.map_or(0, sheet::Sheet::bytes);
        for i in &self.items {
            if let BrushTip::Image { mask, .. } = &i.preset.brush.tip {
                bytes += mask.len() as u64;
            }
            if let Some(m) = &i.masks {
                bytes += m
                    .other
                    .iter()
                    .flatten()
                    .map(|v| v.len() as u64)
                    .sum::<u64>();
            }
            for t in [&i.texture, &i.stroke].into_iter().flatten() {
                bytes += t.byte_size() as u64;
            }
        }
        bytes
    }

    pub(super) fn append(&mut self, batch: Batch) {
        let start = self.items.len();
        self.additions.undo = Some(Before {
            budget: self.additions.budget,
            filter: std::mem::take(&mut self.filter),
            sheet: self.sheet.take(),
            files: self.files,
            tips: start,
            warnings: self.warnings.len(),
        });
        self.additions.budget = batch.budget;
        self.files += batch.files;
        self.items.extend(batch.items);
        self.warnings.extend(batch.warnings);
        self.filter.reveal_after_edit(start);
        self.refresh_additions();
    }

    fn undo_append(&mut self) {
        let Some(previous) = self.additions.undo.take() else { return };
        self.items.truncate(previous.tips);
        if let Some(selection) = &mut self.previous_selection {
            selection.truncate(previous.tips);
        }
        self.warnings.truncate(previous.warnings);
        self.files = previous.files;
        self.additions.budget = previous.budget;
        self.filter = previous.filter;
        self.filter.refocus();
        self.sheet = previous.sheet;
        self.refresh_additions();
    }

    fn refresh_additions(&mut self) {
        self.copied = false;
        self.repeats = duplicates::annotate(&mut self.items);
        self.preview_pending = true;
    }

    pub(super) fn append_controls(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.can_extend() {
            return false;
        }
        let reason = self.limit(1);
        let label = if ui.available_width() > 215.
            || (self.sheet.is_none() && self.additions.undo.is_none())
        {
            "파일 추가"
        } else {
            ""
        };
        let button = widgets::labeled_action(
            ui,
            widgets::Icon::FolderPlus,
            label,
            "파일 추가 · Add files · Ctrl/Cmd+O\n기존 편집과 선택을 유지합니다. 새 항목은 선택하지 않습니다.\n격자 분할은 이미지 한 장만 검토할 때 사용할 수 있습니다.",
            false,
            reason.is_none(),
        );
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("tip-append", "pick")), button.rect)
        });
        if let Some(reason) = reason {
            button.on_disabled_hover_text(reason);
        } else if button.clicked()
            || (!self.filter.composing(ui)
                && !egui::Popup::is_any_open(ui.ctx())
                && ui.input_mut(|i| {
                    let mut open = false;
                    i.events.retain(|event| {
                        if let egui::Event::Key {
                            key: egui::Key::O,
                            pressed: true,
                            modifiers,
                            repeat,
                            ..
                        } = event
                            && modifiers.command_only()
                        {
                            open |= !repeat;
                            return false;
                        }
                        true
                    });
                    open
                }))
        {
            self.additions.pick = true;
            return true;
        }
        if let Some(before) = &self.additions.undo {
            let n = self.items.len() - before.tips;
            let undo = widgets::labeled_action(
                ui,
                widgets::Icon::Undo,
                &format!("{n}개 빼기"),
                &format!(
                    "마지막에 추가한 {n}개만 빼기 · Remove last batch\n이전 목록의 필터와 격자 분할을 복원합니다."
                ),
                false,
                true,
            );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("tip-append", "undo")), undo.rect)
            });
            if undo.clicked() {
                self.undo_append();
                ui.ctx().request_repaint();
                return true;
            }
        }
        false
    }
}

impl Parfait {
    pub(super) fn pick_more_tips(&mut self, ctx: &egui::Context) {
        if let Some(paths) = Self::pick_brush_files(ctx) {
            self.start_tip_import(&paths, ctx);
        }
        if let Some(r) = &mut self.tip_import.review {
            r.filter.refocus();
        }
        ctx.request_repaint();
    }
}
