use crate::{app::Parfait, tools::ToolKind};
use eframe::egui;
use parfait_core::SelectionAntialias;

#[test]
fn compact_selection_controls_remember_reset_and_upgrade_without_touching_artwork()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    let id =
        |kind| app.tools.subtools.iter().find(|t| t.kind == kind).unwrap().id;
    let (rectangle, ellipse) =
        (id(ToolKind::RectangleSelect), id(ToolKind::EllipseSelect));
    app.choose_subtool(rectangle);
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500., 540.));
    let frame = |app: &mut Parfait, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
                        ui.cursor().min,
                        egui::vec2(194., 440.),
                    )),
                    |ui| {
                        ui.set_width(194.);
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new("aa_control_bounds"),
                                ui.max_rect(),
                            )
                        });
                        app.brush_properties_ui(ui, 310.);
                    },
                );
            },
        );
        output.textures_delta.clear();
    };
    let target = |label| {
        ctx.data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new(("selection_aa", label)))
                .unwrap()
        })
    };
    let click = |app: &mut Parfait, rect: egui::Rect| {
        let pos = rect.center();
        frame(
            app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        frame(
            app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
    };
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    let bounds = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("aa_control_bounds")))
        .unwrap();
    for label in ["없음", "약", "중", "강"] {
        let rect = target(label);
        assert!(
            rect.left() >= bounds.left()
                && rect.right() <= bounds.right()
                && rect.height() >= 22.,
            "{label} {rect:?}"
        );
        assert!(rect.bottom() < 310.);
    }
    click(&mut app, target("강"));
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::Strong);
    app.choose_subtool(ellipse);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::None);
    frame(&mut app, vec![]);
    click(&mut app, target("중"));
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::Medium);
    app.choose_subtool(rectangle);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::Strong);
    // Larger text must keep all four choices reachable together on a new row.
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(18.));
    });
    frame(&mut app, vec![]);
    let choices: Vec<_> = ["없음", "약", "중", "강"].map(target).into();
    assert!(choices.iter().all(|r| r.right() <= bounds.right()
        && r.center().y == choices[0].center().y));
    assert!(choices.windows(2).all(|p| p[0].right() <= p[1].left()));
    let reset = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "flat_icon",
                "보조 도구 설정 초기화",
            )))
        })
        .unwrap();
    click(&mut app, reset);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::None);
    app.choose_subtool(ellipse);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::Medium);
    assert_eq!(app.documents.active_session.document, before);
    let keys = app.keymap.clone();
    app.persist_preferences(true);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::Medium);
    app.choose_subtool(rectangle);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::None);
    let mut old: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    old["version"] = 38.into();
    old["tools"].as_object_mut().unwrap().remove("selection_antialias");
    for t in old["tools"]["subtools"].as_array_mut().unwrap() {
        t["options"].as_object_mut().unwrap().remove("selection_antialias");
    }
    drop(app);
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &old.to_string(),
    )
    .unwrap();
    let app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.tools.selection_antialias, SelectionAntialias::None);
    assert!(
        app.tools
            .subtools
            .iter()
            .all(|t| t.options.selection_antialias == SelectionAntialias::None)
    );
    assert!(app.keymap == keys);
    let mut unknown = serde_json::to_value(&app.tools).unwrap();
    unknown["selection_antialias"] = "future_antialias".into();
    assert!(
        serde_json::from_value::<crate::tools::ToolSettings>(unknown).is_err()
    );
}
