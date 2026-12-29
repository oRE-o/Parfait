use super::*;
use parfait_core::Document;

#[test]
fn selection_and_mask_menu_items_apply_real_edits_and_undo_once() {
    use parfait_core::MaskCoverage;
    for command in [
        Command::LayerSelectionCreate,
        Command::LayerSelectionAdd,
        Command::LayerSelectionSubtract,
        Command::LayerSelectionIntersect,
        Command::LayerMaskOutsideSelection,
        Command::LayerMaskSelection,
        Command::SelectAll,
        Command::Deselect,
        Command::InvertSelection,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(8, 8);
        app.documents.active_session.document.layers[1].pixels =
            std::sync::Arc::new([20, 40, 60, 128].repeat(64));
        if command != Command::LayerSelectionCreate
            && command != Command::SelectAll
        {
            app.documents
                .active_session
                .document
                .set_selection(Some(MaskCoverage::Uniform(64)));
        }
        let before = app.documents.active_session.document.clone();
        let rows = app.documents.active_session.history.rows().count();
        let context = egui::Context::default();
        crate::theme::apply(&context);
        frame(&mut app, &context, vec![], 960.);
        frame(&mut app, &context, vec![], 960.);
        let menu = if matches!(
            command,
            Command::SelectAll | Command::Deselect | Command::InvertSelection
        ) {
            TopMenu::Select
        } else {
            TopMenu::Layer
        };
        open(&mut app, &context, menu);
        let mut path = root_path(menu);
        if menu == TopMenu::Layer {
            let group = if command.selection_mode().is_some() {
                "레이어에서 선택 범위"
            } else {
                "레이어 마스크"
            };
            let index = catalog::entries(menu)
                .iter()
                .position(
                    |item| matches!(item, catalog::MenuItem::Group(label, _) if *label == group),
                )
                .unwrap();
            path = open_group(&mut app, &context, path, index);
        }
        let target = reveal(&mut app, &context, path, |context| {
            rect(context, ("menu_item", command.label()))
        });
        click(&mut app, &context, target);
        assert!(!egui::Popup::is_any_open(&context));
        assert!(
            !app.documents.active_session.document.same_edit_state(&before),
            "{command:?}"
        );
        assert!(app.documents.active_session.document.validate());
        assert_eq!(
            app.documents.active_session.history.rows().count(),
            rows.max(1) + 1
        );
        let edited = app.documents.active_session.document.clone();
        app.undo();
        assert!(
            app.documents.active_session.document.same_edit_state(&before),
            "{command:?}"
        );
        app.redo();
        assert!(
            app.documents.active_session.document.same_edit_state(&edited),
            "{command:?}"
        );
    }
}

#[test]
fn folder_menu_actions_create_group_and_ungroup_with_one_edit() {
    for command in [
        Command::NewLayerFolder,
        Command::GroupLayersInFolder,
        Command::UngroupLayerFolder,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(8, 8);
        app.documents.active_session.document.add_layer();
        app.set_layer_selection(6, 2);
        if command == Command::UngroupLayerFolder {
            app.documents
                .active_session
                .document
                .group_layers_in_folder(6, "Folder".into())
                .unwrap();
            app.set_layer_selection(8, 3);
        }
        let before = app.documents.active_session.document.clone();
        let context = egui::Context::default();
        crate::theme::apply(&context);
        for _ in 0..2 {
            frame(&mut app, &context, vec![], 960.);
        }
        open(&mut app, &context, TopMenu::Layer);
        let target =
            reveal(&mut app, &context, root_path(TopMenu::Layer), |context| {
                rect(context, ("menu_item", command.label()))
            });
        click(&mut app, &context, target);
        assert!(!egui::Popup::is_any_open(&context));
        assert!(app.documents.active_session.document.validate());
        assert_ne!(app.documents.active_session.document.layers, before.layers);
        assert_eq!(
            app.documents.active_session.document.layers.len(),
            if command == Command::UngroupLayerFolder { 3 } else { 4 }
        );
        assert_eq!(app.documents.active_session.history.rows().count(), 2);
        app.undo();
        assert_eq!(app.documents.active_session.document.layers, before.layers);
        app.redo();
        assert_ne!(app.documents.active_session.document.layers, before.layers);
    }
}

fn frame(
    app: &mut Parfait,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    width: f32,
) {
    ctx.data_mut(|data| {
        data.remove::<TopMenu>(egui::Id::new("open_top_menu"));
    });
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 640.),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            app.menu_bar(ui);
            if app.documents.is_empty() {
                return;
            }
            app.prepare_layer_list(ui.ctx());
            app.shortcuts(ui.ctx());
            ui.add_enabled_ui(!app.dialog_open(), |ui| {
                app.top_panel(ui);
                egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
            });
        },
    );
    output.textures_delta.clear();
}

