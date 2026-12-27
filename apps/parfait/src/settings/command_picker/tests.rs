use super::*;
use crate::{app::Parfait, settings::preferences_ui::Page};

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let size = ctx
        .data(|d| d.get_temp::<egui::Vec2>(egui::Id::new("picker_test_screen")))
        .unwrap_or(egui::vec2(960., 640.));
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                size,
            )),
            events,
            ..Default::default()
        },
        |ui| app.settings_ui(ui.ctx()),
    );
    out.textures_delta.clear();
}
fn settle(app: &mut Parfait, ctx: &egui::Context) {
    // egui applies the scroll target after constructing that frame's content UI.
    // The following frame renders its new offset, even with animation disabled.
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
}
fn target(
    ctx: &egui::Context,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> (egui::Rect, bool, egui::Rect) {
    ctx.data(|data| data.get_temp(egui::Id::new(id))).unwrap()
}
fn click(app: &mut Parfait, ctx: &egui::Context, rect: egui::Rect) {
    assert!(ctx.content_rect().contains_rect(rect), "off-screen {rect:?}");
    let pos = rect.center();
    frame(
        app,
        ctx,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    frame(
        app,
        ctx,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    settle(app, ctx);
}
fn pick(
    app: &mut Parfait,
    ctx: &egui::Context,
    target: (egui::Rect, bool, egui::Rect),
) {
    assert!(
        target.2.expand(1.).contains_rect(target.0),
        "clipped target {:?} in {:?}",
        target.0,
        target.2
    );
    click(app, ctx, target.0);
}
fn escape(app: &mut Parfait, ctx: &egui::Context) {
    frame(
        app,
        ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
}

#[test]
fn localized_picker_search_order_limits_apply_cancel_and_restart_use_real_widgets()
 {
    use unicode_normalization::UnicodeNormalization;
    for settings in [Command::EditCommandBarSettings, Command::EditPreferences]
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document =
            parfait_core::Document::new(4, 4);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        // Widget hit targets are sampled after programmatic scroll has settled.
        ctx.global_style_mut(|style| {
            style.scroll_animation = egui::style::ScrollAnimation::none();
            style.animation_time = 0.;
        });
        let before = app.options.clone();
        let keys = app.keymap.clone();
        let artwork = app.documents.active_session.document.clone();
        app.execute_command(settings, &ctx);
        if settings == Command::EditPreferences {
            app.settings.dialog.as_mut().unwrap().page = Page::Command;
        }
        for (query, expected) in [
            ("곡선".nfd().collect::<String>(), Command::EditToneCurve),
            ("IMAGE size".into(), Command::EditResolution),
            ("클립 보드".nfd().collect(), Command::NewFromClipboard),
            ("NEW FROM CLIPBOARD".into(), Command::NewFromClipboard),
        ] {
            app.settings.dialog.as_mut().unwrap().filter = query;
            settle(&mut app, &ctx);
            let candidates = ctx
                .data(|d| {
                    d.get_temp::<Vec<Command>>(egui::Id::new(
                        "command_picker_candidates",
                    ))
                })
                .unwrap();
            assert_eq!(candidates, [expected]);
            for id in
                ["command_picker_search", "settings_accept", "settings_cancel"]
            {
                let rect = ctx
                    .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(id)))
                    .unwrap();
                assert!(
                    ctx.content_rect().contains_rect(rect),
                    "{settings:?}: {id} {rect:?}"
                );
            }
        }
        let first = target(
            &ctx,
            ("command_picker_action", Command::NewDrawing, "위로 이동"),
        );
        assert!(!first.1);
        let add =
            target(&ctx, ("command_picker_add", Command::NewFromClipboard));
        assert!(add.1);
        pick(&mut app, &ctx, add);
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.toolbar.last(),
            Some(&Command::NewFromClipboard)
        );
        assert_eq!(app.options, before);
        let down = target(
            &ctx,
            ("command_picker_action", Command::NewFromClipboard, "아래로 이동"),
        );
        let up = target(
            &ctx,
            ("command_picker_action", Command::NewFromClipboard, "위로 이동"),
        );
        assert!(!down.1);
        assert!(up.1);
        let first = target(
            &ctx,
            ("command_picker_action", Command::NewDrawing, "위로 이동"),
        );
        assert_eq!(first.0.left(), up.0.left());
        pick(&mut app, &ctx, up);
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.toolbar[5],
            Command::NewFromClipboard
        );
        let remove = target(
            &ctx,
            ("command_picker_action", Command::NewFromClipboard, "등록 해제"),
        );
        pick(&mut app, &ctx, remove);
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.toolbar,
            before.toolbar
        );
        let add =
            target(&ctx, ("command_picker_add", Command::NewFromClipboard));
        pick(&mut app, &ctx, add);
        let expected = app.settings.dialog.as_ref().unwrap().candidate.clone();
        let accept = ctx
            .data(|d| {
                d.get_temp::<egui::Rect>(egui::Id::new("settings_accept"))
            })
            .unwrap();
        click(&mut app, &ctx, accept);
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options, expected);
        assert!(app.keymap == keys);
        assert_eq!(app.documents.active_session.document, artwork);
        app.execute_command(Command::EditQuickSettings, &ctx);
        app.settings.dialog.as_mut().unwrap().filter = "없는명령표본".into();
        settle(&mut app, &ctx);
        assert!(
            ctx.data(|d| d.get_temp::<Vec<Command>>(egui::Id::new(
                "command_picker_candidates"
            )))
            .unwrap()
            .is_empty()
        );
        app.settings.dialog.as_mut().unwrap().filter = "".into();
        settle(&mut app, &ctx);
        let remove = target(
            &ctx,
            ("command_picker_action", Command::ToolInk, "등록 해제"),
        );
        pick(&mut app, &ctx, remove);
        escape(&mut app, &ctx);
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options, expected);
        app.execute_command(Command::EditCommandBarSettings, &ctx);
        let draft = app.settings.dialog.as_mut().unwrap();
        draft.candidate.toolbar = Command::ALL[..16].to_vec();
        draft.filter = "클립보드".into();
        settle(&mut app, &ctx);
        let add =
            target(&ctx, ("command_picker_add", Command::NewFromClipboard));
        assert!(!add.1);
        pick(&mut app, &ctx, add);
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.toolbar.len(),
            16
        );
        escape(&mut app, &ctx);
        app.execute_command(Command::EditToolCycleSettings, &ctx);
        let draft = app.settings.dialog.as_mut().unwrap();
        draft.candidate.cycle = vec![Command::ToolInk];
        draft.filter = "클립보드".into();
        settle(&mut app, &ctx);
        assert!(
            ctx.data(|d| d.get_temp::<Vec<Command>>(egui::Id::new(
                "command_picker_candidates"
            )))
            .unwrap()
            .is_empty()
        );
        let remove = target(
            &ctx,
            ("command_picker_action", Command::ToolInk, "등록 해제"),
        );
        assert!(!remove.1);
        pick(&mut app, &ctx, remove);
        assert_eq!(
            app.settings.dialog.as_ref().unwrap().candidate.cycle,
            [Command::ToolInk]
        );
        escape(&mut app, &ctx);
        assert_eq!(app.options, expected);
        assert_eq!(app.documents.active_session.document, artwork);
        drop(app);
        let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        assert_eq!(app.options, expected);
        assert!(app.keymap == keys);
    }
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

