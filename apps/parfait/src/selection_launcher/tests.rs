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
    let click = |app: &mut Parfait, label: &str| {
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
    click(&mut app, "복사");
    assert_eq!(app.documents.active_session.document, original);
    assert!(app.documents.active_session.editing.stroke.is_none());
    click(&mut app, "선택 해제");
    assert!(app.documents.active_session.document.selection.is_none());
    assert_eq!(app.documents.active_session.document.layers, original.layers);
    app.undo();
    assert_eq!(
        app.documents.active_session.document.selection,
        original.selection
    );
    frame(&mut app, vec![]);
    click(&mut app, "선택 안 지우기");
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
