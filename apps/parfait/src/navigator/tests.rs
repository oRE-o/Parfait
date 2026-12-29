use super::*;
use parfait_core::Document;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    frame_size(app, ctx, egui::vec2(1440., 920.), events)
}
fn frame_size(
    app: &mut Parfait,
    ctx: &egui::Context,
    size: egui::Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                size,
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    )
}
fn rect(ctx: &egui::Context, name: &str) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(name))).unwrap()
}
fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: Default::default(),
    }
}

fn view_button_rect(
    ctx: &egui::Context,
    navigator: bool,
    command: Command,
) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(("view_button", navigator, command))))
        .unwrap()
}

fn footer_click(app: &mut Parfait, ctx: &egui::Context, command: Command) {
    let position = view_button_rect(ctx, true, command).center();
    frame(app, ctx, vec![egui::Event::PointerMoved(position)])
        .textures_delta
        .clear();
    frame(app, ctx, vec![button(position, true)]).textures_delta.clear();
    frame(app, ctx, vec![button(position, false)]).textures_delta.clear();
}

#[test]
fn navigator_automatic_fit_resizes_per_document_and_escape_restores_mode_without_edits()
 {
    use crate::shortcuts::Command;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(128, 96);
    app.edit_named("temporary", |d| d.layers[1].name = "changed".into());
    app.undo();
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let owner = app.documents.active_id().unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
    }
    footer_click(&mut app, &ctx, Command::FitToNavigator);
    assert!(app.documents.active_session.view.auto_fit);
    let zoom = app.documents.active_session.view.zoom;
    frame_size(&mut app, &ctx, egui::vec2(1200., 800.), vec![])
        .textures_delta
        .clear();
    assert!(app.documents.active_session.view.zoom < zoom);
    frame(&mut app, &ctx, vec![]).textures_delta.clear();
    let pan = app.documents.active_session.view.pan;
    let position = rect(&ctx, "navigator_image").center();
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(position)])
        .textures_delta
        .clear();
    frame(&mut app, &ctx, vec![button(position, true)]).textures_delta.clear();
    assert!(!app.documents.active_session.view.auto_fit);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    )
    .textures_delta
    .clear();
    assert!(app.documents.active_session.view.auto_fit);
    assert_eq!(app.documents.active_session.view.pan, pan);
    frame(&mut app, &ctx, vec![button(position, false)]).textures_delta.clear();
    app.new_document_tab(Document::new(12, 12)).unwrap();
    assert!(!app.documents.active_session.view.auto_fit);
    assert!(app.activate_document(owner, true));
    assert!(app.documents.active_session.view.auto_fit);
    let tool = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(tool);
    app.tool_pointer_down(egui::vec2(20., 20.), Default::default());
    let draft = app.tools.drag.clone();
    app.execute_command(Command::FitToNavigator, &ctx);
    app.execute_command(Command::FitToNavigator, &ctx);
    assert!(app.documents.active_session.view.auto_fit);
    assert!(app.tools.drag == draft);
    frame(&mut app, &ctx, vec![]).textures_delta.clear();
    footer_click(&mut app, &ctx, Command::ActualSize);
    assert!(!app.documents.active_session.view.auto_fit);
    assert_eq!(app.documents.active_session.view.zoom, 1.);
    assert!(app.tools.drag == draft);
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert_eq!(app.documents.active_session.history.state_id(), state);
    app.cancel_polyline_selection();
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].name, "changed");
}

