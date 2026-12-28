use super::*;
use crate::{app::Parfait, shortcuts::Command};
use parfait_core::Document;
use std::collections::VecDeque;

#[derive(Clone, Default)]
struct Backend {
    answers: VecDeque<Option<Vec<PathBuf>>>,
    calls: Vec<Kind>,
}
fn backend_id() -> Id {
    Id::new("test_native_picker_backend")
}
pub(crate) fn mock(ctx: &Context, answers: Vec<Option<Vec<PathBuf>>>) {
    ctx.data_mut(|d| {
        d.insert_temp(
            backend_id(),
            Backend { answers: answers.into(), calls: vec![] },
        )
    });
}
pub(super) fn answer(ctx: &Context, kind: Kind) -> Option<Vec<PathBuf>> {
    ctx.data_mut(|d| {
        let mut backend: Backend = d
            .get_temp(backend_id())
            .expect("Tests must inject picker answers; never open OS dialogs");
        backend.calls.push(kind);
        let selected = backend
            .answers
            .pop_front()
            .expect("Unexpected repeated native picker");
        d.insert_temp(backend_id(), backend);
        selected
    })
}
pub(crate) fn calls(ctx: &Context) -> Vec<Kind> {
    ctx.data(|d| d.get_temp::<Backend>(backend_id())).unwrap().calls
}
fn keys(key: egui::Key, shift: bool) -> Vec<egui::Event> {
    let modifiers = egui::Modifiers {
        command: true,
        mac_cmd: cfg!(target_os = "macos"),
        ctrl: !cfg!(target_os = "macos"),
        shift,
        ..Default::default()
    };
    vec![
        egui::Event::ModifiersChanged(modifiers),
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        },
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        },
    ]
}
fn frame(app: &mut Parfait, ctx: &Context, events: Vec<egui::Event>) {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    );
    out.textures_delta.clear();
}
fn fixture() -> (tempfile::TempDir, Parfait, Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    app.edit(|d| *d = Document::new(8, 6));
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}

#[test]
fn cancelled_picker_stops_the_input_batch_and_return_frame_then_fresh_input_works()
 {
    let (_dir, mut app, ctx) = fixture();
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let canvas: egui::Rect =
        ctx.data(|d| d.get_temp(Id::new("canvas_rect"))).unwrap();
    let point = canvas.center();
    app.navigation_tool = 1;
    frame(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    let pan = app.documents.active_session.view.pan;
    mock(&ctx, vec![None]);
    let events = keys(egui::Key::O, false)
        .into_iter()
        .chain(keys(egui::Key::O, false))
        .chain(keys(egui::Key::N, true))
        .chain([
            egui::Event::Paste("old dialog input".into()),
            egui::Event::PointerMoved(egui::pos2(480., 320.)),
            egui::Event::PointerButton {
                pos: egui::pos2(480., 320.),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ])
        .collect();
    frame(&mut app, &ctx, events);
    assert_eq!(calls(&ctx), [Kind::Files]);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(ctx.input(|i| i.events.is_empty()
        && !i.pointer.any_down()
        && i.keys_down.is_empty()
        && i.modifiers == egui::Modifiers::NONE));
    assert!(app.tabs.input_barrier);
    assert_eq!(app.documents.active_session.view.pan, pan);
    // Input queued while the OS returned is drained exactly at the boundary.
    frame(&mut app, &ctx, keys(egui::Key::N, true));
    assert_eq!(app.documents.active_session.document, before);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(point + egui::vec2(40., 0.))],
    );
    assert_eq!(
        app.documents.active_session.view.pan, pan,
        "movement must not resume after returning from the picker"
    );
    frame(&mut app, &ctx, keys(egui::Key::N, true));
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        before.layers.len() + 1
    );
    assert_eq!(calls(&ctx), [Kind::Files]);
}

