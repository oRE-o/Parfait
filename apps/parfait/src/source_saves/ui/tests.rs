use super::*;
use parfait_core::Document;
use parfait_storage::Store;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> Vec<String> {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                ctx.data(|d| d.get_temp(egui::Id::new("test_window")))
                    .unwrap_or(egui::vec2(960., 640.)),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.shortcuts(ui.ctx());
            app.menu_bar(ui);
            ui.add_enabled_ui(!app.dialog_open(), |ui| {
                egui::CentralPanel::default()
                    .show(ui, |ui| app.document_tabs_ui(ui));
            });
            app.source_save_dialogs(ui.ctx());
        },
    );
    fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    texts(shape, out);
                }
            }
            _ => {}
        }
    }
    let mut result = Vec::new();
    for shape in &output.shapes {
        texts(&shape.shape, &mut result);
    }
    output.textures_delta.clear();
    result
}
fn click(app: &mut Parfait, ctx: &egui::Context, rect: egui::Rect) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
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
}
fn rect(
    ctx: &egui::Context,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Rect {
    ctx.data(|d| d.get_temp(egui::Id::new(id))).unwrap()
}
fn escape(app: &mut Parfait, ctx: &egui::Context) {
    frame(
        app,
        ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
}
fn drain(app: &mut Parfait) {
    app.recovery_runtime.as_ref().unwrap().worker.barrier();
    app.poll_source_saves();
}

#[test]
fn save_activity_shows_inactive_owner_and_delay_and_switches_without_edits() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().to_owned()).unwrap();
    app.edit_named("A", |d| {
        *d = Document::new(8, 8);
        d.name = "첫 그림".into();
    });
    let a = app.documents.active_key().unwrap();
    let original = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    app.display.always_show_tabs = false;
    app.source_saves.pending.insert(
        a.document_id,
        PendingSource {
            key: JobKey {
                document_id: a.document_id.bytes(),
                session_epoch: a.epoch.bytes(),
                request_id: 20,
            },
            path: dir.path().join("저장할 파일.parfait"),
            started: Instant::now() - Duration::from_secs(15),
        },
    );
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![]);
    assert!(
        frame(&mut app, &ctx, vec![]).join("\n").contains("저장 중 · 첫 그림")
    );
    let b = app.new_document_tab(Document::new(3, 2)).unwrap();
    let other = app.documents.active_session.document.clone();
    frame(&mut app, &ctx, vec![]);
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(labels.contains("원본 저장 중 · 1"));
    assert!(labels.contains("저장 중 · 첫 그림"));
    let status = rect(&ctx, "source_save_status");
    assert!(status.left() >= 0. && status.right() <= 960.);
    click(&mut app, &ctx, status);
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(labels.contains("저장할 파일.parfait"));
    assert!(labels.contains("15초"));
    assert!(labels.contains("그림 · 첫 그림"));
    assert!(
        ctx.content_rect()
            .contains_rect(rect(&ctx, ("source_save_view", a.document_id)))
    );
    assert!(labels.contains("OS의 권한 확인 창"));
    assert!(labels.contains("저장 요청 시점"));
    click(&mut app, &ctx, rect(&ctx, ("source_save_view", a.document_id)));
    assert_eq!(app.documents.active_key(), Some(a));
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert_eq!(app.documents.get(b).unwrap().document, other);
    let point = egui::vec2(2., 2.);
    app.tools.drag = Some(crate::tools::ToolDrag {
        owner: a,
        revision: app.documents.active_session.document.revision,
        kind: crate::tools::ToolKind::AutoLayer,
        start: point,
        end: point,
        points: vec![[2., 2.]],
        mode: parfait_core::SelectionMode::Replace,
    });
    app.tool_pointer_up(point, false, &ctx);
    assert!(app.region_tools_busy());
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(labels.contains("영역 계산 중"));
    assert!(labels.contains("원본 저장 중 · 1"));
    assert!(rect(&ctx, "source_save_status").right() <= 960.);
    // In the real root frame region cancellation is polled before the tab
    // strip consumes Escape for its own drag. This focused UI fixture does
    // not advance region jobs while inspecting the two progress controls.
    let mut output = ctx.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        },
        |ui| app.poll_region_tools(ui.ctx()),
    );
    output.textures_delta.clear();
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.region_tools_busy() {
        // The worker is polled once per egui frame. Advance actual frames
        // while its cancellation drains rather than polling one frozen frame.
        let mut output = ctx
            .run_ui(Default::default(), |ui| app.poll_region_tools(ui.ctx()));
        output.textures_delta.clear();
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(app.documents.active_session.document, original);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    app.source_saves
        .pending
        .get_mut(&a.document_id)
        .unwrap()
        .key
        .session_epoch[0] ^= 1;
    assert!(app.pending_source_for(a).is_none());
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(!labels.contains("저장 중 · 첫 그림"));
    app.source_saves.pending.clear();
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(!labels.contains("원본 저장 중 · 1"));
}

