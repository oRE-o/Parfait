use super::*;
use Command::*;
use egui::{Event::PointerMoved, Modifiers};

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    events: Vec<Event>,
) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(width, 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.top_panel(ui),
    );
    out.textures_delta.clear();
}

fn rect(ctx: &egui::Context, command: Command) -> Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(("command_icon", command)))).unwrap()
}

fn button(pos: Pos2, pressed: bool, modified: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: if modified { Modifiers::COMMAND } else { Modifiers::NONE },
    }
}

fn setup(width: f32) -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, width, vec![]);
    }
    (dir, app, ctx)
}

#[test]
fn command_bar_direct_moves_disabled_command_and_persists_actual_button_order()
{
    let (dir, mut app, ctx) = setup(960.);
    let original = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    let from = rect(&ctx, Undo).center();
    let first = rect(&ctx, NewDrawing);
    let to = first.left_center() + egui::vec2(4., 0.);
    assert!(app.command_disabled_reason(Undo).is_some());
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(from), button(from, true, true)],
    );
    assert!(app.settings.reordering_bar());
    frame(&mut app, &ctx, 960., vec![PointerMoved(to)]);
    let hint = ctx
        .data(|d| d.get_temp::<(usize, f32, Rect)>(egui::Id::new("bar_slot")))
        .unwrap();
    assert_eq!(hint.0, 0);
    assert!((hint.1 - first.left()).abs() < 2.);
    assert_eq!(app.options, original);
    frame(&mut app, &ctx, 960., vec![button(to, false, false)]);
    assert_eq!(
        app.options.toolbar,
        [Undo, NewDrawing, OpenProject, SaveProject, Redo, FitCanvas]
    );
    assert!(!app.confirm_new);
    assert_eq!(app.documents.active_session.document, artwork);
    // A protected settings file must not be overwritten by direct moves.
    app.preferences_read_failed = true;
    let before = app.options.clone();
    app.reorder_bar(0, 2);
    assert_eq!(app.options, before);
    assert!(app.error.take().is_some());
    app.preferences_read_failed = false;
    let saved = app.options.clone();
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, saved);
    app.execute_command(EditCommandBarSettings, &ctx);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.toolbar,
        saved.toolbar
    );
}

#[test]
fn command_bar_direct_cancels_without_replaying_click_then_plain_click_executes()
 {
    let (_dir, mut app, ctx) = setup(960.);
    let original = app.options.clone();
    let first = rect(&ctx, NewDrawing).center();
    let last = rect(&ctx, FitCanvas).center();
    let outside = egui::pos2(200., 330.);
    let escape = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for (events, end) in [
        (vec![escape.clone()], first),
        (vec![PointerMoved(last), escape], last),
        (vec![PointerMoved(outside)], outside),
        (vec![PointerMoved(last), Event::PointerGone], last),
        (vec![PointerMoved(last), Event::WindowFocused(false)], last),
        (vec![], first),
    ] {
        frame(
            &mut app,
            &ctx,
            960.,
            vec![PointerMoved(first), button(first, true, true)],
        );
        frame(&mut app, &ctx, 960., events);
        frame(&mut app, &ctx, 960., vec![button(end, false, false)]);
        assert_eq!(app.options, original);
        assert!(!app.confirm_new);
        assert!(!app.settings.reordering_bar());
    }
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(first), button(first, true, false)],
    );
    frame(&mut app, &ctx, 960., vec![button(first, false, false)]);
    assert!(app.confirm_new);
}