fn key(app: &mut Parfait, ctx: &egui::Context, key: egui::Key, shift: bool) {
    let modifiers = egui::Modifiers { shift, ..Default::default() };
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![egui::Event::Key {
                key,
                pressed,
                modifiers,
                physical_key: None,
                repeat: false,
            }],
        );
    }
    settle(app, ctx);
}

fn rect(ctx: &egui::Context, id: &str) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(id))).unwrap()
}

#[test]
fn registered_commands_drag_preview_cancel_move_keyboard_restore_and_save() {
    use Command::*;
    use egui::{Event::PointerMoved, Key};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    app.execute_command(EditCommandBarSettings, &ctx);
    settle(&mut app, &ctx);
    let draft = |app: &Parfait| {
        app.settings.dialog.as_ref().unwrap().candidate.toolbar.clone()
    };
    let first = target(&ctx, ("registered", NewDrawing)).0.center();
    let third = target(&ctx, ("registered", SaveProject)).0;
    let dest = third.center() + egui::vec2(0., 6.);
    let drag = |app: &mut Parfait| {
        frame(app, &ctx, vec![PointerMoved(first), pointer(first, true)]);
        frame(app, &ctx, vec![PointerMoved(dest)]);
        let (source, to, line) = ctx
            .data(|d| {
                d.get_temp::<(usize, usize, f32)>(egui::Id::new(
                    "registered_drop",
                ))
            })
            .unwrap();
        assert_eq!((source, to), (0, 2));
        assert!((line - third.bottom()).abs() <= 2.);
        assert_eq!(draft(app), original.toolbar);
    };
    drag(&mut app);
    escape(&mut app, &ctx);
    frame(&mut app, &ctx, vec![pointer(dest, false)]);
    assert_eq!(draft(&app), original.toolbar);
    drag(&mut app);
    frame(&mut app, &ctx, vec![pointer(dest, false)]);
    settle(&mut app, &ctx);
    assert_eq!(draft(&app)[..3], [OpenProject, SaveProject, NewDrawing]);
    assert_eq!(app.options, original);
    key(&mut app, &ctx, Key::ArrowUp, true);
    assert_eq!(draft(&app)[..3], [OpenProject, NewDrawing, SaveProject]);
    key(&mut app, &ctx, Key::ArrowDown, false);
    key(&mut app, &ctx, Key::End, true);
    assert_eq!(draft(&app).last(), Some(&SaveProject));
    key(&mut app, &ctx, Key::Delete, false);
    assert!(!draft(&app).contains(&SaveProject));
    let changed = draft(&app);
    click(&mut app, &ctx, rect(&ctx, "registered_reset"));
    assert_eq!(draft(&app), original.toolbar);
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    assert_eq!(draft(&app), changed);
    assert_eq!(app.options, original);
    click(&mut app, &ctx, rect(&ctx, "settings_accept"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options.toolbar, changed);
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.options.toolbar, changed);
    assert_eq!(app.options.cycle, original.cycle);
    assert_eq!(app.options.quick, original.quick);
    // Only a real command bar click after applying the draft runs the command.
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let bar = |app: &mut Parfait, events| {
        let mut out = ctx
            .run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                app.top_panel(ui)
            });
        out.textures_delta.clear();
    };
    bar(&mut app, vec![]);
    bar(&mut app, vec![]);
    let pos = |command| {
        ctx.data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new(("command_icon", command)))
        })
        .unwrap()
        .center()
    };
    let new = pos(NewDrawing);
    assert!(pos(OpenProject).x < new.x);
    assert!(!app.confirm_new);
    bar(&mut app, vec![PointerMoved(new), pointer(new, true)]);
    bar(&mut app, vec![pointer(new, false)]);
    assert!(app.confirm_new);
}

