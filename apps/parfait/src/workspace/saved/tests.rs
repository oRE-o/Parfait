use super::*;
use crate::workspace::Palette;
use egui::{Event, Key, Modifiers, Pos2, Rect};
use unicode_normalization::UnicodeNormalization;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            app.workspace_dialog_ui(ui.ctx());
        },
    );
    output.textures_delta.clear();
    output
}

fn point(shape: &egui::Shape, label: &str) -> Option<Pos2> {
    match shape {
        egui::Shape::Text(s) if s.galley.text() == label => {
            Some(s.pos + s.galley.size() * 0.5)
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| point(s, label)),
        _ => None,
    }
}

#[track_caller]
fn click(app: &mut Parfait, ctx: &egui::Context, label: &str) {
    for _ in 0..2 {
        frame(app, ctx, vec![]);
    }
    let out = frame(app, ctx, vec![]);
    let pos = out
        .shapes
        .iter()
        .find_map(|s| {
            point(&s.shape, label).filter(|p| s.clip_rect.contains(*p))
        })
        .expect(&format!("missing {label}"));
    assert!(ctx.content_rect().contains(pos));
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            }],
        );
    }
}

fn register(app: &mut Parfait, ctx: &egui::Context, name: &str) {
    app.execute_command(Command::RegisterWorkspace, ctx);
    frame(app, ctx, vec![]);
    frame(app, ctx, vec![]);
    frame(app, ctx, vec![Event::Text(name.into())]);
    click(app, ctx, "등록");
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn register_switch_return_cancel_delete_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.documents.active_session.document.clone();
    let keys = app.keymap.clone();
    app.workspace.left_width = 314.;
    app.workspace.panels[0].inactive_opacity = 0.35;
    app.workspace.panels[0].scroll_offset = 99.;
    let ink = app.workspace.clone();
    register(&mut app, &ctx, " 선화 ");
    assert!(app.layouts.dialog.is_none());
    assert_eq!(app.layouts.library.0[0].name, "선화");
    assert_eq!(app.layouts.library.0[0].layout.panels[0].scroll_offset, 0.);
    register(&mut app, &ctx, &"선화".nfd().collect::<String>());
    assert!(app.layouts.dialog.is_some());
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert_eq!(app.layouts.library.0.len(), 1);
    app.workspace.relocate(
        Palette::Color,
        Location::Window,
        None,
        egui::pos2(30., 40.),
    );
    app.workspace.panels[0].collapsed = true;
    app.workspace.right_width = 360.;
    let color = app.workspace.clone();
    register(&mut app, &ctx, "채색");
    assert_eq!(app.layouts.library.0.len(), 2);
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "선화");
    click(&mut app, &ctx, "전환");
    assert!(app.workspace.same_preferences(&ink));
    assert!(app.layouts.dialog.is_none());
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert!(app.workspace.same_preferences(&color));
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "삭제");
    click(&mut app, &ctx, "삭제 확인");
    click(&mut app, &ctx, "취소");
    assert_eq!(app.layouts.library.0.len(), 2);
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert!(app.keymap == keys);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.workspace.same_preferences(&color));
    assert_eq!(app.layouts.library.0.len(), 2);
    assert!(app.layouts.library.0[0].layout.same_preferences(&ink));
    assert!(app.command_disabled_reason(Command::PreviousWorkspace).is_some());
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "삭제");
    click(&mut app, &ctx, "삭제 확인");
    click(&mut app, &ctx, "저장");
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.layouts.library.0.len(), 1);
    assert_eq!(app.layouts.library.0[0].name, "선화");
    assert!(app.workspace.same_preferences(&color));
}

