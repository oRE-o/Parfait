use super::*;
use Command::{CanvasPaletteColor as CANVAS, ParentPaletteColor as PARENT};
use parfait_storage::psd;

const RED: [u8; 3] = [217, 53, 30];
const BLUE: [u8; 3] = [25, 48, 213];

fn setup() -> (tempfile::TempDir, Parfait, egui::Context, LayerId) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(8, 8);
    doc.add_layer();
    let folder = doc.group_layers_in_folder(6, "Folder".into()).unwrap();
    doc.set_layer_color(doc.layers[1].id, Some(RED));
    doc.set_layer_color(doc.layers[2].id, Some(BLUE));
    doc.active = 2;
    app.set_layer_selection(6, 2);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx, folder)
}

fn labels(app: &Parfait, folder: LayerId) -> [Option<[u8; 3]>; 2] {
    let s = &app.documents.active_session;
    let d = &s.document;
    let marks = &s.layer_ui.palette_display;
    [
        marks.row(d, d.layer_index(folder).unwrap()).map(|(_, c)| c),
        marks.source(d, None).map(|(_, c)| c),
    ]
}

fn export(doc: &Document) -> Vec<u8> {
    let mut bytes = Vec::new();
    psd::write(doc, &mut bytes, Default::default(), || false).unwrap();
    bytes
}

#[test]
fn marks_follow_ids_through_moves_order_deletion_and_history_without_art_edits()
{
    let (_dir, mut app, ctx, folder) = setup();
    let before = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    let bytes = export(&before);
    for command in [PARENT, CANVAS] {
        app.execute_command(command, &ctx);
        assert!(app.palette_display_checked(command));
    }
    let s = &app.documents.active_session;
    assert_eq!(s.document, before);
    assert_eq!(s.history.state_id(), state);
    assert_eq!(export(&s.document), bytes);
    assert_eq!(s.document.layer_color(folder), None);
    assert_eq!(labels(&app, folder), [Some(BLUE); 2]);
    app.edit(|d| assert!(d.set_layer_color(folder, Some([8, 9, 10]))));
    assert_eq!(labels(&app, folder), [Some([8, 9, 10]), Some(BLUE)]);
    app.undo();
    app.edit(|d| assert!(d.move_layer_subtrees(4, 1, Some(folder))));
    assert_eq!(labels(&app, folder), [Some(RED); 2]);
    app.undo();
    assert_eq!(labels(&app, folder), [Some(BLUE); 2]);
    app.edit(|d| assert!(d.move_layer_subtrees(4, 4, None)));
    assert_eq!(labels(&app, folder), [Some(RED), Some(BLUE)]);
    app.edit(|d| assert!(d.delete_layer_subtrees(8)));
    assert_eq!(labels(&app, folder), [Some(RED); 2]);
    app.undo();
    assert_eq!(labels(&app, folder), [Some(RED), Some(BLUE)]);
    app.redo();
    assert_eq!(labels(&app, folder), [Some(RED); 2]);
}

#[test]
fn selection_skips_ineligible_layers_and_can_clear_after_label_removal() {
    let (_dir, mut app, ctx, folder) = setup();
    app.select_layer(0);
    for c in [PARENT, CANVAS] {
        assert!(app.command_disabled_reason(c).is_some());
    }
    app.select_layer(1);
    app.execute_command(PARENT, &ctx);
    app.set_layer_selection(7, 1);
    assert!(!app.palette_display_checked(PARENT));
    app.execute_command(PARENT, &ctx);
    assert!(app.palette_display_checked(PARENT));
    assert_eq!(labels(&app, folder), [Some(BLUE), None]);
    app.edit(|d| assert!(d.set_layer_color(d.layers[2].id, None)));
    assert_eq!(labels(&app, folder), [Some(RED), None]);
    app.select_layer(2);
    assert!(app.palette_display_checked(PARENT));
    app.execute_command(PARENT, &ctx);
    assert!(app.command_disabled_reason(PARENT).is_some());
    app.undo();
    assert_eq!(labels(&app, folder), [Some(RED), None]);
    app.workspace.resizing = true;
    assert!(app.command_disabled_reason(CANVAS).is_some());
}

#[test]
fn collapsed_folder_paints_dashes_and_rotated_mirrored_canvas_gets_one_overlay()
{
    let (_dir, mut app, ctx, folder) = setup();
    app.execute_command(PARENT, &ctx);
    app.execute_command(CANVAS, &ctx);
    app.select_layer(3);
    app.documents.active_session.layer_ui.list.collapsed.push(folder);
    app.update_previews(&ctx);
    let frame = |app: &mut Parfait| {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                ..Default::default()
            },
            |ui| {
                app.prepare_layer_list(ui.ctx());
                egui::Panel::left("test_layers")
                    .exact_size(240.)
                    .show(ui, |ui| app.palette(ui, Palette::Layers, 500.));
                egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
            },
        )
    };
    frame(&mut app).textures_delta.clear();
    let view = &mut app.documents.active_session.view;
    view.angle = 0.42;
    view.flip_horizontal = true;
    view.zoom = 16.;
    let mut out = frame(&mut app);
    out.textures_delta.clear();
    let (row, _) = ctx
        .data(|d| {
            d.get_temp::<(Rect, Rect)>(egui::Id::new((
                "layer_row_area",
                3usize,
            )))
        })
        .unwrap();
    let canvas =
        ctx.data(|d| d.get_temp::<Rect>(egui::Id::new("canvas_rect"))).unwrap();
    let view = &app.documents.active_session.view;
    let size = egui::vec2(8., 8.);
    let expected =
        [egui::Vec2::ZERO, egui::vec2(8., 0.), size, egui::vec2(0., 8.)]
            .map(|p| view.screen(p, canvas, size));
    let mut bars = 0;
    let mut overlays = 0;
    for s in out.shapes {
        match s.shape {
            egui::Shape::Rect(r)
                if r.fill == Color32::from_rgb(25, 48, 213)
                    && row.contains_rect(r.rect) =>
            {
                assert_eq!(r.rect.width(), 3.);
                assert!(r.rect.height() <= 6.);
                bars += 1;
            }
            egui::Shape::Mesh(m)
                if m.vertices.len() == 4
                    && m.vertices.iter().all(|v| {
                        v.color
                            == Color32::from_rgba_unmultiplied(25, 48, 213, 48)
                    }) =>
            {
                assert_eq!(m.indices, [0, 1, 2, 0, 2, 3]);
                assert_eq!(
                    m.vertices.iter().map(|v| v.pos).collect::<Vec<_>>(),
                    expected
                );
                assert!(canvas.contains_rect(s.clip_rect));
                overlays += 1;
            }
            _ => {}
        }
    }
    assert!(bars >= 2);
    assert_eq!(overlays, 1);
}
