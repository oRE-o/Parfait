//! View-only color labels. Keep marks by layer ID so moves, folds and
//! history navigation do not change their meaning.
use super::{Color32, Command, LayerId, Parfait, Pos2, Rect, egui};
use crate::{color_settings::hex, ui_text::display_name, workspace::Palette};
use parfait_core::{Document, LayerKind};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct PaletteDisplay {
    parent: Vec<LayerId>,
    canvas: Vec<LayerId>,
}

impl PaletteDisplay {
    fn marks(&self, command: Command) -> &[LayerId] {
        match command {
            Command::ParentPaletteColor => &self.parent,
            Command::CanvasPaletteColor => &self.canvas,
            _ => unreachable!(),
        }
    }

    // The first mask includes existing marks, even if a layer was moved
    // out of its folder or its color was removed. It must remain possible
    // to uncheck these without first modifying the document.
    fn selection(
        &self,
        doc: &Document,
        selected: u64,
        command: Command,
    ) -> (u64, u64) {
        let mut targets = 0;
        let mut checked = 0;
        let marks = self.marks(command);
        for (i, layer) in doc.layers.iter().enumerate() {
            let bit = 1u64 << i;
            if selected & bit == 0 {
                continue;
            }
            if marks.contains(&layer.id) {
                checked |= bit;
                targets |= bit;
            } else if (command == Command::CanvasPaletteColor
                || layer.parent.is_some())
                && doc.layer_color(layer.id).is_some()
            {
                targets |= bit;
            }
        }
        (targets, checked)
    }

    fn toggle(&mut self, doc: &Document, selected: u64, command: Command) {
        let (targets, checked) = self.selection(doc, selected, command);
        let marks = match command {
            Command::ParentPaletteColor => &mut self.parent,
            Command::CanvasPaletteColor => &mut self.canvas,
            _ => unreachable!(),
        };
        if targets == checked {
            marks.retain(|id| {
                doc.layer_index(*id).is_none_or(|i| targets & (1 << i) == 0)
            });
        } else {
            for (i, layer) in doc.layers.iter().enumerate() {
                if (targets & !checked) & (1 << i) != 0 {
                    marks.push(layer.id);
                }
            }
        }
        // Keep up to one document's worth of deleted marks for Undo.
        let mut missing = 0;
        marks.reverse();
        marks.retain(|id| {
            if doc.layer_index(*id).is_some() {
                return true;
            }
            missing += 1;
            missing <= 64
        });
        marks.reverse();
    }

    fn source(
        &self,
        doc: &Document,
        parent: Option<LayerId>,
    ) -> Option<(usize, [u8; 3])> {
        let marks = if parent.is_some() { &self.parent } else { &self.canvas };
        if marks.is_empty() {
            return None;
        }
        doc.layers.iter().enumerate().rev().find_map(|(index, layer)| {
            if (parent.is_none() || parent == layer.parent)
                && marks.contains(&layer.id)
            {
                doc.layer_color(layer.id).map(|color| (index, color))
            } else {
                None
            }
        })
    }

    fn row(&self, doc: &Document, index: usize) -> Option<(usize, [u8; 3])> {
        let layer = &doc.layers[index];
        if let Some(color) = doc.layer_color(layer.id) {
            return Some((index, color));
        }
        if layer.kind != LayerKind::Folder {
            return None;
        }
        self.source(doc, Some(layer.id))
    }
}

fn repaint(ctx: &egui::Context) {
    ctx.request_repaint();
    ctx.request_repaint_of(egui::ViewportId::ROOT);
    ctx.request_repaint_of(Palette::Layers.viewport_id());
}

impl Parfait {
    fn palette_display_state(&self, command: Command) -> (u64, u64) {
        let s = &self.documents.active_session;
        s.layer_ui.palette_display.selection(
            &s.document,
            self.selected_layer_mask(),
            command,
        )
    }

    pub(crate) fn palette_display_checked(&self, command: Command) -> bool {
        let (targets, checked) = self.palette_display_state(command);
        targets != 0 && targets == checked
    }

