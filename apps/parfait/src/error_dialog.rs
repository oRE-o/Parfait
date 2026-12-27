//! Acknowledging a failure must not dismiss or edit the suspended document.
use crate::app::Parfait;
use eframe::egui;

impl Parfait {
    pub(crate) fn error_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(error) = self.error.as_ref() else {
            return;
        };
        // A different failure gets fresh focus and scroll position. Reopening
        // the same message after a gap must also focus the acknowledgement.
        let id = egui::Id::new(("error_dialog", error));
        let frame = ctx.cumulative_frame_nr();
        let previous = ctx.data_mut(|d| {
            let previous = d.get_temp::<u64>(id.with("frame"));
            d.insert_temp(id.with("frame"), frame);
            previous
        });
        let first_frame = previous.is_none_or(|p| p.saturating_add(1) < frame);
        let mut dismiss = false;
        let output = egui::Modal::new(id).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 48.).clamp(1., 520.));
            ui.heading("작업을 완료하지 못했습니다");
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt(id.with("details"))
                .max_height(
                    (ctx.content_rect().height() - 160.).clamp(40., 280.),
                )
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(egui::Label::new(error).wrap().selectable(true));
                });
            ui.separator();
            crate::widgets::action_row(ui, |ui| {
                let confirm = crate::widgets::primary_button(ui, "확인", 72.);
                if first_frame {
                    confirm.request_focus();
                } else if confirm.clicked() {
                    dismiss = true;
                }
                if crate::widgets::action_button(ui, "오류 내용 복사", 110.)
                    .on_hover_text("이 창의 내용을 클립보드에 복사합니다.")
                    .clicked()
                {
                    ctx.copy_text(error.clone());
                }
            });
        });
        #[cfg(test)]
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("error_dialog_rect"),
                output.response.rect,
            )
        });
        if output.is_top_modal
            && !output.any_popup_open
            && !first_frame
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            dismiss = true;
        }
        // Clicking the backdrop never discards a failure. No operation is
        // retried here: its original owner may no longer be the active canvas.
        if dismiss {
            self.error = None;
            self.tabs.input_barrier = true;
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests;