#[test]
fn navigator_display_menu_survives_hidden_controls_and_preserves_drawing_redo_and_preferences()
 {
    fn click(app: &mut Parfait, ctx: &egui::Context, position: egui::Pos2) {
        for events in [
            vec![egui::Event::PointerMoved(position)],
            vec![button(position, true)],
            vec![button(position, false)],
        ] {
            frame(app, ctx, events).textures_delta.clear();
        }
        // A new popup measures its contents before settling against the right
        // viewport edge. Read targets after that layout frame.
        frame(app, ctx, vec![]).textures_delta.clear();
    }
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.edit_named("temporary", |d| d.layers[1].name = "changed".into());
    app.undo();
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
    }
    let canvas = rect(&ctx, "canvas_rect");
    let preview = rect(&ctx, "navigator_preview");
    let pan = app.documents.active_session.view.pan;
    let menu = rect(&ctx, "navigator_menu_button");
    click(&mut app, &ctx, menu.center());
    for label in ["캔버스 표시 테두리", "하단 조작 바 표시"] {
        let option = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "navigator_option",
                    label,
                )))
            })
            .unwrap();
        click(&mut app, &ctx, option.center());
    }
    assert!(
        !app.display.navigator_frame && !app.display.navigator_controls,
        "frame={}, controls={}",
        app.display.navigator_frame,
        app.display.navigator_controls
    );
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    )
    .textures_delta
    .clear();
    frame(&mut app, &ctx, vec![]).textures_delta.clear();
    assert_eq!(rect(&ctx, "canvas_rect"), canvas);
    assert!(
        (rect(&ctx, "navigator_preview").height() - preview.height() - 48.)
            .abs()
            < 0.1
    );
    assert!(
        rect(&ctx, "navigator_preview")
            .contains_rect(rect(&ctx, "navigator_menu_button"))
    );
    app.persist_preferences(true);
    let mut old = serde_json::to_value(app.display).unwrap();
    old.as_object_mut().unwrap().remove("navigator_frame");
    old.as_object_mut().unwrap().remove("navigator_controls");
    let defaults: crate::display::DisplaySettings =
        serde_json::from_value(old).unwrap();
    assert!(defaults.navigator_frame && defaults.navigator_controls);
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert_eq!(app.documents.active_session.view.pan, pan);
    app.redo();
    assert_eq!(app.documents.active_session.document.layers[1].name, "changed");
    // The menu remains usable with the footer hidden, so the setting cannot trap users.
    let menu = rect(&ctx, "navigator_menu_button");
    click(&mut app, &ctx, menu.center());
    let option = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "navigator_option",
                "하단 조작 바 표시",
            )))
        })
        .unwrap();
    click(&mut app, &ctx, option.center());
    assert!(app.display.navigator_controls);
    app.display.navigator_controls = false;
    app.persist_preferences(true);
    drop(app);
    let restored = Parfait::open_document_tabs(dir.path().into()).unwrap();
    assert!(
        !restored.display.navigator_frame
            && !restored.display.navigator_controls
    );
}

