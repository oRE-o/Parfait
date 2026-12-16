use super::*;

#[test]
fn selection_brush_upgrade_keeps_custom_tools_and_per_tool_options_and_respects_deletion()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.persist_preferences(true);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    old["version"] = 40.into();
    old["tools"]["subtools"].as_array_mut().unwrap().retain(|t| {
        t["kind"] != "SelectionPen" && t["kind"] != "SelectionEraser"
    });
    old["tools"]["subtools"][2]["id"] = 25.into();
    old["tools"]["subtools"][2]["name"] = "내 손바닥".into();
    old["tools"].as_object_mut().unwrap().remove("size_pressure");
    old["tools"].as_object_mut().unwrap().remove("selection_overlay");
    for tool in old["tools"]["subtools"].as_array_mut().unwrap() {
        tool["options"].as_object_mut().unwrap().remove("size_pressure");
        tool["options"].as_object_mut().unwrap().remove("selection_overlay");
    }
    let existing = old["tools"]["subtools"].clone();
    drop(app);
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &old.to_string(),
    )
    .unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed && app.tools.validate());
    let tools = serde_json::to_value(&app.tools).unwrap();
    for (before, after) in existing
        .as_array()
        .unwrap()
        .iter()
        .zip(tools["subtools"].as_array().unwrap())
    {
        let mut after = after.clone();
        after["options"].as_object_mut().unwrap().remove("size_pressure");
        after["options"].as_object_mut().unwrap().remove("selection_overlay");
        assert_eq!(*before, after);
    }
    let id = |app: &Parfait, kind| {
        app.tools.subtools.iter().find(|t| t.kind == kind).unwrap().id
    };
    let pen = id(&app, ToolKind::SelectionPen);
    let eraser = id(&app, ToolKind::SelectionEraser);
    assert_ne!(pen, 25);
    app.choose_subtool(pen);
    assert_eq!(app.tools.size, 20.);
    assert!(app.tools.selection_overlay);
    app.tools.selection_overlay = false;
    let brush_size = app.brush.size;
    let ctx = egui::Context::default();
    app.execute_command(crate::shortcuts::Command::BrushLarger, &ctx);
    assert_eq!(app.tools.size, 24.);
    assert_eq!(app.brush.size, brush_size);
    app.execute_command(crate::shortcuts::Command::BrushSmaller, &ctx);
    assert_eq!(app.tools.size, 20.);
    assert_eq!(app.tools.selection_mode, 1);
    assert!(!app.tools.size_pressure);
    app.tools.size = 17.;
    app.tools.size_pressure = true;
    app.tools.opacity = 0.8;
    app.tools.selection_antialias = parfait_core::SelectionAntialias::Strong;
    app.choose_subtool(eraser);
    assert_eq!(app.tools.size, 20.);
    assert!(app.tools.selection_overlay);
    assert!(!app.tools.size_pressure);
    app.tools.size = 9.;
    app.persist_preferences(true);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.active_tool(), Some(ToolKind::SelectionEraser));
    assert_eq!(app.tools.size, 9.);
    app.choose_subtool(pen);
    assert_eq!(app.tools.size, 17.);
    assert!(!app.tools.selection_overlay);
    assert!(app.tools.size_pressure);
    assert_eq!(app.tools.opacity, 0.8);
    assert_eq!(
        app.tools.selection_antialias,
        parfait_core::SelectionAntialias::Strong
    );
    app.choose_tool_category(ToolCategory::Pen);
    app.tools.subtools.retain(|t| !t.kind.is_selection_brush());
    app.persist_preferences(true);
    drop(app);
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(!app.tools.subtools.iter().any(|t| t.kind.is_selection_brush()));
    let mut full = ToolSettings::default();
    full.subtools.retain(|t| !t.kind.is_selection_brush());
    while full.subtools.len() < 127 {
        let mut tool = full.subtools[0].clone();
        tool.id = 100 + full.subtools.len() as u64;
        full.subtools.push(tool);
    }
    full.upgrade_selection_brushes();
    assert_eq!(full.subtools.len(), 128);
    assert!(full.validate());
    assert_eq!(
        full.subtools.iter().filter(|t| t.kind.is_selection_brush()).count(),
        1
    );
    let before = full.clone();
    full.upgrade_selection_brushes();
    assert!(full == before);
}
