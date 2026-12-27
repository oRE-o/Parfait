use super::*;
use crate::workspace::Palette;
use egui::Rect;
use egui::{Context, Event, Id, ViewportId};
use parfait_core::Document;
use std::sync::Arc;

fn frame(
    app: &mut Parfait,
    ctx: &Context,
    width: f32,
    child: bool,
    events: Vec<Event>,
) {
    let viewport =
        if child { Palette::Alignment.viewport_id() } else { ViewportId::ROOT };
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 450.));
    let mut input = egui::RawInput {
        viewport_id: viewport,
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    if child {
        input.viewports.insert(
            viewport,
            egui::ViewportInfo {
                parent: Some(ViewportId::ROOT),
                inner_rect: Some(screen),
                ..Default::default()
            },
        );
    }
    let mut out = ctx.run_ui(input, |ui| {
        ui.set_width(width);
        app.alignment_panel(ui);
        assert!(
            ui.min_rect().width() <= width + 0.1,
            "{width} {:?}",
            ui.min_rect()
        );
    });
    out.textures_delta.clear();
}

fn button(ctx: &Context, cmd: Command) -> (Rect, bool) {
    ctx.data(|d| d.get_temp(Id::new(("align_button", cmd)))).unwrap()
}

fn click(app: &mut Parfait, ctx: &Context, child: bool, cmd: Command) {
    for _ in 0..3 {
        frame(app, ctx, 180., child, vec![]);
    }
    let rect = button(ctx, cmd).0;
    let pos = rect.center();
    assert!(pos.x < 180. && pos.y < 435.);
    frame(app, ctx, 180., child, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            180.,
            child,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
}

fn sample() -> Document {
    let mut doc = Document::new(12, 10);
    doc.add_layer();
    doc.add_layer();
    for (i, x) in [0, 7, 10].into_iter().enumerate() {
        let offset = (i * 12 + x) * 4;
        Arc::make_mut(&mut doc.layers[i + 1].pixels)[offset..offset + 4]
            .copy_from_slice(&[100, 150, 200, 255]);
    }
    doc
}

#[test]
fn palette_moves_layers_on_originating_document_and_undo_restores_pixels() {
    for child in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = Context::default();
        crate::theme::apply(&ctx);
        app.documents.active_session.document = sample();
        let x = |app: &Parfait, i| {
            app.documents
                .active_session
                .document
                .layer_pixel_bounds(i)
                .unwrap()
                .x0
        };
        app.set_layer_selection(0b1110, 3);
        click(&mut app, &ctx, child, EditSpaceX);
        assert!(button(&ctx, EditSpaceX).1);
        assert_eq!(x(&app, 2), 7);
        assert!(
            app.documents.active_session.editing.align.cache.borrow().is_none()
        );
        app.process_palette_shortcuts(&ctx);
        assert_eq!(x(&app, 2), 5);
        app.undo();
        assert_eq!(x(&app, 2), 7);
        app.set_layer_selection(0b1000, 3);
        click(&mut app, &ctx, child, EditRefCanvas);
        app.process_palette_shortcuts(&ctx);
        assert!(app.command_selected(EditRefCanvas));
        assert!(!button(&ctx, EditSpaceX).1);
        click(&mut app, &ctx, child, EditAlignRight);
        app.process_palette_shortcuts(&ctx);
        assert_eq!(x(&app, 3), 11);
        app.undo();
        assert_eq!(x(&app, 3), 10);
        click(&mut app, &ctx, child, EditAlignRight);
        app.new_document_tab(sample()).unwrap();
        app.process_palette_shortcuts(&ctx);
        assert_eq!(x(&app, 3), 10);
    }
}

#[test]
fn palette_requires_valid_selection_and_unlocked_layers_without_idle_pixel_scans()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.documents.active_session.document = sample();
    for cmd in [
        EditTextInkBounds,
        EditVectorCenters,
        EditRefSelection,
        EditRefBounds,
        EditRefAuto,
    ] {
        click(&mut app, &ctx, false, cmd);
        app.process_palette_shortcuts(&ctx);
        assert!(app.command_selected(cmd));
        frame(&mut app, &ctx, 190., false, vec![]);
        assert_eq!(
            button(&ctx, EditAlignRight).1,
            !matches!(cmd, EditRefSelection | EditRefBounds)
        );
    }
    app.set_layer_selection(0b1110, 3);
    app.documents.active_session.document.layers[2].locked = true;
    frame(&mut app, &ctx, 240., false, vec![]);
    assert!(!button(&ctx, EditAlignLeft).1);
    assert!(!button(&ctx, EditDistributeTop).1);
    assert!(
        app.documents.active_session.editing.align.cache.borrow().is_none()
    );
}