fn rect(
    ctx: &egui::Context,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Rect {
    ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(id))).unwrap()
}

fn click(app: &mut Parfait, ctx: &egui::Context, target: egui::Rect) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(target.center()),
                egui::Event::PointerButton {
                    pos: target.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            960.,
        );
    }
    frame(app, ctx, vec![], 960.);
}

fn escape(app: &mut Parfait, ctx: &egui::Context) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            }],
            960.,
        );
    }
}

fn open(app: &mut Parfait, ctx: &egui::Context, menu: TopMenu) {
    click(app, ctx, rect(ctx, ("top_menu", menu)));
    assert_eq!(
        ctx.data(
            |data| data.get_temp::<TopMenu>(egui::Id::new("open_top_menu"))
        ),
        Some(menu)
    );
}

fn reveal(
    app: &mut Parfait,
    ctx: &egui::Context,
    path: egui::Id,
    target: impl Fn(&egui::Context) -> egui::Rect,
) -> egui::Rect {
    for _ in 0..80 {
        let viewport = rect(ctx, ("catalog_viewport", path));
        let item = target(ctx);
        if viewport.shrink(1.).contains(item.center()) {
            frame(
                app,
                ctx,
                vec![egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    phase: egui::TouchPhase::End,
                    delta: egui::Vec2::ZERO,
                    modifiers: Default::default(),
                }],
                960.,
            );
            return target(ctx);
        }
        frame(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(viewport.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    phase: egui::TouchPhase::Start,
                    delta: egui::Vec2::ZERO,
                    modifiers: Default::default(),
                },
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    phase: egui::TouchPhase::Move,
                    delta: egui::vec2(
                        0.,
                        (viewport.center().y - item.center().y)
                            .clamp(-240., 240.),
                    ),
                    modifiers: Default::default(),
                },
            ],
            960.,
        );
    }
    panic!("Menu entry did not become visible: {:?}", target(ctx));
}

fn root_path(menu: TopMenu) -> egui::Id {
    egui::Id::new(("catalog_root", menu))
}

fn group_rect(ctx: &egui::Context, id: egui::Id) -> egui::Rect {
    ctx.data(|data| {
        data.get_temp::<(egui::Rect, bool)>(egui::Id::new((
            "catalog_group",
            id,
        )))
        .unwrap()
        .0
    })
}

fn open_group(
    app: &mut Parfait,
    ctx: &egui::Context,
    path: egui::Id,
    index: usize,
) -> egui::Id {
    let id = path.with(index);
    let target = reveal(app, ctx, path, |ctx| group_rect(ctx, id));
    if ctx.data(|data| {
        data.get_temp::<(egui::Rect, bool)>(egui::Id::new((
            "catalog_group",
            id,
        )))
        .unwrap()
        .1
    }) {
        return id;
    }
    click(app, ctx, target);
    assert!(ctx.data(|data| {
        data.get_temp::<(egui::Rect, bool)>(egui::Id::new((
            "catalog_group",
            id,
        )))
        .unwrap()
        .1
    }));
    id
}

#[test]
fn eight_korean_menus_fit_minimum_width_with_separate_save_status_and_glyphs() {
    assert_eq!(
        TopMenu::ALL.map(TopMenu::label),
        ["파일", "편집", "레이어", "선택", "표시", "필터", "창", "도움말"]
    );
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for width in [960., 1440.] {
        frame(&mut app, &ctx, vec![], width);
        frame(&mut app, &ctx, vec![], width);
        let mut right = 0.;
        for menu in TopMenu::ALL {
            let target = rect(&ctx, ("top_menu", menu));
            assert!(target.left() >= right);
            assert!(target.right() < width);
            right = target.right();
            assert!(ctx.fonts_mut(|fonts| {
                fonts.has_glyphs(&egui::FontId::proportional(13.), menu.label())
            }));
        }
        let status = rect(&ctx, "menu_save_status");
        assert!(status.left() > right);
        assert!(status.right() <= width);
    }
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.rows().count(), 0);
    assert_eq!(
        Command::ALL.len(),
        Command::ALL
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .len()
    );
}

#[test]
fn every_menu_opens_and_escape_closes_without_changing_artwork() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    for menu in TopMenu::ALL {
        open(&mut app, &ctx, menu);
        assert!(egui::Popup::is_any_open(&ctx));
        let viewport = rect(&ctx, ("catalog_viewport", root_path(menu)));
        assert!(viewport.height() > 0. && viewport.bottom() <= 640.);
        escape(&mut app, &ctx);
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(app.documents.active_session.document, before);
        assert!(app.documents.active_session.editing.stroke.is_none());
    }
}