    pub(crate) fn palette_display_reason(
        &self,
        command: Command,
    ) -> Option<&'static str> {
        self.layer_palette_color_reason().or_else(|| {
            (self.palette_display_state(command).0 == 0).then_some(
                if command == Command::ParentPaletteColor {
                    "폴더 안의 레이어에 구분 색상을 먼저 지정해 주세요."
                } else {
                    "레이어에 구분 색상을 먼저 지정해 주세요."
                },
            )
        })
    }

    pub(crate) fn toggle_palette_display(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        let selected = self.selected_layer_mask();
        let s = &mut *self.documents.active_session;
        s.layer_ui.palette_display.toggle(&s.document, selected, command);
        repaint(ctx);
    }

    pub(crate) fn palette_display_controls(&mut self, ui: &mut egui::Ui) {
        for (command, label) in [
            (Command::ParentPaletteColor, "부모 폴더에 표시"),
            (Command::CanvasPaletteColor, "캔버스에 표시"),
        ] {
            let (targets, checked) = self.palette_display_state(command);
            let mut value = checked != 0;
            let reason = self.command_disabled_reason(command);
            let response = ui.add_enabled(
                reason.is_none(),
                egui::Checkbox::new(&mut value, label)
                    .indeterminate(checked != 0 && targets != checked),
            );
            if response.clicked() {
                self.execute_command(command, ui.ctx());
            }
            if let Some(reason) = reason {
                response.on_disabled_hover_text(reason);
            } else {
                response.on_hover_text(self.command_tooltip(command).as_ref());
            }
        }
        self.clear_canvas_labels_button(ui, false);
    }

    pub(crate) fn canvas_label_status(&mut self, ui: &mut egui::Ui) {
        if ui.available_width() >= 56. && self.image_edit.dialog.is_none() {
            self.clear_canvas_labels_button(ui, true);
        }
    }

    fn clear_canvas_labels_button(&mut self, ui: &mut egui::Ui, status: bool) {
        let s = &self.documents.active_session;
        let Some((index, color)) =
            s.layer_ui.palette_display.source(&s.document, None)
        else {
            return;
        };
        let source = display_name(&s.document.layers[index].name);
        let reason = self.layer_palette_color_reason();
        let button = if status {
            let [r, g, b] = color;
            let ink =
                if 299 * r as u32 + 587 * g as u32 + 114 * b as u32 > 148000 {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                };
            let label = if ui.available_width() >= 125. {
                "팔레트 색 ×"
            } else {
                "×"
            };
            egui::Button::new(egui::RichText::new(label).size(11.).color(ink))
                .fill(Color32::from_rgb(r, g, b))
                .min_size(egui::vec2(20., 18.))
        } else {
            egui::Button::new("캔버스 표시 모두 끄기").small()
        };
        let response = ui.add_enabled(reason.is_none(), button);
        #[cfg(test)]
        if status {
            ui.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("status_canvas_label"),
                    response.rect,
                )
            });
        }
        if response.clicked() {
            self.documents
                .active_session
                .layer_ui
                .palette_display
                .canvas
                .clear();
            repaint(ui.ctx());
        }
        if let Some(reason) = reason {
            response.on_disabled_hover_text(reason);
        } else {
            response.on_hover_text(format!("캔버스 표시 모두 끄기 · {source} · {}\n레이어 구분 색상과 그림은 그대로 유지합니다.",hex(color)));
        }
    }

    pub(super) fn paint_layer_color(
        &self,
        ui: &mut egui::Ui,
        index: usize,
        rect: Rect,
    ) {
        let s = &self.documents.active_session;
        let Some((source, rgb)) =
            s.layer_ui.palette_display.row(&s.document, index)
        else {
            return;
        };
        let [r, g, b] = rgb;
        let color = Color32::from_rgb(r, g, b);
        let strip =
            Rect::from_min_size(rect.min, egui::vec2(3., rect.height()));
        if source == index {
            ui.painter().rect_filled(strip, 0., color);
        } else {
            let mut y = strip.top();
            while y < strip.bottom() {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        egui::pos2(strip.left(), y),
                        egui::pos2(strip.right(), (y + 6.).min(strip.bottom())),
                    ),
                    0.,
                    color,
                );
                y += 9.;
            }
            ui.interact(
                strip,
                ui.id().with(("folder_color", s.document.layers[index].id)),
                egui::Sense::hover(),
            )
            .on_hover_ui(|ui| {
                let name = display_name(&s.document.layers[source].name);
                ui.label(format!(
                    "자식 레이어에서 표시 · {name} · {}",
                    hex(rgb)
                ));
            });
        }
    }

    pub(crate) fn paint_canvas_label(
        &self,
        painter: &egui::Painter,
        corners: [Pos2; 4],
    ) {
        let s = &self.documents.active_session;
        let Some((_, [r, g, b])) =
            s.layer_ui.palette_display.source(&s.document, None)
        else {
            return;
        };
        // Use the same vertices as the artwork, including reflected views.
        let color = Color32::from_rgba_unmultiplied(r, g, b, 48);
        let mut mesh = egui::Mesh::default();
        for p in corners {
            mesh.colored_vertex(p, color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(mesh));
    }
}
