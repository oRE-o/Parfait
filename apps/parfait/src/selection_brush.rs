use crate::{app::Parfait, tools::ToolKind};
use eframe::egui;
use parfait_core::{
    Brush, MaskCoverage, OpacityMode, Point, SelectionMode, Stroke,
};

impl Parfait {
    pub(crate) fn active_brush_size(&self) -> f32 {
        if self.active_tool().is_some_and(ToolKind::is_selection_brush) {
            self.tools.size
        } else {
            self.brush.size
        }
    }
    pub(crate) fn set_active_brush_size(&mut self, size: f32) {
        if self.active_tool().is_some_and(ToolKind::is_selection_brush) {
            self.tools.size = size;
        } else {
            self.brush.size = size;
        }
    }
    pub(crate) fn begin_selection_stroke(
        &mut self,
        point: Point,
        modifiers: egui::Modifiers,
    ) -> bool {
        let Some(kind) =
            self.active_tool().filter(|kind| kind.is_selection_brush())
        else {
            return false;
        };
        let Some(target) = self.documents.active_key() else {
            return false;
        };
        if self.dialog_open()
            || self.documents.active_session.editing.stroke.is_some()
        {
            return false;
        }
        let mode = if kind == ToolKind::SelectionEraser {
            SelectionMode::Subtract
        } else if modifiers.shift && modifiers.alt {
            SelectionMode::Intersect
        } else if modifiers.shift {
            SelectionMode::Add
        } else if modifiers.alt {
            SelectionMode::Subtract
        } else {
            match self.tools.selection_mode {
                1 => SelectionMode::Add,
                2 => SelectionMode::Subtract,
                3 => SelectionMode::Intersect,
                _ => SelectionMode::Replace,
            }
        };
        let doc = &self.documents.active_session.document;
        if self.tools.opacity == 0.
            || (mode == SelectionMode::Subtract
                && (doc.selection.is_none()
                    || matches!(doc.selection, Some(MaskCoverage::Uniform(0)))))
        {
            return false;
        }
        if let Some(reason) = parfait_storage::selection_update_error(doc, true)
        {
            self.notice = Some(reason.into());
            return false;
        }
        self.finish_layer_edit_for(target);
        let label = if kind == ToolKind::SelectionEraser {
            "Selection brush: 선택 지우개"
        } else {
            "Selection brush: 선택 펜"
        };
        if !self.begin_history_for(target, label) {
            return false;
        }
        if mode == SelectionMode::Replace {
            self.reset_selection_launcher_position();
        }
        let brush = Brush {
            size: self.tools.size,
            pressure: self.tools.size_pressure,
            opacity: self.tools.opacity,
            opacity_mode: OpacityMode::PerStroke,
            spacing: 0.1,
            pressure_spacing: self.tools.size_pressure,
            ..Brush::default()
        };
        let revision = self.documents.active_session.document.revision;
        let session = &mut *self.documents.active_session;
        session.editing.stroke = Stroke::begin_selection(
            &mut session.document,
            brush,
            point,
            mode,
            self.tools.selection_antialias,
        );
        session.editing.stroke_owner =
            session.editing.stroke.as_ref().map(|_| target);
        if session.editing.stroke.is_none() {
            session.commit_edit();
        }
        self.retain_selection_render(revision);
        self.documents.active_session.editing.stroke.is_some()
    }
}