#[test]
fn localized_menu_commands_reuse_transactions_and_view_window_toggles() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let before = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    open(&mut app, &ctx, TopMenu::Layer);
    click(&mut app, &ctx, rect(&ctx, ("menu_item", Command::NewLayer.label())));
    assert_eq!(app.documents.active_session.document.layers.len(), 3);
    assert_eq!(app.documents.active_session.history.rows().count(), 2);
    assert!(!egui::Popup::is_any_open(&ctx));
    open(&mut app, &ctx, TopMenu::Edit);
    click(&mut app, &ctx, rect(&ctx, ("menu_item", Command::Undo.label())));
    assert_eq!(app.documents.active_session.document.layers, before.layers);
    assert!(app.documents.active_session.history.can_redo());
    let before = app.documents.active_session.document.clone();
    open(&mut app, &ctx, TopMenu::Window);
    let visible = app
        .workspace
        .panels
        .iter()
        .find(|placement| {
            placement.palette == crate::workspace::Palette::Layers
        })
        .unwrap()
        .visible;
    let target = reveal(&mut app, &ctx, root_path(TopMenu::Window), |ctx| {
        rect(ctx, ("command_toggle", Command::PaletteLayers))
    });
    click(&mut app, &ctx, target);
    assert_eq!(
        app.workspace
            .panels
            .iter()
            .find(|placement| placement.palette
                == crate::workspace::Palette::Layers)
            .unwrap()
            .visible,
        !visible
    );
    escape(&mut app, &ctx);
    for command in [
        Command::PaletteQuickAccess,
        Command::PaletteAlignment,
        Command::PaletteWorkInfo,
        Command::PaletteSubView,
        Command::PaletteToolSliders,
        Command::PaletteLayerProperties,
        Command::PaletteSwatches,
        Command::PaletteSliders,
    ] {
        for visible in [true, false] {
            open(&mut app, &ctx, TopMenu::Window);
            let target =
                reveal(&mut app, &ctx, root_path(TopMenu::Window), |ctx| {
                    rect(ctx, ("command_toggle", command))
                });
            click(&mut app, &ctx, target);
            assert_eq!(app.command_selected(command), visible);
        }
        escape(&mut app, &ctx);
    }
    open(&mut app, &ctx, TopMenu::View);
    let rulers = app.display.rulers;
    let target = reveal(&mut app, &ctx, root_path(TopMenu::View), |ctx| {
        rect(ctx, ("command_toggle", Command::RulerBar))
    });
    click(&mut app, &ctx, target);
    assert_eq!(app.display.rulers, !rulers);
    escape(&mut app, &ctx);
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.documents.active_session.history.can_redo());
    assert!(!app.keymap.hint(Command::Undo).is_empty());
    open(&mut app, &ctx, TopMenu::Help);
    click(
        &mut app,
        &ctx,
        rect(&ctx, ("menu_item", Command::ShortcutGuide.label())),
    );
    assert!(app.show_help);
    assert!(!egui::Popup::is_any_open(&ctx));
    escape(&mut app, &ctx);
    assert!(!app.show_help);
}

