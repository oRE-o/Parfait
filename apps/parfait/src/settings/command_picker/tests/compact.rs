use super::*;
use Command::*;
use egui::{Context, Event, Id, Key, Rect, vec2};

fn setup(command: Command) -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    ctx.data_mut(|d| {
        d.insert_temp(Id::new("picker_test_screen"), vec2(410., 520.))
    });
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(command, &ctx);
    if command == EditPreferences {
        app.settings.dialog.as_mut().unwrap().page = Page::Command;
    }
    for _ in 0..4 {
        settle(&mut app, &ctx);
    }
    (dir, app, ctx)
}

fn layout(ctx: &Context, command: Command) {
    let (area, clip) = ctx
        .data(|d| d.get_temp::<(Rect, Rect)>(Id::new("command_picker_view")))
        .unwrap();
    assert!(
        clip.expand(2.).contains_rect(area),
        "{command:?}: {area:?} clipped by {clip:?}"
    );
    let undo = rect(ctx, "registered_undo");
    let reset = rect(ctx, "registered_reset");
    assert!(undo.right() < reset.left(), "{command:?} {undo:?} {reset:?}");
    for id in [
        "settings_accept",
        "settings_cancel",
        "command_picker_search",
        "registered_undo",
        "registered_reset",
    ] {
        assert!(
            ctx.content_rect().contains_rect(rect(ctx, id)),
            "{command:?} {id} {:?}",
            rect(ctx, id)
        );
    }
    assert!(area.bottom() < rect(ctx, "settings_accept").top());
}

fn list(app: &Parfait) -> Vec<Command> {
    let dialog = app.settings.dialog.as_ref().unwrap();
    match dialog.command {
        EditToolCycleSettings => dialog.candidate.cycle.clone(),
        EditQuickSettings => dialog.candidate.quick.clone(),
        _ => dialog.candidate.toolbar.clone(),
    }
}

#[test]
fn compact_picker_search_edit_reveal_undo_and_cancel() {
    for command in [
        EditPreferences,
        EditCommandBarSettings,
        EditQuickSettings,
        EditToolCycleSettings,
    ] {
        let (_dir, mut app, ctx) = setup(command);
        layout(&ctx, command);
        let options = app.options.clone();
        let original = list(&app);
        let (query, item) = if command == EditToolCycleSettings {
            ("Eyedropper", ToolPicker)
        } else {
            ("Image Size", EditResolution)
        };
        click(&mut app, &ctx, rect(&ctx, "command_picker_search"));
        frame(&mut app, &ctx, vec![Event::Text(query.into())]);
        settle(&mut app, &ctx);
        layout(&ctx, command);
        let add = target(&ctx, ("command_picker_add", item));
        pick(&mut app, &ctx, add);
        assert_eq!(list(&app).last(), Some(&item), "{command:?}");
        layout(&ctx, command);
        let count = list(&app).len();
        click(&mut app, &ctx, rect(&ctx, "command_picker_existing"));
        key(&mut app, &ctx, Key::Home, true);
        assert_eq!(list(&app).first(), Some(&item), "{command:?}");
        assert_eq!(list(&app).len(), count);
        let name = target(&ctx, ("registered", item));
        let down = target(&ctx, ("command_picker_action", item, "아래로 이동"));
        let up = target(&ctx, ("command_picker_action", item, "위로 이동"));
        let remove = target(&ctx, ("command_picker_action", item, "등록 해제"));
        assert!(
            name.0.right() < up.0.left()
                && up.0.right() < down.0.left()
                && down.0.right() < remove.0.left()
        );
        if matches!(command, EditCommandBarSettings | EditPreferences) {
            let divider = target(&ctx, ("registered_divider", item));
            assert!(
                name.0.right() < divider.0.left()
                    && divider.0.right() < up.0.left()
            );
            pick(&mut app, &ctx, divider);
            assert!(target(&ctx, ("registered_divider", item)).1);
        }
        pick(&mut app, &ctx, down);
        assert_eq!(list(&app)[1], item);
        pick(
            &mut app,
            &ctx,
            target(&ctx, ("command_picker_action", item, "등록 해제")),
        );
        assert_eq!(list(&app), original);
        click(&mut app, &ctx, rect(&ctx, "registered_undo"));
        assert_eq!(list(&app)[1], item);
        click(&mut app, &ctx, rect(&ctx, "registered_reset"));
        assert_eq!(list(&app), original);
        click(&mut app, &ctx, rect(&ctx, "registered_undo"));
        click(&mut app, &ctx, rect(&ctx, "settings_cancel"));
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options, options);
    }
}

