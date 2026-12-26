use super::*;
use egui::Id;

#[test]
fn folder_blend_search_samples_reset_cancel_and_save() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.options.mask_opacity = 71;
    let before = app.documents.active_session.document.clone();
    let draft = |app: &Parfait| {
        app.settings.dialog.as_ref().unwrap().candidate.folder_through
    };
    for accept in [false, true] {
        app.execute_command(Command::EditPreferences, &ctx);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        for query in [
            "레이어 폴더",
            "Use Through blending mode for new layer folders",
            "그룹 합성 모드",
            "Pass Through",
        ] {
            frame(&mut app, &ctx, vec![key(Key::F)]);
            frame(&mut app, &ctx, vec![Event::Text(query.into())]);
            let out = frame(&mut app, &ctx, vec![]);
            for label in [
                "새 폴더 합성 모드",
                "표준",
                "통과",
                "레이어 폴더 작성 시 합성 모드를 통과로 하기",
            ] {
                assert!(visible(&out, label), "{query} {label}");
            }
            assert!(!visible(&out, "복제 시 레이어명"));
        }
        assert!(!draft(&app));
        click(&mut app, &ctx, Id::new("folder_check"));
        assert!(draft(&app));
        click(&mut app, &ctx, Id::new("folder_reset"));
        assert!(!draft(&app));
        for pass in [true, false, true] {
            click(&mut app, &ctx, Id::new(("folder_sample", pass)));
            assert_eq!(draft(&app), pass);
        }
        assert!(!app.options.folder_through);
        click(
            &mut app,
            &ctx,
            Id::new(if accept { "settings_accept" } else { "settings_cancel" }),
        );
        assert!(app.settings.dialog.is_none());
        assert_eq!(app.options.folder_through, accept);
        assert_eq!(app.documents.active_session.document, before);
    }
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.options.folder_through);
    assert_eq!(app.options.mask_opacity, 71);
}

#[test]
fn folder_blend_legacy_default_and_unknown_value_protection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.options.show_new_masks = true;
    app.persist_preferences(true);
    let mut saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    let path = dir.path().join("preferences.sqlite");
    saved["version"] = 49.into();
    saved["options"].as_object_mut().unwrap().remove("folder_through");
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(app.options.show_new_masks);
    assert!(!app.options.folder_through);
    drop(app);
    saved["version"] = crate::preferences::VERSION.into();
    saved["options"]["folder_through"] = "unknown".into();
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), saved.to_string());
}
