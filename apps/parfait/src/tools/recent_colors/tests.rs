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
            assert!(screen.contains_rect(r), "{width} {id:?} {r:?}");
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
        let pin = || {
            ctx.data(|d| d.get_temp::<(Rect, bool)>(egui::Id::new("wheel_pin")))
                .unwrap()
        };
        assert!(pin().1, "width={width}, pin={:?}", pin());
        let initial = app.brush.color;
        let target = egui::Id::new("click_wheel_pin");
        let pin_rect = pin().0;
        ctx.data_mut(|d| d.insert_temp(target, pin_rect));
        click(&mut app, target, Modifiers::NONE);
        assert!(!pin().1);
        assert_eq!(app.tools.pinned_colors.pins().inks(), [initial]);
        app.brush.color = BLUE;
        frame(&mut app, vec![], Modifiers::NONE);
        click(
            &mut app,
            egui::Id::new(("pinned_ink", false, 0usize)),
            Modifiers::NONE,
        );
        assert_eq!(app.brush.color, initial);
        app.tools.pinned_colors.pins_mut().0.clear();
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
        app.tools.pinned_colors.pins_mut().0 = vec![GOLD];
        click(&mut app, show, Modifiers::NONE);
        frame(&mut app, vec![], Modifiers::NONE);
        frame(&mut app, vec![], Modifiers::NONE);
        click(&mut app, clear, Modifiers::NONE);
        assert_eq!(app.tools.recent_colors.inks().len(), LIMIT);
        click(&mut app, clear, Modifiers::NONE);
        assert!(app.tools.recent_colors.inks().is_empty());
        assert_eq!(app.tools.pinned_colors.pins().0, [GOLD]);
        click(&mut app, show, Modifiers::NONE);
        click(
            &mut app,
            egui::Id::new(("pinned_ink", true, 0usize)),
            Modifiers::NONE,
        );
        assert_eq!(app.brush.color, GOLD);
        click(&mut app, show, Modifiers::NONE);
        click(&mut app, egui::Id::new("manage_inks"), Modifiers::NONE);
        assert!(app.settings.swatches.is_some());
        for _ in 0..3 {
            editor_frame(&mut app, &ctx, vec![]);
        }
        click_editor(
            &mut app,
            &ctx,
            egui::Id::new(("pin_action", "견본 삭제")),
        );
        click_editor(&mut app, &ctx, egui::Id::new(("action_button", "취소")));
        assert!(!app.dialog_open());
        assert_eq!(app.tools.pinned_colors.pins().0, [GOLD]);
        app.tools.pinned_colors.add(false);
        app.tools.pinned_colors.pins_mut().record(RED);
        app.tools.pinned_colors.select(0);
        // The editor last rendered in the root viewport. Refresh the detached
        // wheel before reading the button bounds from this viewport.
        frame(&mut app, vec![], Modifiers::NONE);
        click(&mut app, show, Modifiers::NONE);
        for (label, index) in
            [("이전 세트", 1), ("다음 세트", 0), ("다음 세트", 1)]
        {
            click(
                &mut app,
                egui::Id::new(("wheel_set", label)),
                Modifiers::NONE,
            );
            assert_eq!(app.tools.pinned_colors.index(), index);
            assert_eq!(app.brush.color, GOLD);
            assert!(app.tools.recent_colors.inks().is_empty());
        }
        click(
            &mut app,
            egui::Id::new(("pinned_ink", true, 0usize)),
            Modifiers::NONE,
        );
        assert_eq!(app.brush.color, RED);
        app.tools.pinned_colors = ColorSets::default();
        assert_eq!(app.documents.active_session.document, doc);
        assert_eq!(app.documents.active_session.history.state_id(), state);
    }
}

fn editor_frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    );
    out.textures_delta.clear();
}

fn click_editor(app: &mut Parfait, ctx: &egui::Context, id: egui::Id) {
    let r = ctx
        .data(|d| {
            d.get_temp::<Rect>(id).or_else(|| {
                d.get_temp::<(Rect, bool)>(id).map(|(r, on)| {
                    assert!(on, "disabled {id:?}");
                    r
                })
            })
        })
        .unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    let pos = r.center();
    editor_frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        editor_frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    editor_frame(app, ctx, vec![]);
}

