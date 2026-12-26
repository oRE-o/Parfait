use super::*;
use egui::{Event, ImeEvent, Modifiers, PointerButton, Pos2};

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(8, 8);
    doc.layers[1].name = "눈 Ink".into();
    assert!(doc.create_layer_mask(1, 255));
    let folder = doc.group_layers_in_folder(2, "얼굴".into()).unwrap();
    doc.set_layer_color(doc.layers[1].id, Some([12, 34, 56]));
    doc.active = 0;
    doc.add_layer();
    doc.layers[1].name = "눈 Ink".into();
    doc.active = 0;
    let folder_index = doc.layer_index(folder).unwrap();
    doc.layers[folder_index].locked = true;
    doc.layers[folder_index].visible = false;
    app.documents.active_session.layer_ui.list.collapsed.push(folder);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    (dir, app, ctx)
}
fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<Event>) {
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(960., 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| app.draw_ui(ui),
    )
    .textures_delta
    .clear();
}
fn open(app: &mut Parfait, ctx: &egui::Context) {
    app.execute_command(Command::SearchLayers, ctx);
    assert!(app.settings.layer_search.is_some());
    assert!(app.command_disabled_reason(Command::SearchLayers).is_some());
    for _ in 0..3 {
        frame(app, ctx, vec![]);
    }
}
fn key(k: Key, m: Modifiers) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: m,
    }
}
fn press(app: &mut Parfait, ctx: &egui::Context, k: Key) {
    frame(app, ctx, vec![key(k, Modifiers::NONE)]);
    let mut up = key(k, Modifiers::NONE);
    if let Event::Key { pressed, .. } = &mut up {
        *pressed = false;
    }
    frame(app, ctx, vec![up]);
}
fn click(app: &mut Parfait, ctx: &egui::Context, id: Id) {
    let rect = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
    assert!(ctx.content_rect().contains_rect(rect), "{rect:?}");
    let pos = rect.center();
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    frame(app, ctx, vec![]);
}
fn dialog(app: &Parfait) -> &LayerSearch {
    app.settings.layer_search.as_ref().unwrap()
}

#[test]
fn filters_include_native_content_ancestors_custom_color_and_duplicate_names() {
    let (_dir, mut app, ctx) = setup();
    for q in ["Find Layer", "레이어 찾기", "Layer Filter"] {
        assert!(
            crate::shortcuts::CommandQuery::new(q)
                .matches(Command::SearchLayers, &app.keymap)
        );
    }
    let doc = &app.documents.active_session.document;
    assert_eq!(doc.layers.len(), 4);
    let hidden = Row::new(doc, 2);
    assert_eq!(hidden.path, "얼굴");
    assert_eq!(&hidden.flags[..3], &[false, true, true]);
    let f = Filters {
        properties: [2, 1, 1, 0, 0, 0, 0],
        color: Some(Some([12, 34, 56])),
        kind: Some(Kind::Raster),
        ..Default::default()
    };
    assert!(f.matches(&hidden, &search_text("눈 INK")));
    assert!(!f.matches(&Row::new(doc, 1), "눈"));
    assert_eq!(color_name(hidden.color), "#0C2238");
    assert_eq!(Kind::of(doc, 3), Kind::Folder);
    for (cmd, kind, alias) in [
        (Command::NewTextLayer, Kind::Text, "type"),
        (Command::NewVectorLayer, Kind::Vector, "벡터"),
    ] {
        app.execute_command(cmd, &ctx);
        let draft = app.native_dialog.take().unwrap();
        let doc = &mut app.documents.active_session.document;
        doc.create_content_layer((*draft.body).clone(), "Content".into())
            .unwrap();
        let row = Row::new(doc, doc.active);
        assert_eq!(row.kind, kind);
        assert!(Filters::default().matches(&row, alias));
        assert!(!Filters::default().matches(&row, "raster"));
    }
    let owner = app.documents.active_session.key;
    let doc = &mut app.documents.active_session.document;
    doc.active = doc.layers.len() - 1;
    let folder = LayerSearch::new(owner, doc);
    assert_eq!(folder.folder, Some(1 << (doc.active - 1)));
    doc.layers[1].reference = true;
    doc.layers[1].alpha_locked = true;
    let f = Filters { properties: [0, 0, 0, 1, 2, 1, 2], ..Default::default() };
    assert!(f.matches(&Row::new(doc, 1), ""));
    assert!(!f.matches(&Row::new(doc, 2), ""));
    doc.active = 0;
    assert!(doc.begin_quick_mask());
    assert_eq!(Kind::of(doc, doc.active), Kind::QuickMask);
}

