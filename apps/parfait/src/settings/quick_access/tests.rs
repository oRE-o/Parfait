use super::*;
use crate::workspace::{Location, Palette};
use egui::{Context, Event, Id, Rect, ViewportId};
use parfait_core::Document;

fn frame(
    app: &mut Parfait,
    ctx: &Context,
    width: f32,
    child: bool,
    events: Vec<Event>,
) {
    let viewport = if child {
        Palette::QuickAccess.viewport_id()
    } else {
        ViewportId::ROOT
    };
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 450.));
    let mut input = egui::RawInput {
        viewport_id: viewport,
        screen_rect: Some(screen),
        events,
        ..Default::default()
    };
    if child {
        input.viewports.insert(
            viewport,
            egui::ViewportInfo {
                parent: Some(ViewportId::ROOT),
                inner_rect: Some(screen),
                ..Default::default()
            },
        );
    }
    let mut out = ctx.run_ui(input, |ui| {
        ui.set_width(width);
        let workspace = std::mem::take(&mut app.workspace);
        app.quick_access_ui(ui, 435., Some(&workspace));
        app.workspace = workspace;
        assert!(
            ui.min_rect().width() <= width + 0.1,
            "{width} {:?}",
            ui.min_rect()
        );
    });
    out.textures_delta.clear();
}

fn button(ctx: &Context, cmd: Command) -> (Rect, bool, bool) {
    ctx.data(|d| d.get_temp(Id::new(("quick_access", cmd)))).unwrap()
}

fn click(app: &mut Parfait, ctx: &Context, child: bool, cmd: Command) {
    for _ in 0..3 {
        frame(app, ctx, 180., child, vec![]);
    }
    let rect = if cmd == Command::EditQuickSettings {
        ctx.data(|d| d.get_temp::<Rect>(Id::new("quick_access_edit"))).unwrap()
    } else {
        button(ctx, cmd).0
    };
    let pos = rect.center();
    assert!(pos.x < 180. && pos.y < 435.);
    frame(app, ctx, 180., child, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            180.,
            child,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
}

#[test]
fn quick_access_docked_and_child_share_brush_order_and_guard_stale_edits() {
    use Command::*;
    for child in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
        let ctx = Context::default();
        crate::theme::apply(&ctx);
        app.documents.active_session.document = Document::new(8, 8);
        let original = app.documents.active_session.document.clone();
        app.options.quick =
            vec![BrushPreset(1), Undo, NewLayer, PaletteQuickAccess];
        app.brush.color = [7, 22, 99];
        app.execute_command(PaletteQuickAccess, &ctx);
        if child {
            app.workspace
                .panels
                .iter_mut()
                .find(|p| p.palette == Palette::QuickAccess)
                .unwrap()
                .location = Location::Window;
        }
        click(&mut app, &ctx, child, Undo);
        assert!(!button(&ctx, Undo).1);
        assert!(button(&ctx, PaletteQuickAccess).2);
        assert!(
            button(&ctx, BrushPreset(1)).0.bottom()
                < button(&ctx, Undo).0.top()
        );
        app.process_palette_shortcuts(&ctx);
        assert!(app.notice.is_none());
        click(&mut app, &ctx, child, BrushPreset(1));
        app.process_palette_shortcuts(&ctx);
        assert_eq!(app.tip_name, "Soft airbrush");
        assert_eq!(app.brush.color, [7, 22, 99]);
        click(&mut app, &ctx, child, NewLayer);
        assert_eq!(app.documents.active_session.document, original);
        app.process_palette_shortcuts(&ctx);
        assert_eq!(
            app.documents.active_session.document.layers.len(),
            original.layers.len() + 1
        );
        click(&mut app, &ctx, child, Undo);
        app.process_palette_shortcuts(&ctx);
        assert_eq!(
            app.documents.active_session.document.layers,
            original.layers
        );
        click(&mut app, &ctx, child, NewLayer);
        let first = app.documents.active_id().unwrap();
        app.new_document_tab(Document::new(11, 6)).unwrap();
        let second = app.documents.active_session.document.clone();
        app.process_palette_shortcuts(&ctx);
        assert_eq!(app.documents.active_session.document, second);
        assert_eq!(
            app.documents.get(first).unwrap().document.layers,
            original.layers
        );
        click(&mut app, &ctx, child, PaletteQuickAccess);
        app.process_palette_shortcuts(&ctx);
        assert!(!app.command_selected(PaletteQuickAccess));
    }
}

#[test]
fn quick_access_columns_wrap_and_empty_panel_opens_shared_settings() {
    use Command::*;
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().into()).unwrap();
    let ctx = Context::default();
    crate::theme::apply(&ctx);
    app.options.quick =
        vec![NewLayer, ToolPicker, BrushPreset(2), EditCommandBarSettings];
    for width in [180., 540.] {
        for _ in 0..3 {
            frame(&mut app, &ctx, width, false, vec![]);
        }
        let a = button(&ctx, NewLayer).0;
        let b = button(&ctx, ToolPicker).0;
        if width == 180. {
            assert!(a.bottom() < b.top());
        } else {
            assert!(a.right() < b.left());
        }
    }
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    frame(&mut app, &ctx, 180., false, vec![]);
    app.options.quick.clear();
    click(&mut app, &ctx, false, EditQuickSettings);
    app.process_palette_shortcuts(&ctx);
    assert_eq!(
        app.settings.dialog.as_ref().unwrap().command,
        EditQuickSettings
    );
}