#[test]
fn navigator_footer_commands_and_slider_preserve_center_draft_artwork_and_redo()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(128, 96);
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(12.));
    app.edit_named("temporary", |d| d.layers[1].name = "changed".into());
    app.undo();
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
    }
    let canvas = rect(&ctx, "canvas_rect");
    let size = egui::vec2(128., 96.);
    let center = egui::vec2(80., 60.);
    app.documents.active_session.view.center_on(center, size);
    // Manual 1200% falls between the default 800% and 1600% steps.
    for (command, zoom) in [
        (Command::ZoomOut, 8.),
        (Command::ZoomIn, 16.),
        (Command::ActualSize, 1.),
    ] {
        footer_click(&mut app, &ctx, command);
        near(
            app.documents.active_session.view.document(
                canvas.center(),
                canvas,
                size,
            ),
            center,
        );
        assert!((app.documents.active_session.view.zoom - zoom).abs() < 0.0001);
    }
    footer_click(&mut app, &ctx, Command::FlipHorizontal);
    assert!(app.documents.active_session.view.flip_horizontal);
    footer_click(&mut app, &ctx, Command::FlipVertical);
    assert!(app.documents.active_session.view.flip_vertical);
    footer_click(&mut app, &ctx, Command::RotateLeft);
    assert!(
        (app.documents.active_session.view.angle.to_degrees().rem_euclid(360.)
            - (360. - app.display.rotation_step))
            .abs()
            < 0.001
    );
    footer_click(&mut app, &ctx, Command::RotateRight);
    assert!(app.documents.active_session.view.angle.sin().abs() < 0.0001);
    assert!(app.documents.active_session.view.angle.cos() > 0.99999);
    footer_click(&mut app, &ctx, Command::ResetRotation);
    assert_eq!(app.documents.active_session.view.angle, 0.);
    footer_click(&mut app, &ctx, Command::FitCanvas);
    near(app.documents.active_session.view.pan, egui::Vec2::ZERO);
    for degrees in [355_f32, 397., -355., -397., 540.] {
        let angle = degrees.to_radians();
        app.documents.active_session.view.angle = angle;
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
        assert_eq!(
            app.documents.active_session.view.angle, angle,
            "displaying controls must not clamp accumulated canvas turns"
        );
    }
    app.documents.active_session.view.angle = 0.;
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(8.));
    frame(&mut app, &ctx, vec![]).textures_delta.clear();
    app.documents.active_session.view.center_on(center, size);
    let tool = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(tool);
    app.tool_pointer_down(egui::vec2(20., 20.), Default::default());
    let rotation = rect(&ctx, "navigator_rotation_slider");
    let draft = app.tools.drag.clone();
    let point = rotation.right_center() - egui::vec2(0.5, 0.);
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(point)])
        .textures_delta
        .clear();
    frame(&mut app, &ctx, vec![button(point, true)]).textures_delta.clear();
    assert_eq!(app.documents.active_session.view.angle_degrees(), 180.);
    let check_center = |app: &Parfait| {
        let view = &app.documents.active_session.view;
        near(view.document(canvas.center(), canvas, size), center);
        assert!(view.flip_horizontal && view.flip_vertical);
        assert!(app.tools.drag == draft);
    };
    check_center(&app);
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(rotation.center())])
        .textures_delta
        .clear();
    assert_eq!(app.documents.active_session.view.angle_degrees(), 0.);
    frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(canvas.center()),
            button(canvas.center(), false),
        ],
    )
    .textures_delta
    .clear();
    check_center(&app);
    footer_click(&mut app, &ctx, Command::RotateRight);
    check_center(&app);
    footer_click(&mut app, &ctx, Command::ResetRotation);
    assert_eq!(app.documents.active_session.view.angle, 0.);
    check_center(&app);

    let slider = rect(&ctx, "navigator_zoom_slider");
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(slider.center())])
        .textures_delta
        .clear();
    let draft = app.tools.drag.clone();
    frame(&mut app, &ctx, vec![button(slider.center(), true)])
        .textures_delta
        .clear();
    assert!((app.documents.active_session.view.zoom - 8.).abs() > 0.01);
    near(
        app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        ),
        center,
    );
    frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(canvas.center()),
            button(canvas.center(), false),
        ],
    )
    .textures_delta
    .clear();
    near(
        app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        ),
        center,
    );
    assert!(app.tools.drag == draft);
    assert!(app.has_polyline_selection());
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(app.documents.active_session.history.can_redo());
}

#[test]
fn navigator_compact_controls_fit_short_narrow_hosts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.view.zoom = crate::canvas::View::MAX_ZOOM;
    app.documents.active_session.view.angle = (-179.9_f32).to_radians();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for (font, skin) in [
        (12., crate::theme::Skin::Graphite),
        (24., crate::theme::Skin::Classic),
    ] {
        app.options.font_size = font;
        app.options.skin = skin;
        app.apply_font_options(&ctx).unwrap();
        for width in [156., 180., 210., 260.] {
            for height in [60., 190., 360.] {
                let mut measured = egui::Rect::NOTHING;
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
                            ui.scope_builder(
                                egui::UiBuilder::new().max_rect(
                                    egui::Rect::from_min_size(
                                        ui.cursor().min,
                                        egui::vec2(width, height),
                                    ),
                                ),
                                |ui| {
                                    ui.set_width(width);
                                    app.navigator_ui(ui, height);
                                    measured = ui.min_rect();
                                },
                            );
                        });
                    },
                );
                out.textures_delta.clear();
                assert!(
                    rect(&ctx, "navigator_preview")
                        .contains_rect(rect(&ctx, "navigator_menu_button"))
                );
                assert!(
                    measured.width() <= width + 0.1,
                    "{width}x{height}: {measured:?}"
                );
                assert!(
                    measured.height() <= height + 0.1,
                    "{width}x{height}: {measured:?}"
                );
                let zoom = rect(&ctx, "navigator_zoom_number");
                assert!(
                    zoom.right()
                        < view_button_rect(&ctx, true, Command::ZoomOut).left()
                );
                let track = rect(&ctx, "navigator_rotation_slider");
                let number = rect(&ctx, "navigator_rotation_number");
                assert!(track.width() >= 10. && track.right() < number.left());
                assert!(
                    track.top() > rect(&ctx, "navigator_zoom_slider").bottom()
                );
                assert!(
                    number.right()
                        < view_button_rect(&ctx, true, Command::RotateLeft)
                            .left()
                );
                for command in [
                    Command::ActualSize,
                    Command::FitCanvas,
                    Command::FlipVertical,
                ] {
                    assert!(
                        measured.contains_rect(view_button_rect(
                            &ctx, true, command
                        ))
                    );
                }
                if width >= 180. {
                    assert!(measured.contains_rect(view_button_rect(
                        &ctx,
                        true,
                        Command::FitToNavigator
                    )));
                }
            }
        }
    }
}
fn near(actual: egui::Vec2, expected: egui::Vec2) {
    assert!((actual - expected).length() < 0.002, "{actual:?} != {expected:?}");
}