#[test]
fn command_bar_wrapped_mixed_buttons_use_release_row_and_restore_after_write_failure()
 {
    let (dir, mut app, ctx) = setup(188.);
    app.options.toolbar = vec![
        NewDrawing,
        Undo,
        OpenProject,
        EditResolution,
        EditToneCurve,
        Redo,
        FitCanvas,
        SelectAll,
    ];
    for _ in 0..3 {
        frame(&mut app, &ctx, 188., vec![]);
    }
    let first = rect(&ctx, NewDrawing);
    let last = rect(&ctx, SelectAll);
    assert!(last.top() > first.bottom(), "{last:?} {first:?}");
    let to = last.right_center() - egui::vec2(4., 0.);
    let events = || {
        vec![
            PointerMoved(first.center()),
            button(first.center(), true, true),
            PointerMoved(to),
            button(to, false, false),
        ]
    };
    app.persist_preferences(true);
    let before = app.options.clone();
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("preferences.saved");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    frame(&mut app, &ctx, 188., events());
    assert!(app.error.take().is_some());
    assert_eq!(app.options, before);
    assert!(!app.confirm_new);
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    frame(&mut app, &ctx, 188., events());
    assert!(app.error.is_none());
    assert_eq!(app.options.toolbar.last(), Some(&NewDrawing));
    assert!(!app.confirm_new);
    assert!(app.preferences_saved.as_ref().unwrap().matches(&app));
}

#[test]
fn command_bar_root_drag_across_canvas_does_not_draw_or_change_polyline() {
    let (_dir, mut app, _) = setup(960.);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let draw = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1340., 860.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        out.textures_delta.clear();
    };
    for _ in 0..3 {
        draw(&mut app, vec![]);
    }
    let id = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == crate::tools::ToolKind::PolylineSelect)
        .unwrap()
        .id;
    app.choose_subtool(id);
    app.tool_pointer_down(egui::vec2(5., 6.), Default::default());
    let draft = app.tools.drag.clone();
    let original = app.documents.active_session.document.clone();
    let p = rect(&ctx, NewDrawing).center();
    let canvas = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect")))
        .unwrap()
        .center();
    draw(&mut app, vec![PointerMoved(p), button(p, true, true)]);
    assert!(app.settings.reordering_bar());
    draw(&mut app, vec![PointerMoved(canvas)]);
    draw(&mut app, vec![button(canvas, false, false)]);
    assert!(app.has_polyline_selection() && app.tools.drag == draft);
    draw(&mut app, vec![PointerMoved(p), button(p, true, true)]);
    draw(
        &mut app,
        vec![
            PointerMoved(canvas),
            Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    draw(&mut app, vec![button(canvas, false, false)]);
    assert!(app.has_polyline_selection() && app.tools.drag == draft);
    assert_eq!(app.documents.active_session.document, original);
    assert!(!app.confirm_new);
}

#[test]
fn toolbar_divider_positions_and_text_widths_track_wrapping_and_direct_drag() {
    let (_dir, mut app, ctx) = setup(960.);
    app.options.toolbar = vec![
        NewDrawing,
        EditResolution,
        ToolHand,
        EditCanvasSize,
        NewLayer,
        ToolPaint,
    ];
    app.options.toolbar_dividers = vec![EditResolution];
    let check = |ctx: &egui::Context, after: Command| {
        let x = ctx
            .data(|d| {
                d.get_temp::<f32>(egui::Id::new((
                    "bar_divider",
                    EditResolution,
                )))
            })
            .unwrap();
        assert!(
            x > rect(ctx, EditResolution).right()
                && x < rect(ctx, after).left()
        );
    };
    frame(&mut app, &ctx, 960., vec![]);
    check(&ctx, ToolHand);
    let full = rect(&ctx, EditResolution);
    let first = rect(&ctx, NewDrawing);
    let to = first.left_center() + egui::vec2(3., 0.);
    frame(
        &mut app,
        &ctx,
        960.,
        vec![
            PointerMoved(full.center()),
            button(full.center(), true, true),
            PointerMoved(to),
            button(to, false, false),
        ],
    );
    frame(&mut app, &ctx, 960., vec![]);
    assert_eq!(app.options.toolbar[0], EditResolution);
    check(&ctx, NewDrawing);
    assert_eq!(app.options.toolbar_dividers, [EditResolution]);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    for _ in 0..3 {
        frame(&mut app, &ctx, 188., vec![]);
    }
    let narrow = rect(&ctx, EditResolution);
    assert!(narrow.width() < full.width(), "{narrow:?} {full:?}");
    for (index, &item) in app.options.toolbar.iter().enumerate() {
        let r = rect(&ctx, item);
        assert!(
            r.left() >= 0. && r.right() <= 188. && r.height() >= 24.,
            "{item:?} {r:?}"
        );
        for &other in &app.options.toolbar[..index] {
            assert!(!r.intersects(rect(&ctx, other)), "{item:?} {other:?}");
        }
    }
}

#[test]
fn toolbar_version_44_keeps_original_order_and_rejects_duplicate_dividers() {
    let (dir, mut app, _) = setup(960.);
    app.options.toolbar = vec![Undo, SaveProject, OpenProject, EditResolution];
    app.persist_preferences(true);
    let mut json: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    json["version"] = 44.into();
    json["options"].as_object_mut().unwrap().remove("toolbar_dividers");
    let path = dir.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &json.to_string()).unwrap();
    app.restore_preferences();
    assert!(!app.preferences_read_failed);
    assert_eq!(
        app.options.toolbar,
        [Undo, SaveProject, OpenProject, EditResolution]
    );
    assert_eq!(app.options.toolbar_dividers, [SaveProject, Redo]);
    app.persist_preferences(true);
    let mut next: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(next["version"], crate::preferences::VERSION);
    next["options"]["toolbar_dividers"] = serde_json::json!([Undo, Undo]);
    let invalid = next.to_string();
    parfait_storage::save_preferences(&path, &invalid).unwrap();
    app.restore_preferences();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), invalid);
}

