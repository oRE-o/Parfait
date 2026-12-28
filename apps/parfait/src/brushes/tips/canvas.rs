//! Define a reusable, monochrome brush directly from the current raster layer.
use super::{
    Batch, Item, Parfait, Result, Review, Source, egui, ensure, formats, masks,
    ui_text, widgets,
};
use crate::brushes::preview::Preview;
use crate::settings::search::SearchInput;
use anyhow::Context;
use parfait_core::{Document, LayerKind, LayerSample, MaskCoverage};
use std::{collections::HashSet, sync::atomic::Ordering};

struct Snapshot {
    layer: LayerSample,
    name: String,
    origin: &'static str,
}

impl Snapshot {
    fn new(doc: &Document) -> Result<Self> {
        let layer = doc
            .sample_layer(doc.active)
            .context("레이어 픽셀을 읽을 수 없습니다.")?;
        let name = ui_text::display_name(&doc.layers[doc.active].name)
            .chars()
            .filter(|c| !c.is_control())
            .take(128)
            .collect::<String>();
        let origin = if doc.selection.is_some() {
            "선택 영역"
        } else {
            "여백 자르기"
        };
        Ok(Self { layer, name, origin })
    }
}

impl Parfait {
    pub(crate) fn canvas_brush_reason(&self) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("먼저 그림을 여세요.");
        }
        if let Some(reason) = self.tip_import_reason() {
            return Some(reason);
        }
        if self.presets.len() >= 64 {
            return Some(
                "브러시 64개가 등록되어 있습니다. 빈자리를 만들어 주세요.",
            );
        }
        let doc = &self.documents.active_session.document;
        if doc.quick_mask.is_some() {
            return Some("퀵 마스크 편집을 마쳐 주세요.");
        }
        if self.editing_layer_mask()
            || doc
                .layers
                .get(doc.active)
                .is_none_or(|l| l.kind != LayerKind::Raster)
        {
            return Some("레이어의 그림 썸네일을 선택하세요.");
        }
        if matches!(doc.selection, Some(MaskCoverage::Uniform(0))) {
            return Some("비어 있는 선택 범위를 해제하거나 다시 선택하세요.");
        }
        None
    }

    pub(crate) fn begin_canvas_brush(&mut self, ctx: &egui::Context) {
        if let Some(reason) = self.canvas_brush_reason() {
            self.notice = Some(reason.into());
            return;
        }
        let snapshot = Snapshot::new(&self.documents.active_session.document);
        if let Err(error) =
            snapshot.and_then(|source| self.queue_canvas_brush(source, ctx))
        {
            self.notice = Some(error.to_string());
        }
    }

    // A separate in-memory sample for the opt-in diagnostic screenshot.
    pub(crate) fn preview_canvas_brush(
        &mut self,
        ctx: &egui::Context,
    ) -> Result<()> {
        if let Some(reason) = self.canvas_brush_reason() {
            anyhow::bail!(reason);
        }
        let mut doc = Document::new(96, 96);
        doc.layers[1].name = "꽃잎".into();
        let pixels = std::sync::Arc::make_mut(&mut doc.layers[1].pixels);
        for y in 0..96 {
            for x in 0..96 {
                let (dx, dy) = (x as f32 - 47.5, y as f32 - 47.5);
                let radius = dx.hypot(dy);
                let edge = 32. + 9. * (6. * dy.atan2(dx)).cos();
                pixels[(y * 96 + x) * 4 + 3] =
                    ((edge - radius).min(radius - 9.).clamp(0., 1.) * 255.)
                        as u8;
            }
        }
        doc.selection = Some(MaskCoverage::Uniform(255));
        self.queue_canvas_brush(Snapshot::new(&doc)?, ctx)
    }

    fn queue_canvas_brush(
        &mut self,
        source: Snapshot,
        ctx: &egui::Context,
    ) -> Result<()> {
        ensure!(
            self.can_reserve_pixel_headroom(4 * 1024 * 1024),
            "브러시를 준비할 메모리 여유가 없습니다."
        );
        let Snapshot { layer, name, origin } = source;
        self.spawn_tip_job(1, ctx, move |stop, finished| {
            let cancelled = || stop.load(Ordering::Relaxed);
            let r = layer.bounds(cancelled).context(concat!(
                "선택 영역이나 레이어가 비어 있습니다. ",
                "그림이 있는 곳을 선택하세요."
            ))?;
            let (sample, choices) = masks::from_pixels(
                r.x1 - r.x0,
                r.y1 - r.y0,
                |x, y| layer.pixel(x + r.x0, y + r.y0),
                &|| {
                    ensure!(!cancelled(), "만들기 취소");
                    Ok(())
                },
            )
            .context("현재 레이어에 칠한 부분과 마스크를 확인하세요.")?;
            let mut items = formats::make_items(
                Source::Canvas,
                &name,
                &format!("{origin} · {name}"),
                vec![(sample, None, None)],
                Some(choices),
            );
            let brush = &mut items[0].preset.brush;
            brush.spacing = 1.0;
            brush.pressure = false;
            finished.store(1, Ordering::Relaxed);
            Ok(Batch {
                budget: Default::default(),
                raster: None,
                items,
                warnings: vec![],
                files: 0,
            })
        })
    }
}