#[test]
fn navigator_click_drag_escape_and_release_preserve_artwork_redo_and_texture() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(128, 96);
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(12.));
    app.edit_named("temporary", |d| d.layers[1].name = "changed".into());
    app.undo();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
    }
    let original = app.documents.active_session.document.clone();
    let history = app.documents.active_session.history.state_id();
    let image = rect(&ctx, "navigator_image");
    let canvas = rect(&ctx, "canvas_rect");
    let size = egui::vec2(128., 96.);
    let texture = app.render_cache.texture.as_ref().unwrap().id();
    let point = |doc: egui::Vec2| image.min + doc / size * image.size();
    for (angle, horizontal, vertical) in [
        (0., false, false),
        (37_f32.to_radians(), true, false),
        (1.57, false, true),
    ] {
        app.documents.active_session.view.angle = angle;
        app.documents.active_session.view.flip_horizontal = horizontal;
        app.documents.active_session.view.flip_vertical = vertical;
        app.documents.active_session.view.pan = egui::Vec2::ZERO;
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
        let target = egui::vec2(8., 8.);
        let pos = point(target);
        frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)])
            .textures_delta
            .clear();
        frame(&mut app, &ctx, vec![button(pos, true)]).textures_delta.clear();
        assert!(app.documents.active_session.view.navigator_drag.is_some());
        near(
            app.documents.active_session.view.document(
                canvas.center(),
                canvas,
                size,
            ),
            target,
        );
        frame(&mut app, &ctx, vec![button(pos, false)]).textures_delta.clear();
        // Grab away from the center: pressing the visible frame must not jump.
        let inside = point(target + egui::vec2(3., 2.));
        frame(&mut app, &ctx, vec![egui::Event::PointerMoved(inside)])
            .textures_delta
            .clear();
        frame(&mut app, &ctx, vec![button(inside, true)])
            .textures_delta
            .clear();
        near(
            app.documents.active_session.view.document(
                canvas.center(),
                canvas,
                size,
            ),
            target,
        );
        let moved = point(target + egui::vec2(13., 8.));
        let mut out =
            frame(&mut app, &ctx, vec![egui::Event::PointerMoved(moved)]);
        assert!(!out.textures_delta.set.contains_key(&texture));
        out.textures_delta.clear();
        near(
            app.documents.active_session.view.document(
                canvas.center(),
                canvas,
                size,
            ),
            target + egui::vec2(10., 6.),
        );
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        )
        .textures_delta
        .clear();
        near(
            app.documents.active_session.view.document(
                canvas.center(),
                canvas,
                size,
            ),
            target,
        );
        frame(&mut app, &ctx, vec![button(moved, false)])
            .textures_delta
            .clear();
        frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)])
            .textures_delta
            .clear();
        frame(&mut app, &ctx, vec![button(pos, true)]).textures_delta.clear();
        frame(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(canvas.center()),
                button(canvas.center(), false),
            ],
        )
        .textures_delta
        .clear();
        assert!(app.documents.active_session.view.navigator_drag.is_none());
        assert_eq!(app.documents.active_session.document, original);
        assert_eq!(app.documents.active_session.history.state_id(), history);
        assert!(app.documents.active_session.history.can_redo());
        assert_eq!(app.render_cache.texture.as_ref().unwrap().id(), texture);
    }
    // A short click may arrive as down and up in one frame.
    app.documents.active_session.view.pan = egui::Vec2::ZERO;
    let target = egui::vec2(8., 8.);
    let pos = point(target);
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)])
        .textures_delta
        .clear();
    frame(&mut app, &ctx, vec![button(pos, true), button(pos, false)])
        .textures_delta
        .clear();
    near(
        app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        ),
        target,
    );
    assert!(app.documents.active_session.view.navigator_drag.is_none());
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), history);
    assert!(app.documents.active_session.history.can_redo());
    // A quick pen drag may be packed into one frame with a hover sample
    // after release. The down event defines the grip on the reflected view.
    let from = point(target + egui::vec2(3., 2.));
    let to = point(target + egui::vec2(14., 8.));
    frame(
        &mut app,
        &ctx,
        vec![
            button(from, true),
            egui::Event::PointerMoved(to),
            button(to, false),
            egui::Event::PointerMoved(image.center()),
        ],
    )
    .textures_delta
    .clear();
    let center = target + egui::vec2(11., 6.);
    near(
        app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        ),
        center,
    );
    assert!(app.documents.active_session.view.navigator_drag.is_none());
    let outside = image.left_top() - egui::vec2(0., 3.);
    frame(
        &mut app,
        &ctx,
        vec![
            button(outside, true),
            egui::Event::PointerMoved(pos),
            button(pos, false),
        ],
    )
    .textures_delta
    .clear();
    near(
        app.documents.active_session.view.document(
            canvas.center(),
            canvas,
            size,
        ),
        center,
    );
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), history);
    // A canvas view command after palette drawing must schedule its frame update.
    app.documents.active_session.view.step_zoom(-1);
    let mut out = frame(&mut app, &ctx, vec![]);
    assert_eq!(
        out.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
        std::time::Duration::ZERO
    );
    out.textures_delta.clear();
}

