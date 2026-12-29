use super::*;
use egui::Id;

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    width: f32,
    events: Vec<Event>,
) {
    let viewport = Palette::Swatches.viewport_id();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 330.));
    let mut input = egui::RawInput {
        viewport_id: viewport,
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    input.viewports.insert(
        viewport,
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            inner_rect: Some(screen),
            ..Default::default()
        },
    );
    let mut out = ctx.run_ui(input, |ui| {
        ui.set_width(width);
        app.palette(ui, Palette::Swatches, 320.);
        assert!(ui.min_rect().width() <= width + 0.1, "{:?}", ui.min_rect());
    });
    out.textures_delta.clear();
}

#[test]
fn swatch_panel_keeps_set_switches_separate_from_ink_and_tab_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.documents.active_session.document = Document::new(8, 8);
    let first = app.documents.active_id().unwrap();
    let original = app.documents.active_session.document.clone();
    let second = app.new_document_tab(Document::new(12, 6)).unwrap();
    let other = app.documents.active_session.document.clone();
    let states = [first, second]
        .map(|id| app.documents.get(id).unwrap().history.state_id());
    let cmd = Command::PaletteSwatches;
    assert_eq!(cmd.palette(), Some(Palette::Swatches));
    assert!(
        cmd.matches_search("swatchespanel") && cmd.matches_search("색상견본")
    );
    app.execute_command(cmd, &ctx);
    app.tools.primary = RED;
    app.tools.secondary = BLUE;
    app.brush.color = BLUE;
    app.tools.color_slot = 1;
    app.tools.front_color = 1;
    app.tools.recent_colors.record(GOLD);
    app.tools.pinned_colors.pins_mut().record(RED);
    app.tools.pinned_colors.add(false);
    app.tools.pinned_colors.rename("색연필").unwrap();
    let width = 180.;
    let add = || {
        ctx.data(|d| d.get_temp::<(Rect, bool)>(Id::new("panel_add"))).unwrap()
    };
    let click = |app: &mut Parfait, id: Id, modifiers: Modifiers| {
        let r = if id == Id::new("panel_add") {
            add().0
        } else {
            ctx.data(|d| d.get_temp::<Rect>(id))
                .unwrap_or_else(|| panic!("missing panel control {id:?}"))
        };
        assert!(
            Rect::from_min_size(Pos2::ZERO, vec2(width, 330.)).contains_rect(r),
            "{id:?} {r:?}"
        );
        let pos = r.center();
        frame(app, &ctx, width, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                &ctx,
                width,
                vec![
                    Event::ModifiersChanged(modifiers),
                    Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers,
                    },
                ],
            );
        }
        frame(app, &ctx, width, vec![Event::ModifiersChanged(Modifiers::NONE)]);
    };
    for _ in 0..4 {
        frame(&mut app, &ctx, width, vec![]);
    }
    assert!(add().1);
    click(&mut app, Id::new("panel_add"), Modifiers::NONE);
    assert_eq!(app.tools.pinned_colors.pins().inks(), [BLUE]);
    assert!(!add().1);
    click(&mut app, Id::new("panel_set_combo"), Modifiers::NONE);
    frame(&mut app, &ctx, width, vec![]);
    click(&mut app, Id::new(("set_choice", 0usize)), Modifiers::NONE);
    assert_eq!(app.tools.pinned_colors.index(), 0);
    assert_eq!(app.brush.color, BLUE);
    let pin = Id::new(("panel_pinned", true, 0usize));
    let recent = Id::new(("panel_recent", true, 0usize));
    click(&mut app, recent, Modifiers::ALT);
    assert_eq!(
        (app.tools.primary, app.tools.secondary, app.brush.color),
        (GOLD, BLUE, BLUE)
    );
    app.tools.color_slot = 2;
    frame(&mut app, &ctx, width, vec![]);
    assert!(!add().1);
    click(&mut app, pin, Modifiers::NONE);
    assert_eq!((app.tools.color_slot, app.brush.color), (1, RED));
    assert!(app.activate_document(first, false));
    assert_eq!(app.tools.pinned_colors.index(), 0);
    assert_eq!(app.tools.recent_colors.inks(), [GOLD]);
    assert_eq!(app.brush.color, RED);
    assert_eq!(app.documents.get(first).unwrap().document, original);
    assert!(app.begin_canvas_stroke(Point { x: 4., y: 4., pressure: 1. }));
    click(&mut app, recent, Modifiers::NONE);
    assert_eq!(app.brush.color, RED);
    app.cancel_edit();
    click(&mut app, Id::new("panel_manage"), Modifiers::NONE);
    assert!(app.settings.swatches.is_some());
    assert!(!app.activate_document(second, false));
    press(&mut app, &ctx, egui::Key::Escape);
    assert!(
        app.documents.get(first).unwrap().document.same_edit_state(&original)
    );
    assert_eq!(app.documents.get(second).unwrap().document, other);
    assert_eq!(
        [first, second].map(|id| app
            .documents
            .get(id)
            .unwrap()
            .history
            .state_id()),
        states
    );
}

#[test]
fn swatch_panel_grid_reflows_and_does_not_clip_controls_in_a_narrow_column() {
    let (_dir, mut app, ctx) = setup();
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.tools.pinned_colors.rename(&"색".repeat(40)).unwrap();
    for i in 0..24 {
        app.tools.pinned_colors.pins_mut().record([i, 2, 3]);
    }
    let tile = |i: usize| {
        ctx.data(|d| d.get_temp::<Rect>(Id::new(("panel_pinned", true, i))))
            .unwrap()
    };
    for (width, cols) in [(180., 6), (230., 8), (340., 12), (600., 24)] {
        for _ in 0..4 {
            frame(&mut app, &ctx, width, vec![]);
        }
        let first = tile(0);
        assert_eq!(first.top(), tile(cols - 1).top());
        if cols < 24 {
            assert!(tile(cols).top() > first.bottom());
        }
        let button =
            ctx.data(|d| d.get_temp::<Rect>(Id::new("panel_manage"))).unwrap();
        assert!(
            button.right() <= width && button.bottom() <= first.top(),
            "{button:?} {first:?}"
        );
        assert!(tile(23).right() <= width);
        let (_, enabled) = ctx
            .data(|d| d.get_temp::<(Rect, bool)>(Id::new("panel_add")))
            .unwrap();
        assert!(!enabled);
    }
}

#[test]
fn an_empty_set_can_sample_starters_without_pinning_until_requested() {
    let (_dir, mut app, ctx) = setup();
    let original = app.documents.active_session.document.clone();
    let click = |app: &mut Parfait, id| {
        for _ in 0..3 {
            frame(app, &ctx, 180., vec![]);
        }
        let pos = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap().center();
        frame(app, &ctx, 180., vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                &ctx,
                180.,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
    };
    click(&mut app, Id::new(("panel_starter", true, 3usize)));
    assert_eq!(app.brush.color, super::super::mixing::STARTERS[3]);
    assert!(app.tools.pinned_colors.pins().inks().is_empty());
    click(&mut app, Id::new("panel_add_starters"));
    assert_eq!(
        app.tools.pinned_colors.pins().inks(),
        super::super::mixing::STARTERS
    );
    assert_eq!(app.brush.color, super::super::mixing::STARTERS[3]);
    assert!(app.tools.recent_colors.inks().is_empty());
    assert_eq!(app.documents.active_session.document, original);
}
