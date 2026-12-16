use super::*;
use parfait_core::{Brush, Point, SelectionAntialias, SelectionMode, Stroke};

struct Frame(egui::FullOutput);
impl std::ops::Deref for Frame {
    type Target = egui::FullOutput;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Drop for Frame {
    fn drop(&mut self) {
        self.0.textures_delta.clear();
    }
}

fn update(
    cache: &mut SelectionOverlay,
    doc: &Document,
    view: &View,
    ctx: &egui::Context,
    before: OverlayBaseline,
    damage: Option<PixelRect>,
) -> Frame {
    Frame(ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(600., 400.),
            )),
            ..Default::default()
        },
        |ui| {
            let rect = ui.max_rect();
            if let Some(plan) = cache.plan(doc, view, rect, before, damage) {
                cache.apply(ctx, doc, plan);
            }
            cache.paint(ui, doc, view, rect);
        },
    ))
}
fn image(
    output: &egui::FullOutput,
    id: egui::TextureId,
    previous: Option<egui::ColorImage>,
) -> egui::ColorImage {
    let mut result = previous;
    for (texture, deltas) in &output.textures_delta.set {
        if *texture != id {
            continue;
        }
        for delta in deltas {
            let egui::ImageData::Color(pixels) = &delta.image;
            if let Some([x, y]) = delta.pos {
                let target = result.as_mut().unwrap();
                let width = target.size[0];
                for row in 0..pixels.size[1] {
                    target.pixels[(y + row) * width + x
                        ..(y + row) * width + x + pixels.size[0]]
                        .copy_from_slice(
                            &pixels.pixels[row * pixels.size[0]
                                ..(row + 1) * pixels.size[0]],
                        );
                }
            } else {
                result = Some((**pixels).clone());
            }
        }
    }
    result.unwrap()
}

#[test]
fn selection_overlay_partial_updates_equal_full_rebuild_and_keep_faint_selection_data()
 {
    let mut doc = Document::new(96, 67);
    doc.selection = Some(MaskCoverage::Dense(Arc::new(
        (0..96 * 67).map(|i| if i % 96 < 40 { 32 } else { 0 }).collect(),
    )));
    let layers = doc.layers.clone();
    let ctx = egui::Context::default();
    let view = View::default();
    let mut cache = SelectionOverlay::default();
    let out = update(&mut cache, &doc, &view, &ctx, cache_baseline(&doc), None);
    let id = cache.texture.as_ref().unwrap().id();
    let mut pixels = image(&out, id, None);
    assert!(pixels.pixels[10].a() > 0);
    assert_eq!(doc.selection.as_ref().unwrap().value(10), 32);
    let updates = cache.updates;
    let baseline = cache.baseline(&doc);
    let out = update(&mut cache, &doc, &view, &ctx, baseline, None);
    assert_eq!(cache.updates, updates);
    assert!(!out.textures_delta.set.iter().any(|(t, _)| *t == id));
    let before = cache.baseline(&doc);
    let mut stroke = Stroke::begin_selection(
        &mut doc,
        Brush { size: 8., pressure: false, opacity: 0.2, ..Brush::default() },
        Point { x: 70., y: 30., pressure: 1. },
        SelectionMode::Replace,
        SelectionAntialias::Strong,
    )
    .unwrap();
    let damage = stroke.take_damage();
    let out = update(&mut cache, &doc, &view, &ctx, before, damage);
    pixels = image(&out, id, Some(pixels));
    assert_eq!(
        pixels.pixels[10],
        Color32::TRANSPARENT,
        "Replace must erase the old overlay outside the new dab"
    );
    let before = cache.baseline(&doc);
    stroke.extend(&mut doc, Point { x: 78., y: 34., pressure: 1. });
    let out =
        update(&mut cache, &doc, &view, &ctx, before, stroke.take_damage());
    assert!(
        out.textures_delta.set.iter().any(|(t, d)| *t == id && d.iter().any(|delta|delta.pos.is_some()))
    );
    pixels = image(&out, id, Some(pixels));
    let mut fresh = SelectionOverlay::default();
    let out = update(&mut fresh, &doc, &view, &ctx, cache_baseline(&doc), None);
    assert_eq!(pixels, image(&out, fresh.texture.as_ref().unwrap().id(), None));
    let mut zoomed = View::default();
    zoomed.zoom = 10.;
    let before = cache.baseline(&doc);
    let updates = cache.updates;
    let out = update(&mut cache, &doc, &zoomed, &ctx, before, None);
    assert_eq!(
        cache.updates, updates,
        "zooming inside a detailed cached region should only move its quad"
    );
    assert!(!out.textures_delta.set.iter().any(|(texture, _)| *texture == id));
    assert_eq!(doc.layers, layers);
    assert!(Arc::ptr_eq(&doc.layers[1].pixels, &layers[1].pixels));
    // A uniform source needs only a tinted quad, never a canvas-sized texture.
    doc.selection = Some(MaskCoverage::Uniform(23));
    let baseline = cache.baseline(&doc);
    update(&mut cache, &doc, &view, &ctx, baseline, None);
    assert!(cache.texture.is_none() && cache.solid.unwrap().a() > 0);
    assert_eq!(cache.retained_bytes(), 0);
    doc.selection = None;
    let baseline = cache.baseline(&doc);
    update(&mut cache, &doc, &view, &ctx, baseline, None);
    assert!(cache.solid.is_none());
}
fn cache_baseline(doc: &Document) -> OverlayBaseline {
    SelectionOverlay::default().baseline(doc)
}