#[test]
fn command_bar_tracks_active_tool_view_and_layer_without_changing_pixels() {
    let (_dir, mut app, ctx) = setup(960.);
    let original = app.documents.active_session.document.clone();
    app.options.toolbar = vec![
        ToolInk,
        ToolEraser,
        ToolRectangleSelect,
        FlipHorizontal,
        LayerVisibility,
    ];
    let marked = |cmd: Command| {
        ctx.data(|d| d.get_temp::<bool>(egui::Id::new(("bar_selected", cmd))))
            .unwrap()
    };
    for chosen in [ToolInk, ToolEraser, ToolRectangleSelect] {
        app.execute_command(chosen, &ctx);
        frame(&mut app, &ctx, 960., vec![]);
        for candidate in [ToolInk, ToolEraser, ToolRectangleSelect] {
            assert_eq!(
                marked(candidate),
                chosen == candidate,
                "{chosen:?} / {candidate:?}"
            );
        }
        assert!(marked(LayerVisibility));
    }
    for flipped in [true, false] {
        app.execute_command(FlipHorizontal, &ctx);
        frame(&mut app, &ctx, 960., vec![]);
        assert_eq!(marked(FlipHorizontal), flipped);
    }
    assert!(app.documents.active_session.document.same_edit_state(&original));
}

#[test]
fn bar_button_selects_exact_preset_and_marks_only_that_brush() {
    let (_dir, mut app, ctx) = setup(960.);
    let artwork = app.documents.active_session.document.clone();
    app.options.toolbar = vec![BrushPreset(0), BrushPreset(2)];
    frame(&mut app, &ctx, 960., vec![]);
    let position = rect(&ctx, BrushPreset(2)).center();
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(position), button(position, true, false)],
    );
    frame(&mut app, &ctx, 960., vec![button(position, false, false)]);
    frame(&mut app, &ctx, 960., vec![]);
    assert_eq!(app.tip_name, "Dotted pen");
    for i in [0, 2] {
        let marked = ctx
            .data(|d| {
                d.get_temp::<bool>(egui::Id::new((
                    "bar_selected",
                    BrushPreset(i),
                )))
            })
            .unwrap();
        assert_eq!(marked, i == 2);
    }
    assert_eq!(app.documents.active_session.document, artwork);
}

