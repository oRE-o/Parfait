//! Local selection commands share the normal dispatcher and admission rules.
use crate::{
    app::Parfait,
    document_session::SessionKey,
    shortcuts::Command,
    widgets::{self, Icon},
};
use eframe::egui::{self, Pos2, Rect, Vec2};
use parfait_core::{MaskCoverage, PixelRect};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Weak};

fn activated(response: &egui::Response) -> bool {
    response.clicked()
        && (!response.clicked_by(egui::PointerButton::Primary)
            || response
                .interact_pointer_pos()
                .is_some_and(|p| response.rect.contains(p)))
}
const ITEMS: [(Command, Icon, &str); 11] = [
    (Command::Deselect, Icon::Close, "선택 해제"),
    (Command::EditCrop, Icon::Crop, "선택 영역으로 자르기"),
    (Command::InvertSelection, Icon::Transfer, "선택 반전"),
    (Command::ExpandSelection, Icon::Plus, "선택 확장"),
    (Command::ShrinkSelection, Icon::Minus, "선택 축소"),
    (Command::ClearEditingTarget, Icon::Eraser, "선택 안 지우기"),
    (Command::EditClearOutside, Icon::Trash, "선택 밖 지우기"),
    (Command::EditCut, Icon::Cut, "잘라내기"),
    (Command::EditCopy, Icon::Copy, "복사"),
    (Command::EditTransformScaleRotate, Icon::Vector, "크기·회전 변형"),
    (Command::EditFill, Icon::Fill, "선택 영역 채우기"),
];
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub visible: bool,
    enabled: [bool; 11],
    order: [u8; 11],
}
impl Default for Options {
    fn default() -> Self {
        Self {
            visible: true,
            enabled: [true; 11],
            order: std::array::from_fn(|i| i as u8),
        }
    }
}
impl Options {
    pub fn validate(self) -> bool {
        let mut seen = 0u16;
        for index in self.order {
            if index >= 11 || seen & (1 << index) != 0 {
                return false;
            }
            seen |= 1 << index;
        }
        true
    }
}
#[derive(Default)]
pub(crate) struct Launcher {
    pub settings_open: bool,
    owner: Option<SessionKey>,
    dimensions: [u32; 2],
    source: Option<Weak<Vec<u8>>>,
    uniform: Option<u8>,
    selected: bool,
    bounds: Option<PixelRect>,
    manual: Option<Pos2>,
    owns_pointer: bool,
    grip_drag: Option<(Pos2, Pos2)>,
    #[cfg(test)]
    rebuilds: usize,
}
impl Launcher {
    fn matches_mask(&self, doc: &parfait_core::Document) -> (Option<u8>, bool) {
        let uniform = match &doc.selection {
            Some(MaskCoverage::Uniform(v)) => Some(*v),
            _ => None,
        };
        (
            uniform,
            match (&self.source, &doc.selection) {
                (Some(a), Some(MaskCoverage::Dense(b))) => {
                    a.ptr_eq(&Arc::downgrade(b))
                }
                (None, Some(MaskCoverage::Uniform(_))) => {
                    self.uniform == uniform
                }
                (None, None) => !self.selected,
                _ => false,
            },
        )
    }