#[test]
fn legacy_upgrade_invalid_names_and_failed_switch_protect_saved_layouts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    app.workspace.right_width = 318.;
    app.persist_preferences(true);
    let mut legacy: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    legacy["version"] = 43.into();
    legacy.as_object_mut().unwrap().remove("workspaces");
    let path = dir.path().join("preferences.sqlite");
    parfait_storage::save_preferences(&path, &legacy.to_string()).unwrap();
    app.restore_preferences();
    assert!(app.layouts.library.0.is_empty());
    assert_eq!(app.workspace.right_width, 318.);
    app.workspace.dragging = Some(Palette::Tools);
    assert!(app.command_disabled_reason(Command::RegisterWorkspace).is_some());
    app.workspace.dragging = None;
    let old = app.workspace.clone();
    let new = Workspace::default();
    let library =
        Library(vec![Entry { name: "Paint".to_owned(), layout: new.clone() }]);
    for name in ["paint", "  ", "a\nb", &"x".repeat(41)] {
        assert!(library.name(name, None).is_err());
    }
    let backup = dir.path().join("backup");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(!app.commit_layouts(&ctx, library.clone(), Some(new.clone())));
    assert!(app.error.take().is_some());
    assert!(app.workspace.same_preferences(&old));
    assert!(app.layouts.previous.is_none());
    assert!(app.layouts.library.0.is_empty());
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();
    assert!(app.commit_layouts(&ctx, library, Some(new)));
    let mut bad: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    bad["workspaces"][0]["layout"]["left_width"] = 0.into();
    let original = bad.to_string();
    parfait_storage::save_preferences(&path, &original).unwrap();
    app.restore_preferences();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), original);
}

#[test]
fn manager_reveals_current_row_navigates_renames_and_confirms_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for i in 1..=LIMIT {
        let mut layout = Workspace::default();
        layout.left_width = 250. + i as f32;
        app.layouts
            .library
            .0
            .push(Entry { name: format!("배치 {i}"), layout });
    }
    assert!(app.command_disabled_reason(Command::RegisterWorkspace).is_some());
    app.workspace = app.layouts.library.0.last().unwrap().layout.clone();
    let current = app.workspace.clone();
    let visible = |app: &mut Parfait, label: &str| {
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
        let out = frame(app, &ctx, vec![]);
        assert!(
            out.shapes.iter().any(|s| point(&s.shape, label)
                .is_some_and(|p| s.clip_rect.contains(p)
                    && ctx.content_rect().contains(p))),
            "missing {label}"
        );
    };
    app.execute_command(Command::ManageWorkspaces, &ctx);
    visible(&mut app, "배치 16");
    frame(&mut app, &ctx, vec![key(Key::Home)]);
    visible(&mut app, "배치 1");
    frame(&mut app, &ctx, vec![key(Key::F2)]);
    frame(&mut app, &ctx, vec![Event::Text("임시 이름".into())]);
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.layouts.dialog.is_some());
    frame(&mut app, &ctx, vec![key(Key::F2)]);
    frame(&mut app, &ctx, vec![Event::Text("선화 수정".into())]);
    frame(&mut app, &ctx, vec![key(Key::Enter)]);
    visible(&mut app, "선화 수정");
    click(&mut app, &ctx, "현재 배치로 교체");
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    click(&mut app, &ctx, "저장");
    assert_eq!(app.layouts.library.0[0].name, "선화 수정");
    assert_eq!(app.layouts.library.0[0].layout.left_width, 251.);
    app.execute_command(Command::ManageWorkspaces, &ctx);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![key(Key::Home)]);
    visible(&mut app, "선화 수정");
    click(&mut app, &ctx, "현재 배치로 교체");
    click(&mut app, &ctx, "교체 확인");
    click(&mut app, &ctx, "저장");
    assert!(app.layouts.dialog.is_none());
    assert!(app.workspace.same_preferences(&current));
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.layouts.library.0[0].name, "선화 수정");
    assert!(app.layouts.library.0[0].layout.same_preferences(&current));
}

#[test]
fn keyboard_and_double_click_switch_to_the_visible_choice() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for (name, width) in [("일러스트", 280.), ("만화", 315.), ("채색", 335.)]
    {
        let mut layout = app.workspace.snapshot();
        layout.left_width = width;
        app.layouts.library.0.push(Entry { name: name.into(), layout });
    }
    app.execute_command(Command::ManageWorkspaces, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![key(Key::End)]);
    frame(&mut app, &ctx, vec![key(Key::ArrowUp)]);
    frame(&mut app, &ctx, vec![key(Key::Enter)]);
    assert!(app.layouts.dialog.is_none());
    assert_eq!(app.workspace.left_width, 315.);
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "채색");
    click(&mut app, &ctx, "채색");
    assert!(app.layouts.dialog.is_none());
    assert_eq!(app.workspace.left_width, 335.);
}