#[test]
fn grouped_commands_allow_enabled_items_and_move_together() {
    let (dir, mut app, ctx) = setup(960.);
    let artwork = app.documents.active_session.document.clone();
    app.options.toolbar =
        vec![FitCanvas, Undo, ToolHand, BrushPreset(2), OpenProject];
    app.options.toolbar_groups = vec![vec![Undo, ToolHand, BrushPreset(2)]];
    app.options.toolbar_dividers = vec![ToolHand, BrushPreset(2)];
    frame(&mut app, &ctx, 960., vec![]);
    assert_eq!(rect(&ctx, Undo).width(), 38.);
    let from = rect(&ctx, Undo).center();
    let click = |app: &mut Parfait, pos| {
        frame(
            app,
            &ctx,
            960.,
            vec![PointerMoved(pos), button(pos, true, false)],
        );
        frame(app, &ctx, 960., vec![button(pos, false, false)]);
        for _ in 0..3 {
            frame(app, &ctx, 960., vec![]);
        }
    };
    click(&mut app, from);
    let item = |c: Command| {
        ctx.data(|d| {
            d.get_temp::<(Rect, bool)>(egui::Id::new(("bar_group_item", c)))
        })
        .unwrap()
    };
    assert!(egui::Popup::is_any_open(&ctx));
    assert!(!item(Undo).1 && item(ToolHand).1 && item(BrushPreset(2)).1);
    click(&mut app, item(Undo).0.center());
    assert!(egui::Popup::is_any_open(&ctx));
    click(&mut app, item(BrushPreset(2)).0.center());
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(app.tip_name, "Dotted pen");
    assert!(
        ctx.data(|d| d.get_temp::<bool>(egui::Id::new(("bar_selected", Undo))))
            .unwrap()
    );
    let to = rect(&ctx, FitCanvas).left_center() + egui::vec2(3., 0.);
    frame(
        &mut app,
        &ctx,
        960.,
        vec![
            PointerMoved(from),
            button(from, true, true),
            button(from, false, false),
        ],
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(from), button(from, true, true)],
    );
    frame(
        &mut app,
        &ctx,
        960.,
        vec![PointerMoved(to), button(to, false, false)],
    );
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(
        app.options.toolbar,
        [Undo, ToolHand, BrushPreset(2), FitCanvas, OpenProject]
    );
    assert_eq!(app.documents.active_session.document, artwork);
    let saved = app.options.clone();
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, saved);
    app.delete_brush_preset(0);
    assert_eq!(
        app.options.toolbar_groups,
        [vec![Undo, ToolHand, BrushPreset(1)]]
    );
    app.delete_brush_preset(1);
    assert_eq!(app.options.toolbar_groups, [vec![Undo, ToolHand]]);
    assert!(app.options.validate_with_presets(app.presets.len()));
}

#[test]
fn grouped_commands_require_disjoint_ordered_runs_and_default_to_empty() {
    let mut options = super::super::Options::default();
    let mut legacy = serde_json::to_value(&options).unwrap();
    legacy.as_object_mut().unwrap().remove("toolbar_groups");
    assert_eq!(
        serde_json::from_value::<super::super::Options>(legacy).unwrap(),
        options
    );
    for invalid in [
        vec![vec![]],
        vec![vec![Undo]],
        vec![vec![Redo, Undo]],
        vec![vec![OpenProject, Undo]],
        vec![vec![NewDrawing, OpenProject], vec![OpenProject, SaveProject]],
    ] {
        options.toolbar_groups = invalid;
        assert!(!options.validate());
    }
}

#[test]
fn command_bar_visibility_preserves_center_and_order_and_ignores_drag() {
    let (dir, mut app, ctx) = setup(960.);
    let view = &mut app.documents.active_session.view;
    view.pan_by(egui::vec2(32., 15.));
    view.rotate_to(0.5);
    view.request_zoom(crate::canvas::ViewZoom::Scale(1.25));
    app.options.toolbar_groups = vec![app.options.toolbar[..2].to_vec()];
    let options = app.options.clone();
    let art = app.documents.active_session.document.clone();
    let draw = |app: &mut Parfait| {
        for _ in 0..3 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(1180., 760.),
                    )),
                    ..Default::default()
                },
                |ui| app.draw_ui(ui),
            );
            out.textures_delta.clear();
        }
        let rect = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect")))
            .unwrap();
        let view = &app.documents.active_session.view;
        let center =
            view.document(rect.center(), rect, egui::vec2(1024., 768.));
        (rect, center, view.zoom, view.angle)
    };
    let before = draw(&mut app);
    app.settings.bar.drag =
        Some(Drag { command: NewDrawing, start: Pos2::ZERO, moved: true });
    assert!(app.command_disabled_reason(ShowCommandBar).is_some());
    app.settings.cancel_bar_drag();
    app.execute_command(ShowCommandBar, &ctx);
    assert!(!app.command_selected(ShowCommandBar), "{:?}", app.error);
    let hidden = draw(&mut app);
    assert!(hidden.0.height() > before.0.height());
    assert_eq!((hidden.1, hidden.2, hidden.3), (before.1, before.2, before.3));
    app.execute_command(ShowCommandBar, &ctx);
    assert_eq!(draw(&mut app), before);
    assert_eq!(app.options, options);
    assert_eq!(app.documents.active_session.document, art);
    let mut prefs: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    prefs["version"] = 70.into();
    prefs["options"].as_object_mut().unwrap().remove("show_command_bar");
    drop(app);
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &prefs.to_string(),
    )
    .unwrap();
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(
        restored.options.show_command_bar && !restored.preferences_read_failed
    );
    assert_eq!(restored.options.toolbar_groups, options.toolbar_groups);
}

