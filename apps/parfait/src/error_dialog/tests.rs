use super::*;
use parfait_core::Document;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    size: egui::Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                size,
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    );
    out.textures_delta.clear();
    out
}
fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}
fn rect(
    ctx: &egui::Context,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(id))).unwrap()
}
fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    size: egui::Vec2,
    pos: egui::Pos2,
) -> egui::FullOutput {
    frame(
        app,
        ctx,
        size,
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
        ctx,
        size,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    )
}

#[test]
fn long_failure_fits_small_root_and_copies_exact_details_without_editing() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().into()).unwrap();
    app.edit(|d| *d = Document::new(8, 8));
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let error = format!(
        "파일 저장 실패: 한글.parfait\n{}\n마지막 원인",
        "긴 경로/".repeat(1200)
    );
    app.error = Some(error.clone());
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let size = egui::vec2(480., 360.);
    for _ in 0..3 {
        frame(&mut app, &ctx, size, vec![]);
    }
    let bounds = rect(&ctx, "error_dialog_rect");
    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, size).contains_rect(bounds),
        "{bounds:?}"
    );
    let copy = rect(&ctx, ("action_button", "오류 내용 복사"));
    let confirm = rect(&ctx, ("action_button", "확인"));
    assert!(bounds.contains_rect(copy) && bounds.contains_rect(confirm));
    // A backdrop click must not dismiss the message or paint the canvas.
    click(&mut app, &ctx, size, egui::pos2(3., 3.));
    assert_eq!(app.error.as_deref(), Some(error.as_str()));
    let out = click(&mut app, &ctx, size, copy.center());
    assert!(
        out.platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(error.clone()))
    );
    assert_eq!(app.error.as_deref(), Some(error.as_str()));
    // Enter on the focused Copy button copies again; it must not acknowledge.
    frame(&mut app, &ctx, size, vec![key(egui::Key::Enter)]);
    assert!(app.error.is_some());
    click(&mut app, &ctx, size, confirm.center());
    assert!(app.error.is_none());
    assert!(app.tabs.input_barrier);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.state_id(), state);
}

#[test]
fn acknowledgement_suspends_editors_and_opening_enter_does_not_hide_failure() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().into()).unwrap();
    app.edit(|d| *d = Document::new(8, 8));
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let size = egui::vec2(960., 640.);
    app.show_help = true;
    app.error = Some("読み込み失敗 · open failed".into());
    frame(&mut app, &ctx, size, vec![key(egui::Key::Enter)]);
    assert!(app.error.is_some());
    frame(&mut app, &ctx, size, vec![]);
    frame(&mut app, &ctx, size, vec![key(egui::Key::Enter)]);
    assert!(app.error.is_none());
    assert!(app.show_help);
    frame(&mut app, &ctx, size, vec![]);
    app.error = Some("別のエラー".into());
    frame(&mut app, &ctx, size, vec![]);
    frame(&mut app, &ctx, size, vec![key(egui::Key::Escape)]);
    assert!(app.error.is_none());
    assert!(app.show_help, "Esc must only acknowledge the foreground failure");
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    frame(&mut app, &ctx, size, vec![key(egui::Key::Escape)]);
    assert!(!app.show_help);
}