#[test]
fn edit_menu_conversions_change_only_content_and_share_history() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(directory.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    app.documents.active_session.document.layers[1].pixels =
        std::sync::Arc::new([128, 128, 128, 128].repeat(64));
    app.documents.active_session.document.create_layer_mask(1, 127);
    app.brush.color = [17, 140, 230];
    let before = app.documents.active_session.document.clone();
    let context = egui::Context::default();
    crate::theme::apply(&context);
    frame(&mut app, &context, vec![], 960.);
    frame(&mut app, &context, vec![], 960.);
    for command in
        [Command::BrightnessToOpacity, Command::ConvertToDrawingColor]
    {
        open(&mut app, &context, TopMenu::Edit);
        let target =
            reveal(&mut app, &context, root_path(TopMenu::Edit), |context| {
                rect(context, ("menu_item", command.label()))
            });
        click(&mut app, &context, target);
        assert!(!egui::Popup::is_any_open(&context));
    }
    assert_eq!(
        app.documents.active_session.document.layers[1].pixels.as_slice(),
        [17, 140, 230, 64].repeat(64)
    );
    assert_eq!(
        app.documents.active_session.document.layers[1].mask,
        before.layers[1].mask
    );
    assert_eq!(
        app.documents.active_session.document.layers[0],
        before.layers[0]
    );
    assert_eq!(app.documents.active_session.history.rows().count(), 3);
    app.undo();
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn compact_filter_hides_empty_groups_but_keeps_locked_actions_and_opens_edits()
{
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    app.documents.active_session.document.layers[1].locked = true;
    open(&mut app, &ctx, TopMenu::Filter);
    let path = root_path(TopMenu::Filter);
    for (index, item) in catalog::entries(TopMenu::Filter).iter().enumerate() {
        if matches!(item, catalog::MenuItem::Group("선명하게", _)) {
            let id = egui::Id::new(("catalog_group", path.with(index)));
            assert!(
                ctx.data(|d| d.get_temp::<(egui::Rect, bool)>(id)).is_none()
            );
        }
    }
    let target = rect(&ctx, ("menu_item", Command::EditPosterize.label()));
    click(&mut app, &ctx, target);
    assert!(app.image_edit.dialog.is_none());
    escape(&mut app, &ctx);
    app.documents.active_session.document.layers[1].locked = false;
    let before = app.documents.active_session.document.clone();
    open(&mut app, &ctx, TopMenu::Filter);
    click(&mut app, &ctx, target);
    assert!(app.image_edit.dialog.is_some());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(app.documents.active_session.history.rows().count(), 0);
}

#[test]
fn static_menu_catalog_is_bounded_unique_and_separates_actions_from_plans() {
    fn check(
        items: &[catalog::MenuItem],
        depth: usize,
    ) -> (usize, usize, usize) {
        use catalog::MenuItem;
        assert!(!items.is_empty());
        assert!(depth <= 3);
        let mut labels = std::collections::HashSet::new();
        let mut counts = (0, 0, 0);
        for item in items {
            let label = match item {
                MenuItem::Action(command) | MenuItem::Toggle(command) => {
                    assert!(Command::ALL.contains(command));
                    if matches!(item, MenuItem::Toggle(_)) {
                        assert!(
                            matches!(
                                command,
                                Command::LayerVisibility
                                    | Command::LayerLock
                                    | Command::LayerAlphaLock
                                    | Command::LayerReference
                                    | Command::LayerDraft
                                    | Command::LayerClipping
                                    | Command::LayerMaskEnabled
                                    | Command::ShowMaskArea
                                    | Command::ParentPaletteColor
                                    | Command::CanvasPaletteColor
                                    | Command::RulerBar
                                    | Command::CanvasScrollbars
                                    | Command::DrawingGrid
                                    | Command::SnapGrid
                                    | Command::SnapCanvasEdges
                                    | Command::SnapCanvasCenter
                                    | Command::ShowSnapGuides
                                    | Command::SelectionEdges
                                    | Command::TransformLauncher
                                    | Command::PixelGrid
                                    | Command::QuickMask
                                    | Command::ToggleTransparentInk
                                    | Command::FitToNavigator
                                    | Command::FlipHorizontal
                                    | Command::FlipVertical
                                    | Command::LockDockWidth
                                    | Command::LockDockHeight
                                    | Command::LockPalettePlacement
                                    | Command::ShowCommandBar
                                    | Command::HidePalettes
                                    | Command::AlwaysShowTabs
                                    | Command::EditTextInkBounds
                                    | Command::EditVectorCenters
                            ) || command.palette().is_some()
                                || command.align_reference().is_some()
                        );
                    }
                    counts.0 += 1;
                    menu_label(*command)
                }
                MenuItem::Planned(label) => {
                    counts.1 += 1;
                    label
                }
                MenuItem::Group(label, children) => {
                    let children = check(children, depth + 1);
                    counts.0 += children.0;
                    counts.1 += children.1;
                    counts.2 += children.2 + 1;
                    label
                }
                MenuItem::StartGuide => {
                    counts.0 += 1;
                    "시작 안내…"
                }
                MenuItem::RecentFiles => {
                    counts.2 += 1;
                    "최근 사용 파일"
                }
                MenuItem::SelectionLauncher(settings) => {
                    counts.2 += 1;
                    if *settings {
                        "선택 범위 런처 설정…"
                    } else {
                        "선택 범위 런처"
                    }
                }
                MenuItem::Separator => continue,
            };
            assert!(labels.insert(label), "Duplicate sibling: {label}");
            assert!(!label.is_empty());
            assert!(!label.starts_with('/'));
            assert!(!label.contains("http"));
            for excluded in
                ["애니메이션", "타임라인", "무비", "오디오", "타임 랩스"]
            {
                assert!(!label.contains(excluded));
            }
        }
        counts
    }
    let mut counts = (0, 0, 0);
    for menu in TopMenu::ALL {
        let current = check(catalog::entries(menu), 0);
        counts.0 += current.0;
        counts.1 += current.1;
        counts.2 += current.2;
    }
    assert!(
        counts.0 + counts.1 + counts.2 <= 512,
        "Menu catalog exceeds its navigation budget"
    );
    eprintln!(
        "catalog: {} action routes, {} planned leaves, {} groups",
        counts.0, counts.1, counts.2
    );
}

#[test]
fn layer_organization_menu_routes_execute_active_actions_not_selected_set_moves()
 {
    for (command, group, destination) in [
        (Command::RenameLayer, "레이어 설정", 2),
        (Command::MoveActiveLayerUp, "정렬", 3),
        (Command::MoveActiveLayerDown, "정렬", 1),
        (Command::MoveActiveLayerToTop, "정렬", 4),
        (Command::MoveActiveLayerToBottom, "정렬", 0),
        (Command::SelectLayerAbove, "편집 대상으로 설정", 3),
        (Command::SelectLayerBelow, "편집 대상으로 설정", 1),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let mut app =
            Parfait::open_legacy(directory.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(8, 8);
        for _ in 0..3 {
            app.documents.active_session.document.add_layer();
        }
        app.select_layer(2);
        app.set_layer_selection(0b10101, 0);
        let before = app.documents.active_session.document.clone();
        let active_id = app.documents.active_session.document.layers[2].id;
        let context = egui::Context::default();
        crate::theme::apply(&context);
        frame(&mut app, &context, vec![], 960.);
        frame(&mut app, &context, vec![], 960.);
        open(&mut app, &context, TopMenu::Layer);
        let index = catalog::entries(TopMenu::Layer)
            .iter()
            .position(|item| matches!(item, catalog::MenuItem::Group(label, _) if *label == group))
            .unwrap();
        let path =
            open_group(&mut app, &context, root_path(TopMenu::Layer), index);
        let target = reveal(&mut app, &context, path, |context| {
            rect(context, ("menu_item", command.label()))
        });
        click(&mut app, &context, target);
        assert!(!egui::Popup::is_any_open(&context));
        assert_eq!(app.documents.active_session.document.active, destination);
        if command == Command::RenameLayer {
            assert!(app.documents.active_session.layer_ui.rename.is_some());
            assert_eq!(app.documents.active_session.document, before);
        } else if matches!(
            command,
            Command::SelectLayerAbove | Command::SelectLayerBelow
        ) {
            assert_eq!(app.selected_layer_mask(), 1 << destination);
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
            assert_eq!(app.documents.active_session.history.rows().count(), 0);
        } else {
            assert_eq!(
                app.documents.active_session.document.layers[destination].id,
                active_id
            );
            assert_eq!(app.selected_layer_mask().count_ones(), 3);
            assert_eq!(app.documents.active_session.history.rows().count(), 2);
        }
    }
}

#[test]
fn every_catalog_group_opens_and_planned_widgets_remain_disabled_without_edits()
{
    fn collect(
        menu: TopMenu,
        items: &'static [catalog::MenuItem],
        chain: Vec<usize>,
        groups: &mut Vec<(TopMenu, Vec<usize>, &'static [catalog::MenuItem])>,
    ) {
        groups.push((menu, chain.clone(), items));
        for (index, item) in items.iter().enumerate() {
            if let catalog::MenuItem::Group(_, children) = item {
                let mut next = chain.clone();
                next.push(index);
                collect(menu, children, next, groups);
            }
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let artwork = app.documents.active_session.document.clone();
    app.options.show_planned_menu_items = true;
    app.persist_preferences(true);
    let preferences = app.saved_preferences_json();
    let snapshot: crate::preferences::Preferences =
        serde_json::from_str(&preferences).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    let view = (
        app.documents.active_session.view.zoom,
        app.documents.active_session.view.angle,
        app.documents.active_session.view.pan,
    );
    let mut groups = Vec::new();
    for menu in TopMenu::ALL {
        collect(menu, catalog::entries(menu), vec![], &mut groups);
    }
    let expected = groups
        .iter()
        .map(|(_, _, items)| {
            items
                .iter()
                .filter(|item| matches!(item, catalog::MenuItem::Planned(_)))
                .count()
        })
        .sum::<usize>();
    let mut checked = 0;
    for (menu, chain, items) in groups {
        open(&mut app, &ctx, menu);
        let mut path = root_path(menu);
        for index in chain {
            path = open_group(&mut app, &ctx, path, index);
        }
        for (index, item) in items.iter().enumerate() {
            if let catalog::MenuItem::Planned(_) = item {
                let id = egui::Id::new(("catalog_planned", path.with(index)));
                let (target, enabled) = ctx
                    .data(|data| data.get_temp::<(egui::Rect, bool)>(id))
                    .unwrap();
                assert!(!enabled);
                let viewport = rect(&ctx, ("catalog_viewport", path));
                if viewport.shrink(1.).contains(target.center()) {
                    click(&mut app, &ctx, target);
                }
                checked += 1;
            }
        }
        assert_eq!(app.documents.active_session.document, artwork);
        assert_eq!(app.documents.active_session.history.rows().count(), 0);
        assert_eq!(app.saved_preferences_json(), preferences);
        assert!(snapshot.matches(&app));
        assert_eq!(
            (
                app.documents.active_session.view.zoom,
                app.documents.active_session.view.angle,
                app.documents.active_session.view.pan
            ),
            view
        );
        assert!(app.documents.active_session.editing.stroke.is_none());
        escape(&mut app, &ctx);
        assert!(!egui::Popup::is_any_open(&ctx));
    }
    assert_eq!(checked, expected);
}

#[test]
fn long_root_menus_scroll_to_the_last_entry_inside_the_viewport() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let artwork = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    for menu in [TopMenu::Edit, TopMenu::Layer, TopMenu::View, TopMenu::Window]
    {
        open(&mut app, &ctx, menu);
        let path = root_path(menu);
        let items = catalog::entries(menu);
        let target = match items.last().unwrap() {
            catalog::MenuItem::Action(command) => {
                reveal(&mut app, &ctx, path, |ctx| {
                    rect(ctx, ("menu_item", command.label()))
                })
            }
            catalog::MenuItem::Group(_, _) => {
                reveal(&mut app, &ctx, path, |ctx| {
                    group_rect(ctx, path.with(items.len() - 1))
                })
            }
            _ => panic!("Unexpected last entry"),
        };
        let viewport = rect(&ctx, ("catalog_viewport", path));
        assert!(viewport.contains(target.center()));
        assert!(viewport.height() <= 528.1);
        assert!(target.right() <= 960.);
        assert!(target.bottom() <= 640.);
        escape(&mut app, &ctx);
    }
    assert_eq!(app.documents.active_session.document, artwork);
}

#[test]
fn nested_layer_flags_and_subtool_details_keep_the_shared_command_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    open(&mut app, &ctx, TopMenu::Layer);
    let index = catalog::entries(TopMenu::Layer)
        .iter()
        .position(|item| {
            matches!(item, catalog::MenuItem::Group("레이어 설정", _))
        })
        .unwrap();
    open_group(&mut app, &ctx, root_path(TopMenu::Layer), index);
    click(
        &mut app,
        &ctx,
        rect(&ctx, ("command_toggle", Command::LayerAlphaLock)),
    );
    assert!(app.documents.active_session.document.layers[1].alpha_locked);
    assert_eq!(
        app.documents.active_session.document.layers[1].id,
        original.layers[1].id
    );
    assert_eq!(app.documents.active_session.history.rows().count(), 2);
    escape(&mut app, &ctx);
    app.undo();
    assert_eq!(app.documents.active_session.document.layers, original.layers);
    open(&mut app, &ctx, TopMenu::Window);
    let target = reveal(&mut app, &ctx, root_path(TopMenu::Window), |ctx| {
        rect(ctx, ("menu_item", Command::SubToolDetail.label()))
    });
    click(&mut app, &ctx, target);
    assert!(app.brush_details.open);
    assert!(app.documents.active_session.history.can_redo());
    assert_eq!(app.documents.active_session.document.layers, original.layers);
}

#[test]
fn edit_menu_contains_no_planned_leaves() {
    fn walk(items: &[catalog::MenuItem]) {
        for item in items {
            match item {
                catalog::MenuItem::Planned(label) => {
                    panic!("Unimplemented Edit item: {label}")
                }
                catalog::MenuItem::Group(_, children) => walk(children),
                _ => {}
            }
        }
    }
    walk(catalog::entries(TopMenu::Edit));
}

#[test]
fn empty_workspace_keeps_all_eight_distinct_menus_safe_to_open() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let id = app.documents.active_id().unwrap();
    assert!(app.close_document_tab(id));
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    for menu in TopMenu::ALL {
        open(&mut app, &ctx, menu);
        escape(&mut app, &ctx);
        assert!(app.documents.is_empty());
    }
}

#[test]
fn file_quit_uses_durable_shutdown_with_unsaved_and_empty_workspaces() {
    for empty in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(4, 4);
        if empty {
            let id = app.documents.active_id().unwrap();
            assert!(app.close_document_tab(id));
        } else {
            app.edit_named("Unsaved", |d| d.layers[1].opacity = 0.5);
        }
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        frame(&mut app, &ctx, vec![], 960.);
        open(&mut app, &ctx, TopMenu::File);
        let target = reveal(&mut app, &ctx, root_path(TopMenu::File), |ctx| {
            rect(ctx, ("menu_item", Command::Quit.label()))
        });
        click(&mut app, &ctx, target);
        assert!(app.recovery_runtime.as_ref().unwrap().shutdown_ready);
        assert!(
            app.recovery_runtime
                .as_ref()
                .unwrap()
                .store
                .clean_shutdown()
                .unwrap()
        );
        drop(app);
        let reopened = Parfait::open(dir.path().to_owned()).unwrap();
        if !empty {
            assert_eq!(
                reopened.documents.active_session.document.layers[1].opacity,
                0.5
            );
            assert!(reopened.documents.active_session.modified());
        }
    }
}

#[test]
fn named_workspace_submenu_switches_and_preserves_the_previous_layout() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    app.documents.active_session.document = Document::new(8, 8);
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let open_layouts = |app: &mut Parfait| {
        frame(app, &ctx, vec![], 960.);
        frame(app, &ctx, vec![], 960.);
        open(app, &ctx, TopMenu::Window);
        let index = catalog::entries(TopMenu::Window)
            .iter()
            .position(|item| {
                matches!(item, catalog::MenuItem::Group("워크스페이스", _))
            })
            .unwrap();
        open_group(app, &ctx, root_path(TopMenu::Window), index)
    };
    for cmd in [
        Command::IllustrationWorkspace,
        Command::ComicWorkspace,
        Command::WorkspacePresets,
        Command::WorkspaceFiles,
    ] {
        let before = app.workspace.clone();
        let path = open_layouts(&mut app);
        let row = reveal(&mut app, &ctx, path, |ctx| {
            rect(ctx, ("menu_item", cmd.label()))
        });
        click(&mut app, &ctx, row);
        assert!(app.layouts.dialog.is_some(), "{cmd:?}");
        assert!(app.workspace.same_preferences(&before));
        app.layouts.dialog = None;
    }
    app.workspace.left_width = 330.;
    open_layouts(&mut app);
    click(
        &mut app,
        &ctx,
        rect(&ctx, ("menu_item", Command::RegisterWorkspace.label())),
    );
    assert!(app.layouts.dialog.is_some());
    for events in [
        vec![],
        vec![],
        vec![egui::Event::Text("선화".into())],
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    ] {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 640.),
                )),
                events,
                ..Default::default()
            },
            |ui| app.workspace_dialog_ui(ui.ctx()),
        );
        output.textures_delta.clear();
    }
    assert!(app.layouts.dialog.is_none());
    app.workspace.left_width = 251.;
    let path = open_layouts(&mut app);
    let target =
        reveal(&mut app, &ctx, path, |ctx| rect(ctx, ("saved_layout", 0usize)));
    click(&mut app, &ctx, target);
    assert_eq!(app.workspace.left_width, 330.);
    assert!(!egui::Popup::is_any_open(&ctx));
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert_eq!(app.workspace.left_width, 251.);
    app.execute_command(Command::ResetPaletteLayout, &ctx);
    assert!(app.workspace.same_preferences(&Default::default()));
    app.execute_command(Command::PreviousWorkspace, &ctx);
    assert_eq!(app.workspace.left_width, 251.);
}

