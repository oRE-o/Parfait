use super::*;
use crate::{shortcuts::Command, tools::ToolKind};
use parfait_core::{
    Document, GeometricSelection, MaskCoverage, SelectionAntialias,
    SelectionMode,
};
use std::{
    cell::Cell,
    sync::Arc,
    time::{Duration, Instant},
};

fn setup() -> (tempfile::TempDir, Parfait, egui::Context, Cell<f64>) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(32, 24);
    app.documents.active_session.view =
        View { zoom: 5., initialized: true, ..Default::default() };
    let id = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(id);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx, Cell::new(1.))
}
fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    time: &Cell<f64>,
    events: Vec<Event>,
) {
    time.set(time.get() + 0.07);
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600., 500.),
            )),
            time: Some(time.get()),
            events,
            ..Default::default()
        },
        |ui| {
            app.poll_region_tools(ui.ctx());
            app.shortcuts(ui.ctx());
            app.canvas(ui);
        },
    );
    output.textures_delta.clear();
}
fn screen(app: &Parfait, ctx: &egui::Context, p: [f32; 2]) -> Pos2 {
    let rect =
        ctx.data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect"))).unwrap();
    app.documents.active_session.view.screen(
        Vec2::from(p),
        rect,
        egui::vec2(32., 24.),
    )
}
fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    time: &Cell<f64>,
    p: [f32; 2],
    modifiers: egui::Modifiers,
) {
    let pos = screen(app, ctx, p);
    frame(
        app,
        ctx,
        time,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            },
        ],
    );
    frame(
        app,
        ctx,
        time,
        vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers,
        }],
    );
}
fn key(app: &mut Parfait, ctx: &egui::Context, time: &Cell<f64>, key: Key) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            time,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
    }
}
fn drain(app: &mut Parfait, ctx: &egui::Context, time: &Cell<f64>) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.region_tools_busy() {
        frame(app, ctx, time, vec![]);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn polyline_canvas_clicks_finish_by_start_double_click_and_enter_in_all_selection_modes()
 {
    for finish in 0..3 {
        for (mode, modifiers) in [
            (SelectionMode::Replace, egui::Modifiers::NONE),
            (SelectionMode::Add, egui::Modifiers::SHIFT),
            (SelectionMode::Subtract, egui::Modifiers::ALT),
            (
                SelectionMode::Intersect,
                egui::Modifiers {
                    shift: true,
                    alt: true,
                    ..Default::default()
                },
            ),
        ] {
            for rotated in [false, true] {
                let (dir, mut app, ctx, time) = setup();
                app.documents.active_session.view.angle =
                    if rotated { 0.7 } else { 0. };
                app.documents.active_session.view.flip_horizontal = rotated;
                app.documents.active_session.view.flip_vertical = rotated;
                app.tools.selection_antialias = if rotated {
                    SelectionAntialias::Strong
                } else {
                    SelectionAntialias::None
                };
                app.documents.active_session.document.set_selection(Some(
                    MaskCoverage::Dense(Arc::new(
                        (0..768).map(|i| [0, 128, 255][i % 3]).collect(),
                    )),
                ));
                let before = app.documents.active_session.document.clone();
                frame(&mut app, &ctx, &time, vec![]);
                for (i, p) in [[-2., 3.], [21., 2.], [28., 19.], [4., 22.]]
                    .into_iter()
                    .enumerate()
                {
                    click(
                        &mut app,
                        &ctx,
                        &time,
                        p,
                        if i == 0 { modifiers } else { egui::Modifiers::NONE },
                    );
                    assert!(
                        app.has_polyline_selection(),
                        "finish={finish} mode={mode:?} rotated={rotated} i={i}"
                    );
                    assert_eq!(
                        app.tools.drag.as_ref().unwrap().points.len(),
                        i + 1
                    );
                    assert_eq!(app.tools.drag.as_ref().unwrap().mode, mode);
                    assert!(
                        app.documents
                            .active_session
                            .document
                            .same_edit_state(&before)
                    );
                    assert!(!app.documents.active_session.history.can_undo());
                }
                let points = app.tools.drag.as_ref().unwrap().points.clone();
                let coverage = parfait_core::geometric_selection_with_antialias_cancellable(
                    [32,24], GeometricSelection::Polygon(&points), app.tools.selection_antialias, || false).unwrap();
                let mut expected = before.clone();
                assert!(expected.combine_selection(coverage, mode));
                match finish {
                    0 => click(
                        &mut app,
                        &ctx,
                        &time,
                        [-2., 3.],
                        Default::default(),
                    ),
                    1 => click(
                        &mut app,
                        &ctx,
                        &time,
                        [4., 22.],
                        Default::default(),
                    ),
                    _ => key(&mut app, &ctx, &time, Key::Enter),
                }
                assert!(
                    !app.has_polyline_selection(),
                    "finish={finish} {mode:?}"
                );
                drain(&mut app, &ctx, &time);
                let doc = &app.documents.active_session.document;
                assert_eq!(doc.selection, expected.selection);
                assert!(Arc::ptr_eq(
                    &doc.layers[1].pixels,
                    &before.layers[1].pixels
                ));
                assert_eq!(
                    app.documents
                        .active_session
                        .history
                        .rows()
                        .last()
                        .unwrap()
                        .label,
                    "선택 범위"
                );
                app.undo();
                assert!(
                    app.documents
                        .active_session
                        .document
                        .same_edit_state(&before)
                );
                app.redo();
                assert_eq!(
                    app.documents.active_session.document.selection,
                    expected.selection
                );
                let mut store = parfait_storage::Store::open(
                    &dir.path().join("polyline.parfait"),
                )
                .unwrap();
                store.save(&app.documents.active_session.document).unwrap();
                assert_eq!(
                    store.load().unwrap().unwrap().document.selection,
                    expected.selection
                );
            }
        }
    }
}

#[test]
fn polyline_corner_keys_cancel_and_interrupted_drafts_preserve_artwork_and_redo()
 {
    let (_dir, mut app, ctx, time) = setup();
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let history = |app: &Parfait| {
        app.documents
            .active_session
            .history
            .rows()
            .map(|r| (r.id, r.future))
            .collect::<Vec<_>>()
    };
    let before_history = history(&app);
    frame(&mut app, &ctx, &time, vec![]);
    click(&mut app, &ctx, &time, [1., 1.], Default::default());
    key(&mut app, &ctx, &time, Key::Enter);
    assert!(app.has_polyline_selection());
    assert!(!app.region_tools_busy());
    click(&mut app, &ctx, &time, [20., 2.], Default::default());
    click(&mut app, &ctx, &time, [23., 19.], Default::default());
    let points_before_pan = app.tools.drag.as_ref().unwrap().points.clone();
    let pos = screen(&app, &ctx, [16., 12.]);
    frame(
        &mut app,
        &ctx,
        &time,
        vec![Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    frame(
        &mut app,
        &ctx,
        &time,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    frame(
        &mut app,
        &ctx,
        &time,
        vec![Event::PointerMoved(pos + egui::vec2(20., 10.))],
    );
    frame(
        &mut app,
        &ctx,
        &time,
        vec![
            Event::PointerButton {
                pos: pos + egui::vec2(20., 10.),
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
            Event::Key {
                key: Key::Space,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Default::default(),
            },
        ],
    );
    assert_eq!(app.tools.drag.as_ref().unwrap().points, points_before_pan);
    assert_ne!(app.documents.active_session.view.pan, Vec2::ZERO);
    key(&mut app, &ctx, &time, Key::Delete);
    assert_eq!(app.tools.drag.as_ref().unwrap().points.len(), 2);
    key(&mut app, &ctx, &time, Key::Backspace);
    assert_eq!(app.tools.drag.as_ref().unwrap().points.len(), 1);
    assert!(app.command_disabled_reason(Command::Undo).is_none());
    app.execute_command(Command::Undo, &ctx);
    assert!(!app.has_polyline_selection());
    assert_eq!(history(&app), before_history);
    assert!(app.documents.active_session.history.can_redo());
    for interruption in 0..5 {
        click(&mut app, &ctx, &time, [1., 1.], Default::default());
        click(&mut app, &ctx, &time, [20., 2.], Default::default());
        match interruption {
            0 => key(&mut app, &ctx, &time, Key::Escape),
            1 => {
                frame(&mut app, &ctx, &time, vec![Event::WindowFocused(false)])
            }
            2 => {
                app.choose_tool_category(crate::tools::ToolCategory::Pen);
                frame(&mut app, &ctx, &time, vec![]);
            }
            3 => {
                app.tools.drag.as_mut().unwrap().points = vec![[1., 1.]; 4096];
                click(&mut app, &ctx, &time, [24., 18.], Default::default());
                assert_eq!(app.tools.drag.as_ref().unwrap().points.len(), 4096);
                key(&mut app, &ctx, &time, Key::Escape);
            }
            _ => {
                key(&mut app, &ctx, &time, Key::Backspace);
                key(&mut app, &ctx, &time, Key::Backspace);
            }
        }
        assert!(!app.has_polyline_selection());
        assert!(!app.region_tools_busy());
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert_eq!(history(&app), before_history);
        frame(&mut app, &ctx, &time, vec![Event::WindowFocused(true)]);
        let id = app
            .tools
            .subtools
            .iter()
            .find(|t| t.kind == ToolKind::PolylineSelect)
            .unwrap()
            .id;
        app.choose_subtool(id);
        // Separate clicks after a cancelled draft are not a double click.
        time.set(time.get() + 1.);
    }
    click(&mut app, &ctx, &time, [1., 1.], Default::default());
    app.select_preset(0);
    assert!(app.tools.drag.is_none());
    assert_eq!(history(&app), before_history);
    let id = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(id);
    time.set(time.get() + 1.);
    click(&mut app, &ctx, &time, [1., 1.], Default::default());
    app.execute_command(Command::SelectAll, &ctx);
    assert!(app.documents.active_session.document.selection.is_some());
    app.undo();
    assert!(app.tools.drag.is_none());
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn snap_grid_rotated_polyline_and_marquee_share_visible_intersections_and_allow_bypass()
 {
    let (_dir, mut app, ctx, time) = setup();
    app.documents.active_session.view.angle = 0.71;
    app.documents.active_session.view.flip_horizontal = true;
    app.display.grid.spacing = 8;
    app.display.grid.divisions = 2;
    app.execute_command(Command::SnapGrid, &ctx);
    frame(&mut app, &ctx, &time, vec![]);
    click(&mut app, &ctx, &time, [4.3, 3.6], egui::Modifiers::SHIFT);
    click(&mut app, &ctx, &time, [19.7, 4.3], egui::Modifiers::NONE);
    click(&mut app, &ctx, &time, [21., 16.], egui::Modifiers::CTRL);
    let drag = app.tools.drag.as_ref().unwrap();
    assert_eq!(drag.mode, SelectionMode::Add);
    assert_eq!(drag.points[..2], [[4., 4.], [20., 4.]]);
    assert!(
        (Vec2::from(drag.points[2]) - egui::vec2(21., 16.)).length() < 0.001
    );
    key(&mut app, &ctx, &time, Key::Escape);
    app.execute_command(Command::ToolRectangleSelect, &ctx);
    frame(&mut app, &ctx, &time, vec![]);
    let mut expected = app.documents.active_session.document.clone();
    let start = screen(&app, &ctx, [3.1, 4.7]);
    let end = screen(&app, &ctx, [23.1, 15.1]);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(
        &mut app,
        &ctx,
        &time,
        vec![Event::PointerMoved(start), button(start, true)],
    );
    frame(&mut app, &ctx, &time, vec![Event::PointerMoved(end)]);
    let drag = app.tools.drag.as_ref().unwrap();
    assert_eq!(drag.start, egui::vec2(4., 4.));
    assert_eq!(drag.end, egui::vec2(24., 16.));
    let release = screen(&app, &ctx, [19.2, 19.3]);
    frame(&mut app, &ctx, &time, vec![button(release, false)]);
    drain(&mut app, &ctx, &time);
    let coverage =
        parfait_core::geometric_selection_with_antialias_cancellable(
            [32, 24],
            GeometricSelection::Rectangle { start: [4., 4.], end: [20., 20.] },
            app.tools.selection_antialias,
            || false,
        )
        .unwrap();
    assert!(expected.combine_selection(coverage, SelectionMode::Replace));
    assert_eq!(
        app.documents.active_session.document.selection,
        expected.selection
    );
}

#[test]
fn canvas_guides_work_without_grid_on_rotated_shapes_and_selection() {
    let (_dir, mut app, ctx, time) = setup();
    app.documents.active_session.view.angle = 0.8;
    app.documents.active_session.view.flip_vertical = true;
    app.execute_command(Command::SnapCanvasCenter, &ctx);
    app.execute_command(Command::SnapCanvasEdges, &ctx);
    assert!(!app.display.grid.visible);
    frame(&mut app, &ctx, &time, vec![]);
    click(&mut app, &ctx, &time, [15.3, 1.], egui::Modifiers::NONE);
    click(&mut app, &ctx, &time, [31.7, 11.9], egui::Modifiers::NONE);
    assert_eq!(
        app.tools.drag.as_ref().unwrap().points,
        [[16., 0.], [32., 12.]]
    );
    key(&mut app, &ctx, &time, Key::Escape);
    app.execute_command(Command::ShowSnapGuides, &ctx);
    assert!(!app.command_selected(Command::ShowSnapGuides));
    app.execute_command(Command::ToolLine, &ctx);
    frame(&mut app, &ctx, &time, vec![]);
    let pos = screen(&app, &ctx, [1., 1.]);
    let end = screen(&app, &ctx, [16.8, 12.4]);
    frame(
        &mut app,
        &ctx,
        &time,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    frame(&mut app, &ctx, &time, vec![Event::PointerMoved(end)]);
    let drag = app.tools.drag.as_ref().unwrap();
    assert_eq!(drag.start, Vec2::ZERO);
    assert_eq!(drag.end, egui::vec2(16., 12.));
}