#[test]
fn palette_shortcuts_share_header_icons_and_command_glyphs_are_bundled() {
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let font =
            egui::FontId::new(14., egui::FontFamily::Name("icons".into()));
        ui.ctx().fonts_mut(|fonts| {
            let mut uv = |s: &str| {
                fonts
                    .layout_no_wrap(
                        s.into(),
                        font.clone(),
                        egui::Color32::WHITE,
                    )
                    .rows[0]
                    .glyphs[0]
                    .uv_rect
            };
            let missing = uv("\u{10ffff}");
            for &cmd in Command::ALL {
                if let Some(palette) = cmd.palette() {
                    assert_eq!(command_icon(cmd), Some(palette.icon()));
                }
                if let Some(icon) = command_icon(cmd)
                    && !icon.glyph().is_empty()
                {
                    assert_ne!(uv(icon.glyph()), missing, "{cmd:?}");
                }
            }
        });
    });
    out.textures_delta.clear();
}

#[test]
fn compact_commands_retain_distinct_selection_and_format_buttons() {
    let (_dir, mut app, ctx) = setup(720.);
    app.options.toolbar = vec![
        SelectAll,
        Deselect,
        InvertSelection,
        ExportPng,
        ExportJpeg,
        ExportPsd,
        EditPreferences,
        ShortcutSettings,
        NewLayerFolder,
        PaletteWorkInfo,
    ];
    frame(&mut app, &ctx, 720., vec![]);
    let mut seen = std::collections::HashSet::new();
    for &cmd in &app.options.toolbar {
        assert!(seen.insert(command_icon(cmd).unwrap()));
        assert_eq!(rect(&ctx, cmd).width(), 25.);
    }
    let p = rect(&ctx, SelectAll).center();
    frame(&mut app, &ctx, 720., vec![PointerMoved(p), button(p, true, false)]);
    frame(&mut app, &ctx, 720., vec![button(p, false, false)]);
    assert!(app.documents.active_session.document.selection.is_some());
    // Select All dispatches at the end of the bar pass. Allow the next
    // pass to register the newly enabled Deselect hit target.
    frame(&mut app, &ctx, 720., vec![]);
    assert!(app.command_disabled_reason(Deselect).is_none());
    let p = rect(&ctx, Deselect).center();
    frame(&mut app, &ctx, 720., vec![PointerMoved(p)]);
    frame(&mut app, &ctx, 720., vec![PointerMoved(p), button(p, true, false)]);
    frame(&mut app, &ctx, 720., vec![button(p, false, false)]);
    assert!(app.documents.active_session.document.selection.is_none());
}