#[test]
fn parent_color_and_canvas_color_toggle_from_the_layer_settings_menu() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(8, 8);
    doc.group_layers_in_folder(2, "Folder".into()).unwrap();
    doc.set_layer_color(doc.layers[1].id, Some([24, 60, 99]));
    doc.active = 1;
    let before = doc.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    frame(&mut app, &ctx, vec![], 960.);
    frame(&mut app, &ctx, vec![], 960.);
    for (cmd, queries) in [
        (Command::ParentPaletteColor, ["부모 폴더 색상", "Folder Color"]),
        (Command::CanvasPaletteColor, ["캔버스 색상", "Color Overlay"]),
    ] {
        for q in queries {
            assert!(
                crate::shortcuts::CommandQuery::new(q)
                    .matches(cmd, &app.keymap)
            );
        }
        open(&mut app, &ctx, TopMenu::Layer);
        let index = catalog::entries(TopMenu::Layer)
            .iter()
            .position(|item| {
                matches!(item, catalog::MenuItem::Group("레이어 설정", _))
            })
            .unwrap();
        let path = open_group(&mut app, &ctx, root_path(TopMenu::Layer), index);
        let target = reveal(&mut app, &ctx, path, |ctx| {
            rect(ctx, ("command_toggle", cmd))
        });
        click(&mut app, &ctx, target);
        assert!(app.command_selected(cmd));
        assert_eq!(app.documents.active_session.document, before);
        escape(&mut app, &ctx);
    }
}

