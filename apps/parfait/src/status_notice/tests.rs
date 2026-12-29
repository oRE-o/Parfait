use super::*;
use parfait_core::Document;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    size: egui::Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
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
    output.textures_delta.clear();
    output
}
fn rect(ctx: &egui::Context, name: &str) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(name))).unwrap()
}
fn settle(app: &mut Parfait, ctx: &egui::Context, size: egui::Vec2) {
    for _ in 0..3 {
        frame(app, ctx, size, vec![]);
    }
}
fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    size: egui::Vec2,
    pos: egui::Pos2,
) -> egui::FullOutput {
    frame(app, ctx, size, vec![egui::Event::PointerMoved(pos)]);
    let button = |pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: Default::default(),
    };
    frame(app, ctx, size, vec![button(true)]);
    frame(app, ctx, size, vec![button(false)])
}

#[test]
fn notices_and_dismissal_preserve_canvas_transform_for_tabs_and_legacy() {
    for tabs in [true, false] {
        for size in [egui::vec2(1440., 920.), egui::vec2(960., 640.)] {
            let dir = tempfile::tempdir().unwrap();
            let mut app = if tabs {
                Parfait::open_document_tabs(dir.path().into()).unwrap()
            } else {
                Parfait::open_legacy(dir.path().into()).unwrap()
            };
            app.documents.active_session.document = Document::new(32, 24);
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx);
            app.notice = None;
            settle(&mut app, &ctx, size);
            let canvas = rect(&ctx, "canvas_rect");
            let slot = rect(&ctx, "status_notice_slot");
            let view = &app.documents.active_session.view;
            let zoom = view.zoom;
            let pan = view.pan;
            let art = app.documents.active_session.document.clone();
            for message in ["저장했습니다".into(), "긴 경로/\n".repeat(500)]
            {
                app.notice = Some(message);
                settle(&mut app, &ctx, size);
                assert_eq!(
                    rect(&ctx, "canvas_rect"),
                    canvas,
                    "tabs={tabs} {size:?}"
                );
                assert_eq!(
                    rect(&ctx, "status_notice_slot").height(),
                    slot.height()
                );
                assert_eq!(app.documents.active_session.view.zoom, zoom);
                assert_eq!(app.documents.active_session.view.pan, pan);
                assert!(rect(&ctx, "status_notice_close").bottom() <= size.y);
                click(
                    &mut app,
                    &ctx,
                    size,
                    rect(&ctx, "status_notice_close").center(),
                );
                assert!(app.notice.is_none());
                settle(&mut app, &ctx, size);
                assert_eq!(rect(&ctx, "canvas_rect"), canvas);
                assert_eq!(app.documents.active_session.document, art);
            }
        }
    }
}

#[test]
fn expanded_notice_copy_and_close_do_not_paint_or_discard_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(128, 96);
    app.documents
        .active_session
        .view
        .request_zoom(crate::canvas::ViewZoom::Scale(12.));
    app.edit_named("Temporary edit", |d| {
        d.layers[1].name = "Changed".into();
    });
    app.undo();
    assert!(app.documents.active_session.history.can_redo());
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let message =
        format!("작업 파일 저장됨\n{}\n끝", "폴더/한글.parfait\n".repeat(80));
    app.notice = Some(message.clone());
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let size = egui::vec2(1440., 920.);
    settle(&mut app, &ctx, size);
    let canvas = rect(&ctx, "canvas_rect");
    click(&mut app, &ctx, size, rect(&ctx, "status_notice_details").center());
    settle(&mut app, &ctx, size);
    let popup = rect(&ctx, "status_notice_popup");
    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, size).contains_rect(popup)
    );
    let copy = rect(&ctx, "status_notice_copy").center();
    assert!(
        canvas.contains(copy),
        "popup must cover canvas to exercise input ownership"
    );
    let point = app.documents.active_session.view.document(
        copy,
        canvas,
        egui::vec2(128., 96.),
    );
    assert!(
        (0. ..128.).contains(&point.x) && (0. ..96.).contains(&point.y),
        "popup must cover actual editable artwork, not only the surrounding board: {point:?}"
    );
    let out = click(&mut app, &ctx, size, copy);
    assert!(
        out.platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(message.clone()))
    );
    assert_eq!(app.notice.as_deref(), Some(message.as_str()));
    click(&mut app, &ctx, size, rect(&ctx, "status_notice_details").center());
    settle(&mut app, &ctx, size);
    click(
        &mut app,
        &ctx,
        size,
        rect(&ctx, "status_notice_popup_close").center(),
    );
    assert!(app.notice.is_none());
    settle(&mut app, &ctx, size);
    assert_eq!(rect(&ctx, "canvas_rect"), canvas);
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(app.documents.active_session.history.can_redo());
    // The closed reading popup must return primary shortcuts to the canvas.
    frame(
        &mut app,
        &ctx,
        size,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    assert_eq!(
        app.documents.active_session.document.selection,
        Some(parfait_core::MaskCoverage::Uniform(255))
    );
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&original));
}