#[test]
fn swatch_panel_upgrades_current_and_named_layouts_without_moving_other_windows()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("preferences.sqlite");
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.workspace.left_width = 311.;
    let mut custom = app.workspace.clone();
    custom.relocate(
        Palette::Color,
        Location::Window,
        None,
        egui::pos2(42., 32.),
    );
    // The v62 layout ended with Color. Migration appends the new hidden panel.
    custom.relocate(Palette::Swatches, Location::Right, None, egui::Pos2::ZERO);
    custom.relocate(Palette::Sliders, Location::Right, None, egui::Pos2::ZERO);
    custom.relocate(
        Palette::QuickAccess,
        Location::Right,
        None,
        egui::Pos2::ZERO,
    );
    custom.relocate(
        Palette::Alignment,
        Location::Right,
        None,
        egui::Pos2::ZERO,
    );
    custom.relocate(Palette::WorkInfo, Location::Right, None, egui::Pos2::ZERO);
    custom.relocate(Palette::SubView, Location::Right, None, egui::Pos2::ZERO);
    custom.relocate(
        Palette::ToolSliders,
        Location::Right,
        None,
        egui::Pos2::ZERO,
    );
    custom.relocate(
        Palette::LayerProperties,
        Location::Right,
        None,
        egui::Pos2::ZERO,
    );
    custom.right_width = 315.;
    app.layouts.library = Library(vec![Entry {
        name: "팔레트".into(),
        layout: custom.clone(),
    }]);
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    let original = app.workspace.clone();
    drop(app);
    old["version"] = 62.into();
    let strip = |v: &mut serde_json::Value| {
        v["panels"].as_array_mut().unwrap().retain(|p| {
            p["palette"] != "Swatches"
                && p["palette"] != "Sliders"
                && p["palette"] != "QuickAccess"
                && p["palette"] != "Alignment"
                && p["palette"] != "WorkInfo"
                && p["palette"] != "SubView"
                && p["palette"] != "ToolSliders"
                && p["palette"] != "LayerProperties"
        })
    };
    strip(&mut old["workspace"]);
    strip(&mut old["workspaces"][0]["layout"]);
    parfait_storage::save_preferences(&path, &old.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.workspace.same_preferences(&original));
    assert!(app.layouts.library.0[0].layout.same_preferences(&custom));
    assert!(!app.command_selected(Command::PaletteSwatches));
    app.execute_command(Command::PaletteSwatches, &ctx);
    assert!(app.command_selected(Command::PaletteSwatches));
    app.workspace.dock_to(
        Palette::Swatches,
        Palette::Color,
        super::super::DockDirection::Bottom,
    );
    let docked = app.workspace.clone();
    assert!(
        app.workspace.dock_columns(Location::Left).iter().any(
            |column| column.ends_with(&[Palette::Color, Palette::Swatches])
        )
    );
    app.workspace.relocate(
        Palette::Swatches,
        Location::Window,
        None,
        egui::pos2(30., 85.),
    );
    let placement = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Swatches)
        .unwrap();
    placement.window_rect = Some([30., 85., 214., 300.]);
    placement.inactive_opacity = 0.55;
    let windowed = app.workspace.clone();
    app.execute_command(Command::PaletteSwatches, &ctx);
    app.execute_command(Command::PaletteSwatches, &ctx);
    assert!(app.workspace.same_preferences(&windowed));
    let mut library = app.layouts.library.clone();
    library.0.push(Entry { name: "견본".into(), layout: windowed.clone() });
    assert!(app.commit_layouts(&ctx, library, Some(docked.clone())));
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert!(app.workspace.same_preferences(&windowed));
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.workspace.same_preferences(&windowed));
    assert!(app.layouts.library.0[1].layout.same_preferences(&windowed));
    app.execute_command(Command::ResetPaletteLayout, &ctx);
    assert!(!app.command_selected(Command::PaletteSwatches));
    drop(app);
    old["version"] = crate::preferences::VERSION.into();
    let bytes = old.to_string();
    parfait_storage::save_preferences(&path, &bytes).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), bytes);
}

