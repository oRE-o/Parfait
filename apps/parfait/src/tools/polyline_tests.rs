use super::*;

#[test]
fn polyline_upgrade_preserves_existing_tools_and_settings_and_respects_current_deletion_and_limits()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let ellipse = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == ToolKind::EllipseSelect)
        .unwrap()
        .id;
    app.choose_subtool(ellipse);
    app.tools.selection_antialias = parfait_core::SelectionAntialias::Medium;
    app.tools.selection_mode = 2;
    app.remember_native_options();
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    old["version"] = 39.into();
    old["tools"]["subtools"]
        .as_array_mut()
        .unwrap()
        .retain(|t| t["kind"] != "PolylineSelect");
    // A custom tool already uses the new built-in's default ID; keep it intact.
    old["tools"]["subtools"][2]["id"] = 24.into();
    old["tools"]["subtools"][2]["name"] = "내 이동 도구".into();
    let existing = old["tools"]["subtools"].clone();
    let old_keys = old["keymap"].clone();
    let old_workspace = old["workspace"].clone();
    drop(app);
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &old.to_string(),
    )
    .unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(
        app.tools.selection_antialias,
        parfait_core::SelectionAntialias::Medium
    );
    assert_eq!(app.tools.selection_mode, 2);
    let id = app
        .tools
        .subtools
        .iter()
        .find(|t| t.kind == ToolKind::PolylineSelect)
        .unwrap()
        .id;
    assert!(app.tools.validate());
    let tools = serde_json::to_value(&app.tools).unwrap();
    assert_eq!(
        &tools["subtools"].as_array().unwrap()
            [..existing.as_array().unwrap().len()],
        existing.as_array().unwrap()
    );
    app.choose_subtool(id);
    assert_eq!(
        app.tools.selection_antialias,
        parfait_core::SelectionAntialias::None
    );
    app.tools.selection_antialias = parfait_core::SelectionAntialias::Strong;
    app.tools.selection_mode = 1;
    app.persist_preferences(true);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.active_tool(), Some(ToolKind::PolylineSelect));
    assert_eq!(
        app.tools.selection_antialias,
        parfait_core::SelectionAntialias::Strong
    );
    assert_eq!(app.tools.selection_mode, 1);
    app.choose_tool_category(ToolCategory::Pen);
    app.tools.subtools.retain(|t| t.kind != ToolKind::PolylineSelect);
    app.persist_preferences(true);
    let saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    assert_eq!(saved["version"], crate::preferences::VERSION);
    assert_eq!(saved["keymap"], old_keys);
    assert_eq!(saved["workspace"], old_workspace);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(
        !app.tools.subtools.iter().any(|t| t.kind == ToolKind::PolylineSelect)
    );
    let mut full = ToolSettings::default();
    full.subtools.retain(|t| t.kind != ToolKind::PolylineSelect);
    while full.subtools.len() < 128 {
        let mut tool = full.subtools[0].clone();
        tool.id = 100 + full.subtools.len() as u64;
        full.subtools.push(tool);
    }
    let before = full.clone();
    full.upgrade_polyline();
    assert!(full == before && full.validate());
}
