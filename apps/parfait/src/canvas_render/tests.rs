use super::*;
use crate::workspace::Palette;
use std::sync::Arc;

fn document(width: u32, height: u32, color: [u8; 3]) -> Document {
    let mut doc = Document::new(width, height);
    doc.layers[1].pixels = Arc::new(
        [color[0], color[1], color[2], 255].repeat((width * height) as usize),
    );
    doc
}
fn queued(doc: &Document, owner: SessionKey) -> CompositeJob {
    let (tx, receiver) = mpsc::channel();
    tx.send(CompositeResult {
        owner,
        revision: doc.revision,
        overlay: None,
        image: composite(doc, None),
    })
    .unwrap();
    CompositeJob {
        receiver,
        snapshot: Arc::new(doc.clone()),
        reserved_bytes: u64::from(doc.width) * u64::from(doc.height) * 8
            + 1024 * 1024,
    }
}
fn frame(app: &mut Parfait, ctx: &egui::Context) -> egui::FullOutput {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440., 920.),
            )),
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    )
}
fn meshes(shape: &egui::Shape, id: egui::TextureId) -> usize {
    match shape {
        egui::Shape::Mesh(m) => usize::from(m.texture_id == id),
        egui::Shape::Vec(items) => items.iter().map(|s| meshes(s, id)).sum(),
        _ => 0,
    }
}
fn uses(out: &egui::FullOutput, id: egui::TextureId) -> usize {
    out.shapes.iter().map(|s| meshes(&s.shape, id)).sum()
}
fn assert_color(out: &egui::FullOutput, id: egui::TextureId, color: [u8; 3]) {
    let updates = out.textures_delta.set.get(&id).unwrap();
    let egui::ImageData::Color(image) = &updates.last().unwrap().image;
    assert!(
        image.pixels.iter().all(
            |p| *p == egui::Color32::from_rgb(color[0], color[1], color[2])
        )
    );
}

#[test]
fn ready_composite_is_visible_in_navigator_and_canvas_on_the_same_single_pass()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = document(32, 24, [25, 75, 125]);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    // A second egui layout pass must not conceal a missing first-pass image.
    ctx.options_mut(|o| o.max_passes = 1.try_into().unwrap());
    for _ in 0..3 {
        frame(&mut app, &ctx).textures_delta.clear();
    }
    let a = app.documents.active_id().unwrap();
    let b = app.new_document_tab(document(40, 20, [190, 70, 40])).unwrap();
    let doc = app.documents.active_session.document.clone();
    let key = app.documents.active_session.key;
    app.render_cache.composite_job = Some(queued(&doc, key));
    let state = app.documents.active_session.history.state_id();
    let mut out = frame(&mut app, &ctx);
    let texture = app.render_cache.texture.as_ref().unwrap();
    assert_eq!(texture.size(), [40, 20]);
    assert_eq!(
        uses(&out, texture.id()),
        2,
        "one navigator and one canvas image must be recorded in the delivery frame"
    );
    assert_color(&out, texture.id(), [190, 70, 40]);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    out.textures_delta.clear();
    // A previous document's late result must not become a new palette image.
    assert!(app.activate_document(a, true));
    app.render_cache.composite_job = Some(queued(&doc, key));
    let before = app.documents.active_session.document.clone();
    let mut out = frame(&mut app, &ctx);
    let id = app.render_cache.texture.as_ref().unwrap().id();
    assert_eq!(
        uses(&out, id),
        1,
        "stale owner gets a placeholder until the synchronous canvas is ready"
    );
    assert_color(&out, id, [25, 75, 125]);
    assert_eq!(
        out.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
        std::time::Duration::ZERO
    );
    out.textures_delta.clear();
    let mut next = frame(&mut app, &ctx);
    assert_eq!(
        uses(&next, id),
        2,
        "the scheduled follow-up frame paints the navigator without input"
    );
    assert!(
        !next.textures_delta.set.contains_key(&id),
        "follow-up reuses pixels instead of recompositing"
    );
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.get(b).is_some());
    next.textures_delta.clear();
}