#[test]
fn conflict_modal_escape_stale_controls_and_overwrite_keep_captured_owner_and_new_edits()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().join("profile")).unwrap();
    app.edit_named("A", |d| *d = Document::new(8, 8));
    let path = dir.path().join("대상 원본.parfait");
    app.save_project_to(path.clone()).unwrap();
    let a = app.documents.active_key().unwrap();
    let mut external = Document::new(8, 8);
    external.layers[1].opacity = 0.8;
    Parfait::write_project_document(&external, &path).unwrap();
    app.edit_named("Requested", |d| d.layers[1].opacity = 0.5);
    app.save_project_to_for(a, path.clone()).unwrap();
    app.edit_named("Later", |d| d.layers[1].opacity = 0.25);
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let b = app.new_document_tab(Document::new(3, 2)).unwrap();
    let other = app.documents.active_session.document.clone();
    drain(&mut app);
    assert_eq!(app.source_saves.prompts.len(), 1);
    let bytes = std::fs::read(&path).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![]);
    let labels = frame(&mut app, &ctx, vec![]).join("\n");
    assert!(labels.contains("저장할 파일이 변경되었습니다"));
    assert!(labels.contains("대상 원본.parfait"));
    assert!(labels.contains("대상 그림: 대상 원본"));
    assert!(labels.contains("저장 요청 시점의 그림"));
    let cancel = rect(&ctx, ("action_button", "취소"));
    let overwrite = rect(&ctx, "source_overwrite");
    let save_as = rect(&ctx, ("action_button", "다른 이름으로 저장…"));
    assert!(!cancel.intersects(save_as) && !save_as.intersects(overwrite));
    assert!((cancel.top() - overwrite.top()).abs() < 1.);
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new("test_window"), egui::vec2(410., 520.))
    });
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let choices = [
        rect(&ctx, "source_overwrite"),
        rect(&ctx, ("action_button", "다른 이름으로 저장…")),
        rect(&ctx, ("action_button", "취소")),
    ];
    assert!(
        choices.iter().all(|r| ctx.content_rect().contains_rect(*r)),
        "{choices:?}"
    );
    assert!(choices.windows(2).all(|p| !p[0].intersects(p[1])));
    let epoch = app.documents.get_by_key(a).unwrap().binding_epoch;
    app.documents.get_by_key_mut(a).unwrap().binding_epoch += 1;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, rect(&ctx, "source_overwrite"));
    assert_eq!(app.source_saves.prompts.len(), 1);
    app.documents.get_by_key_mut(a).unwrap().binding_epoch = epoch;
    frame(&mut app, &ctx, vec![]);
    escape(&mut app, &ctx);
    assert!(app.source_saves.prompts.is_empty());
    assert!(app.tabs.input_barrier);
    assert_eq!(app.documents.active_id(), Some(b));
    assert_eq!(app.documents.get_by_key(a).unwrap().document, before);
    assert_eq!(app.documents.get_by_key(a).unwrap().history.state_id(), state);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    app.save_project_to_for(a, path.clone()).unwrap();
    let captured = app.documents.get_by_key(a).unwrap().history.state_id();
    app.edit_named_for(a, "Another later edit", |d| {
        d.layers[1].opacity = 0.125
    });
    drain(&mut app);
    assert_eq!(app.source_saves.prompts.len(), 1);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, rect(&ctx, "source_overwrite"));
    drain(&mut app);
    assert!(app.error.is_none(), "{:?}", app.error);
    assert!(app.source_saves.prompts.is_empty());
    let owner = app.documents.get_by_key(a).unwrap();
    assert_eq!(owner.saved_edit_state, Some(captured));
    assert_eq!(owner.document.layers[1].opacity, 0.125);
    assert!(owner.modified());
    assert_eq!(app.documents.active_id(), Some(b));
    assert_eq!(app.documents.active_session.document, other);
    let loaded = Store::open_read_only(&path).unwrap().load().unwrap().unwrap();
    assert_eq!(loaded.document.layers[1].opacity, 0.25);
}
