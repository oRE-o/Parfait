//! Suggest a clear side once. The window's per-command egui ID remembers moves.
use super::{launcher::Action, *};
use crate::widgets::{self, Icon};
use egui::{Pos2, Rect};

fn placement(screen: Rect, target: Option<Rect>) -> (Pos2, f32) {
    let safe = screen.shrink(8.);
    let top = safe.top() + (safe.height() * 0.1).clamp(8., 92.);
    let max_width = (safe.width() - 20.).clamp(194., 315.);
    let right = |width| (egui::pos2(safe.right() - width - 16., top), width);
    if let Some(bounds) = target {
        let right_space = safe.right() - bounds.right() - 32.;
        let left_space = bounds.left() - safe.left() - 32.;
        if right_space >= 216. {
            return right(max_width.min(right_space));
        }
        if left_space >= 216. {
            return (egui::pos2(safe.left(), top), max_width.min(left_space));
        }
        // Neither edge is clear. Leave room for a top corner handle.
        let (mut pos, width) = right(max_width.min(240.));
        if bounds.top() > top - 16. && bounds.top() < safe.bottom() - 350. {
            pos.y = bounds.top() + 20.;
        }
        return (pos, width);
    }
    right(max_width)
}

impl Parfait {
    pub(super) fn transform_inspector(
        &self,
        ctx: &egui::Context,
        draft: &mut EditDialog,
        target: Option<Rect>,
    ) -> (Option<Rect>, Option<Action>) {
        let screen = ctx.content_rect();
        let (pos, width) = placement(screen, target);
        let mut action = None;
        let mut open = true;
        let result = crate::editor_window::window(ctx, draft.command, width)
            .default_pos(pos)
            .collapsible(true)
            .open(&mut open)
            .show(ctx, |ui| {
                let line =
                    ui.text_style_height(&egui::TextStyle::Button).max(24.);
                let max_height =
                    (screen.height() - line - 125.).clamp(96., 520.);
                egui::ScrollArea::vertical()
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let selected = self
                            .documents
                            .active_session
                            .document
                            .selection
                            .is_some();
                        draft.inspector_body(ui, selected);
                    });
                ui.separator();
                let w = ((ui.available_width() - 38.) / 2.).min(120.);
                widgets::action_row(ui, |ui| {
                    let discard = widgets::action_button(ui, "취소", w)
                        .on_hover_text(
                            self.keymap.tooltip(Command::EditTransformCancel),
                        );
                    let apply = widgets::primary_button(ui, "확인", w)
                        .on_hover_text(
                            self.keymap.tooltip(Command::EditTransformApply),
                        );
                    let reset = widgets::icon(
                        ui,
                        Icon::ResetTransform,
                        false,
                        "변형 초기화 · Reset transform",
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new("image_edit_accept"),
                            apply.rect,
                        );
                        d.insert_temp(
                            egui::Id::new("image_edit_cancel"),
                            discard.rect,
                        );
                        d.insert_temp(
                            egui::Id::new("transform_reset"),
                            reset.rect,
                        );
                    });
                    if reset.clicked() {
                        action = Some(Action::Reset);
                    }
                    if apply.clicked() {
                        action = Some(Action::Apply);
                    }
                    if discard.clicked() {
                        action = Some(Action::Cancel);
                    }
                });
            });
        #[cfg(test)]
        if let Some(w) = &result {
            ctx.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("transform_window"),
                    w.response.rect,
                )
            });
        }
        if !open {
            action = Some(Action::Cancel);
        }
        (result.map(|window| window.response.rect), action)
    }
}

impl EditDialog {
    fn inspector_body(&mut self, ui: &mut egui::Ui, selected: bool) {
        ui.horizontal(|ui| {
            if widgets::icon(
                ui,
                Icon::Refresh,
                false,
                "미리보기 다시 계산 · Refresh preview",
            )
            .clicked()
            {
                self.transform_canvas.requested = None;
            }
            ui.strong(match (self.mask_target, selected) {
                (true, true) => "마스크 선택 영역",
                (true, false) => "레이어 마스크",
                (false, true) => "선택한 픽셀",
                (false, false) => "활성 레이어",
            });
        });
        self.transform_controls(ui);
        // Keep the footer still while the asynchronous preview catches up.
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        } else if self.transform_canvas.shown.as_ref() != Some(&self.transform)
        {
            ui.weak("미리보기 계산 중…");
        } else {
            ui.weak("미리보기 완료");
        }
        if self.transform.kind == WarpKind::Pins {
            ui.weak("클릭으로 핀 추가 · Alt+클릭으로 삭제 · 선택한 핀의 원으로 회전");
        } else {
            ui.weak("캔버스에서 점과 테두리를 끌어 조절하세요.");
        }
        ui.weak("캔버스 밖으로 나간 픽셀은 잘립니다.");
    }
}

#[test]
fn inspector_fits_either_clear_edge_and_avoids_the_top_corner() {
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1440., 920.));
    for (left, right) in [(352., 1150.), (320., 1340.), (5., 1420.)] {
        let target =
            Rect::from_min_max(egui::pos2(left, 202.), egui::pos2(right, 800.));
        let (pos, width) = placement(screen, Some(target));
        let inspector = Rect::from_min_size(pos, egui::vec2(width + 16., 310.));
        assert!(screen.contains_rect(inspector));
        assert!(!inspector.expand(10.).contains(target.right_top()));
        assert!(!inspector.expand(10.).contains(target.left_top()));
    }
}