#[test]
fn view_buttons_are_distinct_from_canvas_edits_and_history() {
    let (_dir, mut app, ctx) = setup(960.);
    let artwork = app.documents.active_session.document.clone();
    app.options.toolbar = vec![
        ActualSize,
        DoubleSize,
        RotateLeft,
        RotateRight,
        View90,
        View180,
        View270,
        FlipHorizontal,
        FlipVertical,
        EditCanvasRotateLeft,
        EditCanvasRotateRight,
        EditCanvasRotateHalf,
        EditCanvasFlipX,
        EditCanvasFlipY,
        BrushSmaller,
        BrushLarger,
    ];
    frame(&mut app, &ctx, 960., vec![]);
    let mut seen =
        std::collections::HashSet::from([Icon::Undo, Icon::Redo, Icon::Rotate]);
    for &cmd in &app.options.toolbar {
        assert!(seen.insert(command_icon(cmd).unwrap()));
        assert_eq!(rect(&ctx, cmd).width(), 25.);
        assert!(app.keymap.tooltip(cmd).contains(cmd.label()));
    }
    assert_ne!(
        app.keymap.label(EditCanvasFlipX),
        app.keymap.label(FlipHorizontal)
    );
    assert!(app.keymap.tooltip(EditCanvasFlipX).contains("모든 레이어"));
    assert!(app.keymap.tooltip(FlipHorizontal).contains("화면 표시만"));
    for cmd in [View90, View180, View270, FlipHorizontal, FlipVertical] {
        let p = rect(&ctx, cmd).center();
        frame(
            &mut app,
            &ctx,
            960.,
            vec![PointerMoved(p), button(p, true, false)],
        );
        frame(&mut app, &ctx, 960., vec![button(p, false, false)]);
        assert!(app.command_selected(cmd), "{cmd:?}");
        assert!(
            app.documents.active_session.document.same_edit_state(&artwork)
        );
    }
    for (zoom, selected) in [(1., ActualSize), (2., DoubleSize)] {
        app.documents.active_session.view.zoom = zoom;
        assert!(app.command_selected(selected));
        assert_ne!(
            app.command_selected(ActualSize),
            app.command_selected(DoubleSize)
        );
    }
}

#[test]
fn layer_actions_avoid_lookalikes_in_the_same_bar() {
    let (_dir, mut app, ctx) = setup(780.);
    app.options.toolbar = vec![
        NewLayer,
        LayerDetails,
        EditCommandBarSettings,
        PaletteLayerProperties,
        LayerDraft,
        ToolSketch,
        LayerMaskRevealAll,
        LayerMaskHideAll,
        LayerMaskOutsideSelection,
        LayerMaskSelection,
        LayerMaskEnabled,
        ShowMaskArea,
        LayerSelectionCreate,
    ];
    frame(&mut app, &ctx, 780., vec![]);
    let mut seen = std::collections::HashSet::from([Icon::Raster]);
    for &cmd in &app.options.toolbar {
        assert!(seen.insert(command_icon(cmd).unwrap()), "{cmd:?}");
        assert_eq!(rect(&ctx, cmd).width(), 25., "{cmd:?}");
    }
}

#[test]
fn dimensions_share_the_last_row_and_open_the_selected_preview() {
    for (width, command) in [(960., EditCanvasSize), (312., EditResolution)] {
        let (_dir, mut app, ctx) = setup(width);
        let doc = app.documents.active_session.document.clone();
        let target = |name| {
            ctx.data(|d| d.get_temp::<Rect>(egui::Id::new(name))).unwrap()
        };
        let menu = target("canvas_size_menu");
        let settings = target("command_bar_settings");
        assert_eq!(menu.center().y, settings.center().y);
        assert!(menu.left() > settings.right() && menu.right() <= width);
        assert_eq!(menu.width() == 38., width < 400.);
        let click = |app: &mut Parfait, pos| {
            frame(
                app,
                &ctx,
                width,
                vec![PointerMoved(pos), button(pos, true, false)],
            );
            frame(app, &ctx, width, vec![button(pos, false, false)]);
            for _ in 0..3 {
                frame(app, &ctx, width, vec![]);
            }
        };
        click(&mut app, menu.center());
        assert!(egui::Popup::is_any_open(&ctx));
        let item = ctx
            .data(|d| {
                d.get_temp::<Rect>(egui::Id::new((
                    "menu_item",
                    command.label(),
                )))
            })
            .unwrap();
        assert!(ctx.content_rect().contains_rect(item));
        click(&mut app, item.center());
        assert!(app.image_edit.dialog.is_some());
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(app.documents.active_session.document, doc);
    }
}
