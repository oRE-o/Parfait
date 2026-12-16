use super::*;

impl Parfait {
    pub(crate) fn has_polyline_selection(&self) -> bool {
        self.tools.drag.as_ref().is_some_and(|draft| {
            !self.documents.is_empty()
                && draft.kind == K::PolylineSelect
                && draft.owner == self.documents.active_session.key
                && draft.revision
                    == self.documents.active_session.document.revision
                && self.active_tool() == Some(K::PolylineSelect)
        })
    }

    pub(crate) fn cancel_polyline_selection(&mut self) -> bool {
        let current = self.has_polyline_selection();
        if self.tools.drag.as_ref().is_some_and(|d| d.kind == K::PolylineSelect)
        {
            self.tools.drag = None;
            current
        } else {
            false
        }
    }

    pub(crate) fn polyline_selection_click(
        &mut self,
        p: Vec2,
        modifiers: egui::Modifiers,
        ctx: &egui::Context,
    ) {
        if !p.x.is_finite() || !p.y.is_finite() {
            return;
        }
        if !self.has_polyline_selection() {
            self.tools.drag = None;
            self.tool_pointer_down(p, modifiers);
            return;
        }
        let draft = self.tools.drag.as_ref().unwrap();
        let close = (p - draft.start).length()
            * self.documents.active_session.view.zoom
            <= 5.;
        if close {
            self.finish_polyline_selection(ctx);
            return;
        }
        let draft = self.tools.drag.as_mut().unwrap();
        draft.end = p;
        if draft.points.last().copied() == Some([p.x, p.y]) {
            return;
        }
        if draft.points.len() >= 4096 {
            self.notice = Some("점은 4096개까지 추가할 수 있습니다. Enter로 확정하거나 Esc로 취소해 주세요.".into());
            return;
        }
        draft.points.push([p.x, p.y]);
    }

    pub(crate) fn finish_polyline_selection(&mut self, ctx: &egui::Context) {
        if !self.has_polyline_selection() {
            self.cancel_polyline_selection();
            return;
        }
        if self.tools.drag.as_ref().unwrap().points.len() < 3 {
            self.notice =
                Some("꺾은선 선택에는 점이 3개 이상 필요합니다.".into());
            return;
        }
        let draft = self.tools.drag.take().unwrap();
        self.queue_region_tool(draft, ctx);
    }

    pub(crate) fn polyline_selection_keys(&mut self, ctx: &egui::Context) {
        if !self.has_polyline_selection()
            || self.dialog_open()
            || ctx.text_edit_focused()
            || egui::Popup::is_any_open(ctx)
            || !ctx.input(|i| i.focused)
        {
            return;
        }
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        }) {
            self.cancel_polyline_selection();
        } else if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
        }) {
            self.finish_polyline_selection(ctx);
        } else if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
                | i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
        }) {
            let draft = self.tools.drag.as_mut().unwrap();
            draft.points.pop();
            if draft.points.is_empty() {
                self.tools.drag = None;
            } else {
                draft.end = Vec2::from(*draft.points.last().unwrap());
            }
        }
    }
}