#[test]
fn registered_commands_drag_scroll_outside_and_cycle_minimum() {
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.options.clone();
    app.execute_command(EditQuickSettings, &ctx);
    let long = Command::ALL[..16].to_vec();
    app.settings.dialog.as_mut().unwrap().candidate.quick = long.clone();
    settle(&mut app, &ctx);
    let (r, _, clip) = target(&ctx, ("registered", long[0]));
    let pos = r.center();
    let edge = egui::pos2(pos.x, clip.bottom() - 6.);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(pos), pointer(pos, true)],
    );
    frame(&mut app, &ctx, vec![egui::Event::PointerMoved(edge)]);
    for _ in 0..10 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(target(&ctx, ("registered", long[0])).0.top() < r.top() - 5.);
    let outside = rect(&ctx, "command_picker_search").center();
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(outside), pointer(outside, false)],
    );
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate.quick, long);
    click(&mut app, &ctx, rect(&ctx, "registered_reset"));
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.quick,
        original.quick
    );
    escape(&mut app, &ctx);
    app.execute_command(EditToolCycleSettings, &ctx);
    app.settings.dialog.as_mut().unwrap().candidate.cycle = vec![ToolInk];
    settle(&mut app, &ctx);
    pick(&mut app, &ctx, target(&ctx, ("registered", ToolInk)));
    key(&mut app, &ctx, egui::Key::Delete, false);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.cycle,
        [ToolInk]
    );
    click(&mut app, &ctx, rect(&ctx, "registered_reset"));
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.cycle,
        original.cycle
    );
    escape(&mut app, &ctx);
    assert_eq!(app.options, original);
}