#[test]
fn selection_overlay_view_grid_is_bounded_and_memory_pressure_drops_display_before_undo()
 {
    let mut view = View::default();
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000., 800.));
    view.zoom = 0.1;
    let grid = grid_for_view([4096, 4096], &view, rect).unwrap();
    assert!(grid.size()[0] * grid.size()[1] <= MAX_TEXELS);
    assert_eq!(grid.step(), 4);
    view.zoom = 8.;
    view.angle = 0.7;
    view.flip_horizontal = true;
    view.flip_vertical = true;
    let grid = grid_for_view([4096, 4096], &view, rect).unwrap();
    assert_eq!(grid.step(), 1);
    view.zoom = f32::NAN;
    assert!(grid_for_view([4096, 4096], &view, rect).is_none());
    let mut doc = Document::new(32, 24);
    doc.selection = Some(MaskCoverage::Dense(Arc::new(
        (0..32 * 24).map(|i| if i % 32 < 16 { 32 } else { 0 }).collect(),
    )));
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = doc;
    app.new_layer();
    app.undo();
    assert!(app.documents.active_session.history.can_redo());
    let ctx = egui::Context::default();
    let doc = &app.documents.active_session.document;
    let baseline = app.render_cache.selection_overlay.baseline(doc);
    update(
        &mut app.render_cache.selection_overlay,
        doc,
        &View::default(),
        &ctx,
        baseline,
        None,
    );
    assert!(app.render_cache.selection_overlay.retained_bytes() > 0);
    let floor = |app: &mut Parfait| {
        let original = app.documents.retained_limit;
        let (mut low, mut high) = (0, original);
        while low < high {
            let mid = low + (high - low) / 2;
            app.documents.retained_limit = mid;
            if app.can_reserve_pixel_headroom(0) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        app.documents.retained_limit = original;
        low
    };
    let saved = std::mem::take(&mut app.render_cache.selection_overlay);
    let without = floor(&mut app);
    app.render_cache.selection_overlay = saved;
    app.documents.retained_limit = without + 1024;
    assert!(!app.can_reserve_pixel_headroom(512));
    assert!(app.reserve_pixel_headroom(512));
    assert_eq!(app.render_cache.selection_overlay.retained_bytes(), 0);
    assert!(app.documents.active_session.history.can_redo());
}
