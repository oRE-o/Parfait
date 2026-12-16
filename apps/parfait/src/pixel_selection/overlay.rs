//! A single bounded viewport texture. Coverage and artwork remain untouched.
use crate::{app::Parfait, canvas::View};
use eframe::egui::{self, Color32, Rect};
use parfait_core::{Document, MaskCoverage, PixelRect, SelectionDisplayGrid};
use std::sync::{Arc, Weak};

const MAX_TEXELS: u32 = 1_048_576;
#[derive(Default)]
enum Source {
    #[default]
    None,
    Uniform(u8),
    Dense(Weak<Vec<u8>>),
}
impl Source {
    fn capture(doc: &Document) -> Self {
        match &doc.selection {
            None => Self::None,
            Some(MaskCoverage::Uniform(v)) => Self::Uniform(*v),
            Some(MaskCoverage::Dense(v)) => Self::Dense(Arc::downgrade(v)),
        }
    }
    fn matches(&self, doc: &Document) -> bool {
        match (self, &doc.selection) {
            (Self::None, None) => true,
            (Self::Uniform(a), Some(MaskCoverage::Uniform(b))) => a == b,
            (Self::Dense(a), Some(MaskCoverage::Dense(b))) => {
                a.ptr_eq(&Arc::downgrade(b))
            }
            _ => false,
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) struct OverlayBaseline {
    current: bool,
    uniform: Option<u8>,
}
#[derive(Default)]
pub(crate) struct SelectionOverlay {
    source: Source,
    dimensions: [u32; 2],
    grid: Option<SelectionDisplayGrid>,
    texture: Option<egui::TextureHandle>,
    solid: Option<Color32>,
    suppressed: bool,
    #[cfg(test)]
    updates: usize,
}
enum Plan {
    Solid(Option<u8>),
    Cells {
        grid: SelectionDisplayGrid,
        new_grid: bool,
        patch: Option<PixelRect>,
        seed: Option<u8>,
    },
}
impl Plan {
    fn additional_bytes(&self) -> u64 {
        match self {
            Self::Solid(_) => 0,
            Self::Cells { grid, new_grid, patch, .. } => {
                if *new_grid {
                    u64::from(grid.size()[0]) * u64::from(grid.size()[1]) * 12
                } else {
                    patch.map_or(0, |p| {
                        u64::from(p.x1 - p.x0) * u64::from(p.y1 - p.y0) * 4
                    })
                }
            }
        }
    }
}
fn color(value: u8) -> Color32 {
    if value == 0 {
        Color32::TRANSPARENT
    } else {
        Color32::from_rgba_unmultiplied(
            85,
            145,
            245,
            24 + ((u16::from(value) * 72 + 127) / 255) as u8,
        )
    }
}
fn grid_for_view(
    dimensions: [u32; 2],
    view: &View,
    viewport: Rect,
) -> Option<SelectionDisplayGrid> {
    let [width, height] = dimensions;
    if !view.zoom.is_finite() || view.zoom <= 0. || !viewport.is_finite() {
        return None;
    }
    let size = egui::vec2(width as f32, height as f32);
    let mut bounds = Rect::NOTHING;
    for p in [
        viewport.left_top(),
        viewport.right_top(),
        viewport.right_bottom(),
        viewport.left_bottom(),
    ] {
        let p = view.document(p, viewport, size).to_pos2();
        if !p.is_finite() {
            return None;
        }
        bounds.extend_with(p);
    }
    let bounds = bounds.intersect(Rect::from_min_size(egui::Pos2::ZERO, size));
    if !bounds.is_positive() {
        return None;
    }
    // Quantization avoids rebuilding the whole display for every pixel of pan.
    let bounds = PixelRect {
        x0: bounds.left().floor() as u32 / 64 * 64,
        y0: bounds.top().floor() as u32 / 64 * 64,
        x1: (bounds.right().ceil() as u32)
            .div_ceil(64)
            .saturating_mul(64)
            .min(width),
        y1: (bounds.bottom().ceil() as u32)
            .div_ceil(64)
            .saturating_mul(64)
            .min(height),
    };
    SelectionDisplayGrid::new(dimensions, bounds, MAX_TEXELS)
}
impl SelectionOverlay {
    pub(crate) fn baseline(&self, doc: &Document) -> OverlayBaseline {
        OverlayBaseline {
            current: self.source.matches(doc),
            uniform: match doc.selection {
                None => Some(0),
                Some(MaskCoverage::Uniform(v)) => Some(v),
                _ => None,
            },
        }
    }
    pub(crate) fn retained_bytes(&self) -> u64 {
        self.grid
            .filter(|_| self.texture.is_some())
            .map_or(0, |g| u64::from(g.size()[0]) * u64::from(g.size()[1]) * 12)
    }
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
    fn plan(
        &self,
        doc: &Document,
        view: &View,
        rect: Rect,
        before: OverlayBaseline,
        damage: Option<PixelRect>,
    ) -> Option<Plan> {
        let uniform = match doc.selection {
            None => Some(None),
            Some(MaskCoverage::Uniform(v)) => Some(Some(v)),
            _ => None,
        };
        if let Some(value) = uniform {
            return (!self.source.matches(doc)
                || self.texture.is_some()
                || self.suppressed)
                .then_some(Plan::Solid(value));
        }
        let Some(grid) = grid_for_view([doc.width, doc.height], view, rect)
        else {
            return Some(Plan::Solid(None));
        };
        // Keep a sufficiently detailed superset while zooming/panning inside
        // it. Moving the quad must not cause another mask upload by itself.
        let grid = self
            .grid
            .filter(|old| {
                let a = old.bounds();
                let b = grid.bounds();
                self.dimensions == [doc.width, doc.height]
                    && old.step() <= grid.step()
                    && a.x0 <= b.x0
                    && a.y0 <= b.y0
                    && a.x1 >= b.x1
                    && a.y1 >= b.y1
            })
            .unwrap_or(grid);
        let new_grid = self.grid != Some(grid) || self.texture.is_none();
        if !new_grid && self.source.matches(doc) {
            return None;
        }
        let can_patch = before.current && damage.is_some();
        let seed = (new_grid && can_patch).then_some(before.uniform).flatten();
        let patch = if can_patch && (!new_grid || seed.is_some()) {
            damage.and_then(|d| grid.patch(d))
        } else {
            Some(grid.full_patch())
        };
        Some(Plan::Cells { grid, new_grid, patch, seed })
    }
    fn apply(&mut self, ctx: &egui::Context, doc: &Document, plan: Plan) {
        match plan {
            Plan::Solid(value) => {
                self.texture = None;
                self.grid = None;
                self.solid = value.filter(|v| *v > 0).map(color);
            }
            Plan::Cells { grid, new_grid, patch, seed } => {
                let mask = doc.selection.as_ref().unwrap();
                let image = if let (true, Some(seed)) = (new_grid, seed) {
                    let size = grid.size().map(|v| v as usize);
                    let mut pixels = vec![color(seed); size[0] * size[1]];
                    if let Some(p) = patch {
                        let width = (p.x1 - p.x0) as usize;
                        let mut i = 0;
                        if !grid.visit(
                            mask,
                            p,
                            || false,
                            |value| {
                                pixels[(p.y0 as usize + i / width) * size[0]
                                    + p.x0 as usize
                                    + i % width] = color(value);
                                i += 1;
                            },
                        ) {
                            self.clear();
                            return;
                        }
                    }
                    Some((egui::ColorImage::new(size, pixels), None))
                } else if let Some(p) = patch {
                    let size = [(p.x1 - p.x0) as usize, (p.y1 - p.y0) as usize];
                    let mut pixels = Vec::with_capacity(size[0] * size[1]);
                    if !grid.visit(
                        mask,
                        p,
                        || false,
                        |value| pixels.push(color(value)),
                    ) {
                        self.clear();
                        return;
                    }
                    Some((
                        egui::ColorImage::new(size, pixels),
                        (!new_grid).then_some([p.x0 as usize, p.y0 as usize]),
                    ))
                } else {
                    None
                };
                if let Some((image, offset)) = image {
                    if let Some(texture) = &mut self.texture {
                        if let Some(offset) = offset {
                            texture.set_partial(
                                offset,
                                image,
                                egui::TextureOptions::NEAREST,
                            );
                        } else {
                            texture.set(image, egui::TextureOptions::NEAREST);
                        }
                    } else {
                        self.texture = Some(ctx.load_texture(
                            "selection-coverage-overlay",
                            image,
                            egui::TextureOptions::NEAREST,
                        ));
                    }
                    #[cfg(test)]
                    {
                        self.updates += 1;
                    }
                }
                self.grid = Some(grid);
                self.solid = None;
            }
        }
        self.source = Source::capture(doc);
        self.dimensions = [doc.width, doc.height];
        self.suppressed = false;
    }
    fn paint(&self, ui: &egui::Ui, doc: &Document, view: &View, rect: Rect) {
        if !rect.is_finite()
            || !view.zoom.is_finite()
            || view.zoom <= 0.
            || !view.angle.is_finite()
            || !view.pan.is_finite()
        {
            return;
        }
        let size = egui::vec2(doc.width as f32, doc.height as f32);
        let (bounds, uv_max, tint, texture) = if let Some(solid) = self.solid {
            (
                PixelRect { x0: 0, y0: 0, x1: doc.width, y1: doc.height },
                egui::pos2(1., 1.),
                solid,
                None,
            )
        } else if let (Some(grid), Some(texture)) = (self.grid, &self.texture) {
            let b = grid.bounds();
            let s = grid.size();
            (
                b,
                egui::pos2(
                    (b.x1 - b.x0) as f32 / (s[0] * grid.step()) as f32,
                    (b.y1 - b.y0) as f32 / (s[1] * grid.step()) as f32,
                ),
                Color32::WHITE,
                Some(texture.id()),
            )
        } else {
            if self.suppressed {
                ui.painter().text(
                    rect.right_top() - egui::vec2(8., -8.),
                    egui::Align2::RIGHT_TOP,
                    "선택 색상 표시: 메모리 부족",
                    egui::FontId::proportional(11.),
                    Color32::LIGHT_GRAY,
                );
            }
            return;
        };
        let corners = [
            egui::vec2(bounds.x0 as f32, bounds.y0 as f32),
            egui::vec2(bounds.x1 as f32, bounds.y0 as f32),
            egui::vec2(bounds.x1 as f32, bounds.y1 as f32),
            egui::vec2(bounds.x0 as f32, bounds.y1 as f32),
        ]
        .map(|p| view.screen(p, rect, size));
        let mut mesh =
            texture.map_or_else(egui::Mesh::default, egui::Mesh::with_texture);
        let uvs = [
            egui::pos2(0., 0.),
            egui::pos2(uv_max.x, 0.),
            uv_max,
            egui::pos2(0., uv_max.y),
        ];
        for i in 0..4 {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: corners[i],
                uv: if texture.is_some() {
                    uvs[i]
                } else {
                    egui::epaint::WHITE_UV
                },
                color: tint,
            });
        }
        mesh.indices = vec![0, 1, 2, 0, 2, 3];
        ui.painter().with_clip_rect(rect).add(egui::Shape::mesh(mesh));
    }
}
impl Parfait {
    pub(crate) fn paint_selection_overlay(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        before: OverlayBaseline,
        damage: Option<PixelRect>,
    ) {
        if !self
            .active_tool()
            .is_some_and(crate::tools::ToolKind::is_selection_brush)
            || !self.tools.selection_overlay
            || self.dialog_open()
        {
            self.render_cache.selection_overlay.clear();
            return;
        }
        if let Some(plan) = self.render_cache.selection_overlay.plan(
            &self.documents.active_session.document,
            &self.documents.active_session.view,
            rect,
            before,
            damage,
        ) {
            if plan.additional_bytes() == 0
                || self.can_reserve_pixel_headroom(plan.additional_bytes())
            {
                self.render_cache.selection_overlay.apply(
                    ui.ctx(),
                    &self.documents.active_session.document,
                    plan,
                );
            } else {
                self.render_cache.selection_overlay.clear();
                self.render_cache.selection_overlay.suppressed = true;
            }
        }
        self.render_cache.selection_overlay.paint(
            ui,
            &self.documents.active_session.document,
            &self.documents.active_session.view,
            rect,
        );
    }
}

#[cfg(test)]
mod tests;