mod compact;
mod search;

#[test]
fn toolbar_dividers_follow_commands_undo_reset_cancel_and_reopen() {
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.options.clone();
    let draft =
        |app: &Parfait| app.settings.dialog.as_ref().unwrap().candidate.clone();
    app.execute_command(EditCommandBarSettings, &ctx);
    settle(&mut app, &ctx);
    let (divider, active, clip) =
        target(&ctx, ("registered_divider", OpenProject));
    assert!(!active && clip.contains_rect(divider));
    let name = target(&ctx, ("registered", OpenProject)).0;
    let up =
        target(&ctx, ("command_picker_action", OpenProject, "위로 이동")).0;
    assert!(name.right() < divider.left() && divider.right() < up.left());
    click(&mut app, &ctx, divider);
    assert!(target(&ctx, ("registered_divider", OpenProject)).1);
    let added = draft(&app);
    assert_eq!(added.toolbar_dividers, [OpenProject, SaveProject, Redo]);
    key(&mut app, &ctx, egui::Key::ArrowUp, true);
    assert_eq!(draft(&app).toolbar[0], OpenProject);
    assert_eq!(draft(&app).toolbar_dividers, added.toolbar_dividers);
    key(&mut app, &ctx, egui::Key::Space, false);
    assert_eq!(draft(&app).toolbar_dividers, before.toolbar_dividers);
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    let moved = draft(&app);
    assert_eq!(moved.toolbar_dividers, added.toolbar_dividers);
    click(&mut app, &ctx, rect(&ctx, "registered_reset"));
    assert_eq!(draft(&app), before);
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    assert_eq!(draft(&app), moved);
    let remove =
        target(&ctx, ("command_picker_action", OpenProject, "등록 해제"));
    pick(&mut app, &ctx, remove);
    assert!(!draft(&app).toolbar_dividers.contains(&OpenProject));
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    assert_eq!(draft(&app), moved);
    assert_eq!(app.options, before);
    click(&mut app, &ctx, rect(&ctx, "settings_accept"));
    assert_eq!(app.options, moved);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, moved);
    app.execute_command(EditPreferences, &ctx);
    app.settings.dialog.as_mut().unwrap().page = Page::Command;
    settle(&mut app, &ctx);
    let (divider, active, _) =
        target(&ctx, ("registered_divider", OpenProject));
    assert!(active);
    click(&mut app, &ctx, divider);
    assert_eq!(draft(&app).toolbar_dividers, before.toolbar_dividers);
    escape(&mut app, &ctx);
    assert_eq!(app.options, moved);
}

#[test]
fn group_buttons_join_split_reorder_undo_reset_and_reopen() {
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.options.clone();
    let draft =
        |app: &Parfait| app.settings.dialog.as_ref().unwrap().candidate.clone();
    let toggle = |app: &mut Parfait, c| {
        let (button, _, clip) = target(&ctx, ("registered_group", c));
        assert!(clip.contains_rect(button));
        click(app, &ctx, button);
    };
    app.execute_command(EditCommandBarSettings, &ctx);
    settle(&mut app, &ctx);
    toggle(&mut app, OpenProject);
    assert_eq!(draft(&app).toolbar_groups, [vec![NewDrawing, OpenProject]]);
    key(&mut app, &ctx, egui::Key::Space, true);
    assert_eq!(draft(&app), before);
    toggle(&mut app, OpenProject);
    toggle(&mut app, SaveProject);
    key(&mut app, &ctx, egui::Key::ArrowUp, true);
    assert_eq!(
        draft(&app).toolbar_groups,
        [vec![NewDrawing, SaveProject, OpenProject]]
    );
    key(&mut app, &ctx, egui::Key::Delete, false);
    assert_eq!(draft(&app).toolbar_groups, [vec![NewDrawing, OpenProject]]);
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    let grouped = draft(&app);
    assert_eq!(
        grouped.toolbar_groups,
        [vec![NewDrawing, SaveProject, OpenProject]]
    );
    click(&mut app, &ctx, rect(&ctx, "registered_reset"));
    assert_eq!(draft(&app), before);
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    assert_eq!(draft(&app), grouped);
    assert_eq!(app.options, before);
    click(&mut app, &ctx, rect(&ctx, "settings_accept"));
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options, grouped);
    app.execute_command(EditCommandBarSettings, &ctx);
    settle(&mut app, &ctx);
    toggle(&mut app, SaveProject);
    assert_eq!(draft(&app).toolbar_groups, [vec![SaveProject, OpenProject]]);
    escape(&mut app, &ctx);
    assert_eq!(app.options, grouped);
}