fn open_editor(app: &mut Parfait, ctx: &egui::Context, cmd: Command) {
    app.execute_command(cmd, ctx);
    assert!(app.settings.swatches.is_some());
    assert!(app.command_disabled_reason(cmd).is_some());
    for _ in 0..3 {
        editor_frame(app, ctx, vec![]);
    }
}

#[test]
fn swatch_editor_add_replace_reorder_delete_cancel_and_reopen() {
    let (dir, mut app, ctx) = setup();
    let artwork = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    app.tools.primary = GOLD;
    app.brush.color = GOLD;
    app.tools.recent_colors.record(RED);
    app.tools.recent_colors.record(BLUE);
    let cmd = Command::ColorSet;
    assert!(cmd.matches_search("swatches") && cmd.matches_search("색상견본"));
    assert!(Command::ColorHistory.matches_search("최근사용색상"));
    app.options.toolbar.push(cmd);
    app.options.quick.push(Command::ColorHistory);
    let key = crate::shortcuts::Chord::new(egui::Key::F6, false, false, false);
    app.keymap.assign(cmd, None, key, true).unwrap();
    let action = |label: &str| egui::Id::new(("pin_action", label));
    let button = |label: &str| egui::Id::new(("action_button", label));
    let recent = |i: usize| egui::Id::new(("editor_recent", true, i));
    let pin = |i: usize| egui::Id::new(("editor_pinned", true, i));
    let click = |app: &mut Parfait, id| click_editor(app, &ctx, id);
    open_editor(&mut app, &ctx, cmd);
    click(&mut app, action("견본 추가"));
    let (_, enabled) =
        ctx.data(|d| d.get_temp::<(Rect, bool)>(action("견본 추가"))).unwrap();
    assert!(!enabled);
    click(&mut app, recent(1));
    click(&mut app, action("견본 추가"));
    click(&mut app, action("앞으로 이동"));
    click(&mut app, pin(1));
    click(&mut app, recent(0));
    click(&mut app, action("선택한 견본 교체"));
    assert!(app.tools.pinned_colors.pins().0.is_empty());
    // egui derives repeat from its key-down set. A held key from a
    // different chord must not apply a draft until released and pressed again.
    for (pressed, modifiers, stays_open) in [
        (true, Modifiers::COMMAND | Modifiers::SHIFT, true),
        (true, Modifiers::COMMAND, true),
        (false, Modifiers::COMMAND, true),
        (true, Modifiers::COMMAND, false),
        (false, Modifiers::NONE, false),
    ] {
        editor_frame(
            &mut app,
            &ctx,
            vec![Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }],
        );
        assert_eq!(app.dialog_open(), stays_open);
    }
    assert!(!app.dialog_open());
    assert_eq!(app.tools.pinned_colors.pins().0, [RED, BLUE]);
    assert_eq!(app.brush.color, GOLD);
    open_editor(&mut app, &ctx, cmd);
    click(&mut app, action("견본 삭제"));
    editor_frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(!app.dialog_open());
    assert_eq!(app.tools.pinned_colors.pins().0, [RED, BLUE]);
    open_editor(&mut app, &ctx, Command::ColorHistory);
    click(&mut app, recent(1));
    click(&mut app, button("색상 사용"));
    assert_eq!(app.brush.color, RED);
    assert_eq!(app.tools.recent_colors.0, [BLUE, RED]);
    assert_eq!(app.documents.active_session.document, artwork);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    app.persist_preferences(true);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.keymap.resolve(key, None), Some(cmd));
    assert!(app.options.toolbar.contains(&cmd));
    assert!(app.options.quick.contains(&Command::ColorHistory));
    assert_eq!(app.tools.pinned_colors.pins().0, [RED, BLUE]);
    open_editor(&mut app, &ctx, cmd);
    click(&mut app, action("견본 삭제"));
    click(&mut app, button("저장"));
    assert_eq!(app.tools.pinned_colors.pins().0, [BLUE]);
    assert_eq!(app.tools.recent_colors.0, [BLUE, RED]);
}

