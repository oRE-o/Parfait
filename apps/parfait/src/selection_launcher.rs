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
mod editor;

// Persist indices, never discriminants. Keep the first eleven in their v30 order.
const LEGACY: usize = 11;
const PREVIOUS: usize = 16;
const ITEMS: [Command; 17] = [
    Command::Deselect,
    Command::EditCrop,
    Command::InvertSelection,
    Command::ExpandSelection,
    Command::ShrinkSelection,
    Command::ClearEditingTarget,
    Command::EditClearOutside,
    Command::EditCut,
    Command::EditCopy,
    Command::EditTransformScaleRotate,
    Command::EditFill,
    Command::FeatherSelection,
    Command::EditBorder,
    Command::LayerMaskOutsideSelection,
    Command::LayerMaskSelection,
    Command::SaveSelectionLayer,
    Command::DefineBrush,
];
const COUNT: usize = ITEMS.len();

fn item_icon(command: Command) -> Icon {
    crate::settings::command_icon(command)
        .expect("every launcher command has a shared icon")
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "StoredOptions")]
pub struct Options {
    pub visible: bool,
    enabled: [bool; COUNT],
    order: [u8; COUNT],
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StoredOptions {
    Current { visible: bool, enabled: [bool; COUNT], order: [u8; COUNT] },
    Previous { visible: bool, enabled: [bool; PREVIOUS], order: [u8; PREVIOUS] },
    Legacy { visible: bool, enabled: [bool; LEGACY], order: [u8; LEGACY] },
}

impl TryFrom<StoredOptions> for Options {
    type Error = &'static str;
    fn try_from(raw: StoredOptions) -> Result<Self, Self::Error> {
        let options = match raw {
            StoredOptions::Current { visible, enabled, order } => {
                Self { visible, enabled, order }
            }
            StoredOptions::Previous { visible, enabled, order } => {
                Self::upgrade(visible, enabled, order)
            }
            StoredOptions::Legacy { visible, enabled, order } => {
                Self::upgrade(visible, enabled, order)
            }
        };
        options
            .validate()
            .then_some(options)
            .ok_or("invalid selection launcher order")
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            visible: true,
            enabled: std::array::from_fn(|i| i < LEGACY),
            order: std::array::from_fn(|i| i as u8),
        }
    }
}
impl Options {
    fn upgrade<const N: usize>(
        visible: bool,
        enabled: [bool; N],
        order: [u8; N],
    ) -> Self {
        // Preserve the saved permutation and keep new controls opt-in.
        let mut result = Self { visible, ..Default::default() };
        result.enabled[..N].copy_from_slice(&enabled);
        result.order[..N].copy_from_slice(&order);
        result
    }
    pub fn validate(self) -> bool {
        let mut seen = [false; COUNT];
        self.order.into_iter().all(|i| {
            seen.get_mut(i as usize)
                .is_some_and(|v| !std::mem::replace(v, true))
        })
    }
    fn commands(&self) -> impl Iterator<Item = Command> + '_ {
        self.order
            .iter()
            .map(|&i| i as usize)
            .filter(|&i| self.enabled[i])
            .map(|i| ITEMS[i])
    }
}
#[derive(Default)]
pub(crate) struct Launcher {
    pub settings_open: bool,
    editor: Option<editor::Editor>,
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
fn drag_handle(ui: &mut egui::Ui) -> Rect {
    let (rect, grip) =
        ui.allocate_exact_size(Vec2::splat(24.), egui::Sense::drag());
    widgets::paint_flat_icon(ui, rect, Icon::Grip, grip.dragged(), 19.);
    grip.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text(
        "드래그하여 이동 · Move launcher\n드래그 중 Esc로 위치 초기화",
    );
    rect
}

impl Parfait {
    fn launcher_button(&self, ui: &mut egui::Ui, cmd: Command) -> bool {
        let reason = self.command_disabled_reason(cmd);
        let tip = self.keymap.tooltip(cmd);
        let response = ui
            .add_enabled_ui(reason.is_none(), |ui| {
                widgets::flat_icon(ui, item_icon(cmd), false, tip, 24.)
            })
            .inner;
        if let Some(reason) = reason {
            response.on_disabled_hover_ui(|ui| {
                ui.label(tip);
                ui.separator();
                ui.label(reason);
            });
            false
        } else {
            activated(&response)
        }
    }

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
        // Use the actual number of rows when clamping to the lower edge.
        // A full-size grip cell avoids a partial button on the next line.
        let cells = options.commands().count() + 2;
        let columns =
            (((canvas.width() - 8.) / 26.).floor() as usize).clamp(1, cells);
        let width = columns as f32 * 26. + 8.;
        let height = cells.div_ceil(columns) as f32 * 26. + 8.;
        let preferred = self.selection_launcher.manual.unwrap_or(egui::pos2(
            screen.center().x - width / 2.,
            screen.bottom() + 8.,
        ));
        let position = egui::pos2(
            preferred.x.clamp(
                canvas.left(),
                (canvas.right() - width).max(canvas.left()),
            ),
            preferred.y.clamp(
                canvas.top(),
                (canvas.bottom() - height).max(canvas.top()),
            ),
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
                let v = ui.visuals();
                egui::Frame::NONE
                    .fill(v.window_fill)
                    .stroke(v.window_stroke)
                    .corner_radius(v.menu_corner_radius)
                    .shadow(v.popup_shadow)
                    .inner_margin(4)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(2.);
                        ui.spacing_mut().interact_size.y = 24.;
                        ui.set_width(width - 10.);
                        let mut enabled = options.commands();
                        // Disabled controls use child UIs, which can expand a
                        // wrapped row before the parent measures its width.
                        for start in (0..cells).step_by(columns) {
                            ui.horizontal(|ui| {
                                for slot in start..cells.min(start + columns) {
                                    if slot == 0 {
                                        grip_rect = drag_handle(ui);
                                    } else if let Some(cmd) = enabled.next() {
                                        if self.launcher_button(ui, cmd) {
                                            command = Some(cmd);
                                        }
                                    } else {
                                        settings = activated(&widgets::flat_icon(
                                            ui, Icon::Settings, false,
                                            "선택 런처 설정 · Selection launcher settings",
                                            24.,
                                        ));
                                    }
                                }
                            });
                        }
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
}
#[cfg(test)]
mod tests;