    // During a selection stroke or immediately after an edit the old bounds
    // must not be attributed to a new mask. The canvas refreshes them on release.
    pub(crate) fn cached_bounds(
        &self,
        key: SessionKey,
        doc: &parfait_core::Document,
    ) -> Option<PixelRect> {
        if self.owner == Some(key)
            && self.dimensions == [doc.width, doc.height]
            && self.matches_mask(doc).1
        {
            self.bounds
        } else {
            None
        }
    }
}
impl Parfait {
    pub(crate) fn reset_selection_launcher_position(&mut self) {
        self.selection_launcher.manual = None;
    }
    /// Draw before processing raw canvas events: even a newly appearing bar owns its press.
    pub(crate) fn selection_launcher_ui(
        &mut self,
        ui: &egui::Ui,
        canvas: Rect,
        size: Vec2,
        events: &[egui::Event],
    ) -> bool {
        // A live selection brush changes its mask on each input frame. Bounds
        // are only needed when the launcher can actually be used, after release.
        if self.documents.active_session.editing.stroke.is_some() {
            self.selection_launcher.owns_pointer = false;
            self.selection_launcher.grip_drag = None;
            return false;
        }
        let state = &mut self.selection_launcher;
        let doc = &self.documents.active_session.document;
        let dimensions = [doc.width, doc.height];
        let (uniform, same) = state.matches_mask(doc);
        if state.owner != Some(self.documents.active_session.key)
            || state.dimensions != dimensions
            || !same
        {
            if state.owner != Some(self.documents.active_session.key)
                || state.dimensions != dimensions
                || doc.selection.is_none()
            {
                state.manual = None;
            }
            state.owner = Some(self.documents.active_session.key);
            state.dimensions = dimensions;
            state.bounds = doc.selection_bounds();
            state.uniform = uniform;
            state.selected = doc.selection.is_some();
            state.source = match &doc.selection {
                Some(MaskCoverage::Dense(v)) => Some(Arc::downgrade(v)),
                _ => None,
            };
            #[cfg(test)]
            {
                state.rebuilds += 1;
            }
        }
        if !self.display.selection_launcher.visible
            || !state.selected
            || self.dialog_open()
            || self.workspace.has_drag()
            || self.workspace.resizing
            || self.tools.drag.is_some()
            || self.documents.active_session.editing.stroke.is_some()
        {
            if ui.input(|i| !i.focused || !i.pointer.primary_down()) {
                self.selection_launcher.grip_drag = None;
            }
            if ui.input(|i| !i.focused || !i.pointer.any_down()) {
                self.selection_launcher.owns_pointer = false;
            }
            return false;
        }
        let view = &self.documents.active_session.view;
        let b = self.selection_launcher.bounds;
        let mut screen = Rect::NOTHING;
        if let Some(b) = b {
            for p in [
                egui::vec2(b.x0 as f32, b.y0 as f32),
                egui::vec2(b.x1 as f32, b.y0 as f32),
                egui::vec2(b.x0 as f32, b.y1 as f32),
                egui::vec2(b.x1 as f32, b.y1 as f32),
            ] {
                screen.extend_with(view.screen(p, canvas, size));
            }
        } else {
            screen = Rect::from_center_size(canvas.center(), Vec2::ZERO);
        }
        let options = self.display.selection_launcher;
        let width =
            (options.enabled.iter().filter(|v| **v).count() as f32 + 2.) * 26.
                + 12.;
        let preferred = self.selection_launcher.manual.unwrap_or(egui::pos2(
            screen.center().x - width / 2.,
            screen.bottom() + 8.,
        ));
        let position = egui::pos2(
            preferred.x.clamp(
                canvas.left(),
                (canvas.right() - width).max(canvas.left()),
            ),
            preferred
                .y
                .clamp(canvas.top(), (canvas.bottom() - 36.).max(canvas.top())),
        );
        let mut command = None;
        let mut grip_rect = Rect::NOTHING;
        let mut settings = false;
        let response = egui::Area::new(egui::Id::new("selection_launcher"))
            .order(egui::Order::Foreground)
            .fixed_pos(position)
            .constrain_to(canvas)
            .movable(false)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_gray(65))
                    .stroke(egui::Stroke::new(
                        1.,
                        egui::Color32::from_gray(100),
                    ))
                    .inner_margin(4)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        ui.set_max_width(
                            width.min((canvas.width() - 8.).max(32.)),
                        );
                        ui.horizontal_wrapped(|ui| {
                            let (rect, grip) = ui.allocate_exact_size(
                                egui::vec2(16., 24.),
                                egui::Sense::drag(),
                            );
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                Icon::Grip.glyph(),
                                egui::FontId::new(
                                    12.,
                                    egui::FontFamily::Name("icons".into()),
                                ),
                                egui::Color32::LIGHT_GRAY,
                            );
                            grip_rect = rect;
                            grip.on_hover_text(
                                "드래그하여 이동 · 드래그 중 Esc: 기본 위치",
                            );
                            for index in options.order {
                                let i = index as usize;
                                if !options.enabled[i] {
                                    continue;
                                }
                                let (cmd, icon, label) = ITEMS[i];
                                let reason = self.command_disabled_reason(cmd);
                                ui.add_enabled_ui(reason.is_none(), |ui| {
                                    let r = widgets::flat_icon(
                                        ui, icon, false, label, 24.,
                                    );
                                    if activated(&r) {
                                        command = Some(cmd);
                                    }
                                    if let Some(reason) = reason {
                                        r.on_disabled_hover_text(reason);
                                    }
                                });
                            }
                            if activated(&widgets::flat_icon(
                                ui,
                                Icon::Settings,
                                false,
                                "선택 런처 설정",
                                24.,
                            )) {
                                settings = true;
                            }
                        });
                    });
            });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("selection_launcher_grip"), grip_rect)
        });
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("selection_launcher_rect"),
                response.response.rect,
            )
        });
        let old_manual = self.selection_launcher.manual;
        let layer = response.response.layer_id;
        let mut owns = self.selection_launcher.owns_pointer;
        let focused = ui.input(|input| input.focused);
        for event in events {
            match *event {
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed: true,
                    ..
                } => {
                    let admitted = focused
                        && canvas.contains(pos)
                        && response.response.rect.contains(pos)
                        && ui
                            .ctx()
                            .layer_id_at(pos)
                            .is_none_or(|id| id == layer);
                    if admitted {
                        owns = true;
                        self.selection_launcher.owns_pointer = true;
                        if button == egui::PointerButton::Primary
                            && grip_rect.contains(pos)
                        {
                            self.selection_launcher.grip_drag =
                                Some((pos, response.response.rect.min));
                        }
                    }
                }
                egui::Event::PointerMoved(pos) => {
                    if let Some((start, origin)) =
                        self.selection_launcher.grip_drag
                    {
                        self.selection_launcher.manual =
                            Some(origin + (pos - start));
                        owns = true;
                    }
                }
                egui::Event::PointerButton { pos, pressed: false, .. } => {
                    owns |= self.selection_launcher.owns_pointer;
                    if let Some((start, origin)) =
                        self.selection_launcher.grip_drag.take()
                    {
                        self.selection_launcher.manual =
                            Some(origin + (pos - start));
                    }
                    self.selection_launcher.owns_pointer = false;
                }
                egui::Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    ..
                } if self.selection_launcher.grip_drag.is_some() => {
                    self.selection_launcher.grip_drag = None;
                    self.selection_launcher.manual = None;
                }
                egui::Event::PointerGone
                | egui::Event::WindowFocused(false) => {
                    self.selection_launcher.grip_drag = None;
                    self.selection_launcher.owns_pointer = false;
                }
                _ => {}
            }
        }
        if old_manual != self.selection_launcher.manual {
            ui.ctx().request_repaint();
        }
        if settings {
            self.selection_launcher.settings_open = true;
        }
        let owns = owns || response.response.contains_pointer();
        if let Some(command) = command {
            self.execute_command(command, ui.ctx());
        }
        owns
    }
    pub(crate) fn selection_launcher_settings_ui(
        &mut self,
        ctx: &egui::Context,
    ) {
        if !self.selection_launcher.settings_open {
            return;
        }
        let mut open = true;
        let mut close = false;
        egui::Window::new("선택 범위 런처 설정")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(300.)
            .default_pos(ctx.content_rect().center() - egui::vec2(160., 200.))
            .show(ctx, |ui| {
                ui.checkbox(
                    &mut self.display.selection_launcher.visible,
                    "선택 범위 런처 표시",
                );
                for slot in 0..11 {
                    let index =
                        self.display.selection_launcher.order[slot] as usize;
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(210., 24.),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_size(egui::vec2(210., 24.));
                                ui.checkbox(
                                    &mut self
                                        .display
                                        .selection_launcher
                                        .enabled[index],
                                    ITEMS[index].2,
                                );
                            },
                        );
                        if ui
                            .add_enabled(slot > 0, egui::Button::new("↑"))
                            .clicked()
                        {
                            self.display
                                .selection_launcher
                                .order
                                .swap(slot, slot - 1);
                        }
                        if ui
                            .add_enabled(slot < 10, egui::Button::new("↓"))
                            .clicked()
                        {
                            self.display
                                .selection_launcher
                                .order
                                .swap(slot, slot + 1);
                        }
                    });
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("기본 구성").clicked() {
                        self.display.selection_launcher = Default::default();
                    }
                    if ui.button("위치 초기화").clicked() {
                        self.reset_selection_launcher_position();
                    }
                    close = ui.button("닫기").clicked();
                });
            });
        if !open
            || close
            || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            self.selection_launcher.settings_open = false;
        }
    }
}
#[cfg(test)]
mod tests;