#[test]
fn swatch_editor_protects_old_preferences_and_retains_draft_for_retry() {
    let (dir, mut app, ctx) = setup();
    let path = dir.path().join("preferences.sqlite");
    app.tools.recent_colors.record(BLUE);
    app.persist_preferences(true);
    let mut file: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    file["version"] = 46.into();
    file["tools"].as_object_mut().unwrap().remove("pinned_colors");
    parfait_storage::save_preferences(&path, &file.to_string()).unwrap();
    app.restore_preferences();
    assert!(
        !app.preferences_read_failed
            && app.tools.pinned_colors.pins().0.is_empty()
    );
    assert_eq!(app.tools.recent_colors.0, [BLUE]);
    let before = app.brush.color;
    open_editor(&mut app, &ctx, Command::ColorHistory);
    click_editor(&mut app, &ctx, egui::Id::new(("pin_action", "견본 추가")));
    app.preferences_read_failed = true;
    let use_color = egui::Id::new(("action_button", "색상 사용"));
    click_editor(&mut app, &ctx, use_color);
    assert_eq!(app.brush.color, before);
    assert!(
        app.tools.pinned_colors.pins().0.is_empty()
            && app.settings.swatches.is_some()
    );
    app.preferences_read_failed = false;
    click_editor(&mut app, &ctx, use_color);
    assert_eq!(app.brush.color, BLUE);
    assert_eq!(app.tools.pinned_colors.pins().0, [BLUE]);
    file["version"] = 47.into();
    file["tools"]["pinned_colors"] = serde_json::json!([GOLD, GOLD]);
    parfait_storage::save_preferences(&path, &file.to_string()).unwrap();
    app.restore_preferences();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), file.to_string());
}

