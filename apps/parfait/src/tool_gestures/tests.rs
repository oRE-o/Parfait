use super::*;
use parfait_core::Document;

fn rows(app: &Parfait) -> Vec<(u64, bool, bool)> {
    app.documents
        .active_session
        .history
        .rows()
        .map(|row| (row.id, row.current, row.future))
        .collect()
}

#[test]
fn rejected_gestures_preserve_undo_redo_before_history_eviction() {
    #[derive(Clone, Copy, Debug)]
    enum Reason {
        NoReference,
        NoMove,
        ShortGradient,
        Locked,
        Hidden,
        ShortLasso,
        EmptySelection,
        NoOpacity,
    }
    for (kind, reason) in [
        (K::AutoReference, Reason::NoReference),
        (K::FillReference, Reason::NoReference),
        (K::MoveLayer, Reason::NoMove),
        (K::Object, Reason::NoMove),
        (K::LinearGradient, Reason::ShortGradient),
        (K::RadialGradient, Reason::ShortGradient),
        (K::MoveLayer, Reason::Locked),
        (K::FillLayer, Reason::Locked),
        (K::LinearGradient, Reason::Hidden),
        (K::Lasso, Reason::ShortLasso),
        (K::FillLayer, Reason::EmptySelection),
        (K::Line, Reason::NoOpacity),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_document_tabs(dir.path().to_owned()).unwrap();
        let doc = &mut app.documents.active_session.document;
        *doc = Document::new(32, 32);
        match reason {
            Reason::Locked => doc.layers[1].locked = true,
            Reason::Hidden => doc.layers[1].visible = false,
            Reason::EmptySelection => {
                doc.set_selection(Some(MaskCoverage::Uniform(0)));
            }
            _ => {}
        }
        if matches!(reason, Reason::NoOpacity) {
            app.tools.opacity = 0.;
        }
        let session = &mut *app.documents.active_session;
        for value in 1..=5 {
            session.history.begin(&session.document, "Fixture paint");
            Arc::make_mut(&mut session.document.layers[1].pixels)[0] = value;
            session.document.touch();
            assert!(session.history.commit(&session.document));
        }
        assert!(session.history.undo(&mut session.document));
        assert!(session.history.can_undo() && session.history.can_redo());
        // Find the actual census floor rather than assuming which buffers are shared.
        let original_limit = app.documents.retained_limit;
        let (mut low, mut high) = (0, original_limit);
        while low < high {
            let mid = low + (high - low) / 2;
            app.documents.retained_limit = mid;
            if app.can_reserve_pixel_headroom(0) {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        let reservation = 32 * 32 * 14 + 1024 * 1024;
        app.documents.retained_limit = low + reservation - 1;
        assert!(!app.can_reserve_pixel_headroom(reservation));
        let before = app.documents.active_session.document.clone();
        let history = rows(&app);
        let state = app.documents.active_session.history.state_id();
        let start = egui::vec2(4., 4.);
        let end = if matches!(reason, Reason::NoMove) {
            start + Vec2::splat(0.2)
        } else if matches!(reason, Reason::ShortGradient) {
            start + Vec2::splat(0.02)
        } else {
            egui::vec2(10., 10.)
        };
        app.tools.drag = Some(ToolDrag {
            owner: app.documents.active_session.key,
            revision: before.revision,
            kind,
            start,
            end: start,
            points: vec![[start.x, start.y]],
            mode: SelectionMode::Replace,
        });
        app.tool_pointer_up(end, false, &egui::Context::default());
        assert!(app.tools.drag.is_none());
        assert_eq!(
            app.documents.active_session.document, before,
            "{kind:?}/{reason:?}"
        );
        assert_eq!(rows(&app), history, "{kind:?}/{reason:?}");
        assert_eq!(app.documents.active_session.history.state_id(), state);
        assert_eq!(app.documents.active_session.edit_reservation, 0);
        let session = &mut *app.documents.active_session;
        assert!(session.history.undo(&mut session.document));
        assert!(session.history.redo(&mut session.document));
        assert_eq!(session.document.layers, before.layers);
        // Prove this fixture would actually discard old undo if reservation came first.
        assert!(app.reserve_pixel_headroom(reservation));
        assert!(rows(&app).len() < history.len(), "{kind:?}/{reason:?}");
    }
}