#[test]
fn command_bar_visibility_draft_cancel_apply_and_reopen_from_hidden() {
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let before = app.options.clone();
    for cancel in [true, false] {
        app.execute_command(EditCommandBarSettings, &ctx);
        settle(&mut app, &ctx);
        click(&mut app, &ctx, rect(&ctx, "command_bar_visible"));
        assert!(
            !app.settings.dialog.as_ref().unwrap().candidate.show_command_bar
        );
        assert_eq!(app.options, before);
        click(
            &mut app,
            &ctx,
            rect(
                &ctx,
                if cancel { "settings_cancel" } else { "settings_accept" },
            ),
        );
        assert_eq!(app.options.show_command_bar, cancel);
    }
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.command_selected(ShowCommandBar));
    app.execute_command(EditPreferences, &ctx);
    app.settings.dialog.as_mut().unwrap().page = Page::Command;
    settle(&mut app, &ctx);
    click(&mut app, &ctx, rect(&ctx, "command_bar_visible"));
    click(&mut app, &ctx, rect(&ctx, "settings_accept"));
    assert_eq!(app.options, before);
}

#[test]
fn command_rows_keep_icons_and_separate_shortcuts_when_registered() {
    use crate::settings::command_row::{Purpose, command_icon};
    use Command::*;
    use egui::{Id, Rect};
    for dialog in [EditQuickSettings, EditCommandBarSettings] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.execute_command(dialog, &ctx);
        app.settings.dialog.as_mut().unwrap().filter = "Save As".into();
        settle(&mut app, &ctx);
        let verify = |purpose, rect: Rect| {
            let (icon, slot) = ctx
                .data(|d| {
                    d.get_temp::<(crate::widgets::Icon, Rect)>(Id::new((
                        "command_row_icon",
                        purpose,
                        SaveAs,
                    )))
                })
                .unwrap();
            assert_eq!(Some(icon), command_icon(SaveAs));
            assert!(rect.contains_rect(slot));
            let (end, start) = ctx
                .data(|d| {
                    d.get_temp::<(f32, f32)>(Id::new((
                        "command_row_key",
                        purpose,
                        SaveAs,
                    )))
                })
                .unwrap();
            assert!(
                slot.right() < end
                    && end + 10. <= start
                    && start < rect.right()
            );
        };
        let add = target(&ctx, ("command_picker_add", SaveAs)).0;
        verify(Purpose::Add, add);
        click(&mut app, &ctx, add);
        settle(&mut app, &ctx);
        verify(Purpose::Registered, target(&ctx, ("registered", SaveAs)).0);
        assert!(!app.options.quick.contains(&SaveAs));
        assert!(!app.options.toolbar.contains(&SaveAs));
    }
    for (panel, action) in [
        (PaletteColor, ColorSettings),
        (PaletteBrushes, ToolInk),
        (PaletteQuickAccess, ShowQuickMenu),
        (PaletteWorkInfo, About),
        (PaletteSliders, PaletteAlignment),
    ] {
        assert_ne!(
            command_icon(panel).unwrap().glyph(),
            command_icon(action).unwrap().glyph()
        );
    }
}