#[test]
fn compact_picker_add_by_enter_and_save_with_shortcut() {
    let (dir, mut app, ctx) = setup(EditCommandBarSettings);
    let artwork = app.documents.active_session.document.clone();
    click(&mut app, &ctx, rect(&ctx, "command_picker_search"));
    frame(&mut app, &ctx, vec![Event::Text("곡선".into())]);
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(list(&app).last(), Some(&EditToneCurve));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(list(&app).len(), app.options.toolbar.len() + 1);
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.documents.active_session.document, artwork);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.toolbar.last(), Some(&EditToneCurve));
}

#[test]
fn compact_picker_category_and_search_filter_both_lists_without_changing_the_draft()
 {
    use crate::shortcuts::Category;
    let results = |ctx: &Context| {
        ctx.data(|d| {
            d.get_temp::<Vec<Command>>(Id::new("command_picker_candidates"))
        })
        .unwrap()
    };
    for command in [EditPreferences, EditQuickSettings, EditCommandBarSettings]
    {
        let (_dir, mut app, ctx) = setup(command);
        let original = list(&app);
        let category = |app: &mut Parfait, label: &str| {
            click(app, &ctx, rect(&ctx, "picker_category"));
            assert!(egui::Popup::is_any_open(&ctx));
            let item = ctx
                .data(|d| {
                    d.get_temp::<Rect>(Id::new(("picker_category_item", label)))
                })
                .unwrap();
            click(app, &ctx, item);
            assert!(!egui::Popup::is_any_open(&ctx));
            layout(&ctx, command);
        };
        category(&mut app, "파일");
        let files = results(&ctx);
        assert!(files.contains(&SaveAs));
        assert!(files.iter().all(|c| c.category() == Category::File));
        click(&mut app, &ctx, rect(&ctx, "command_picker_search"));
        frame(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
        settle(&mut app, &ctx);
        assert!(results(&ctx).is_empty());
        key(&mut app, &ctx, Key::Enter, false);
        assert_eq!(list(&app), original);
        click(&mut app, &ctx, rect(&ctx, "picker_clear_category"));
        assert_eq!(results(&ctx), [EditResolution]);
        category(&mut app, "편집");
        assert_eq!(results(&ctx), [EditResolution]);
        pick(
            &mut app,
            &ctx,
            target(&ctx, ("command_picker_add", EditResolution)),
        );
        assert_eq!(list(&app).last(), Some(&EditResolution));
        category(&mut app, "파일");
        assert!(results(&ctx).is_empty());
        click(&mut app, &ctx, rect(&ctx, "picker_clear_category"));
        click(&mut app, &ctx, rect(&ctx, "command_picker_existing"));
        assert_eq!(list(&app).len(), original.len() + 1);
        click(&mut app, &ctx, rect(&ctx, "registered_undo"));
        assert_eq!(list(&app), original);
        assert_eq!(results(&ctx), [EditResolution]);
        assert_eq!(app.settings.dialog.as_ref().unwrap().filter, "Image Size");
        click(&mut app, &ctx, rect(&ctx, "settings_cancel"));
        assert!(app.settings.dialog.is_none());
    }
    let (_dir, _app, ctx) = setup(EditToolCycleSettings);
    assert!(
        ctx.data(|d| d.get_temp::<Rect>(Id::new("picker_category"))).is_none()
    );
    assert!(results(&ctx).iter().all(|c| c.is_tool()));
}

#[test]
fn quick_menu_cannot_register_itself_but_legacy_entries_remain_removable() {
    for command in [EditQuickSettings, EditCommandBarSettings] {
        let (_dir, mut app, ctx) = setup(command);
        let results = || {
            ctx.data(|d| {
                d.get_temp::<Vec<Command>>(Id::new("command_picker_candidates"))
            })
            .unwrap()
        };
        assert_eq!(
            results().contains(&ShowQuickMenu),
            command == EditCommandBarSettings
        );
        if command == EditQuickSettings {
            app.settings.dialog.as_mut().unwrap().candidate.quick =
                vec![ShowQuickMenu];
            settle(&mut app, &ctx);
            pick(
                &mut app,
                &ctx,
                target(
                    &ctx,
                    ("command_picker_action", ShowQuickMenu, "등록 해제"),
                ),
            );
            assert!(list(&app).is_empty());
            assert!(!results().contains(&ShowQuickMenu));
        }
    }
}
