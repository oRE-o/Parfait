use super::*;
use crate::{shortcuts::Command, tools::ToolKind, workspace::Palette};
use egui::{Event, Modifiers, PointerButton, Pos2};
use parfait_core::{Brush, Document, Point};

const RED: Ink = [208, 50, 50];
const BLUE: Ink = [36, 104, 220];
const GOLD: Ink = [208, 175, 12];

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(32, 32);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}

#[test]
fn committed_paint_uses_captured_ink_and_excludes_cancel_erase_noop_and_masks()
{
    let (_dir, mut app, ctx) = setup();
    let point = Point { x: 10., y: 9., pressure: 1. };
    app.brush = Brush { color: RED, size: 8., ..Default::default() };
    assert!(app.begin_canvas_stroke(point));
    app.cancel_edit();
    assert!(app.tools.recent_colors.inks().is_empty());
    assert!(app.begin_canvas_stroke(point));
    app.brush.color = BLUE;
    assert!(app.finish_stroke());
    assert_eq!(app.tools.recent_colors.inks(), [RED]);
    for (slot, erase) in [(2, false), (0, true)] {
        app.tools.color_slot = slot;
        app.brush.erase = erase;
        assert!(app.begin_canvas_stroke(point));
        app.finish_stroke();
    }
    app.brush.erase = false;
    assert!(app.begin_canvas_stroke(Point { x: -99., ..point }));
    app.finish_stroke();
    app.execute_mask_command(Command::LayerMaskHideAll);
    app.select_layer_target(1, true);
    assert!(app.editing_layer_mask());
    assert!(app.begin_canvas_stroke(point));
    app.finish_stroke();
    assert_eq!(app.tools.recent_colors.inks(), [RED]);
    app.select_layer_target(1, false);
    app.execute_command(Command::EditFill, &ctx);
    assert_eq!(app.tools.recent_colors.inks(), [BLUE, RED]);
    app.undo();
    app.redo();
    assert_eq!(app.tools.recent_colors.inks(), [BLUE, RED]);
}

#[test]
fn shape_and_gradient_promote_recent_inks_and_preserve_swatches_on_erase() {
    let (_dir, mut app, ctx) = setup();
    let draw = |app: &mut Parfait, kind: ToolKind| {
        app.navigation_tool = kind as u8;
        assert!(app.tool_pointer_down(vec2(1., 2.), Modifiers::NONE));
        app.tool_pointer_up(vec2(29., 28.), false, &ctx);
    };
    app.brush.color = RED;
    draw(&mut app, ToolKind::Line);
    assert_eq!(app.tools.recent_colors.inks(), [RED]);
    app.tools.shape_fill = true;
    app.brush.color = BLUE;
    draw(&mut app, ToolKind::Rectangle);
    assert_eq!(app.tools.recent_colors.inks(), [BLUE, RED]);
    app.brush.color = RED;
    app.tools.secondary = GOLD;
    draw(&mut app, ToolKind::LinearGradient);
    assert_eq!(app.tools.recent_colors.inks(), [RED, GOLD, BLUE]);
    app.tools.color_slot = 2;
    app.brush.color = BLUE;
    draw(&mut app, ToolKind::Ellipse);
    assert_eq!(app.tools.recent_colors.inks(), [RED, GOLD, BLUE]);
}

#[test]
fn bound_deduplicate_reload_and_protect_unknown_or_malformed_data() {
    let (dir, mut app, _) = setup();
    let path = dir.path().join("preferences.sqlite");
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    old["version"] = 45.into();
    old["tools"].as_object_mut().unwrap().remove("recent_colors");
    parfait_storage::save_preferences(&path, &old.to_string()).unwrap();
    app.restore_preferences();
    assert!(
        app.tools.recent_colors.inks().is_empty()
            && !app.preferences_read_failed
    );
    for i in 0..40 {
        app.tools.recent_colors.record([i, 1, 1]);
    }
    app.tools.recent_colors.record([20, 1, 1]);
    assert_eq!(app.tools.recent_colors.inks().len(), LIMIT);
    assert_eq!(app.tools.recent_colors.inks()[..2], [[20, 1, 1], [39, 1, 1]]);
    assert_eq!(app.tools.recent_colors.inks().last(), Some(&[16, 1, 1]));
    app.persist_preferences(true);
    let saved = app.tools.recent_colors.inks().to_owned();
    drop(app);
    let mut app2 = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app2.tools.recent_colors.inks(), saved);
    let mut next: serde_json::Value =
        serde_json::from_str(&app2.saved_preferences_json()).unwrap();
    for invalid in [vec![RED, RED], (0..25).map(|i| [i, 0, 0]).collect()] {
        next["tools"]["recent_colors"] = serde_json::json!(invalid);
        let bytes = next.to_string();
        parfait_storage::save_preferences(&path, &bytes).unwrap();
        app2.restore_preferences();
        assert!(app2.preferences_read_failed);
        app2.persist_preferences(true);
        assert_eq!(app2.saved_preferences_json(), bytes);
    }
}

