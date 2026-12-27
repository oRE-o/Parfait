use super::*;
use crate::{
    file_dialog::tests::{calls, mock},
    workspace::Palette,
};
use egui::{Event, Id, PointerButton, RawInput, ViewportId};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    child: bool,
) -> Rect {
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(180., 240.));
    let id =
        if child { Palette::SubView.viewport_id() } else { ViewportId::ROOT };
    let mut input = RawInput {
        viewport_id: id,
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    if child {
        input.viewports.insert(
            id,
            egui::ViewportInfo {
                parent: Some(ViewportId::ROOT),
                inner_rect: Some(screen),
                ..Default::default()
            },
        );
    }
    let mut out = ctx.run_ui(input, |ui| {
        ui.set_width(180.);
        app.reference_panel(ui, 238.);
        assert!(ui.min_rect().width() <= 180.1, "{:?}", ui.min_rect());
    });
    out.textures_delta.clear();
    ctx.data(|d| d.get_temp(Id::new("reference_rect"))).unwrap()
}
fn click(app: &mut Parfait, ctx: &egui::Context, pos: Pos2, child: bool) {
    frame(app, ctx, vec![Event::PointerMoved(pos)], child);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            }],
            child,
        );
    }
}
fn button(ctx: &egui::Context, name: &str) -> Pos2 {
    ctx.data(|d| d.get_temp::<Rect>(Id::new(("flat_icon", name))))
        .unwrap()
        .center()
}
fn drain(app: &mut Parfait) {
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.image_import.job.is_some() {
        assert!(std::time::Instant::now() < limit);
        app.poll_image_import();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn detached_and_docked_pick_without_creating_artwork_or_recent_files() {
    for child in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("colors.png");
        image::save_buffer(
            &path,
            &[23, 95, 170, 90, 255, 0, 0, 0],
            2,
            1,
            image::ColorType::Rgba8,
        )
        .unwrap();
        let mut app =
            Parfait::open_document_tabs(dir.path().join("state")).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.execute_command(Command::PaletteSubView, &ctx);
        let before = app.documents.active_session.document.clone();
        let state = app.documents.active_session.history.state_id();
        let recent = app.recent_files.clone();
        let tab = app.documents.active_key();
        mock(&ctx, vec![Some(vec![path.clone()])]);
        let rect = frame(&mut app, &ctx, vec![], child);
        click(&mut app, &ctx, rect.center(), child);
        assert!(calls(&ctx).is_empty());
        app.process_reference_open(&ctx);
        assert_eq!(calls(&ctx).len(), 1);
        assert!(app.queue_reference(path).is_err());
        drain(&mut app);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.image_import.reserved_bytes(), 0);
        assert!(app.image_import.reference_bytes() >= 24);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![], false);
        }
        for _ in 0..2 {
            frame(&mut app, &ctx, vec![], child);
        }
        let ink = app.brush.color;
        let left = rect.center() - vec2(45., 0.);
        let right = rect.center() + vec2(45., 0.);
        click(&mut app, &ctx, right, child);
        assert_eq!(app.brush.color, ink);
        click(&mut app, &ctx, button(&ctx, "참조 그림 좌우 반전"), child);
        click(&mut app, &ctx, left, child);
        assert_eq!(app.brush.color, ink);
        click(&mut app, &ctx, right, child);
        assert_eq!(app.brush.color, [23, 95, 170]);
        click(&mut app, &ctx, button(&ctx, "참조 그림 확대"), child);
        assert!(app.image_import.reference.as_ref().unwrap().zoom > 1.);
        click(&mut app, &ctx, button(&ctx, "참조 그림 맞추기"), child);
        assert_eq!(app.image_import.reference.as_ref().unwrap().zoom, 1.);
        click(&mut app, &ctx, button(&ctx, "참조 그림 닫기"), child);
        assert_eq!(app.image_import.reference_bytes(), 0);
        assert_eq!(app.documents.active_session.document, before);
        assert_eq!(app.documents.active_session.history.state_id(), state);
        assert_eq!(app.documents.active_key(), tab);
        assert_eq!(app.documents.tab_order.len(), 1);
        assert_eq!(app.recent_files, recent);
    }
}

#[test]
fn zoom_and_drag_keep_pixel_mapping_and_failed_replacement_preserves_reference()
{
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("strip.png");
    let mut pixels = vec![0; 4096 * 4];
    pixels[1024 * 4..1024 * 4 + 4].copy_from_slice(&[1, 2, 3, 255]);
    image::save_buffer(&path, &pixels, 4096, 1, image::ColorType::Rgba8)
        .unwrap();
    let mut app =
        Parfait::open_document_tabs(dir.path().join("state")).unwrap();
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 1;
    assert!(app.queue_reference(path.clone()).is_err());
    assert!(app.image_import.job.is_none());
    app.documents.retained_limit = limit;
    app.queue_reference(path.clone()).unwrap();
    drain(&mut app);
    let r = app.image_import.reference.as_mut().unwrap();
    assert_eq!(r.image.reference_preview.as_ref().unwrap().size, [2048, 1]);
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1024., 512.));
    let focus = egui::pos2(256., 256.);
    r.zoom_at(rect, focus, 4.);
    assert_eq!(r.sample(r.bounds(rect), focus), Some([1, 2, 3]));
    assert_eq!(r.sample(r.bounds(rect), Pos2::ZERO), None);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let area = frame(&mut app, &ctx, vec![], false);
    let pos = area.center();
    let center = app.image_import.reference.as_ref().unwrap().center;
    frame(
        &mut app,
        &ctx,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed: true,
                button: PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        false,
    );
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(pos + vec2(30., 0.))],
        false,
    );
    assert!(app.image_import.reference.as_ref().unwrap().center.x < center.x);
    app.queue_reference(path).unwrap();
    app.image_import.job.as_mut().unwrap().cancelled = true;
    drain(&mut app);
    assert_eq!(app.image_import.reference.as_ref().unwrap().zoom, 4.);
    app.queue_reference(dir.path().join("missing.png")).unwrap();
    drain(&mut app);
    assert!(app.error.is_some());
    assert_eq!(
        app.image_import.reference.as_ref().unwrap().image.pixels,
        pixels
    );
}