#[test]
fn idle_status_opens_guide_without_changing_canvas() {
    for size in [egui::vec2(960., 640.), egui::vec2(1440., 920.)] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        app.documents.active_session.document = Document::new(32, 24);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.notice = None;
        settle(&mut app, &ctx, size);
        let before = app.documents.active_session.document.clone();
        let zoom = app.documents.active_session.view.zoom;
        let canvas = rect(&ctx, "canvas_rect");
        let button = rect(&ctx, "status_shortcut_guide");
        assert!(
            ctx.content_rect().contains_rect(button),
            "{size:?} {button:?}"
        );
        click(&mut app, &ctx, size, button.center());
        settle(&mut app, &ctx, size);
        assert!(app.show_help, "{size:?}");
        assert_eq!(before, app.documents.active_session.document);
        assert_eq!(zoom, app.documents.active_session.view.zoom);
        assert_eq!(canvas, rect(&ctx, "canvas_rect"));
    }
}

#[test]
fn canvas_label_status_clears_all_marks_after_switching_layers_without_reflow()
{
    use crate::shortcuts::Command;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let d = &mut app.documents.active_session.document;
    *d = Document::new(8, 8);
    d.set_layer_color(d.layers[0].id, Some([20, 40, 60]));
    d.set_layer_color(d.layers[1].id, Some([200, 220, 240]));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let size = egui::vec2(960., 640.);
    settle(&mut app, &ctx, size);
    let canvas = rect(&ctx, "canvas_rect");
    app.set_layer_selection(3, 1);
    app.execute_command(Command::CanvasPaletteColor, &ctx);
    app.select_layer(0);
    settle(&mut app, &ctx, size);
    assert!(app.palette_display_checked(Command::CanvasPaletteColor));
    let before = app.documents.active_session.document.clone();
    let button = rect(&ctx, "status_canvas_label");
    assert!(!button.intersects(rect(&ctx, "status_notice_slot")));
    assert_eq!(canvas, rect(&ctx, "canvas_rect"));
    click(&mut app, &ctx, size, button.center());
    settle(&mut app, &ctx, size);
    assert_eq!(canvas, rect(&ctx, "canvas_rect"));
    assert_eq!(app.documents.active_session.document, before);
    assert!(!app.palette_display_checked(Command::CanvasPaletteColor));
    app.select_layer(1);
    assert!(!app.palette_display_checked(Command::CanvasPaletteColor));
}

#[test]
fn selection_edges_are_local_to_each_view_and_status_restores_without_editing()
{
    use crate::shortcuts::Command;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let size = egui::vec2(960., 640.);
    let first = app.documents.active_id().unwrap();
    app.execute_command(Command::SelectAll, &ctx);
    settle(&mut app, &ctx, size);
    let original = app.documents.active_session.document.clone();
    assert!(original.selection.is_some());
    let before = rect(&ctx, "canvas_rect");
    let rows = app.documents.active_session.history.rows().count();
    app.execute_command(Command::SelectionEdges, &ctx);
    assert!(!app.command_selected(Command::SelectionEdges));
    assert!(Command::SelectionEdges.matches_search("marchingants"));
    let second = app.new_document_tab(Document::new(16, 16)).unwrap();
    assert_eq!(app.documents.active_id(), Some(second));
    assert!(app.command_selected(Command::SelectionEdges));
    assert!(app.activate_document(first, true));
    assert!(!app.command_selected(Command::SelectionEdges));
    app.notice = Some("저장했습니다".into());
    settle(&mut app, &ctx, size);
    let badge = rect(&ctx, "hidden_selection_status");
    assert!(badge.right() <= size.x && badge.bottom() <= size.y);
    assert_eq!(before, rect(&ctx, "canvas_rect"));
    click(&mut app, &ctx, size, badge.center());
    assert!(app.command_selected(Command::SelectionEdges));
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.rows().count(), rows);
    assert_eq!(app.notice.as_deref(), Some("저장했습니다"));
}

#[test]
fn status_fields_keep_their_positions_and_compact_view_actions_are_reachable() {
    use crate::shortcuts::Command;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(32, 24);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let size = egui::vec2(960., 640.);
    settle(&mut app, &ctx, size);
    let positions = || {
        [
            "status_zoom",
            "status_angle",
            "status_view_menu",
            "status_notice_slot",
        ]
        .map(|name| rect(&ctx, name))
    };
    let before = positions();
    let doc = app.documents.active_session.document.clone();
    let view = &mut app.documents.active_session.view;
    view.rotate_to((-179.5_f32).to_radians());
    view.request_zoom(crate::canvas::ViewZoom::Scale(30.));
    settle(&mut app, &ctx, size);
    assert_eq!(before, positions());
    let canvas = rect(&ctx, "canvas_rect");
    app.notice = Some("그림을 저장했습니다 · Saved".into());
    settle(&mut app, &ctx, size);
    assert_eq!(before, positions());
    assert_eq!(canvas, rect(&ctx, "canvas_rect"));
    assert!(before[3].contains_rect(rect(&ctx, "status_notice_details")));
    assert!(before.windows(2).all(|w| w[0].right() <= w[1].left()));
    assert!(before[3].width() >= 50., "{before:?}");
    click(&mut app, &ctx, size, before[2].center());
    settle(&mut app, &ctx, size);
    let item = ctx
        .data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new((
                "menu_item",
                Command::ActualSize.label(),
            )))
        })
        .unwrap();
    assert!(ctx.content_rect().contains_rect(item));
    click(&mut app, &ctx, size, item.center());
    settle(&mut app, &ctx, size);
    assert_eq!(app.documents.active_session.view.zoom, 1.);
    assert_eq!(app.documents.active_session.document, doc);
}