#[test]
fn application_mark_opens_settings_menu_and_escape_preserves_work() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let original = app.documents.active_session.document.clone();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], 960.);
    }
    let mark = rect(&ctx, "application_menu");
    assert!(mark.right() <= rect(&ctx, ("top_menu", TopMenu::File)).left());
    click(&mut app, &ctx, mark);
    assert!(egui::Popup::is_any_open(&ctx));
    escape(&mut app, &ctx);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert!(app.documents.active_session.document.same_edit_state(&original));
}

#[test]
fn start_guide_first_session_and_help_keep_art_and_saved_options() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    assert!(app.settings.offer_start && !app.dialog_open());
    let initial = app.documents.active_session.document.clone();
    app.persist_preferences(true);
    let prefs = app.saved_preferences_json();
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], 960.);
    }
    let first = rect(&ctx, ("start_guide", true));
    assert!(first.left() >= rect(&ctx, ("top_menu", TopMenu::Help)).right());
    click(&mut app, &ctx, first);
    assert!(app.settings.start_open && !app.settings.offer_start);
    app.settings.start_open = false;
    open(&mut app, &ctx, TopMenu::Help);
    click(&mut app, &ctx, rect(&ctx, ("start_guide", false)));
    assert!(app.settings.start_open);
    assert!(!egui::Popup::is_any_open(&ctx));
    assert_eq!(app.documents.active_session.document, initial);
    assert_eq!(app.saved_preferences_json(), prefs);
    drop(app);
    let restored = Parfait::open(dir.path().into()).unwrap();
    assert!(!restored.settings.offer_start && !restored.settings.start_open);
}

