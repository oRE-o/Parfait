use super::*;
use crate::{app::Parfait, settings::preferences_ui::Page};

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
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
        ]
        {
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