#[test]
fn navigator_frame_clips_rotated_flipped_views_and_ignores_window_origin() {
    let size = egui::vec2(512., 320.);
    let image = egui::Rect::from_min_size(egui::pos2(24., 12.), size / 2.);
    let root = egui::Rect::from_min_size(
        egui::pos2(300., 50.),
        egui::vec2(900., 700.),
    );
    for angle in [0., 0.64, std::f32::consts::FRAC_PI_2] {
        for flip in [false, true] {
            let mut view = crate::canvas::View::default();
            view.angle = angle;
            view.zoom = 4.;
            view.flip_horizontal = flip;
            view.flip_vertical = !flip;
            let point = egui::vec2(380., 80.);
            view.center_on(point, size);
            near(view.document(root.center(), root, size), point);
            let translated = root.translate(egui::vec2(-1800., 2000.));
            near(view.document(translated.center(), translated, size), point);
            let polygon = clipped_frame(
                corners(&view, root, size)
                    .map(|p| image.min + p.to_vec2() / 2.),
                image,
            );
            assert!((3..=8).contains(&polygon.len()));
            assert!(polygon.iter().all(|p| image.expand(0.001).contains(*p)));
            assert!(polygon.iter().any(|p| p.distance(image.center()) > 4.));
        }
    }
    assert!(clipped_frame([egui::pos2(f32::NAN, 0.); 4], image).is_empty());
}

