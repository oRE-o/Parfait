use super::*;
use crate::{
    shortcuts::{Chord, Command},
    tools::ToolCategory,
};
use egui::{Event, ImeEvent, Key};

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}

#[test]
fn rename_preserves_slots_unsaved_edits_and_category_through_restart() {
    let (dir, mut app, ctx) = setup();
    let command = Command::BrushPreset(0);
    let chord = Chord::new(Key::F8, false, false, false);
    app.keymap.assign(command, None, chord, false).unwrap();
    app.options.quick = vec![command];
    app.options.toolbar = vec![Command::Undo, command];
    app.options.toolbar_groups = vec![app.options.toolbar.clone()];
    app.options.toolbar_dividers = vec![command];
    app.presets[0].favorite = true;
    let original = app.presets[0].clone();
    app.tools.assign(original.name.clone(), ToolCategory::Move);
    app.tools.category = ToolCategory::Move;
    app.select_preset(0);
    app.brush.size = 45.;
    app.remember_brush();
    let art = app.documents.active_session.document.clone();
    app.begin_brush_name(Some(0), &ctx);
    let mut draft = app.brush_library.naming.take().unwrap();
    for bad in
        [" ", "Round pen", "Dotted pen", "점선펜", " 매\n직 ", &"가".repeat(33)]
    {
        draft.text = bad.into();
        assert!(!app.apply_brush_name(&draft));
        assert!(app.presets[0] == original);
    }
    draft.text = "  마이 펜  ".into();
    assert!(app.apply_brush_name(&draft), "{:?}", app.error);
    assert!(
        app.brush_library.remembered.iter().any(|(_, _, n, _)| n == "마이 펜")
    );
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.tip_name, "마이 펜");
    assert_eq!(app.brush.size, 45.);
    assert!(app.presets[0].brush == original.brush);
    assert_eq!(app.tools.preset_category(&app.presets[0]), ToolCategory::Move);
    assert!(app.presets[0].favorite);
    assert_eq!(app.keymap.resolve(chord, None), Some(command));
    assert!(app.keymap.label(command).contains("마이 펜"));
    assert_eq!(app.options.quick, [command]);
    assert_eq!(app.options.toolbar_groups, [vec![Command::Undo, command]]);
    assert_eq!(app.options.toolbar_dividers, [command]);
    app.choose_tool_category(ToolCategory::Move);
    assert_eq!(app.navigation_tool, 0);
    assert_eq!(app.tip_name, "마이 펜");
}

#[test]
fn save_as_copies_live_settings_and_rolls_back_write_failure() {
    let (dir, mut app, ctx) = setup();
    app.select_preset(0);
    let original = app.presets.clone();
    app.brush.size = 59.;
    app.persist_preferences(true);
    let path = dir.path().join("preferences.sqlite");
    let backup = dir.path().join("saved");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    for index in [None, Some(0)] {
        app.begin_brush_name(index, &ctx);
        let mut draft = app.brush_library.naming.take().unwrap();
        draft.text = "수채 펜".into();
        assert!(!app.apply_brush_name(&draft));
        assert!(app.error.take().is_some());
        assert_eq!(app.tip_name, original[0].name);
        assert!(app.presets == original);
    }
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    app.begin_brush_name(None, &ctx);
    let mut draft = app.brush_library.naming.take().unwrap();
    draft.text = "수채 펜".into();
    assert!(app.apply_brush_name(&draft));
    assert_eq!(app.tip_name, "수채 펜");
    assert!(app.presets[..original.len()] == original);
    assert_eq!(app.presets.last().unwrap().brush.size, 59.);
    while app.presets.len() < 64 {
        app.presets.push(original[0].clone());
    }
    app.begin_brush_name(None, &ctx);
    let full = app.brush_library.naming.take().unwrap();
    assert!(!app.apply_brush_name(&full));
}

#[test]
fn ime_enter_and_escape_never_commit_a_partial_rename() {
    let (_dir, mut app, ctx) = setup();
    let original = app.tip_name.clone();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.brush_name_ui(ui.ctx()),
        );
        out.textures_delta.clear();
    };
    let key = |key, pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Default::default(),
    };
    for finish in [Key::Escape, Key::Enter] {
        app.begin_brush_name(Some(0), &ctx);
        for _ in 0..4 {
            frame(&mut app, vec![]);
        }
        frame(
            &mut app,
            vec![Event::Ime(ImeEvent::Preedit {
                text: "ㅂ".into(),
                active_range_chars: None,
            })],
        );
        frame(
            &mut app,
            vec![
                Event::Ime(ImeEvent::Commit("별빛 펜".into())),
                key(Key::Enter, true),
                key(Key::Enter, false),
            ],
        );
        assert!(app.dialog_open());
        assert_eq!(app.tip_name, original);
        assert_eq!(app.brush_library.naming.as_ref().unwrap().text, "별빛 펜");
        frame(&mut app, vec![key(finish, true), key(finish, false)]);
        assert!(!app.dialog_open());
        assert_eq!(
            app.tip_name,
            if finish == Key::Escape {
                original.as_str()
            } else {
                "별빛 펜"
            }
        );
        frame(&mut app, vec![]);
    }
}