#[test]
fn selected_open_and_save_results_are_applied_once_while_following_edits_are_dropped()
 {
    let (dir, mut app, ctx) = fixture();
    let original = app.documents.active_id().unwrap();
    let before = app.documents.active_session.document.clone();
    let source = dir.path().join("chosen.parfait");
    let source_doc = Document::new(7, 5);
    parfait_storage::Store::open(&source).unwrap().save(&source_doc).unwrap();
    let bytes = std::fs::read(&source).unwrap();
    mock(&ctx, vec![Some(vec![source.clone()])]);
    frame(
        &mut app,
        &ctx,
        keys(egui::Key::O, false)
            .into_iter()
            .chain(keys(egui::Key::N, true))
            .collect(),
    );
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(10);
    while app.documents.tab_order.len() < 2 {
        frame(&mut app, &ctx, vec![]);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(app.documents.get(original).unwrap().document, before);
    assert_eq!(app.documents.active_session.document.layers, source_doc.layers);
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    frame(&mut app, &ctx, vec![]);
    let target = app.documents.active_key().unwrap();
    let captured = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let destination = dir.path().join("saved.parfait");
    mock(&ctx, vec![Some(vec![destination.clone()])]);
    frame(
        &mut app,
        &ctx,
        keys(egui::Key::S, true)
            .into_iter()
            .chain(keys(egui::Key::N, true))
            .collect(),
    );
    app.recovery_runtime.as_ref().unwrap().worker.barrier();
    app.poll_source_saves();
    assert_eq!(calls(&ctx), [Kind::Save]);
    assert_eq!(app.documents.active_key(), Some(target));
    let mut renamed = captured.clone();
    renamed.name = "saved".into();
    renamed.touch();
    assert_eq!(app.documents.active_session.document, renamed);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(!app.documents.active_session.modified());
    let saved = parfait_storage::Store::open_read_only(&destination)
        .unwrap()
        .load()
        .unwrap()
        .unwrap();
    assert_eq!(saved.document.layers, captured.layers);
}

#[test]
fn palette_picker_discards_deferred_tail_and_root_aliases_without_retargeting_owner()
 {
    let (_dir, mut app, ctx) = fixture();
    let before = app.documents.active_session.document.clone();
    let child = crate::workspace::Palette::Color.viewport_id();
    ctx.set_embed_viewports(false);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        ui.ctx().show_viewport_deferred(
            child,
            egui::ViewportBuilder::default(),
            |_, _| {},
        );
    });
    out.textures_delta.clear();
    let mut input = egui::RawInput {
        viewport_id: child,
        events: keys(egui::Key::O, false)
            .into_iter()
            .chain(keys(egui::Key::N, true))
            .collect(),
        ..Default::default()
    };
    input.viewports.entry(child).or_default().parent = Some(ViewportId::ROOT);
    let mut out =
        ctx.run_ui(input, |ui| app.capture_palette_shortcuts(ui.ctx()));
    out.textures_delta.clear();
    mock(&ctx, vec![None]);
    frame(&mut app, &ctx, keys(egui::Key::N, true));
    assert_eq!(calls(&ctx), [Kind::Files]);
    assert_eq!(app.documents.active_session.document, before);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, keys(egui::Key::N, true));
    assert_eq!(
        app.documents.active_session.document.layers.len(),
        before.layers.len() + 1
    );
    // Ordinary edits still execute without a picker or a permanent focus lock.
    frame(&mut app, &ctx, vec![]);
    app.execute_command(Command::Undo, &ctx);
    assert_eq!(app.documents.active_session.document.layers, before.layers);
}

#[test]
fn output_shortcut_requires_fresh_confirmation_and_keeps_options_on_picker_cancel()
 {
    let (dir, mut app, ctx) = fixture();
    let dest = dir.path().join("시안.png");
    let before = app.documents.active_session.document.clone();
    mock(&ctx, vec![None, Some(vec![dest.clone()])]);
    app.execute_command(Command::SaveCopyPng, &ctx);
    app.exports.dialog.as_mut().unwrap().options.include_drafts = true;
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    let enter = || keys(egui::Key::Enter, false);
    // egui derives repeat from held keys. Hold Shift+Cmd/Ctrl+Enter,
    // then release just Shift before the next Enter event.
    let mut held = keys(egui::Key::Enter, true);
    held.pop();
    frame(&mut app, &ctx, held);
    assert!(calls(&ctx).is_empty(), "extra modifier");
    frame(&mut app, &ctx, enter());
    assert!(calls(&ctx).is_empty(), "held key");
    frame(
        &mut app,
        &ctx,
        std::iter::once(egui::Event::Ime(egui::ImeEvent::Commit(
            "그림".into(),
        )))
        .chain(enter())
        .collect(),
    );
    assert!(calls(&ctx).is_empty());
    frame(&mut app, &ctx, enter().into_iter().chain(enter()).collect());
    assert_eq!(calls(&ctx), [Kind::Save]);
    assert!(app.exports.dialog.as_ref().unwrap().options.include_drafts);
    frame(&mut app, &ctx, enter());
    assert_eq!(calls(&ctx), [Kind::Save]);
    assert!(!dest.exists());
    frame(&mut app, &ctx, vec![]);
    frame(
        &mut app,
        &ctx,
        enter().into_iter().chain(keys(egui::Key::N, true)).collect(),
    );
    assert_eq!(calls(&ctx), [Kind::Save, Kind::Save]);
    assert!(app.exports.dialog.is_none());
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.exports.pending.is_some() {
        assert!(std::time::Instant::now() < deadline);
        frame(&mut app, &ctx, vec![]);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(
        image::open(dest).unwrap().to_rgba8().into_raw(),
        before.composite()
    );
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.active_session.project.is_none());
}

#[test]
fn import_command_shortcut_opens_one_picker_and_keeps_artwork_on_cancel() {
    for key in [egui::Key::B, egui::Key::J] {
        let (_dir, mut app, ctx) = fixture();
        let before = app.documents.active_session.document.clone();
        let count = app.presets.len();
        let chord = crate::shortcuts::Chord::new(key, true, true, false);
        if key == egui::Key::J {
            app.keymap
                .assign(Command::ImportBrushes, None, chord, true)
                .unwrap();
        }
        assert_eq!(
            app.keymap.resolve(chord, None),
            Some(Command::ImportBrushes)
        );
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        assert!(
            app.command_tooltip(Command::ImportBrushes)
                .contains(&chord.label())
        );
        mock(&ctx, vec![None]);
        frame(&mut app, &ctx, [keys(key, true), keys(key, true)].concat());
        assert_eq!(calls(&ctx), [Kind::Files]);
        assert!(!app.tip_import.is_open());
        assert_eq!(app.presets.len(), count);
        assert_eq!(app.documents.active_session.document, before);
    }
}
