use super::*;
use parfait_core::Document;

#[test]
fn launcher_clicks_do_not_paint_and_settings_survive_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new_with_paper(64, 48);
    app.documents.active_session.document.layers[1].pixels =
        Arc::new([60, 80, 100, 255].repeat(64 * 48));
    app.documents.active_session.document.set_selection(Some(
        MaskCoverage::Dense(Arc::new(
            (0..64 * 48)
                .map(|i| {
                    if (8..56).contains(&(i % 64))
                        && (8..40).contains(&(i / 64))
                    {
                        255
                    } else {
                        0
                    }
                })
                .collect(),
        )),
    ));
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(960., 640.));
    let frame = |app: &mut Parfait, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.canvas(ui),
        );
        output.textures_delta.clear();
    };
    for _ in 0..3 {
        frame(&mut app, vec![]);
    }
    let launcher_rect = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new("selection_launcher_rect")))
        .unwrap();
    assert!(launcher_rect.width() <= 400.);
    assert!(screen.contains_rect(launcher_rect));
    let rebuilds = app.selection_launcher.rebuilds;
    frame(&mut app, vec![]);
    assert_eq!(app.selection_launcher.rebuilds, rebuilds);
    let grip = ctx
        .data(|d| d.get_temp::<Rect>(egui::Id::new("selection_launcher_grip")))
        .unwrap();
    let start = grip.center();
    let end = start + egui::vec2(48., 32.);
    frame(
        &mut app,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                pressed: true,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            },
            egui::Event::PointerMoved(end),
            egui::Event::PointerButton {
                pos: end,
                pressed: false,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            },
        ],
    );
    assert_eq!(
        app.selection_launcher.manual,
        Some(launcher_rect.min + egui::vec2(48., 32.))
    );
    assert!(app.documents.active_session.editing.stroke.is_none());
    assert_eq!(app.documents.active_session.document, original);
    frame(&mut app, vec![]);
    let click = |app: &mut Parfait, command: Command| {
        let label = app.keymap.tooltip(command);
        let rect = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new(("flat_icon", label))))
            .unwrap();
        let pos = rect.center();
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    click(&mut app, Command::EditCopy);
    assert_eq!(app.documents.active_session.document, original);
    assert!(app.documents.active_session.editing.stroke.is_none());
    click(&mut app, Command::Deselect);
    assert!(app.documents.active_session.document.selection.is_none());
    assert_eq!(app.documents.active_session.document.layers, original.layers);
    app.undo();
    assert_eq!(
        app.documents.active_session.document.selection,
        original.selection
    );
    frame(&mut app, vec![]);
    click(&mut app, Command::ClearEditingTarget);
    assert_eq!(
        &app.documents.active_session.document.layers[1].pixels[..4],
        &original.layers[1].pixels[..4]
    );
    assert_eq!(
        app.documents.active_session.document.layers[1].pixels
            [(10 * 64 + 10) * 4 + 3],
        0
    );
    app.undo();
    assert_eq!(app.documents.active_session.document.layers, original.layers);
    app.display.selection_launcher.enabled[PREVIOUS] = true;
    for _ in 0..3 {
        frame(&mut app, vec![]);
    }
    let before_brush = app.documents.active_session.document.clone();
    click(&mut app, Command::DefineBrush);
    assert!(app.tip_import.is_open());
    assert!(app.documents.active_session.editing.stroke.is_none());
    assert_eq!(app.documents.active_session.document, before_brush);
    app.tip_import = Default::default();
    app.display.selection_launcher.enabled[3] = false;
    app.display.selection_launcher.order.swap(0, 4);
    app.display.selection_launcher.visible = false;
    let options = app.display.selection_launcher;
    app.persist_preferences(true);
    drop(app);
    let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(restored.display.selection_launcher, options);
    let mut invalid = options;
    invalid.order[0] = invalid.order[1];
    assert!(!invalid.validate());
}

#[test]
fn old_launchers_preserve_hidden_items_permutation_and_reject_bad_data() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    old["version"] = 79.into();
    let order = [9, 3, 2, 1, 4, 5, 6, 7, 8, 0, 10];
    let enabled =
        [true, false, true, true, true, true, true, true, true, true, false];
    old["display"]["selection_launcher"] =
        serde_json::json!({"visible":false,"order":order,"enabled":enabled});
    let path = dir.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &old.to_string()).unwrap();
    app.restore_preferences();
    assert!(!app.preferences_read_failed);
    let options = app.display.selection_launcher;
    assert!(!options.visible);
    assert_eq!(options.order[..LEGACY], order);
    assert_eq!(options.enabled[..LEGACY], enabled);
    assert!(!options.enabled[LEGACY..].contains(&true));
    assert_eq!(
        options.commands().next(),
        Some(Command::EditTransformScaleRotate)
    );
    for bad in [0, 11, 255] {
        old["display"]["selection_launcher"]["order"][0] = bad.into();
        let bad = old.to_string();
        parfait_storage::save_preferences(&path, &bad).unwrap();
        app.restore_preferences();
        assert!(app.preferences_read_failed);
        app.persist_preferences(true);
        assert_eq!(app.saved_preferences_json(), bad);
    }
}

