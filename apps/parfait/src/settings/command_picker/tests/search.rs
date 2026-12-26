use super::*;
use crate::shortcuts::Chord;
use egui::{Event, ImeEvent, Key, Modifiers};

fn press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if key == Key::F {
            Modifiers::COMMAND
        } else {
            Modifiers::NONE
        },
    }
}

fn release(key: Key) -> Event {
    let mut event = press(key);
    if let Event::Key { pressed, .. } = &mut event {
        *pressed = false;
    }
    event
}

fn results(ctx: &egui::Context) -> (Vec<Command>, Option<usize>) {
    ctx.data(|d| {
        (
            d.get_temp(egui::Id::new("command_picker_candidates")).unwrap(),
            d.get_temp(egui::Id::new("command_picker_selected")).unwrap(),
        )
    })
}

#[test]
fn shortcut_or_alias_adds_one_command_to_draft_and_escape_clears_before_cancel()
{
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let chord = Chord::new(Key::J, true, true, true);
    app.keymap.assign(EditToneCurve, None, chord, true).unwrap();
    let original = app.options.clone();
    let artwork = app.documents.active_session.document.clone();
    app.execute_command(EditCommandBarSettings, &ctx);
    settle(&mut app, &ctx);
    let draft = |app: &Parfait| {
        app.settings.dialog.as_ref().unwrap().candidate.toolbar.clone()
    };
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text(chord.label())]);
    assert_eq!(results(&ctx), (vec![EditToneCurve], Some(0)));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(draft(&app).last(), Some(&EditToneCurve));
    assert_eq!(results(&ctx), (vec![], None));
    assert!(ctx.text_edit_focused());
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(draft(&app).len(), original.toolbar.len() + 1);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("Image size".into())]);
    assert_eq!(results(&ctx), (vec![EditResolution], Some(0)));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(draft(&app).last(), Some(&EditResolution));
    assert_eq!(app.options, original);
    assert_eq!(app.documents.active_session.document, artwork);
    key(&mut app, &ctx, Key::Escape, false);
    assert!(app.settings.dialog.as_ref().unwrap().filter.is_empty());
    assert!(ctx.text_edit_focused());
    key(&mut app, &ctx, Key::Escape, false);
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.options, original);
}

#[test]
fn command_results_follow_arrows_and_block_repeat_and_full_list() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.execute_command(Command::EditQuickSettings, &ctx);
    settle(&mut app, &ctx);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    for _ in 0..16 {
        frame(&mut app, &ctx, vec![press(Key::ArrowDown)]);
    }
    frame(&mut app, &ctx, vec![press(Key::ArrowUp)]);
    settle(&mut app, &ctx);
    let (list, selected) = results(&ctx);
    assert_eq!(selected, Some(14));
    let (row, enabled, clip) = target(&ctx, ("command_picker_add", list[14]));
    assert!(enabled && clip.expand(1.).contains_rect(row), "{row:?} {clip:?}");
    let draft = |app: &Parfait| {
        app.settings.dialog.as_ref().unwrap().candidate.quick.clone()
    };
    let before = draft(&app);
    // egui assigns repeat from consecutive key-downs until the key-up.
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    frame(&mut app, &ctx, vec![release(Key::Enter)]);
    assert_eq!(draft(&app).len(), before.len() + 1);
    assert_eq!(draft(&app).last(), Some(&list[14]));
    let full = Command::ALL[..16].to_vec();
    app.settings.dialog.as_mut().unwrap().candidate.quick = full.clone();
    frame(&mut app, &ctx, vec![Event::Text("곡선".into())]);
    assert_eq!(results(&ctx), (vec![Command::EditToneCurve], Some(0)));
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(draft(&app), full);
    assert!(!target(&ctx, ("command_picker_add", Command::EditToneCurve)).1);
}

#[test]
fn preferences_command_search_preserves_korean_composition_and_sidebar() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.options.clone();
    app.execute_command(Command::EditPreferences, &ctx);
    settle(&mut app, &ctx);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("command".into())]);
    settle(&mut app, &ctx);
    click(&mut app, &ctx, rect(&ctx, "command_picker_search"));
    let initial = results(&ctx);
    let preedit = |s: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: s.into(),
            active_range_chars: None,
        })
    };
    frame(&mut app, &ctx, vec![preedit("곡"), press(Key::ArrowDown)]);
    frame(
        &mut app,
        &ctx,
        vec![preedit("곡서"), press(Key::Escape), release(Key::Escape)],
    );
    assert_eq!(results(&ctx), initial);
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Ime(ImeEvent::Commit("곡선".into())),
            press(Key::Enter),
            release(Key::Enter),
        ],
    );
    settle(&mut app, &ctx);
    assert_eq!(results(&ctx), (vec![Command::EditToneCurve], Some(0)));
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.candidate.toolbar, original.toolbar);
    assert_eq!(draft.page, Page::Command);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("Image size".into())]);
    assert_eq!(results(&ctx), (vec![Command::EditResolution], Some(0)));
    key(&mut app, &ctx, Key::Enter, false);
    key(&mut app, &ctx, Key::Escape, false);
    let draft = app.settings.dialog.as_ref().unwrap();
    assert_eq!(draft.page, Page::Command);
    assert!(draft.filter.is_empty());
    assert_eq!(draft.candidate.toolbar.last(), Some(&Command::EditResolution));
    assert_eq!(app.options, original);
}

#[test]
fn cycle_search_uses_only_tools_and_refreshes_when_registration_is_undone() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let initial = app.options.cycle.clone();
    app.execute_command(Command::EditToolCycleSettings, &ctx);
    settle(&mut app, &ctx);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("Image Size".into())]);
    assert_eq!(results(&ctx), (vec![], None));
    key(&mut app, &ctx, Key::Enter, false);
    frame(&mut app, &ctx, vec![press(Key::F), release(Key::F)]);
    frame(&mut app, &ctx, vec![Event::Text("Eyedropper".into())]);
    let one = (vec![Command::ToolPicker], Some(0));
    assert_eq!(results(&ctx), one);
    key(&mut app, &ctx, Key::Enter, false);
    assert_eq!(results(&ctx), (vec![], None));
    click(&mut app, &ctx, rect(&ctx, "registered_undo"));
    assert_eq!(results(&ctx), one);
    assert_eq!(app.settings.dialog.as_ref().unwrap().candidate.cycle, initial);
    assert_eq!(app.options.cycle, initial);
}
