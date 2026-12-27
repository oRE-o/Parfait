//! Sample the root canvas once, including for a detached information palette.
use crate::{
    app::Parfait,
    document_session::{DocumentSession, SessionKey},
    workspace::{Location, Palette},
};
use eframe::egui::{self, Context, Pos2, Rect, RichText, Ui, vec2};
use parfait_core::{LayerKind, PixelRect};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Readout {
    owner: SessionKey,
    dimensions: [u32; 2],
    zoom: f32,
    angle: f32,
    flips: [bool; 2],
    cursor: Option<[u32; 2]>,
    source: Option<[u8; 4]>,
    selection: Option<PixelRect>,
}

impl Readout {
    fn sample(
        session: &DocumentSession,
        rect: Rect,
        pos: Option<Pos2>,
        selection: Option<PixelRect>,
    ) -> Self {
        let doc = &session.document;
        let view = &session.view;
        let size = vec2(doc.width as f32, doc.height as f32);
        let cursor = pos.filter(|p| rect.contains(*p)).and_then(|pos| {
            let p = view.document(pos, rect, size);
            (p.x >= 0. && p.y >= 0. && p.x < size.x && p.y < size.y)
                .then_some([p.x as u32, p.y as u32])
        });
        let source = cursor.and_then(|[x, y]| {
            let layer = &doc.layers[doc.active];
            match layer.kind {
                LayerKind::Raster
                | LayerKind::Fill(_)
                | LayerKind::Paper(_) => {
                    Some(layer.source_pixel((y * doc.width + x) as usize))
                }
                _ => None,
            }
        });
        Self {
            owner: session.key,
            dimensions: [doc.width, doc.height],
            zoom: view.zoom,
            angle: view.angle_degrees(),
            flips: [view.flip_horizontal, view.flip_vertical],
            cursor,
            source,
            selection,
        }
    }
}

impl Parfait {
    pub(crate) fn update_work_info(
        &mut self,
        ctx: &Context,
        rect: Rect,
        over_canvas: bool,
    ) {
        let Some(panel) = self.workspace.panels.iter().find(|p| {
            p.palette == Palette::WorkInfo && p.visible && !p.collapsed
        }) else {
            self.work_info = None;
            return;
        };
        let session = &self.documents.active_session;
        let pos = if over_canvas {
            ctx.input(|i| i.pointer.hover_pos())
        } else {
            None
        };
        let bounds = self
            .selection_launcher
            .cached_bounds(session.key, &session.document);
        let next = Readout::sample(session, rect, pos, bounds);
        // Docked panels render before the canvas. Wake them only on a change.
        if self.work_info != Some(next) {
            self.work_info = Some(next);
            ctx.request_repaint_of(if panel.location == Location::Window {
                Palette::WorkInfo.viewport_id()
            } else {
                egui::ViewportId::ROOT
            });
        }
    }

    pub(crate) fn work_info_panel(&self, ui: &mut Ui) {
        let session = &self.documents.active_session;
        let Some(info) = self.work_info.filter(|v| v.owner == session.key)
        else {
            ui.weak("캔버스 정보 대기 중");
            return;
        };
        ui.spacing_mut().item_spacing = vec2(4., 3.);
        let coords = |[x, y]: [u32; 2]| format!("X {x}   Y {y}");
        let size = |[w, h]: [u32; 2]| format!("{w} × {h} px");
        field(ui,"포인터",info.cursor.map(coords).as_deref().unwrap_or("—"),true)
            .on_hover_text("그림 왼쪽 위가 (0, 0)입니다. 회전·반전 전의 픽셀 좌표를 표시합니다.");
        let color = info.source.map(|[r, g, b, a]| {
            format!(
                "#{r:02X}{g:02X}{b:02X}  {}%",
                (u32::from(a) * 100 + 127) / 255
            )
        });
        field(ui,"레이어",color.as_deref().unwrap_or("—"),false)
            .on_hover_text("활성 레이어 원본 픽셀의 RGB와 알파입니다. 마스크와 레이어 불투명도를 적용하기 전 값입니다.");
        ui.separator();
        field(ui, "캔버스", &size(info.dimensions), false);
        field(ui, "확대율", &format!("{:.1}%", info.zoom * 100.), false);
        let flip = match info.flips {
            [true, true] => " · 좌우·상하",
            [true, false] => " · 좌우",
            [false, true] => " · 상하",
            _ => "",
        };
        field(ui, "회전", &format!("{:.1}°{flip}", info.angle), false);
        ui.separator();
        if let Some(r) = info.selection {
            field(ui, "선택", &size([r.x1 - r.x0, r.y1 - r.y0]), true)
                .on_hover_text(
                    "선택 영역을 감싸는 최소 사각형의 너비와 높이입니다.",
                );
            field(ui, "시작점", &coords([r.x0, r.y0]), false);
        } else {
            field(ui, "선택", "—", false);
        }
    }
}

fn field(
    ui: &mut Ui,
    title: &str,
    value: &str,
    accent: bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.weak(title);
        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                let mut text = RichText::new(value);
                if accent && value != "—" {
                    text = text
                        .color(ui.visuals().selection.stroke.color)
                        .strong();
                }
                ui.add(egui::Label::new(text).truncate()).on_hover_text(value);
            },
        );
    })
    .response
}
