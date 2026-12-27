use super::*;
use egui::{Event, RawInput};
use parfait_core::{Document, MaskCoverage};
use std::sync::Arc;

#[test]
fn inverted_view_maps_to_original_coordinates_and_active_source() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let session = &mut app.documents.active_session;
    session.document = Document::new(32, 24);
    let i = 4 * (2 * 32 + 9);
    Arc::make_mut(&mut session.document.layers[1].pixels)[i..i + 4]
        .copy_from_slice(&[9, 77, 192, 81]);
    session.document.layers[1].opacity = 0.4;
    let rect = Rect::from_min_size(egui::pos2(50., 35.), vec2(640., 400.));
    let size = vec2(32., 24.);
    session.view.pan = vec2(20., -37.);
    session.view.zoom = 2.7;
    for angle in [0., 0.624, std::f32::consts::FRAC_PI_2, -std::f32::consts::PI]
    {
        for (h, v) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            session.view.angle = angle;
            session.view.flip_horizontal = h;
            session.view.flip_vertical = v;
            let sample = |p| {
                Readout::sample(
                    session,
                    rect,
                    Some(session.view.screen(p, rect, size)),
                    None,
                )
            };
            let info = sample(vec2(9.5, 2.5));
            assert_eq!(info.cursor, Some([9, 2]));
            assert_eq!(info.source, Some([9, 77, 192, 81]));
            assert_eq!(info.flips, [h, v]);
            assert_eq!(sample(vec2(-0.5, 3.)).cursor, None);
            assert_eq!(sample(vec2(31.8, 24.2)).cursor, None);
        }
    }
}

#[test]
fn canvas_publishes_cached_bounds_and_drops_stale_pointer_on_leave_and_tab_change()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(crate::shortcuts::Command::PaletteWorkInfo, &ctx);
    app.display.selection_launcher.visible = false;
    let mut doc = Document::new(32, 24);
    let mut mask = vec![0; 32 * 24];
    mask[37] = 255;
    mask[5 * 32 + 20] = 1;
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(mask))));
    app.documents.active_session.document = doc;
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(720., 540.));
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.canvas(ui),
        );
        out.textures_delta.clear();
        app.work_info.unwrap()
    };
    for _ in 0..2 {
        frame(&mut app, vec![]);
    }
    let info = frame(&mut app, vec![Event::PointerMoved(screen.center())]);
    assert_eq!(info.selection, Some(PixelRect { x0: 5, y0: 1, x1: 21, y1: 6 }));
    assert!(info.cursor.is_some());
    assert_eq!(frame(&mut app, vec![Event::PointerGone]).cursor, None);
    app.documents
        .active_session
        .document
        .set_selection(Some(MaskCoverage::Uniform(255)));
    let full = frame(&mut app, vec![]);
    assert_eq!(
        full.selection,
        Some(PixelRect { x0: 0, y0: 0, x1: 32, y1: 24 })
    );
    for width in [180., 220., 420.] {
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    vec2(width, 380.),
                )),
                ..Default::default()
            },
            |ui| {
                ui.set_width(width);
                app.work_info_panel(ui);
                assert!(ui.min_rect().width() <= width + 0.1);
            },
        );
        out.textures_delta.clear();
    }
    app.new_document_tab(Document::new(12, 9)).unwrap();
    let fresh = frame(&mut app, vec![]);
    assert_ne!(fresh.owner, full.owner);
    assert_eq!(fresh.dimensions, [12, 9]);
    assert_eq!(fresh.selection, None);
    app.execute_command(crate::shortcuts::Command::PaletteWorkInfo, &ctx);
    let mut out = ctx.run_ui(
        RawInput { screen_rect: Some(screen), ..Default::default() },
        |ui| app.canvas(ui),
    );
    out.textures_delta.clear();
    assert!(app.work_info.is_none());
}