pub(super) struct Draft {
    pub(super) text: String,
    input: SearchInput,
    taken: HashSet<String>,
    preview: Preview,
}

impl Draft {
    pub(super) fn new(item: &Item, mut taken: HashSet<String>) -> Self {
        let text = item.preset.name.clone();
        taken.remove(&ui_text::search_text(&text));
        Self {
            text,
            input: Default::default(),
            taken,
            preview: Default::default(),
        }
    }
    fn name(&self) -> Result<String, &'static str> {
        let s = ui_text::display_name(self.text.trim());
        if s.is_empty() || s.chars().any(char::is_control) {
            return Err("브러시 이름을 입력하세요.");
        }
        if s.chars().count() > 32 || s.len() > 128 {
            return Err("이름은 최대 32자입니다.");
        }
        if self.taken.contains(&ui_text::search_text(&s)) {
            return Err("이미 사용 중인 이름입니다.");
        }
        Ok(s)
    }
}

impl Review {
    pub(super) fn canvas_ui(&mut self, ui: &mut egui::Ui) -> Option<bool> {
        let draft = self.canvas.as_mut()?;
        let item = &mut self.items[0];
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 48.).clamp(238., 412.));
        ui.spacing_mut().item_spacing.y = 7.;
        let apply = self.keys.apply_shortcut(ui.ctx());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(
                egui::Vec2::splat(24.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(
                ui,
                r,
                widgets::Icon::DefineBrush,
                false,
                23.,
            );
            ui.heading("브러시 만들기");
        });
        let [w, h] = item.original;
        let size = w.max(h).min(256);
        ui.add(
            egui::Label::new(format!(
                "{w} × {h} → {size} × {size} px   ·   {}",
                item.filename
            ))
            .truncate(),
        )
        .on_hover_text(&item.filename);
        let room = screen.y
            - ui.min_rect().height()
            - ui.text_style_height(&egui::TextStyle::Button).max(24.)
            - 86.;
        egui::ScrollArea::vertical().max_height(room.max(60.)).show(ui, |ui| {
            let id = egui::Id::new("canvas-brush-name");
            draft.input.read_popup(ui, id, &mut draft.text);
            ui.horizontal(|ui| {
                let name = ui.label("이름");
                ui.add(
                    egui::TextEdit::singleline(&mut draft.text)
                        .id(id)
                        .char_limit(128)
                        .desired_width(ui.available_width())
                        .hint_text("브러시 이름"),
                )
                .labelled_by(name.id);
            });
            if let Err(err) = draft.name() {
                ui.colored_label(ui.visuals().error_fg_color, err);
            }
            ui.horizontal_wrapped(|ui| {
                super::review::group_picker(
                    ui,
                    &mut self.category,
                    draft.input.composing,
                );
                let cycle = !draft.input.composing
                    && !egui::Popup::is_any_open(ui.ctx())
                    && !ui.input(|i| {
                        i.events
                            .iter()
                            .any(|e| matches!(e, egui::Event::Ime(_)))
                    })
                    && super::filter::pressed(ui, egui::Key::F4, false);
                if item.mask_picker(ui, 146.) || (cycle && item.cycle_mask()) {
                    draft.preview = Default::default();
                    super::duplicates::annotate(std::slice::from_mut(item));
                }
            });
            let brush = &mut item.preset.brush;
            ui.horizontal_wrapped(|ui| {
                ui.label("간격");
                for (label, ratio) in
                    [("연속", 0.1), ("도장", 1.), ("넓게", 1.5)]
                {
                    let choice = ui.selectable_value(
                        &mut brush.spacing,
                        ratio,
                        format!("{label} {}%", (ratio * 100.) as u32),
                    );
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("brush-spacing", label)),
                            choice.rect,
                        )
                    });
                    if choice.changed() {
                        draft.preview = Default::default();
                    }
                }
            });
            draft.preview.show(ui, brush, false);
            if let Some(duplicate) = &item.duplicate {
                ui.add(
                    egui::Label::new(format!("같은 모양 · {duplicate}"))
                        .truncate(),
                )
                .on_hover_text(duplicate);
            }
            ui.weak(concat!(
                "레이어 마스크와 선택 농도를 반영합니다. ",
                "레이어 불투명도와 합성 효과는 제외하고 현재 색으로 그립니다."
            ));
        });
        ui.separator();
        let name = draft.name();
        widgets::action_row(ui, |ui| {
            if widgets::action_button(ui, "취소", 76.)
                .on_hover_text("Esc")
                .clicked()
            {
                return Some(false);
            }
            let add = ui
                .add_enabled_ui(name.is_ok(), |ui| {
                    widgets::primary_button(ui, "브러시 추가", 142.)
                })
                .inner
                .on_hover_text(widgets::dialog_keys::APPLY);
            if (apply || add.clicked())
                && let Ok(name) = name
            {
                item.preset.name = name;
                item.selected = true;
                return Some(true);
            }
            None
        })
        .inner
    }
}