#[test]
fn navigator_pending_and_ready_images_keep_controls_in_place_for_all_aspects() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut placements = std::collections::BTreeMap::new();
    for (width, height) in [(32, 24), (24, 96), (96, 24)] {
        for panel_width in [180., 260.] {
            app.documents.active_session.document =
                document(width, height, [70, 100, 150]);
            let before = app.documents.active_session.document.clone();
            app.render_cache.texture = None;
            let draw = |app: &mut Parfait| {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(800., 640.),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.set_width(panel_width);
                            app.palette(ui, Palette::Navigator, 190.);
                        });
                    },
                );
                out.textures_delta.clear();
                ctx.data(|d| {
                    (
                        d.get_temp::<egui::Rect>(egui::Id::new(
                            "navigator_preview",
                        ))
                        .unwrap(),
                        d.get_temp::<egui::Rect>(egui::Id::new(
                            "navigator_zoom_slider",
                        ))
                        .unwrap(),
                    )
                })
            };
            let pending = draw(&mut app);
            assert!(pending.0.width() > 0. && pending.0.height() > 0.);
            if let Some(previous) =
                placements.insert(panel_width as u32, pending)
            {
                assert_eq!(
                    previous, pending,
                    "changing document aspect must not move navigation controls"
                );
            }
            let image = ctx
                .data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new("navigator_image"))
                })
                .unwrap();
            assert!(pending.0.contains_rect(image));
            assert!(
                (image.width() / image.height() - width as f32 / height as f32)
                    .abs()
                    < 0.001
            );
            app.render_cache.texture = Some(ctx.load_texture(
                "navigator_ready",
                composite(&before, None),
                egui::TextureOptions::LINEAR,
            ));
            let ready = draw(&mut app);
            assert_eq!(pending, ready, "{width}x{height}, panel={panel_width}");
            assert_eq!(app.documents.active_session.document, before);
        }
    }
}

#[test]
fn mask_display_rejects_late_colors_and_replaces_same_revision_texture() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let d = &mut app.documents.active_session.document;
    *d = document(32, 24, [22, 78, 127]);
    d.create_layer_mask(1, 0);
    let doc = d.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx).textures_delta.clear();
    let rev = app.render_cache.rendered;
    let id = app.render_cache.texture.as_ref().unwrap().id();
    let owner = app.documents.active_session.key;
    app.execute_command(crate::shortcuts::Command::ShowMaskArea, &ctx);
    let job = |overlay| {
        let (tx, receiver) = mpsc::channel();
        tx.send(CompositeResult {
            owner,
            revision: doc.revision,
            overlay,
            image: composite(&doc, overlay),
        })
        .unwrap();
        CompositeJob {
            receiver,
            snapshot: Arc::new(doc.clone()),
            reserved_bytes: 0,
        }
    };
    let stale = app.mask_display_overlay();
    app.render_cache.composite_job = Some(job(stale));
    app.options.mask_opacity = 100;
    app.options.mask_color = [21, 153, 217];
    app.poll_composite(&ctx);
    assert!(app.render_cache.rendered_overlay.is_none());
    let current = app.mask_display_overlay();
    app.render_cache.composite_job = Some(job(current));
    app.poll_composite(&ctx);
    assert_eq!(app.render_cache.rendered_overlay, current);
    assert_eq!(app.render_cache.rendered, rev);
    let mut out = frame(&mut app, &ctx);
    assert_color(&out, id, [21, 153, 217]);
    out.textures_delta.clear();
    app.options.mask_opacity = 0;
    let mut out = frame(&mut app, &ctx);
    assert!(app.render_cache.rendered_overlay.is_none());
    assert_color(&out, id, [255, 255, 255]);
    out.textures_delta.clear();
    assert_eq!(app.documents.active_session.document, doc);
}