#[test]
fn about_menu_and_logo_work_with_and_without_artwork() {
    for empty in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        if empty {
            let id = app.documents.active_id().unwrap();
            assert!(app.close_document_tab(id));
        }
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![], 960.);
        }
        for logo in [true, false] {
            if logo {
                click(&mut app, &ctx, rect(&ctx, "application_menu"));
            } else {
                open(&mut app, &ctx, TopMenu::Help);
            }
            click(
                &mut app,
                &ctx,
                rect(&ctx, ("menu_item", Command::About.label())),
            );
            assert!(app.settings.about_open && !app.settings.start_open);
            assert!(!egui::Popup::is_any_open(&ctx));
            assert!(app.command_disabled_reason(Command::About).is_some());
            app.settings.about_open = false;
            frame(&mut app, &ctx, vec![], 960.);
        }
        app.execute_command(Command::Notices, &ctx);
        assert!(app.show_licenses);
        assert_eq!(app.documents.is_empty(), empty);
        assert!(
            Command::About.matches_search("버전정보")
                && Command::About.matches_search("systeminfo")
        );
    }
}

#[test]
fn save_indicators_preserve_drag_space_and_show_actions_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    app.edit_named("Edit", |d| d.layers[1].opacity = 0.4);
    app.documents.active_session.recovery.failed = true;
    assert_eq!(app.recovery_state(), RecoveryStatus::Failed);
    let before = app.documents.active_session.document.clone();
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![], 960.);
    }
    let drag = rect(&ctx, "window_drag");
    let file = rect(&ctx, "project_save_status");
    let recovery = rect(&ctx, "menu_save_status");
    assert!(drag.width() >= 84.);
    assert!(rect(&ctx, ("top_menu", TopMenu::Help)).right() <= drag.left());
    assert!(drag.right() <= file.left(), "{drag:?} {file:?}");
    assert!(file.right() < recovery.left());
    for target in [file, recovery] {
        click(&mut app, &ctx, target);
        assert!(egui::Popup::is_any_open(&ctx));
        for command in [Command::SaveProject, Command::SaveAs] {
            let item = rect(&ctx, ("menu_item", command.label()));
            assert!(ctx.content_rect().contains_rect(item), "{item:?}");
        }
        escape(&mut app, &ctx);
        assert!(!egui::Popup::is_any_open(&ctx));
        assert!(app.documents.active_session.project.is_none());
        assert!(app.source_saves.pending.is_empty());
        assert_eq!(app.documents.active_session.document, before);
    }
}
