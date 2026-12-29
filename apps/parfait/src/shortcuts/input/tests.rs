use super::*;
use crate::{
    app::Parfait,
    shortcuts::{Chord, Command},
};

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        modifiers,
        pressed: true,
        repeat: false,
        physical_key: Some(key),
    }
}

fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<Event>) {
    frame_keys(app, ctx, events, true);
}
fn frame_keys(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
    release_keys: bool,
) {
    let events = events
        .into_iter()
        .flat_map(|event| {
            let release = if let Event::Key {
                key,
                modifiers,
                physical_key,
                pressed: true,
                ..
            } = event
            {
                release_keys.then_some(Event::Key {
                    key,
                    modifiers,
                    physical_key,
                    pressed: false,
                    repeat: false,
                })
            } else {
                None
            };
            std::iter::once(event).chain(release)
        })
        .collect();
    let mut output = ctx
        .run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            app.shortcuts(ui.ctx())
        });
    output.textures_delta.clear();
}

#[test]
fn clipboard_pairs_keep_exact_binding_order_once_and_empty_paste() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 6);
    let original = app.documents.active_session.document.clone();
    app.options.clipboard_read = false;
    app.options.clipboard_write = false;
    let ctx = egui::Context::default();
    let primary = Modifiers::COMMAND;
    for (key, command) in [
        (Key::C, Command::NewLayer),
        (Key::V, Command::Redo),
        (Key::X, Command::SelectAll),
    ] {
        app.keymap
            .assign(command, None, Chord::from_event(key, primary), true)
            .unwrap();
    }
    frame(
        &mut app,
        &ctx,
        vec![
            Event::Copy,
            key(Key::C, primary),
            key(Key::Z, primary),
            Event::Paste("not artwork".into()),
            key(Key::V, primary),
            Event::Cut,
            key(Key::X, primary),
            key(Key::D, primary),
        ],
    );
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        original.layers.len() + 1
    );
    assert!(app.documents.active_session.document.selection.is_none());
    assert!(
        ctx.input(|i| !i.events.iter().any(|event| matches!(
            event,
            Event::Copy
                | Event::Cut
                | Event::Paste(_)
                | Event::Key { pressed: true, .. }
        ))),
        "semantic and raw commands are consumed once"
    );

    // Exact shifted binding wins over the canonical Copy owner.
    let shifted = Modifiers { shift: true, ..primary };
    app.keymap
        .assign(
            Command::SelectAll,
            None,
            Chord::from_event(Key::C, shifted),
            true,
        )
        .unwrap();
    frame(&mut app, &ctx, vec![Event::Copy, key(Key::C, shifted)]);
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(parfait_core::MaskCoverage::Uniform(255))
    );
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        original.layers.len() + 1
    );

    // A Windows alias retains its own binding even in portable metadata tests.
    let control = Modifiers { ctrl: true, ..Modifiers::NONE };
    app.keymap
        .assign(
            Command::Deselect,
            None,
            Chord::from_event(Key::Insert, control),
            true,
        )
        .unwrap();
    frame(&mut app, &ctx, vec![Event::Copy, key(Key::Insert, control)]);
    assert!(app.documents.active_session.document.selection.is_none());

    app.keymap
        .assign(
            Command::NewLayer,
            None,
            Chord::from_event(Key::V, primary),
            true,
        )
        .unwrap();
    // Native Paste can have no semantic event (image-only or empty clipboard).
    frame_keys(&mut app, &ctx, vec![key(Key::V, primary)], false);
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        original.layers.len() + 2
    );
    let mut repeated = key(Key::V, primary);
    if let Event::Key { repeat, .. } = &mut repeated {
        *repeat = true;
    }
    frame_keys(&mut app, &ctx, vec![repeated], false);
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        original.layers.len() + 2,
        "held nonrepeatable command"
    );

    // Semantic-only input still resolves the canonical binding, in sequence.
    frame(&mut app, &ctx, vec![Event::Copy, Event::Cut]);
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        original.layers.len() + 3
    );
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(parfait_core::MaskCoverage::Uniform(255))
    );
    let before = app.documents.active_session.document.clone();
    app.keymap.remove(Command::NewLayer, Chord::from_event(Key::C, primary));
    frame(&mut app, &ctx, vec![Event::Copy, key(Key::C, primary)]);
    assert_eq!(app.documents.active_session.document, before);
    assert!(!ctx.input(|input| input.events.iter().any(|event| matches!(
        event,
        Event::Copy | Event::Key { pressed: true, .. }
    ))));
}