#[test]
fn detached_wheel_picks_active_or_other_color_without_changing_artwork_or_layout()
 {
    let (_dir, mut app, ctx) = setup();
    let doc = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    for width in [156., 340.] {
        let ctx = ctx.clone();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 330.));
        let viewport = Palette::Color.viewport_id();
        let frame = |app: &mut Parfait, mut events: Vec<Event>, modifiers| {
            events.insert(0, Event::ModifiersChanged(modifiers));
            let mut input = egui::RawInput {
                viewport_id: viewport,
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            input.viewports.insert(
                viewport,
                egui::ViewportInfo {
                    parent: Some(egui::ViewportId::ROOT),
                    inner_rect: Some(screen),
                    ..Default::default()
                },
            );
            let mut output = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    app.palette(ui, Palette::Color, ui.available_height());
                });
            });
            output.textures_delta.clear();
        };
        let rect = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        let click = |app: &mut Parfait, id, modifiers| {
            let r = rect(id);
            assert!(screen.contains_rect(r), "{width} {r:?}");
            let pos = r.center();
            frame(app, vec![Event::PointerMoved(pos)], modifiers);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers,
                    }],
                    modifiers,
                );
            }
            frame(app, vec![], Modifiers::NONE);
        };
        let tile_id =
            |grid: bool, i: usize| egui::Id::new(("recent_ink", grid, i));
        let show = egui::Id::new("recent_more");
        let clear = egui::Id::new("recent_clear");
        app.tools.color_slot = 1;
        app.tools.primary = GOLD;
        app.brush.color = [30; 3];
        frame(&mut app, vec![], Modifiers::NONE);
        let empty_pos = rect(show);
        for i in 0..22 {
            app.tools.recent_colors.record([i, 0, 0]);
        }
        app.tools.recent_colors.record(RED);
        app.tools.recent_colors.record(BLUE);
        frame(&mut app, vec![], Modifiers::NONE);
        assert_eq!(rect(show), empty_pos);
        let first = rect(tile_id(false, 0));
        assert!(!first.intersects(rect(egui::Id::new("color_readout"))));
        assert!(!first.intersects(rect(egui::Id::new((
            "color_swatch",
            1u8,
            0usize
        )))));
        click(&mut app, tile_id(false, 0), Modifiers::NONE);
        assert_eq!(
            (app.tools.primary, app.tools.secondary, app.brush.color),
            (GOLD, BLUE, BLUE)
        );
        click(&mut app, tile_id(false, 1), Modifiers::ALT);
        assert_eq!(
            (app.tools.primary, app.tools.secondary, app.brush.color),
            (RED, BLUE, BLUE)
        );
        assert_eq!(app.tools.color_slot, 1);
        click(
            &mut app,
            egui::Id::new(("color_swatch", 2u8, 0usize)),
            Modifiers::NONE,
        );
        assert_eq!(app.tools.color_slot, 2);
        click(&mut app, show, Modifiers::NONE);
        click(&mut app, tile_id(true, 9), Modifiers::NONE);
        assert_eq!(app.tools.color_slot, 1);
        assert_eq!(app.brush.color, app.tools.recent_colors.inks()[9]);
        assert_eq!(app.tools.recent_colors.inks()[..2], [BLUE, RED]);
        click(&mut app, show, Modifiers::NONE);
        click(&mut app, clear, Modifiers::NONE);
        assert_eq!(app.tools.recent_colors.inks().len(), LIMIT);
        click(&mut app, clear, Modifiers::NONE);
        assert!(app.tools.recent_colors.inks().is_empty());
        assert_eq!(app.documents.active_session.document, doc);
        assert_eq!(app.documents.active_session.history.state_id(), state);
    }
}