fn variation(ctx: &egui::Context) -> (Rect, [usize; 2], Ink) {
    ctx.data(|d| d.get_temp(egui::Id::new("variation_grid"))).unwrap()
}
fn press(app: &mut Parfait, ctx: &egui::Context, key: egui::Key) {
    for pressed in [true, false] {
        editor_frame(
            app,
            ctx,
            vec![Event::Key {
                key,
                pressed,
                repeat: false,
                physical_key: None,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}
fn open_variation(app: &mut Parfait, ctx: &egui::Context, cmd: Command) {
    app.execute_command(cmd, ctx);
    assert!(app.settings.color_grid.is_some());
    assert!(app.command_disabled_reason(Command::ColorSet).is_some());
    for _ in 0..3 {
        editor_frame(app, ctx, vec![]);
    }
}

#[test]
fn intermediate_corners_size_keyboard_target_reset_and_cancel() {
    use egui::Key;
    let (_dir, mut app, ctx) = setup();
    app.tools.primary = GOLD;
    app.tools.secondary = BLUE;
    app.brush.color = GOLD;
    app.tools.pinned_colors.pins_mut().record(GOLD);
    app.tools.pinned_colors.add(false);
    app.tools.pinned_colors.pins_mut().0 = vec![RED];
    app.tools.recent_colors.record(BLUE);
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    assert!(Command::IntermediateColor.matches_search("색상보간"));
    assert!(Command::ApproximateColor.matches_search("colorvariations"));
    let cmd = Command::IntermediateColor;
    open_variation(&mut app, &ctx, cmd);
    assert_eq!(variation(&ctx).2, GOLD);
    press(&mut app, &ctx, Key::End);
    assert_eq!(variation(&ctx).2, BLUE);
    click_editor(
        &mut app,
        &ctx,
        egui::Id::new(("editor_corner", false, 3usize)),
    );
    assert_eq!(variation(&ctx).2, [0; 3]);
    click_editor(
        &mut app,
        &ctx,
        egui::Id::new(("editor_grid_pins", true, 0usize)),
    );
    assert_eq!(variation(&ctx).2, RED);
    click_editor(&mut app, &ctx, egui::Id::new(("variation_size", 5usize)));
    assert_eq!(variation(&ctx).1, [4, 4]);
    for _ in 0..2 {
        press(&mut app, &ctx, Key::ArrowLeft);
        press(&mut app, &ctx, Key::ArrowUp);
    }
    assert_eq!(variation(&ctx).1, [2, 2]);
    let mixed = [177, 146, 134];
    assert_eq!(variation(&ctx).2, mixed);
    click_editor(&mut app, &ctx, egui::Id::new(("variation_mode", true)));
    assert_eq!(variation(&ctx).2, mixed);
    assert_eq!(app.brush.color, GOLD);
    click_editor(&mut app, &ctx, egui::Id::new(("action_button", "초기화")));
    assert_eq!(variation(&ctx).1, [4, 4]);
    assert_eq!(variation(&ctx).2, GOLD);
    press(&mut app, &ctx, Key::Escape);
    assert!(!app.dialog_open());
    assert_eq!(app.brush.color, GOLD);
    app.tools.color_slot = 2;
    app.tools.front_color = 1;
    open_variation(&mut app, &ctx, cmd);
    assert_eq!(variation(&ctx).2, BLUE);
    click_editor(&mut app, &ctx, egui::Id::new(("variation_target", 0usize)));
    assert_eq!(app.tools.color_slot, 2);
    press(&mut app, &ctx, Key::Enter);
    assert!(!app.dialog_open());
    assert_eq!(app.tools.color_slot, 0);
    assert_eq!(
        (app.brush.color, app.tools.primary, app.tools.secondary),
        (BLUE, BLUE, BLUE)
    );
    assert_eq!(app.tools.pinned_colors.pins().0, [RED]);
    assert_eq!(app.tools.recent_colors.0, [BLUE]);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.state_id(), state);
}

#[test]
fn approximate_channel_range_drag_and_explicit_apply() {
    let (_dir, mut app, ctx) = setup();
    app.brush.color = BLUE;
    app.tools.secondary = GOLD;
    app.tools.recent_colors.record(RED);
    open_variation(&mut app, &ctx, Command::ApproximateColor);
    assert_eq!(variation(&ctx).2, BLUE);
    let click = |app: &mut Parfait, id| click_editor(app, &ctx, id);
    let bounds = |id| ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    let clip = bounds(egui::Id::new("variation_controls_clip"));
    let source = bounds(egui::Id::new(("editor_grid_recent", true, 0usize)));
    assert!(clip.contains(source.center()), "{clip:?} {source:?}");
    click(&mut app, egui::Id::new(("editor_grid_recent", true, 0usize)));
    assert_eq!(variation(&ctx).2, RED);
    click(&mut app, egui::Id::new(("axis", 0usize)));
    click(&mut app, egui::Id::new(("channel", 0usize, "초록 G")));
    let range = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new(("axis_range", 0usize))))
        .unwrap();
    let r = variation(&ctx).0;
    let drag = |app: &mut Parfait, from: Pos2, to: Pos2| {
        editor_frame(app, &ctx, vec![Event::PointerMoved(from)]);
        for (pressed, pos) in [(true, from), (false, to)] {
            if !pressed {
                editor_frame(app, &ctx, vec![Event::PointerMoved(to)]);
            }
            editor_frame(
                app,
                &ctx,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        editor_frame(app, &ctx, vec![]);
    };
    drag(&mut app, range.center(), range.right_center() - vec2(1., 0.));
    drag(&mut app, r.center(), r.right_center() - vec2(4., 0.));
    assert_eq!(variation(&ctx).1, [8, 4]);
    assert_eq!(variation(&ctx).2, [208, 255, 50]);
    click(&mut app, egui::Id::new(("variation_target", 1usize)));
    assert_eq!(app.tools.secondary, GOLD);
    click(&mut app, egui::Id::new(("action_button", "색상 적용")));
    assert!(!app.dialog_open());
    assert_eq!(app.brush.color, [208, 255, 50]);
    assert_eq!(
        (app.tools.color_slot, app.tools.primary, app.tools.secondary),
        (1, BLUE, [208, 255, 50])
    );
    assert_eq!(app.tools.recent_colors.0, [RED]);
}

#[test]
fn color_grid_short_and_narrow_viewports_keep_actions_inside() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    for i in 0..24 {
        app.tools.pinned_colors.pins_mut().0.push([i, 1, 3]);
        app.tools.recent_colors.record([0, i, 3]);
    }
    for (cmd, size) in [
        (Command::IntermediateColor, vec2(410., 520.)),
        (Command::ApproximateColor, vec2(960., 512.)),
    ] {
        app.execute_command(cmd, &ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        for _ in 0..4 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.color_grid_ui(ui.ctx()),
            );
            out.textures_delta.clear();
        }
        assert!(screen.contains_rect(variation(&ctx).0));
        let mut left = screen.right();
        for label in ["취소", "색상 적용", "초기화"] {
            let r = ctx
                .data(|d| {
                    d.get_temp::<Rect>(egui::Id::new(("action_button", label)))
                })
                .unwrap();
            assert!(
                screen.contains_rect(r) && r.right() <= left,
                "{cmd:?} {label} {r:?}"
            );
            left = r.left();
        }
        press(&mut app, &ctx, egui::Key::Escape);
    }
}

mod aco;
mod gpl;
mod mixing;
mod palette;
mod panel;
mod sets;
