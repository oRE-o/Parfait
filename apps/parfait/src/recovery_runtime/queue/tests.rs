use super::*;
use parfait_storage::{NativePath, SessionStore};

pub(in crate::recovery_runtime) fn click(
    app: &mut Parfait,
    ctx: &egui::Context,
    label: &str,
) {
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                app.document_tabs_ui(ui);
            },
        );
        out.textures_delta.clear();
    };
    for _ in 0..4 {
        frame(app, vec![]);
    }
    let r = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("recovery", label))))
        .unwrap();
    let strip = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_tab_strip")))
        .unwrap();
    assert!(
        ctx.content_rect().contains_rect(r) && strip.contains_rect(r),
        "{label}: {r:?} {strip:?}"
    );
    let pos = r.center();
    for pressed in [true, false] {
        frame(
            app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn skip_reappears_after_clean_exit_and_locate_preserves_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let source_dir = tempfile::tempdir().unwrap();
    let source = source_dir.path().join("바다 그림.parfait");
    let missing = source_dir
        .path()
        .join(format!("{}.parfait", "아주 긴 그림 이름 ".repeat(6)));
    let registry = dir.path().join("session.sqlite");
    let id = [42; 16];
    SessionStore::open(&registry)
        .unwrap()
        .register(id, Some(NativePath::encode(&missing).unwrap()))
        .unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let name =
        identity(&app.recovery_runtime.as_ref().unwrap().pending_restore[0]);
    assert!(
        name.0.ends_with(".parfait")
            && name.1.contains(&parfait_storage::document_hex(id))
    );
    let context = || {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        ctx.style_mut_of(egui::Theme::Dark, |s| {
            s.animation_time = 0.;
            s.text_styles.insert(
                egui::TextStyle::Button,
                egui::FontId::proportional(24.),
            );
        });
        ctx
    };
    let ctx = context();
    assert!(app.documents.is_empty());
    click(&mut app, &ctx, "이번만 건너뛰기");
    assert!(app.recovery_runtime.as_ref().unwrap().pending_restore.is_empty());
    app.flush_document_recovery(true).unwrap();
    drop(app);
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = context();
    let doc = parfait_core::Document::new(7, 11);
    Parfait::write_project_document(&doc, &source).unwrap();
    let bytes = std::fs::read(&source).unwrap();
    crate::file_dialog::tests::mock(
        &ctx,
        vec![None, Some(vec![registry]), Some(vec![source.clone()])],
    );
    for _ in 0..2 {
        click(&mut app, &ctx, "원본 찾기…");
        assert!(app.documents.is_empty());
        let pending = &app.recovery_runtime.as_ref().unwrap().pending_restore;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].record.document_id, id);
        assert_eq!(identity(&pending[0]), name);
    }
    click(&mut app, &ctx, "원본 찾기…");
    assert_eq!(app.documents.active_id().unwrap().bytes(), id);
    assert_eq!(app.documents.active_session.document.layers, doc.layers);
    assert!(app.recovery_runtime.as_ref().unwrap().pending_restore.is_empty());
    app.flush_document_recovery(true).unwrap();
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
}