#[test]
fn keyboard_filter_ime_cancel_and_confirm_preserve_selection_until_apply() {
    let (_dir, mut app, ctx) = setup();
    app.set_layer_selection(3, 0);
    let before = app.documents.active_session.document.clone();
    let history = app.documents.active_session.history.state_id();
    open(&mut app, &ctx);
    let ime = |s: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: s.into(),
            active_range_chars: None,
        })
    };
    frame(&mut app, &ctx, vec![ime("누")]);
    press(&mut app, &ctx, Key::ArrowDown);
    press(&mut app, &ctx, Key::Enter);
    assert!(dialog(&app).committed.is_empty());
    frame(&mut app, &ctx, vec![Event::Ime(ImeEvent::Commit("눈".into()))]);
    assert_eq!(dialog(&app).committed, "눈");
    assert_eq!(dialog(&app).selected, Some(before.layers[2].id));
    press(&mut app, &ctx, Key::ArrowDown);
    assert_eq!(dialog(&app).selected, Some(before.layers[1].id));
    frame(&mut app, &ctx, vec![key(Key::F, Modifiers::COMMAND)]);
    frame(&mut app, &ctx, vec![Event::Text("no results".into())]);
    assert!(dialog(&app).selected.is_none());
    press(&mut app, &ctx, Key::Enter);
    assert!(app.dialog_open());
    click(&mut app, &ctx, Id::new(("action_button", "취소")));
    assert!(!app.dialog_open());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.selected_layer_mask(), 3);
    assert_eq!(app.layer_depth_and_hidden(2), (1, true));
    open(&mut app, &ctx);
    frame(&mut app, &ctx, vec![Event::Text("눈".into())]);
    press(&mut app, &ctx, Key::Escape);
    assert!(dialog(&app).committed.is_empty());
    click(&mut app, &ctx, Id::new(("ls_prop", 1usize)));
    click(&mut app, &ctx, Id::new(("ls_choice", "잠김")));
    assert_eq!(dialog(&app).filters.properties, [0, 1, 0, 0, 0, 0, 0]);
    click(&mut app, &ctx, Id::new(("action_button", "초기화")));
    assert_eq!(dialog(&app).filters.properties, [0; 7]);
    frame(&mut app, &ctx, vec![Event::Text("INK".into())]);
    click(&mut app, &ctx, Id::new(("action_button", "결과 모두 선택")));
    assert!(!app.dialog_open());
    assert_eq!(app.selected_layer_mask(), 6);
    assert_eq!(app.layer_depth_and_hidden(2), (1, false));
    assert!(app.documents.active_session.document.same_edit_state(&before));
    assert_eq!(app.documents.active_session.history.state_id(), history);
    open(&mut app, &ctx);
    frame(&mut app, &ctx, vec![Event::Text("Ink".into())]);
    let row = Id::new(("search_layer_row", 1usize));
    click(&mut app, &ctx, row);
    assert_eq!(dialog(&app).selected, Some(before.layers[1].id));
    click(&mut app, &ctx, row);
    assert!(!app.dialog_open());
    assert_eq!(app.selected_layer_mask(), 2);
}

#[test]
fn return_reveals_scrolled_layer_and_large_type_fits() {
    let (_dir, mut app, ctx) = setup();
    let doc = &mut app.documents.active_session.document;
    for _ in 0..34 {
        doc.add_layer();
    }
    let id = doc.layers[0].id;
    doc.layers[0].name = "Bottom".into();
    let panel = app
        .workspace
        .panels
        .iter_mut()
        .find(|p| p.palette == Palette::Layers)
        .unwrap();
    panel.visible = false;
    panel.collapsed = true;
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    open(&mut app, &ctx);
    frame(&mut app, &ctx, vec![Event::Text("bottom".into())]);
    assert_eq!(dialog(&app).selected, Some(id));
    press(&mut app, &ctx, Key::Enter);
    assert!(!app.dialog_open());
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.documents.active_session.document.active, 0);
    let (rect, clip) = ctx
        .data(|d| {
            d.get_temp::<(Rect, Rect)>(Id::new(("layer_row_area", 0usize)))
        })
        .unwrap();
    assert!(clip.contains(rect.center()), "{rect:?} {clip:?}");
    open(&mut app, &ctx);
    for size in [vec2(960., 512.), vec2(410., 520.)] {
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        for _ in 0..4 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.layer_search_ui(ui.ctx()),
            )
            .textures_delta
            .clear();
        }
        let mut right = screen.right();
        for name in ["취소", "선택", "결과 모두 선택"] {
            let r = ctx
                .data(|d| d.get_temp::<Rect>(Id::new(("action_button", name))))
                .unwrap();
            assert!(
                screen.contains_rect(r) && r.right() <= right,
                "{name} {r:?}"
            );
            right = r.left();
        }
    }
}

#[test]
fn parent_color_is_not_a_stored_folder_color_for_search() {
    let (_dir, mut app, ctx) = setup();
    app.select_layer(2);
    app.execute_command(Command::ParentPaletteColor, &ctx);
    assert!(app.palette_display_checked(Command::ParentPaletteColor));
    let doc = &app.documents.active_session.document;
    assert_eq!(Row::new(doc, 2).color, Some([12, 34, 56]));
    assert_eq!(Row::new(doc, 3).color, None);
}
