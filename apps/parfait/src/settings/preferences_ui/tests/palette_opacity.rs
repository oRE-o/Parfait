use super::*;
use crate::workspace::{Location, Palette, Workspace};
use egui::{Id, Rect};

fn click(app: &mut Parfait, ctx: &egui::Context, id: Id) {
    let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(rect), "{rect:?}");
    click_at(app, ctx, rect.center());
}

fn click_at(app: &mut Parfait, ctx: &egui::Context, pos: egui::Pos2) {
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
    frame(app, ctx, vec![key(Key::F)]);
    frame(app, ctx, vec![Event::Text("Floating Panel".into())]);
    let out = frame(app, ctx, vec![]);
    assert!(visible(&out, "분리 팔레트"));
    assert!(!visible(&out, "UI 글꼴 크기"));
}

fn draft(app: &Parfait) -> &Workspace {
    &app.settings.dialog.as_ref().unwrap().workspace
}

fn input(app: &mut Parfait, ctx: &egui::Context, parts: &[&str]) {
    click(app, ctx, Id::new(("opacity_number", Palette::Brushes)));
    assert!(ctx.text_edit_focused());
    for &part in parts {
        frame(app, ctx, vec![Event::Text(part.into())]);
    }
    frame(app, ctx, vec![key(Key::Enter)]);
    frame(app, ctx, vec![]);
}

#[test]
fn enter_percentage_preview_apply_and_reopen_preserves_latest_geometry() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.workspace.panels[0].location = Location::Window;
    app.workspace.panels[0].window_rect = Some([30., 40., 240., 300.]);
    app.workspace.panels[1].inactive_opacity = 0.557;
    let art = app.documents.active_session.document.clone();
    app.persist_preferences(true);
    open(&mut app, &ctx);
    input(&mut app, &ctx, &["3", "5"]);
    assert_eq!(draft(&app).panels[0].inactive_opacity, 0.35);
    assert_eq!(app.workspace.panels[0].inactive_opacity, 1.);
    assert_eq!(app.settings.preview_opacity(&app.workspace.panels[0]), 0.35);
    let out = frame(&mut app, &ctx, vec![]);
    for text in ["독립 창", "불투명도 되돌리기", "모두 100%", "35%"]
    {
        assert!(visible(&out, text), "clipped {text}");
    }
    let new_bounds = Some([70., 80., 245., 305.]);
    app.workspace.panels[0].window_rect = new_bounds;
    app.workspace.panels.swap(0, 1);
    click(&mut app, &ctx, Id::new("settings_accept"));
    assert!(app.settings.dialog.is_none());
    assert!(art.same_edit_state(&app.documents.active_session.document));
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert_eq!(app.workspace.panels[1].palette, Palette::Brushes);
    assert_eq!(app.workspace.panels[1].inactive_opacity, 0.35);
    assert_eq!(app.workspace.panels[1].window_rect, new_bounds);
    assert_eq!(app.workspace.panels[0].inactive_opacity, 0.557);
}

#[test]
fn copy_and_restore_only_opacities_and_cancel_preserves_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.workspace.panels[1].inactive_opacity = 0.65;
    let before = app.workspace.clone();
    open(&mut app, &ctx);
    app.settings.dialog.as_mut().unwrap().candidate.autosave_delay_ms = 950;
    input(&mut app, &ctx, &["35%"]);
    assert_eq!(draft(&app).panels[0].inactive_opacity, 0.35);
    click(
        &mut app,
        &ctx,
        Id::new(("flat_icon", "보조 도구 불투명도를 모든 팔레트에 적용")),
    );
    assert!(draft(&app).panels.iter().all(|p| p.inactive_opacity == 0.35));
    click(
        &mut app,
        &ctx,
        Id::new(("flat_icon", "보조 도구 불투명도를 100%로 복원")),
    );
    assert_eq!(draft(&app).panels[0].inactive_opacity, 1.);
    assert_eq!(draft(&app).panels[1].inactive_opacity, 0.35);
    for label in ["모두 100%", "불투명도 되돌리기"] {
        let output = frame(&mut app, &ctx, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|shape| {
                if let egui::Shape::Text(t) = &shape.shape
                    && t.galley.text() == label
                {
                    Some(t.pos + t.galley.size() * 0.5)
                } else {
                    None
                }
            })
            .unwrap();
        click_at(&mut app, &ctx, pos);
        if label == "모두 100%" {
            assert!(
                draft(&app).panels.iter().all(|p| p.inactive_opacity == 1.)
            );
        }
    }
    assert!(draft(&app).same_preferences(&before));
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().candidate.autosave_delay_ms,
        950
    );
    input(&mut app, &ctx, &["60"]);
    click(&mut app, &ctx, Id::new("settings_cancel"));
    assert!(app.settings.dialog.is_none());
    assert!(app.workspace.same_preferences(&before));
}

#[test]
fn floating_area_uses_draft_until_cancel_without_changing_saved_values() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.workspace.panels[0].location = Location::Floating;
    let render = |app: &mut Parfait, time| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                time: Some(time),
                events: vec![Event::PointerGone],
                ..Default::default()
            },
            |ui| app.draw_ui(ui),
        );
        output.textures_delta.clear();
        ctx.data(|d| {
            d.get_temp::<f32>(Id::new(("floating_alpha", Palette::Brushes)))
        })
        .unwrap()
    };
    assert_eq!(render(&mut app, 0.), 1.);
    app.execute_command(Command::EditPreferences, &ctx);
    app.settings.dialog.as_mut().unwrap().workspace.panels[0]
        .inactive_opacity = 0.35;
    render(&mut app, 0.1);
    assert_eq!(render(&mut app, 0.5), 0.35);
    app.persist_preferences(true);
    assert_eq!(app.workspace.panels[0].inactive_opacity, 1.);
    frame(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.settings.dialog.is_none());
    render(&mut app, 0.6);
    assert_eq!(render(&mut app, 0.9), 1.);
}
