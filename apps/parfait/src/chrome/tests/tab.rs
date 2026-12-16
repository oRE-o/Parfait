use super::*;

#[test]
fn window_actions_tab_hide_restore_keeps_canvas_keyboard_ownership() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = parfait_core::Document::new(8, 6);
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for events in [vec![], vec![]] {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        output.textures_delta.clear();
    }
    for (pressed, hidden) in [
        (true, true),
        (false, true),
        (true, false),
        (false, false),
        (true, true),
        (false, true),
        (true, false),
        (false, false),
    ] {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events: vec![Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        output.textures_delta.clear();
        assert_eq!(app.hide_panels, hidden);
        assert_eq!(ctx.memory(|memory| memory.focused()), None);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert!(app.documents.active_session.history.can_redo());
    }
}