#[test]
fn navigator_keeps_polyline_draft_and_cancels_drag_when_switching_documents() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(128, 96);
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(12.));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]).textures_delta.clear();
    }
    let tool = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(tool);
    app.tool_pointer_down(egui::vec2(20., 20.), Default::default());
    let image = rect(&ctx, "navigator_image");
    let canvas = rect(&ctx, "canvas_rect");
    let pos = image.left_top() + egui::vec2(8., 8.);
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)])
        .textures_delta
        .clear();
    let draft = app.tools.drag.clone();
    frame(&mut app, &ctx, vec![button(pos, true)]).textures_delta.clear();
    assert!(app.documents.active_session.view.navigator_drag.is_some());
    frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(canvas.center()),
            button(canvas.center(), false),
        ],
    )
    .textures_delta
    .clear();
    assert!(
        app.tools.drag == draft,
        "navigation must not append polygon points or move its last point"
    );
    assert!(app.has_polyline_selection());
    let original = app.documents.active_id().unwrap();
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(pos)])
        .textures_delta
        .clear();
    frame(&mut app, &ctx, vec![button(pos, true)]).textures_delta.clear();
    assert!(app.documents.active_session.view.navigator_drag.is_some());
    app.new_document_tab(Document::new(12, 12)).unwrap();
    assert!(app.documents.active_session.view.navigator_drag.is_none());
    assert!(app.activate_document(original, true));
    assert!(app.documents.active_session.view.navigator_drag.is_none());
}

#[test]
fn navigator_detached_rotation_accepts_signed_input_snap_and_reset() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.display.rotation_step = 17.;
    let size = egui::vec2(128., 96.);
    let center = egui::vec2(90., 30.);
    let view = &mut app.documents.active_session.view;
    view.flip_horizontal = true;
    view.zoom = 4.;
    view.center_on(center, size);
    let viewport = crate::workspace::Palette::Navigator.viewport_id();
    let draw = |app: &mut Parfait, mut events: Vec<egui::Event>, modifiers| {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(196., 280.));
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
        let mut out = ctx.run_ui(input, |ui| {
            app.navigator = Default::default();
            egui::CentralPanel::default().show(ui, |ui| {
                app.navigator_ui(ui, ui.available_height());
            });
        });
        out.textures_delta.clear();
        let view = &app.documents.active_session.view;
        near(view.document(screen.center(), screen, size), center);
        assert!(view.flip_horizontal);
    };
    let click = |app: &mut Parfait, point| {
        draw(app, vec![egui::Event::PointerMoved(point)], Default::default());
        draw(app, vec![button(point, true)], Default::default());
        draw(app, vec![button(point, false)], Default::default());
    };
    draw(&mut app, vec![], Default::default());
    click(&mut app, rect(&ctx, "navigator_rotation_number").center());
    draw(
        &mut app,
        vec![
            egui::Event::Paste("−32.5°".into()),
            egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            },
        ],
        Default::default(),
    );
    draw(&mut app, vec![], Default::default());
    assert!(
        (app.documents.active_session.view.angle_degrees() + 32.5).abs()
            < 0.001
    );
    let track = rect(&ctx, "navigator_rotation_slider");
    let point = track.center() + egui::vec2(track.width() * 0.2, 0.);
    draw(
        &mut app,
        vec![egui::Event::PointerMoved(point)],
        egui::Modifiers::SHIFT,
    );
    draw(&mut app, vec![button(point, true)], egui::Modifiers::SHIFT);
    let angle = app.documents.active_session.view.angle_degrees();
    assert!(
        angle > 0. && (angle - (angle / 17.).round() * 17.).abs() < 0.001,
        "{angle}"
    );
    draw(&mut app, vec![button(point, false)], egui::Modifiers::SHIFT);
    let reset = view_button_rect(&ctx, true, Command::ResetRotation);
    click(&mut app, reset.center());
    assert_eq!(app.documents.active_session.view.angle, 0.);
}