#[test]
fn wrapped_launcher_uses_shared_actions_and_fits_skins() {
    use crate::theme::{Appearance, Brightness, Skin};
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.documents
        .active_session
        .document
        .set_selection(Some(MaskCoverage::Uniform(255)));
    app.display.selection_launcher.enabled.fill(true);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let icons = ITEMS.map(item_icon);
    assert_eq!(std::collections::HashSet::from(icons).len(), COUNT);
    assert!(
        !icons.contains(&Icon::Close)
            && !icons.contains(&Icon::Transfer)
            && !icons.contains(&Icon::Vector)
    );
    let canvas =
        Rect::from_min_size(egui::pos2(30., 28.), egui::vec2(147., 240.));
    app.selection_launcher.manual = Some(canvas.right_bottom());
    for skin in Skin::ALL {
        for brightness in Brightness::ALL {
            let appearance =
                Appearance { skin, brightness, ..Default::default() };
            appearance.install(&ctx);
            let v = appearance.visuals();
            let lum = |color: egui::Color32| {
                let [r, g, b, _] = egui::Rgba::from(color).to_array();
                0.2126 * r + 0.7152 * g + 0.0722 * b
            };
            assert!(
                (lum(v.text_color()) + 0.05) / (lum(v.window_fill) + 0.05)
                    > 4.5
            );
            for _ in 0..3 {
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    app.selection_launcher_ui(ui, canvas, Vec2::splat(8.), &[]);
                });
                output.textures_delta.clear();
            }
            let bar = ctx
                .data(|d| {
                    d.get_temp::<Rect>(egui::Id::new("selection_launcher_rect"))
                })
                .unwrap();
            assert!(canvas.contains_rect(bar), "{bar:?}");
            let mut cells = vec![];
            for cmd in ITEMS {
                let label = app.keymap.tooltip(cmd);
                assert!(
                    !label.is_ascii()
                        && label.chars().any(|c| c.is_ascii_alphabetic()),
                    "{label}"
                );
                assert!(label.contains(app.keymap.hint(cmd)));
                let cell = ctx
                    .data(|d| {
                        d.get_temp::<Rect>(egui::Id::new(("flat_icon", label)))
                    })
                    .unwrap();
                assert!(bar.contains_rect(cell), "{cmd:?} {cell:?} {bar:?}");
                assert!(!cells.iter().any(|other| cell.intersects(*other)));
                cells.push(cell);
            }
        }
    }
}

#[test]
fn settings_apply_reorder_cancel_reset_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(960., 640.));
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| app.selection_launcher_settings_ui(ui.ctx()),
        );
        out.textures_delta.clear();
    };
    let click = |app: &mut Parfait, id: egui::Id| {
        for _ in 0..3 {
            frame(app, vec![]);
        }
        let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
        assert!(screen.contains_rect(rect), "{rect:?}");
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    egui::Event::PointerMoved(rect.center()),
                    egui::Event::PointerButton {
                        pos: rect.center(),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    let before = app.display.selection_launcher;
    app.selection_launcher.settings_open = true;
    click(&mut app, egui::Id::new(("launcher_choice", Command::EditCrop)));
    click(
        &mut app,
        egui::Id::new(("flat_icon", "선택 해제 아래로 · Move down")),
    );
    assert_eq!(app.display.selection_launcher, before);
    click(&mut app, egui::Id::new(("action_button", "확인")));
    let changed = app.display.selection_launcher;
    assert!(!app.selection_launcher.settings_open);
    assert!(!changed.enabled[1]);
    assert_eq!(changed.order[..2], [1, 0]);
    app.selection_launcher.settings_open = true;
    click(&mut app, egui::Id::new(("action_button", "기본 구성")));
    click(&mut app, egui::Id::new(("action_button", "취소")));
    assert_eq!(app.display.selection_launcher, changed);
    app.selection_launcher.settings_open = true;
    click(&mut app, egui::Id::new(("action_button", "기본 구성")));
    frame(
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(!app.selection_launcher.settings_open);
    assert_eq!(app.display.selection_launcher, changed);
    app.persist_preferences(true);
    drop(app);
    let restored = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(restored.display.selection_launcher, changed);
}

#[test]
fn version_83_launcher_keeps_all_sixteen_slots_and_leaves_define_brush_off() {
    let mut order: Vec<_> = (0..PREVIOUS).collect();
    order.rotate_right(3);
    let enabled: Vec<_> = (0..PREVIOUS).map(|n| n % 2 == 1).collect();
    let mut raw =
        serde_json::json!({"visible":true,"enabled":enabled,"order":order});
    let options: Options = serde_json::from_value(raw.clone()).unwrap();
    assert!(options.visible);
    assert_eq!(
        options.commands().collect::<Vec<_>>(),
        order
            .iter()
            .copied()
            .filter(|&i| enabled[i])
            .map(|i| ITEMS[i])
            .collect::<Vec<_>>()
    );
    assert_eq!(options.order[PREVIOUS] as usize, PREVIOUS);
    assert!(!options.enabled[PREVIOUS]);
    raw["order"][0] = PREVIOUS.into();
    assert!(serde_json::from_value::<Options>(raw).is_err());
}
