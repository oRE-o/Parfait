use super::*;
use std::sync::Arc;

#[test]
fn layer_palette_plan_uses_exact_snapshot_budget_and_preserves_noops() {
    let mut doc = Document::new(8, 8);
    let before = doc.clone();
    let base = parfait_storage::snapshot_size(&doc).unwrap();
    assert!(plan(&doc, 3, Some([1, 2, 3]), base + 1).is_err());
    assert!(doc.same_edit_state(&before));
    assert!(plan(&doc, 3, None, 0).unwrap().is_none());
    let change = plan(&doc, 3, Some([1, 2, 3]), u64::MAX).unwrap().unwrap();
    for id in change.ids {
        doc.set_layer_color(id, change.color);
    }
    let size = parfait_storage::snapshot_size(&doc).unwrap();
    assert_eq!(size, base + 38);
    assert!(plan(&before, 3, Some([1, 2, 3]), size).unwrap().is_some());
    assert!(plan(&doc, 3, Some([1, 2, 3]), 0).unwrap().is_none());
    assert_eq!(parse_hex(" #eF1000 "), Some([239, 16, 0]));
    assert_eq!(parse_hex("2a7bce"), Some([42, 123, 206]));
    for invalid in ["#", "#ABCDE", "#1234567", "#gg0000", "ＡＢＣ", "##123456"]
    {
        assert!(parse_hex(invalid).is_none());
    }
}

#[test]
fn layer_palette_group_edit_preserves_artwork_history_storage_and_busy_gestures()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let mut doc = Document::new(8, 8);
    doc.layers[1].pixels = Arc::new([120, 20, 80, 160].repeat(64));
    doc.layers[1].locked = true;
    doc.create_layer_mask(1, 128);
    doc.create_layer_folder("Group".into()).unwrap();
    doc.selection =
        Some(parfait_core::MaskCoverage::Dense(Arc::new(vec![64; 64])));
    app.documents.active_session.document = doc;
    app.set_layer_selection(7, 2);
    let before = app.documents.active_session.document.clone();
    let rgba = before.composite();
    assert!(app.apply_layer_palette_color(Some([42, 123, 206])).unwrap());
    let after = &app.documents.active_session.document;
    assert_eq!(after.layer_colors.len(), 3);
    assert_eq!(after.layers, before.layers);
    assert_eq!(after.contents, before.contents);
    assert_eq!(after.selection, before.selection);
    assert_eq!(after.composite(), rgba);
    for (a, b) in after.layers.iter().zip(&before.layers) {
        assert!(Arc::ptr_eq(&a.pixels, &b.pixels));
    }
    assert_eq!(
        app.documents
            .active_session
            .history
            .rows()
            .filter(|r| r.label == "레이어 구분 색상")
            .count(),
        1
    );
    let path = dir.path().join("palette.parfait");
    Parfait::write_project_document(after, &path).unwrap();
    let restored = parfait_storage::Store::open_read_only(&path)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(restored.layer_colors, after.layer_colors);
    assert_eq!(restored.composite(), rgba);
    assert!(restored.validate());
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(app.selected_layer_mask(), 7);
    assert!(app.documents.active_session.history.can_redo());
    let state = app.documents.active_session.history.state_id();
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 0;
    assert!(!app.apply_layer_palette_color(None).unwrap());
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(app.documents.active_session.history.can_redo());
    app.documents.retained_limit = limit;
    app.redo();
    assert_eq!(app.documents.active_session.document.layer_colors.len(), 3);
    assert_eq!(app.selected_layer_mask(), 7);
    app.undo();
    app.workspace.dragging = Some(crate::workspace::Palette::Color);
    assert!(app.apply_layer_palette_color(Some([1, 2, 3])).is_err());
    app.workspace.dragging = None;
    app.settings.about_open = true;
    assert!(app.apply_layer_palette_color(Some([1, 2, 3])).is_err());
    app.settings.about_open = false;
    app.begin_layer_rename(1);
    assert!(app.apply_layer_palette_color(Some([1, 2, 3])).is_err());
    app.documents.active_session.layer_ui.list.cancel_pointer();
    app.documents.active_session.document.layers[1].locked = false;
    assert!(app.begin_canvas_stroke(parfait_core::Point {
        x: 2.,
        y: 2.,
        pressure: 1.
    }));
    let during = app.documents.active_session.document.clone();
    assert!(app.apply_layer_palette_color(Some([1, 2, 3])).is_err());
    assert!(app.documents.active_session.editing.stroke.is_some());
    assert!(app.documents.active_session.document.same_edit_state(&during));
}

#[test]
fn layer_palette_hex_ui_keeps_drafts_and_invalid_values_out_of_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.set_layer_selection(3, 1);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let frame = |app: &mut Parfait, events: Vec<egui::Event>| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640., 700.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.layer_color_menu(ui, 1),
        );
        output.textures_delta.clear();
    };
    let click = |app: &mut Parfait, point| {
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        frame(app, vec![]);
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    let target = |name| {
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(name)))
            .unwrap()
            .center()
    };
    click(&mut app, target("layer_palette_button"));
    click(&mut app, target("layer_palette_hex_field"));
    assert!(egui::Popup::is_any_open(&ctx));
    let type_text = |app: &mut Parfait, text: &str| {
        frame(
            app,
            vec![
                egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers {
                        command: true,
                        ..Default::default()
                    },
                },
                egui::Event::Text(text.into()),
            ],
        );
    };
    type_text(&mut app, "#oops");
    click(&mut app, target("layer_palette_hex_apply"));
    assert!(egui::Popup::is_any_open(&ctx));
    assert!(app.documents.active_session.document.layer_colors.is_empty());
    assert_eq!(app.documents.active_session.history.rows().count(), 0);
    click(&mut app, target("layer_palette_hex_field"));
    type_text(&mut app, "#2a7bce");
    assert!(app.documents.active_session.document.layer_colors.is_empty());
    click(&mut app, target("layer_palette_hex_apply"));
    assert_eq!(app.documents.active_session.document.layer_colors.len(), 2);
    assert!(
        app.documents
            .active_session
            .document
            .layer_colors
            .iter()
            .all(|(_, c)| *c == [42, 123, 206])
    );
    assert_eq!(
        app.documents
            .active_session
            .history
            .rows()
            .filter(|r| r.label == "레이어 구분 색상")
            .count(),
        1
    );
    app.undo();
    assert!(app.documents.active_session.document.layer_colors.is_empty());
}