#[test]
fn live_panel_migrates_v63_swatch_layouts_and_preserves_detached_bounds() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("preferences.sqlite");
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    app.execute_command(Command::PaletteSwatches, &ctx);
    let saved = app.workspace.clone();
    app.layouts.library =
        Library(vec![Entry { name: "색".into(), layout: saved.clone() }]);
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    old["version"] = 63.into();
    old["tools"].as_object_mut().unwrap().remove("slider_model");
    old["workspace"]["panels"].as_array_mut().unwrap().truncate(9);
    old["workspaces"][0]["layout"]["panels"]
        .as_array_mut()
        .unwrap()
        .truncate(9);
    parfait_storage::save_preferences(&path, &old.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(
        app.workspace.same_preferences(&saved)
            && app.layouts.library.0[0].layout.same_preferences(&saved)
    );
    assert!(app.command_selected(Command::PaletteSwatches));
    assert!(!app.command_selected(Command::PaletteSliders));
    app.execute_command(Command::PaletteSliders, &ctx);
    app.workspace.relocate(
        Palette::Sliders,
        Location::Window,
        None,
        Pos2::ZERO,
    );
    let panel = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Sliders)
        .unwrap();
    panel.window_rect = Some([18., 25., 230., 219.]);
    panel.inactive_opacity = 0.65;
    let windowed = app.workspace.clone();
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.workspace.same_preferences(&windowed));
    assert!(app.command_selected(Command::PaletteSliders));
}

#[test]
fn template_picker_previews_then_switches_preserving_named_and_detached_layouts()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let original = app.documents.active_session.document.clone();
    let keys = app.keymap.clone();
    app.workspace.relocate(
        Palette::Color,
        Location::Window,
        None,
        egui::pos2(45., 80.),
    );
    let panel = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Color)
        .unwrap();
    panel.window_rect = Some([45., 80., 255., 340.]);
    panel.inactive_opacity = 0.45;
    let prior = app.workspace.snapshot();
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "채색");
    assert!(app.workspace.same_preferences(&prior));
    click(&mut app, &ctx, "취소");
    assert!(app.workspace.same_preferences(&prior));
    register(&mut app, &ctx, "나의 팔레트");
    let library = app.layouts.library.clone();
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "추천 배치");
    click(&mut app, &ctx, "채색");
    click(&mut app, &ctx, "전환");
    assert!(app.layouts.dialog.is_none());
    assert!(app.layouts.library == library);
    assert_eq!(
        app.workspace.dock_columns(Location::Right),
        [vec![Palette::Sliders, Palette::Swatches, Palette::Layers]]
    );
    let panel = app
        .workspace
        .panels
        .iter()
        .find(|p| p.palette == Palette::Color)
        .unwrap();
    assert_eq!(panel.inactive_opacity, 0.45);
    assert_eq!(panel.window_rect, Some([45., 80., 255., 340.]));
    assert_eq!(panel.location, Location::Left);
    assert!(app.workspace.validate());
    let paint = app.workspace.snapshot();
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert!(app.workspace.same_preferences(&prior));
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert!(app.workspace.same_preferences(&paint));
    assert!(app.documents.active_session.document.same_edit_state(&original));
    assert!(app.keymap == keys);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.workspace.same_preferences(&paint));
    assert!(app.layouts.library == library);
}

#[test]
fn template_keyboard_and_double_click_work_with_no_personal_entries() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.execute_command(Command::ManageWorkspaces, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![key(Key::End)]);
    frame(&mut app, &ctx, vec![key(Key::Enter)]);
    assert!(app.layouts.dialog.is_none());
    assert!(app.workspace.dock_columns(Location::Left).is_empty());
    // The current template is already selected when opening the picker again.
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "전환");
    assert!(app.workspace.dock_columns(Location::Left).is_empty());
    assert_eq!(
        app.workspace.dock_columns(Location::Right),
        [vec![Palette::Brushes, Palette::Layers]]
    );
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "레이어 편집");
    click(&mut app, &ctx, "레이어 편집");
    assert!(app.layouts.dialog.is_none());
    assert_eq!(
        app.workspace.dock_columns(Location::Right),
        [vec![Palette::Layers, Palette::History]]
    );
    assert!(app.layouts.library.0.is_empty());
}

fn submit() -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|down| {
            let mut event = key(Key::Enter);
            if let Event::Key { modifiers, pressed, .. } = &mut event {
                *modifiers = Modifiers::COMMAND;
                *pressed = down;
            }
            event
        })
        .collect()
}

