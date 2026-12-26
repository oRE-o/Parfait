use super::*;
use crate::mask_area::{TINT, Tint};
use egui::{Id, Rect};

fn click(app: &mut Parfait, ctx: &egui::Context, id: Id) {
    let r = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(r), "{r:?}");
    let pos = r.center();
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    frame(app, ctx, vec![]);
}
fn open(app: &mut Parfait, ctx: &egui::Context) {
    app.execute_command(Command::EditPreferences, ctx);
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
    for query in [
        "Mask Overlay",
        "영역 표시 불투명도",
        "Opacity of Mask",
        "마스크 영역 표시",
    ] {
        frame(app, ctx, vec![key(Key::F)]);
        frame(app, ctx, vec![Event::Text(query.into())]);
        let out = frame(app, ctx, vec![]);
        assert!(visible(&out, "레이어 마스크"), "{query}");
        assert!(!visible(&out, "복제 시 레이어명"));
        assert!(visible(&out, "마스크 작성 시 마스크 영역 표시"), "{query}");
    }
}

#[test]
fn mask_display_draft_previews_cancels_restores_and_persists_without_layer_edits()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.options.mask_color = [11, 22, 33];
    app.options.mask_opacity = 67;
    let doc = &mut app.documents.active_session.document;
    *doc = parfait_core::Document::new(8, 8);
    doc.create_layer_mask(1, 0);
    let before = doc.clone();
    let old = app.options.clone();
    let saved = app.documents.active_session.history.state_id();
    open(&mut app, &ctx);
    assert!(app.mask_display_overlay().is_none());
    click(&mut app, &ctx, Id::new("mask_preview"));
    assert!(app.active_mask_overlay().is_none());
    assert_eq!(app.mask_display_overlay().unwrap().tint.rgb, [11, 22, 33]);
    click(&mut app, &ctx, Id::new("mask_reset"));
    assert_eq!(app.mask_display_overlay().unwrap().tint, Tint::default());
    click(&mut app, &ctx, Id::new("mask_undo"));
    assert_eq!(app.mask_display_overlay().unwrap().tint.rgb, [11, 22, 33]);
    click(&mut app, &ctx, Id::new(("mask_swatch", "빨강")));
    click(&mut app, &ctx, Id::new("mask_on_create"));
    assert_eq!(app.mask_display_overlay().unwrap().tint.rgb, [255, 0, 0]);
    assert_eq!(app.options, old);
    click(&mut app, &ctx, Id::new("settings_cancel"));
    assert_eq!(app.options, old);
    assert!(app.mask_display_overlay().is_none());
    app.execute_command(Command::ShowMaskArea, &ctx);
    open(&mut app, &ctx);
    click(&mut app, &ctx, Id::new(("mask_swatch", "파랑")));
    click(&mut app, &ctx, Id::new("mask_opacity"));
    frame(&mut app, &ctx, vec![Event::Text("35".into())]);
    frame(&mut app, &ctx, vec![key(Key::Enter)]);
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, Id::new("mask_on_create"));
    assert_eq!(
        app.mask_display_overlay().unwrap().tint,
        Tint { rgb: [0, 0, 255], alpha: 89 }
    );
    click(&mut app, &ctx, Id::new("settings_accept"));
    assert!(app.settings.dialog.is_none());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.state_id(), saved);
    assert_eq!(app.mask_display_overlay().unwrap().tint.rgb, [0, 0, 255]);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.options.mask_color, [0, 0, 255]);
    assert_eq!(app.options.mask_opacity, 35);
    assert!(app.options.show_new_masks);
    assert!(app.active_mask_overlay().is_none());
}

#[test]
fn mask_display_legacy_default_and_invalid_opacity_protection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.options.copy_naming = parfait_core::CopyNaming::Korean;
    app.persist_preferences(true);
    let mut saved: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    drop(app);
    let path = dir.path().join("preferences.sqlite");
    saved["version"] = 48.into();
    for k in ["mask_opacity", "mask_color", "show_new_masks"] {
        saved["options"].as_object_mut().unwrap().remove(k);
    }
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.options.mask_color, TINT);
    assert_eq!(app.options.mask_opacity, 50);
    assert!(!app.options.show_new_masks);
    assert_eq!(app.options.copy_naming, parfait_core::CopyNaming::Korean);
    drop(app);
    saved["version"] = crate::preferences::VERSION.into();
    saved["options"]["mask_opacity"] = 101.into();
    parfait_storage::save_preferences(&path, &saved.to_string()).unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(app.preferences_read_failed);
    app.persist_preferences(true);
    assert_eq!(app.saved_preferences_json(), saved.to_string());
}

#[test]
fn mask_display_palette_link_filters_to_controls_and_cancel_removes_canvas_tint()
 {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let doc = &mut app.documents.active_session.document;
    *doc = parfait_core::Document::new(32, 32);
    doc.create_layer_mask(1, 0);
    let before = doc.clone();
    let mut menu = |events| {
        ctx.run_ui(
            egui::RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(320., 512.),
                )),
                ..Default::default()
            },
            |ui| app.layer_mask_menu(ui),
        )
        .textures_delta
        .clear();
    };
    menu(vec![]);
    menu(vec![]);
    let pos = ctx
        .data(|d| {
            d.get_temp::<Rect>(Id::new(("menu_item", "마스크 표시 설정…")))
        })
        .unwrap()
        .center();
    for pressed in [true, false] {
        menu(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let out = frame(&mut app, &ctx, vec![]);
    assert!(visible(&out, "레이어 마스크"));
    assert!(!visible(&out, "복제 시 레이어명"));
    click(&mut app, &ctx, Id::new("mask_preview"));
    click(&mut app, &ctx, Id::new(("mask_swatch", "빨강")));
    let check = |app: &mut Parfait, color| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        let id = app.render_cache.texture.as_ref().unwrap().id();
        let egui::ImageData::Color(image) =
            &out.textures_delta.set.get(&id).unwrap().last().unwrap().image;
        let correct = image.pixels.iter().all(|p| *p == color);
        out.textures_delta.clear();
        assert!(correct);
    };
    check(&mut app, egui::Color32::from_rgb(255, 127, 127));
    click(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    check(&mut app, egui::Color32::WHITE);
    assert_eq!(app.documents.active_session.document, before);
}