#[test]
fn view_presets_from_both_reset_menus_are_absolute_and_keep_tab_center() {
    use crate::shortcuts::Command;
    use egui::{Event, PointerButton};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(320, 240);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let draw = |app: &mut Parfait, events| {
        frame(app, &ctx, events).textures_delta.clear()
    };
    let click = |app: &mut Parfait, pos: egui::Pos2, button| {
        draw(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            draw(
                app,
                vec![Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Default::default(),
                }],
            );
        }
        for _ in 0..3 {
            draw(app, vec![]);
        }
    };
    let first = app.documents.active_id().unwrap();
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    for _ in 0..4 {
        draw(&mut app, vec![]);
    }
    for command in [
        Command::ActualSize,
        Command::FitToNavigator,
        Command::FlipHorizontal,
        Command::ZoomIn,
        Command::ResetRotation,
    ] {
        let bottom = view_button_rect(&ctx, false, command);
        let navigator = view_button_rect(&ctx, true, command);
        assert!(bottom.top() > rect(&ctx, "canvas_rect").bottom());
        assert!(!bottom.intersects(navigator));
        let tip = app.keymap.tooltip(command);
        assert!(tip.contains(crate::menus::menu_label(command)));
        assert!(tip.chars().any(|c| c.is_ascii_alphabetic()), "{tip}");
        assert!(tip.contains(app.keymap.hint(command)));
    }
    let size = egui::vec2(320., 240.);
    let center = egui::vec2(65., 98.);
    app.display.rotation_step = 17.;
    let view = &mut app.documents.active_session.view;
    view.flip_horizontal = true;
    view.rotate_to(0.4);
    view.center_on(center, size);
    let zoom = view.zoom;
    for (navigator, command, angle) in [
        (false, Command::View90, 90.),
        (true, Command::View180, 180.),
        (false, Command::View270, -90.),
    ] {
        let reset = view_button_rect(&ctx, navigator, Command::ResetRotation);
        click(&mut app, reset.center(), PointerButton::Secondary);
        let entry = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "rotation_choice",
                    command,
                )))
            })
            .unwrap();
        assert!(ctx.content_rect().contains_rect(entry));
        click(&mut app, entry.center(), PointerButton::Primary);
        assert!(
            app.command_selected(command),
            "navigator={navigator} {command:?} angle {}",
            app.documents.active_session.view.angle_degrees()
        );
        app.execute_command(command, &ctx);
        let view = &app.documents.active_session.view;
        assert!((view.angle_degrees() - angle).abs() < 0.001);
        assert!(view.flip_horizontal && !view.flip_vertical);
        assert_eq!(view.zoom, zoom);
        let canvas = rect(&ctx, "canvas_rect");
        near(view.document(canvas.center(), canvas, size), center);
    }
    app.display.zoom_levels =
        serde_json::from_str("[33.33,125.25,350]").unwrap();
    for (navigator, percent) in [(true, 125.25_f32), (false, 350.)] {
        let actual = view_button_rect(&ctx, navigator, Command::ActualSize);
        click(&mut app, actual.center(), PointerButton::Secondary);
        let entry = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new((
                    "scale_choice",
                    percent.to_bits(),
                )))
            })
            .unwrap();
        assert!(ctx.content_rect().contains_rect(entry));
        click(&mut app, entry.center(), PointerButton::Primary);
        let view = &app.documents.active_session.view;
        assert!(
            (view.zoom * 100. - percent).abs() < 0.001,
            "zoom = {}",
            view.zoom
        );
        near(
            view.document(
                rect(&ctx, "canvas_rect").center(),
                rect(&ctx, "canvas_rect"),
                size,
            ),
            center,
        );
        assert!(view.flip_horizontal && app.command_selected(Command::View270));
    }
    app.display.navigator_controls = false;
    for _ in 0..3 {
        draw(&mut app, vec![]);
    }
    let caption = rect(&ctx, "navigator_scale_menu");
    assert!(caption.bottom() <= rect(&ctx, "navigator_image").top());
    click(&mut app, caption.center(), PointerButton::Primary);
    let target = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "scale_choice",
                33.33_f32.to_bits(),
            )))
        })
        .unwrap();
    assert!(ctx.content_rect().contains_rect(target));
    click(&mut app, target.center(), PointerButton::Primary);
    assert!((app.documents.active_session.view.zoom - 0.3333).abs() < 0.0001);
    app.new_document_tab(Document::new(32, 24)).unwrap();
    assert_eq!(app.documents.active_session.view.angle, 0.);
    assert!(app.activate_document(first, true));
    assert!(app.command_selected(Command::View270));
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), state);
}