#[test]
fn personal_layout_order_and_command_enter_keep_current_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    register(&mut app, &ctx, "잉크");
    app.workspace.left_width = 315.;
    app.execute_command(Command::RegisterWorkspace, &ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("묘사".into())]);
    frame(&mut app, &ctx, submit());
    assert!(app.layouts.dialog.is_none());
    let original = app.workspace.snapshot();
    let saved = app.layouts.library.clone();
    for confirm in [false, true] {
        app.execute_command(Command::ManageWorkspaces, &ctx);
        click(&mut app, &ctx, "위로");
        assert!(app.layouts.library == saved);
        if confirm {
            frame(&mut app, &ctx, vec![key(Key::F2)]);
            frame(&mut app, &ctx, vec![Event::Text("세부 묘사".into())]);
            frame(&mut app, &ctx, submit());
        } else {
            click(&mut app, &ctx, "취소");
            assert!(app.layouts.library == saved);
        }
        assert!(app.layouts.dialog.is_none(), "confirm={confirm}");
        assert!(app.workspace.same_preferences(&original));
    }
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.layouts.library.0[0].name, "세부 묘사");
    assert_eq!(app.layouts.library.0[1].name, "잉크");
    assert!(app.layouts.library.0[0].layout.same_preferences(&original));
}

#[test]
fn workspace_dialog_compact_footer_and_draft_controls_across_skins() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(410., 520.));
    for skin in crate::theme::Skin::ALL {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.skin = skin;
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        for (command, personal, primary) in [
            (Command::RegisterWorkspace, false, "등록"),
            (Command::ManageWorkspaces, false, "전환"),
            (Command::ComicWorkspace, true, "전환"),
            (Command::ManageWorkspaces, true, "저장"),
        ] {
            app.layouts.library.0.clear();
            if personal {
                app.layouts.library.0.push(Entry {
                    name: "선화".repeat(18),
                    layout: app.workspace.snapshot(),
                });
            }
            app.execute_command(command, &ctx);
            for _ in 0..8 {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| app.workspace_dialog_ui(ui.ctx()),
                );
                out.textures_delta.clear();
            }
            let button = |label| {
                ctx.data(|d| {
                    d.get_temp::<Rect>(egui::Id::new(("action_button", label)))
                        .unwrap()
                })
            };
            let cancel = button("취소");
            let apply = button(primary);
            assert!(
                screen.contains_rect(cancel)
                    && screen.contains_rect(apply)
                    && cancel.left() > apply.right(),
                "{skin:?} {primary} {apply:?} {cancel:?}"
            );
            let (used, width) = ctx.data(|d| {
                d.get_temp::<(f32, f32)>(egui::Id::new("workspace_width"))
                    .unwrap()
            });
            assert!(used <= width + 2., "{skin:?} {primary} {used} > {width}");
            app.layouts.dialog = None;
        }
    }
}

#[test]
fn workspace_file_preview_cancel_add_save_and_restart_are_separate() {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let document = app.documents.active_session.document.clone();
    let source = app.workspace.snapshot();
    let path = dir.path().join("my.playout");
    mock(
        &ctx,
        vec![
            Some(vec![path.clone()]),
            None,
            Some(vec![path.clone()]),
            Some(vec![path.clone()]),
            Some(vec![path]),
        ],
    );
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "파일…");
    click(&mut app, &ctx, "내보내기…");
    click(&mut app, &ctx, "돌아가기");
    click(&mut app, &ctx, "취소");
    app.workspace.left_width = 333.;
    let active = app.workspace.snapshot();
    register(&mut app, &ctx, "현재 화면");
    assert_eq!(app.layouts.library.0.len(), 1);
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "파일…");
    click(&mut app, &ctx, "가져오기…");
    click(&mut app, &ctx, "가져오기…");
    // The native picker drains the first returning frame, including Escape.
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.layouts.dialog.is_some());
    assert_eq!(app.layouts.library.0.len(), 1);
    click(&mut app, &ctx, "파일…");
    click(&mut app, &ctx, "가져오기…");
    click(&mut app, &ctx, "내 배치에 추가");
    click(&mut app, &ctx, "취소");
    assert_eq!(app.layouts.library.0.len(), 1);
    assert!(app.workspace.same_preferences(&active));
    app.execute_command(Command::ManageWorkspaces, &ctx);
    click(&mut app, &ctx, "파일…");
    click(&mut app, &ctx, "가져오기…");
    click(&mut app, &ctx, "내 배치에 추가");
    assert_eq!(app.layouts.library.0.len(), 1);
    click(&mut app, &ctx, "저장");
    assert_eq!(
        calls(&ctx),
        [Kind::Save, Kind::File, Kind::File, Kind::File, Kind::File]
    );
    assert_eq!(app.layouts.library.0.len(), 2);
    assert_eq!(app.layouts.library.0[1].name, "현재 화면 2");
    assert!(app.layouts.library.0[1].layout.same_preferences(&source));
    assert!(app.layouts.library.0[0].layout.same_preferences(&active));
    assert!(app.workspace.same_preferences(&active));
    assert_eq!(app.documents.active_session.document, document);
    drop(app);
    let restored = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(restored.layouts.library.0[1].layout.same_preferences(&source));
    assert!(restored.workspace.same_preferences(&active));
}

