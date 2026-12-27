use super::*;
use Command::*;
use egui::{Ui, vec2};

#[cfg(test)]
mod tests;

const ALIGN: [Command; 6] = [
    EditAlignLeft,
    EditAlignCenterX,
    EditAlignRight,
    EditAlignTop,
    EditAlignCenterY,
    EditAlignBottom,
];
const DISTRIBUTE: [Command; 6] = [
    EditDistributeLeft,
    EditDistributeCenterX,
    EditDistributeRight,
    EditDistributeTop,
    EditDistributeCenterY,
    EditDistributeBottom,
];

impl Parfait {
    // The full command guard computes exact content and selection bounds. Don't
    // make an idle palette scan the artwork after each stroke.
    fn alignment_hint(&self, mask: u64) -> Option<&'static str> {
        let session = &self.documents.active_session;
        let doc = &session.document;
        let settings = &session.editing.align;
        if doc.layers.iter().enumerate().any(|(i, l)| {
            mask & (1 << i) != 0
                && (l.kind != parfait_core::LayerKind::Raster
                    || !doc.layer_ancestors_unlocked(i))
        }) {
            return Some("잠금이 풀린 그림·텍스트·벡터 레이어를 선택하세요.");
        }
        match settings.reference {
            AlignReference::Selection
                if matches!(
                    doc.selection,
                    None | Some(parfait_core::MaskCoverage::Uniform(0))
                ) =>
            {
                Some("선택 범위를 먼저 만드세요.")
            }
            AlignReference::Bounds if mask.count_ones() < 2 => {
                Some("대상 기준은 레이어가 2개 이상 필요합니다.")
            }
            AlignReference::Guides if settings.guides.is_none() => {
                Some("가이드 범위를 지정하세요.")
            }
            _ => None,
        }
    }

    pub(crate) fn alignment_panel(&mut self, ui: &mut Ui) {
        if self.documents.is_empty() {
            ui.weak("그림을 먼저 열어 주세요.");
            return;
        }
        let mask = self.selected_layer_mask();
        let count = mask.count_ones();
        let busy = self.command_disabled_reason(EditRefCanvas);
        let align = busy.or_else(|| self.alignment_hint(mask));
        let distribute =
            align
                .or((count < 3)
                    .then_some("분포에는 레이어가 3개 이상 필요합니다."));
        ui.spacing_mut().item_spacing = vec2(3., 3.);
        ui.horizontal_wrapped(|ui| {
            ui.strong("정렬 기준");
            ui.weak(format!(" · 레이어 {count}개"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding.x = 4.;
            for (cmd, title) in [
                (EditRefAuto, "자동"),
                (EditRefCanvas, "캔버스"),
                (EditRefBounds, "대상"),
                (EditRefSelection, "선택"),
                (EditRefGuides, "가이드…"),
            ] {
                let r = ui.add_enabled(
                    busy.is_none(),
                    egui::Button::selectable(self.command_selected(cmd), title),
                );
                self.align_response(ui, cmd, r, busy);
            }
        });
        ui.separator();
        for (title, cmds, reason) in
            [("정렬", ALIGN, align), ("분포", DISTRIBUTE, distribute)]
        {
            ui.strong(title);
            let cols = if ui.available_width() >= 165. { 6 } else { 3 };
            let width =
                ((ui.available_width() + 3.) / cols as f32 - 3.).floor();
            for (row, chunk) in cmds.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    for (col, &cmd) in chunk.iter().enumerate() {
                        let r = ui
                            .add_enabled_ui(reason.is_none(), |ui| {
                                let r = ui.add_sized(
                                    [width, 26.],
                                    egui::Button::new(""),
                                );
                                r.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        ui.is_enabled(),
                                        cmd.label(),
                                    )
                                });
                                glyph(
                                    ui,
                                    &r,
                                    row * cols + col,
                                    cmds == DISTRIBUTE,
                                );
                                r
                            })
                            .inner;
                        self.align_response(ui, cmd, r, reason);
                    }
                });
            }
        }
        let width = ((ui.available_width() - 3.) * 0.5).floor();
        ui.horizontal(|ui| {
            for (cmd, title) in
                [(EditSpaceX, "가로 등간격"), (EditSpaceY, "세로 등간격")]
            {
                let r = ui.add_enabled(
                    distribute.is_none(),
                    egui::Button::new(title).min_size(vec2(width, 23.)),
                );
                self.align_response(ui, cmd, r, distribute);
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (cmd, title) in [
                (EditTextInkBounds, "글자 윤곽"),
                (EditVectorCenters, "벡터 중심선"),
            ] {
                let mut checked = self.command_selected(cmd);
                let r = ui.add_enabled(
                    busy.is_none(),
                    egui::Checkbox::new(&mut checked, title),
                );
                self.align_response(ui, cmd, r, busy);
            }
        });
        if let Some(reason) = distribute {
            ui.label(egui::RichText::new(reason).small().weak());
        }
    }

    fn align_response(
        &mut self,
        ui: &Ui,
        cmd: Command,
        r: egui::Response,
        reason: Option<&'static str>,
    ) {
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("align_button", cmd)),
                (r.rect, r.enabled()),
            )
        });
        let r = r.on_hover_ui(|ui| {
            ui.label(self.command_tooltip(cmd).as_ref());
        });
        if let Some(reason) = reason {
            r.on_disabled_hover_text(format!("{}\n{reason}", cmd.label()));
        } else if r.clicked() {
            self.enqueue_palette_command(cmd, ui.ctx());
        }
    }
}

// Transpose the same mark for the vertical axis. The accent denotes
// the edge or center used for each operation.
fn glyph(ui: &Ui, r: &egui::Response, index: usize, distribute: bool) {
    let center = r.rect.center();
    let pos = |x, y| center + if index < 3 { vec2(x, y) } else { vec2(y, x) };
    let ink = ui.style().interact(r).fg_stroke.color;
    let accent = ui.visuals().selection.stroke.color;
    let factor = (index % 3) as f32 * 0.5;
    let bar = |x: f32, y: f32, w: f32, h: f32, color| {
        ui.painter().rect_filled(
            egui::Rect::from_two_pos(pos(x, y), pos(x + w, y + h)),
            0.6,
            color,
        );
    };
    if distribute {
        for (x, w, h) in [(-7., 3., 9.), (0., 5., 13.), (7., 2., 8.)] {
            bar(x - w * factor, 6. - h, w, h, ink);
            bar(x - 0.8, 7., 1.6, 2.5, accent);
        }
    } else {
        let x = 14. * factor - 7.;
        for (y, w) in [(-6., 9.), (2., 14.)] {
            bar(x - w * factor, y, w, 4., ink);
        }
        bar(x - 0.75, -9., 1.5, 18., accent);
    }
}