#[test]
fn text_clipboard_aliases_cut_and_paste_once_without_global_edits() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let original = app.documents.active_session.document.clone();
    app.options.clipboard_read = false;
    app.options.clipboard_write = false;
    let ctx = egui::Context::default();
    let mut text = "abcd".to_owned();
    let id = egui::Id::new("clipboard-text-owner");
    let mut run = |events: Vec<Event>, selection: Option<(usize, usize)>| {
        let mut output =
            ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                app.shortcuts(ui.ctx());
                let mut field =
                    egui::TextEdit::singleline(&mut text).id(id).show(ui);
                field.response.request_focus();
                if let Some((a, b)) = selection {
                    field.state.cursor.set_char_range(Some(
                        egui::text::CCursorRange::two(
                            egui::text::CCursor::new(a),
                            egui::text::CCursor::new(b),
                        ),
                    ));
                    field.state.store(ui.ctx(), id);
                }
            });
        output.textures_delta.clear();
        (text.clone(), output.platform_output.commands)
    };
    run(vec![], Some((1, 3)));
    let (text, commands) =
        run(vec![Event::Cut, key(Key::Delete, Modifiers::SHIFT)], None);
    assert_eq!(
        text, "ad",
        "raw Shift+Delete must not delete a second character"
    );
    assert_eq!(
        commands
            .iter()
            .filter(
                |c| matches!(c, egui::OutputCommand::CopyText(t) if t == "bc")
            )
            .count(),
        1
    );
    let (text, commands) = run(
        vec![Event::Paste("한글".into()), key(Key::V, Modifiers::COMMAND)],
        Some((1, 3)),
    );
    assert_eq!(text, "a한글d");
    assert!(commands.is_empty());
    let (text, commands) =
        run(vec![Event::Copy, key(Key::C, Modifiers::COMMAND)], None);
    assert_eq!(text, "a한글d");
    assert_eq!(
        commands
            .iter()
            .filter(
                |c| matches!(c, egui::OutputCommand::CopyText(t) if t == "한글")
            )
            .count(),
        1
    );
    assert_eq!(app.documents.active_session.document, original);
}

#[test]
fn ink_keys_follow_live_brush_without_a_palette_and_keep_clipboard_bindings() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    let doc = app.documents.active_session.document.clone();
    let main = [3, 88, 255];
    let sub = [220, 11, 99];
    app.brush.color = main;
    app.tools.secondary = sub;
    app.hide_panels = true;
    for (press, slot, ink) in [
        (Key::X, 1, sub),
        (Key::C, 2, sub),
        (Key::C, 1, sub),
        (Key::C, 2, sub),
        (Key::X, 0, main),
    ] {
        frame(&mut app, &ctx, vec![key(press, Modifiers::NONE)]);
        assert_eq!((app.tools.color_slot, app.brush.color), (slot, ink));
        assert_eq!((app.tools.primary, app.tools.secondary), (main, sub));
        assert_eq!(
            app.command_selected(Command::ToggleTransparentInk),
            slot == 2
        );
        assert!(app.spring_tool.is_none());
    }
    for (letter, command) in
        [(Key::C, Command::EditCopy), (Key::X, Command::EditCut)]
    {
        assert_eq!(
            app.keymap.resolve(Chord::new(letter, true, false, false), None),
            Some(command)
        );
    }
    assert_eq!(app.documents.active_session.document, doc);
    assert!(app.begin_canvas_stroke(parfait_core::Point {
        x: 1.,
        y: 2.,
        pressure: 1.
    }));
    frame(&mut app, &ctx, vec![key(Key::X, Modifiers::NONE)]);
    assert_eq!(app.tools.color_slot, 0);
    assert!(
        app.command_disabled_reason(Command::ToggleTransparentInk).is_some()
    );
}