#[test]
fn workspace_shortcuts_preview_swap_and_restore_without_overwriting_personal_layouts()
 {
    use Palette::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.workspace.left_width = 293.;
    register(&mut app, &ctx, "내 그림판");
    let original = app.workspace.snapshot();
    let doc = app.documents.active_session.document.clone();
    let library = app.layouts.library.clone();
    let keys = app.keymap.clone();
    for (cmd, term) in [
        (Command::IllustrationWorkspace, "illustration"),
        (Command::ComicWorkspace, "웹툰"),
        (Command::WorkspacePresets, "왼손"),
    ] {
        assert!(cmd.matches_search(term));
        app.execute_command(cmd, &ctx);
        assert!(
            app.command_disabled_reason(Command::WorkspacePresets).is_some()
        );
        click(&mut app, &ctx, "좌우 배치 바꾸기");
        assert!(app.workspace.same_preferences(&original));
        frame(&mut app, &ctx, vec![key(Key::Escape)]);
        assert!(app.layouts.dialog.is_none());
        assert!(app.layouts.previous.is_none());
    }
    app.execute_command(Command::IllustrationWorkspace, &ctx);
    click(&mut app, &ctx, "좌우 배치 바꾸기");
    frame(&mut app, &ctx, vec![key(Key::Enter)]);
    assert!(app.layouts.dialog.is_none());
    assert_eq!(
        app.workspace.dock_columns(Location::Right),
        [vec![Brushes, ToolSliders, Color]]
    );
    assert_eq!(
        app.workspace.dock_columns(Location::Left),
        [vec![SubView, Layers]]
    );
    assert_eq!(app.workspace.dock_columns(Location::Rail), [vec![Tools]]);
    assert_eq!(app.workspace.left_width, 278.);
    assert_eq!(app.workspace.right_width, 244.);
    let flipped = app.workspace.snapshot();
    app.execute_command(Command::WorkspacePresets, &ctx);
    click(&mut app, &ctx, "전환");
    assert!(app.workspace.same_preferences(&flipped));
    app.execute_command(Command::ComicWorkspace, &ctx);
    click(&mut app, &ctx, "전환");
    assert_eq!(
        app.workspace.dock_columns(Location::Right),
        [vec![Brushes, Properties, QuickAccess]]
    );
    assert_eq!(
        app.workspace.dock_columns(Location::Left),
        [vec![Navigator, Alignment, Layers]]
    );
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert!(app.workspace.same_preferences(&flipped));
    assert!(app.layouts.library == library && app.keymap == keys);
    assert!(app.documents.active_session.document.same_edit_state(&doc));
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.workspace.same_preferences(&flipped));
    assert!(app.layouts.library.0[0].layout.same_preferences(&original));
}

#[test]
fn direct_workspace_files_export_and_preview_are_cancelable() {
    use crate::file_dialog::{
        Kind,
        tests::{calls, mock},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let path = dir.path().join("pen.playout");
    mock(&ctx, vec![Some(vec![path.clone()]), Some(vec![path])]);
    register(&mut app, &ctx, "선화");
    app.workspace.left_width = 333.;
    let active = app.workspace.snapshot();
    app.execute_command(Command::WorkspaceFiles, &ctx);
    click(&mut app, &ctx, "선택한 내 배치");
    click(&mut app, &ctx, "내보내기…");
    click(&mut app, &ctx, "닫기");
    assert!(!app.dialog_open());
    app.execute_command(Command::WorkspaceFiles, &ctx);
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(!app.dialog_open());
    app.execute_command(Command::WorkspaceFiles, &ctx);
    click(&mut app, &ctx, "가져오기…");
    click(&mut app, &ctx, "내 배치에 추가");
    click(&mut app, &ctx, "저장");
    assert_eq!(calls(&ctx), [Kind::Save, Kind::File]);
    assert_eq!(app.layouts.library.0[1].name, "선화 2");
    assert!(
        app.layouts.library.0[1]
            .layout
            .same_preferences(&app.layouts.library.0[0].layout)
    );
    assert!(app.workspace.same_preferences(&active));
}
