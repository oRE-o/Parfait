use super::*;
use parfait_core::{MaskCoverage, SelectionMode};

fn setup() -> (tempfile::TempDir, Parfait, egui::Context) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_document_tabs(dir.path().to_owned()).unwrap();
    let mut doc = Document::new(8, 6);
    doc.layers[1].reference = true;
    doc.layers[1].pixels = Arc::new(
        (0..48)
            .flat_map(|i| {
                if i % 8 < 4 { [240, 50, 80, 255] } else { [40, 80, 220, 255] }
            })
            .collect(),
    );
    app.documents.active_session.document = doc;
    app.brush.color = [15, 180, 90];
    app.tools.opacity = 0.6;
    (dir, app, egui::Context::default())
}
fn click(app: &mut Parfait, ctx: &egui::Context, kind: ToolKind, x: f32) {
    let p = egui::vec2(x, 2.);
    app.tools.drag = Some(ToolDrag {
        owner: app.documents.active_session.key,
        revision: app.documents.active_session.document.revision,
        kind,
        start: p,
        end: p,
        points: vec![[x, 2.]],
        mode: SelectionMode::Replace,
    });
    app.tool_pointer_up(p, false, ctx);
}
fn frame(app: &mut Parfait, ctx: &egui::Context, events: Vec<egui::Event>) {
    let mut output = ctx
        .run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            app.poll_region_tools(ui.ctx())
        });
    output.textures_delta.clear();
}
fn drain(app: &mut Parfait, ctx: &egui::Context) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while app.region_tools_busy() {
        frame(app, ctx, vec![]);
        assert!(
            std::time::Instant::now() < deadline,
            "region worker did not drain"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}
fn history(app: &Parfait) -> Vec<(u64, bool, bool)> {
    app.documents
        .active_session
        .history
        .rows()
        .map(|r| (r.id, r.current, r.future))
        .collect()
}
fn assert_document(actual: &Document, expected: &Document) {
    // same_edit_state intentionally compares Arc identity, not pixel equality.
    let mut expected = expected.clone();
    expected.revision = actual.revision;
    assert_eq!(actual, &expected);
}

#[test]
fn async_regions_publish_exact_selection_fill_undo_redo_and_saved_pixels() {
    for kind in [
        ToolKind::AutoLayer,
        ToolKind::AutoAll,
        ToolKind::AutoReference,
        ToolKind::FillLayer,
        ToolKind::FillAll,
        ToolKind::FillReference,
    ] {
        let (dir, mut app, ctx) = setup();
        let before = app.documents.active_session.document.clone();
        let source = match kind {
            ToolKind::AutoLayer | ToolKind::FillLayer => SampleSource::Active,
            ToolKind::AutoReference | ToolKind::FillReference => {
                SampleSource::Reference
            }
            _ => SampleSource::Composite,
        };
        let coverage =
            before.region_at(1, 2, app.tools.tolerance, true, source).unwrap();
        let mut expected = before.clone();
        if kind.is_selection() {
            expected.combine_selection(coverage, SelectionMode::Replace);
        } else {
            expected.paint_tool(
                Some(&coverage),
                app.brush.color,
                None,
                None,
                app.tools.opacity,
                false,
            );
        }
        let ink = app.brush.color;
        click(&mut app, &ctx, kind, 1.);
        app.brush.color = [88, 95, 101];
        assert!(app.tools.recent_colors.inks().is_empty());
        assert_eq!(
            app.documents.active_session.document, before,
            "queueing must not edit"
        );
        assert!(app.region_tool_reservation() > 0);
        app.documents.active_session.document.name = "계산 중 이름 변경".into();
        expected.name = "계산 중 이름 변경".into();
        drain(&mut app, &ctx);
        if kind.is_selection() {
            assert!(app.tools.recent_colors.inks().is_empty());
        } else {
            assert_eq!(app.tools.recent_colors.inks(), [ink]);
        }
        assert_document(&app.documents.active_session.document, &expected);
        assert_eq!(history(&app).len(), 2);
        app.undo();
        assert!(app.documents.active_session.document.same_edit_state(&before));
        app.redo();
        assert_document(&app.documents.active_session.document, &expected);
        let path = dir.path().join("region.parfait");
        let mut store = parfait_storage::Store::open(&path).unwrap();
        store.save(&app.documents.active_session.document).unwrap();
        assert_document(&store.load().unwrap().unwrap().document, &expected);
    }
}

#[test]
fn escape_and_latest_click_cancel_without_publishing_the_old_result() {
    let (_dir, mut app, ctx) = setup();
    app.tools.gap_closing = 1.;
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let rows = history(&app);
    click(&mut app, &ctx, ToolKind::FillLayer, 1.);
    app.execute_command(crate::shortcuts::Command::Undo, &ctx);
    drain(&mut app, &ctx);
    assert!(app.tools.recent_colors.inks().is_empty());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(
        history(&app),
        rows,
        "Undo cancels the pending click, not an earlier edit"
    );
    click(&mut app, &ctx, ToolKind::FillLayer, 1.);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    drain(&mut app, &ctx);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(history(&app), rows);
    assert!(app.documents.active_session.history.can_redo());
    click(&mut app, &ctx, ToolKind::AutoLayer, 1.);
    click(&mut app, &ctx, ToolKind::AutoLayer, 6.);
    assert!(
        app.region_tools.job.as_ref().unwrap().cancel.load(Ordering::Acquire)
    );
    assert!(app.region_tools.pending.is_some());
    drain(&mut app, &ctx);
    let expected = before
        .region_at(6, 2, app.tools.tolerance, true, SampleSource::Active)
        .unwrap();
    assert_eq!(app.documents.active_session.document.selection, Some(expected));
    app.undo();
    assert!(app.documents.active_session.document.same_edit_state(&before));
}

#[test]
fn changed_history_layer_and_document_round_trips_never_retarget_a_result() {
    for reason in 0..3 {
        let (_dir, mut app, ctx) = setup();
        click(&mut app, &ctx, ToolKind::FillLayer, 1.);
        match reason {
            0 => app.new_layer(),
            1 => {
                app.select_layer(0);
                app.select_layer(1);
            }
            _ => {
                let a = app.documents.active_id().unwrap();
                app.new_document_tab(Document::new(4, 4)).unwrap();
                assert!(app.activate_document(a, true));
            }
        }
        let after = app.documents.active_session.document.clone();
        let rows = history(&app);
        drain(&mut app, &ctx);
        assert_eq!(
            app.documents.active_session.document, after,
            "reason={reason}"
        );
        assert_eq!(history(&app), rows);
    }
}

#[test]
fn budget_rejection_and_noop_keep_history_and_redo_without_eviction() {
    let (_dir, mut app, ctx) = setup();
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let rows = history(&app);
    let original_limit = app.documents.retained_limit;
    app.documents.retained_limit = 1;
    click(&mut app, &ctx, ToolKind::AutoLayer, 1.);
    assert!(!app.region_tools_busy());
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(history(&app), rows);
    app.documents.retained_limit = original_limit;
    app.documents.logical_limit = app.documents.logical_bytes();
    click(&mut app, &ctx, ToolKind::AutoLayer, 1.);
    assert!(app.region_tools_busy());
    drain(&mut app, &ctx);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(history(&app), rows);
    assert!(app.documents.active_session.history.can_redo());
    app.documents.logical_limit = 512 * 1024 * 1024;
    app.brush.color = [240, 50, 80];
    app.tools.opacity = 1.;
    click(&mut app, &ctx, ToolKind::FillLayer, 1.);
    assert!(app.region_tools_busy());
    drain(&mut app, &ctx);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(history(&app), rows);
}

#[test]
fn discarded_layout_passes_do_not_restart_or_publish_a_fill_twice() {
    let (_dir, mut app, ctx) = setup();
    let before = app.documents.active_session.document.clone();
    let mut first = true;
    let mut passes = 0;
    let mut output = ctx.run_ui(Default::default(), |ui| {
        passes += 1;
        app.poll_region_tools(ui.ctx());
        click(&mut app, ui.ctx(), ToolKind::FillLayer, 1.);
        if first {
            first = false;
            ui.ctx().request_discard("region queue layout test");
        }
    });
    output.textures_delta.clear();
    assert_eq!(passes, 2);
    assert_eq!(app.documents.active_session.document, before);
    assert!(app.region_tools.pending.is_none());
    assert!(
        !app.region_tools.job.as_ref().unwrap().cancel.load(Ordering::Acquire)
    );
    drain(&mut app, &ctx);
    let coverage = before
        .region_at(1, 2, app.tools.tolerance, true, SampleSource::Active)
        .unwrap();
    let mut expected = before.clone();
    expected.paint_tool(
        Some(&coverage),
        app.brush.color,
        None,
        None,
        app.tools.opacity,
        false,
    );
    assert_document(&app.documents.active_session.document, &expected);
    assert_eq!(history(&app).len(), 2);
}

#[test]
fn scaling_regions_precedes_selection_combination_and_clipped_fill() {
    use crate::tools::AreaScalingMode;
    for kind in [ToolKind::AutoLayer, ToolKind::FillLayer] {
        for mode in [AreaScalingMode::Round, AreaScalingMode::Square] {
            for amount in [1, -1, -16] {
                let (_dir, mut app, ctx) = setup();
                app.tools.area_scaling = amount as f32;
                app.tools.area_scaling_mode = mode;
                // Growth starts at one pixel; erosion starts at a square with
                // one missing corner. Its center survives only round erosion.
                app.documents.active_session.document.layers[1].pixels =
                    Arc::new(
                        (0..48)
                            .flat_map(|i| {
                                let (x, y) = (i % 8, i / 8);
                                let red = if amount > 0 {
                                    (x, y) == (3, 2)
                                } else {
                                    (2..=4).contains(&x)
                                        && (1..=3).contains(&y)
                                        && (x, y) != (2, 1)
                                };
                                if red {
                                    [240, 50, 80, 255]
                                } else {
                                    [40, 80, 220, 255]
                                }
                            })
                            .collect(),
                    );
                if kind == ToolKind::FillLayer {
                    app.documents.active_session.document.selection =
                        Some(MaskCoverage::Dense(Arc::new(
                            (0..48)
                                .map(|i| if i % 8 >= 3 { 128 } else { 0 })
                                .collect(),
                        )));
                }
                let before = app.documents.active_session.document.clone();
                let coverage = MaskCoverage::Dense(Arc::new(
                    (0_i32..48)
                        .map(|i| {
                            let (x, y) = (i % 8, i / 8);
                            let inside = if amount > 0 {
                                let (dx, dy) = ((x - 3).abs(), (y - 2).abs());
                                if mode == AreaScalingMode::Round {
                                    dx + dy <= 1
                                } else {
                                    dx.max(dy) <= 1
                                }
                            } else {
                                amount == -1
                                    && mode == AreaScalingMode::Round
                                    && (x, y) == (3, 2)
                            };
                            if inside { 255 } else { 0 }
                        })
                        .collect(),
                ));
                let mut expected = before.clone();
                let changed = if kind.is_selection() {
                    expected.combine_selection(coverage, SelectionMode::Replace)
                } else {
                    expected.paint_tool(
                        Some(&coverage),
                        app.brush.color,
                        None,
                        None,
                        app.tools.opacity,
                        false,
                    )
                };
                click(&mut app, &ctx, kind, 3.);
                // Changing the live property must not retarget a queued click.
                app.tools.area_scaling_mode = if mode == AreaScalingMode::Round
                {
                    AreaScalingMode::Square
                } else {
                    AreaScalingMode::Round
                };
                drain(&mut app, &ctx);
                assert_document(
                    &app.documents.active_session.document,
                    &expected,
                );
                assert_eq!(history(&app).len(), if changed { 2 } else { 0 });
                if kind.is_selection()
                    && (amount == -16
                        || (amount == -1 && mode == AreaScalingMode::Square))
                {
                    assert_eq!(
                        app.documents.active_session.document.selection,
                        Some(MaskCoverage::Uniform(0))
                    );
                    let empty = app.documents.active_session.document.clone();
                    assert!(!app.documents.active_session.document.paint_tool(
                        None,
                        [0, 0, 0],
                        None,
                        None,
                        1.,
                        false
                    ));
                    assert_eq!(app.documents.active_session.document, empty);
                }
                if changed {
                    app.undo();
                    assert_document(
                        &app.documents.active_session.document,
                        &before,
                    );
                    app.redo();
                    assert_document(
                        &app.documents.active_session.document,
                        &expected,
                    );
                }
            }
        }
    }
}

#[test]
fn gap_assistance_publishes_exact_regions_clipped_pixels_and_one_undo() {
    for kind in [ToolKind::AutoLayer, ToolKind::FillLayer] {
        let (dir, mut app, ctx) = setup();
        let doc = &mut app.documents.active_session.document;
        *doc = Document::new(32, 32);
        doc.layers[0].visible = false;
        doc.layers[1].reference = true;
        doc.layers[1].pixels = Arc::new(
            (0..1024)
                .flat_map(|i| {
                    let (x, y) = (i % 32, i / 32);
                    if (((x == 8 || x == 23) && (8..=23).contains(&y))
                        || ((y == 8 || y == 23) && (8..=23).contains(&x)))
                        && !(x == 16 && y == 8)
                    {
                        [15, 20, 30, 255]
                    } else {
                        [90, 45, 170, 0]
                    }
                })
                .collect(),
        );
        if kind == ToolKind::FillLayer {
            doc.selection = Some(MaskCoverage::Uniform(128));
        }
        let before = doc.clone();
        let coverage = MaskCoverage::Dense(Arc::new(
            (0..1024)
                .map(|i| {
                    if (9..23).contains(&(i % 32))
                        && (9..23).contains(&(i / 32))
                    {
                        255
                    } else {
                        0
                    }
                })
                .collect(),
        ));
        let mut expected = before.clone();
        if kind.is_selection() {
            expected.combine_selection(coverage, SelectionMode::Replace);
        } else {
            expected.paint_tool(
                Some(&coverage),
                app.brush.color,
                None,
                None,
                app.tools.opacity,
                false,
            );
        }
        app.tools.gap_closing = 1.;
        let p = egui::vec2(16., 16.);
        app.tools.drag = Some(ToolDrag {
            owner: app.documents.active_session.key,
            revision: before.revision,
            kind,
            start: p,
            end: p,
            points: vec![[16., 16.]],
            mode: SelectionMode::Replace,
        });
        app.tool_pointer_up(p, false, &ctx);
        app.tools.gap_closing = 0.; // capture the click's options, not later UI edits
        drain(&mut app, &ctx);
        assert_document(&app.documents.active_session.document, &expected);
        assert_eq!(history(&app).len(), 2);
        app.undo();
        assert_document(&app.documents.active_session.document, &before);
        app.redo();
        assert_document(&app.documents.active_session.document, &expected);
        let mut store = parfait_storage::Store::open(
            &dir.path().join("closed-gap.parfait"),
        )
        .unwrap();
        store.save(&app.documents.active_session.document).unwrap();
        assert_document(&store.load().unwrap().unwrap().document, &expected);
    }
}

#[test]
fn ambiguous_gap_click_does_not_evict_redo_or_fall_back_to_an_open_fill() {
    let (_dir, mut app, ctx) = setup();
    let doc = &mut app.documents.active_session.document;
    *doc = Document::new(8, 6);
    doc.layers[1].pixels = Arc::new(
        (0..48)
            .flat_map(|i| if i % 8 == 1 { [0; 4] } else { [0, 0, 0, 255] })
            .collect(),
    );
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let rows = history(&app);
    app.tools.gap_closing = 2.;
    app.tools.fill_narrow_areas = true;
    click(&mut app, &ctx, ToolKind::FillLayer, 1.);
    drain(&mut app, &ctx);
    assert_eq!(app.documents.active_session.document, before);
    assert_eq!(history(&app), rows);
    assert!(app.documents.active_session.history.can_redo());
    assert!(app.notice.as_ref().unwrap().contains("반경을 줄이거나"));
}

#[test]
fn antialias_click_is_captured_and_publishes_partial_coverage_with_undo_and_recovery()
 {
    for kind in
        [ToolKind::AutoLayer, ToolKind::FillLayer, ToolKind::FillReference]
    {
        let (dir, mut app, ctx) = setup();
        app.documents.active_session.document.layers[0].visible = false;
        app.documents.active_session.document.layers[1].pixels = Arc::new(
            (0..48)
                .flat_map(|i| {
                    if (2..=4).contains(&(i % 8)) && (1..=3).contains(&(i / 8))
                    {
                        [255; 4]
                    } else {
                        [0, 0, 0, 255]
                    }
                })
                .collect(),
        );
        app.tools.anti_alias = true;
        app.tools.tolerance = 0.;
        app.tools.color_slot =
            if kind == ToolKind::FillReference { 2 } else { 0 };
        if !kind.is_selection() {
            app.documents.active_session.document.selection =
                Some(MaskCoverage::Dense(Arc::new(
                    (0..48).map(|i| if i % 8 >= 3 { 128 } else { 0 }).collect(),
                )));
        }
        let before = app.documents.active_session.document.clone();
        let coverage = MaskCoverage::Dense(Arc::new(
            (0..48)
                .map(|i| {
                    let (x, y) = (i % 8, i / 8);
                    if !(2..=4).contains(&x) || !(1..=3).contains(&y) {
                        0
                    } else if [2, 4].contains(&x) && [1, 3].contains(&y) {
                        231
                    } else {
                        255
                    }
                })
                .collect(),
        ));
        let mut expected = before.clone();
        if kind.is_selection() {
            assert!(
                expected.combine_selection(coverage, SelectionMode::Replace)
            );
        } else {
            assert!(expected.paint_tool(
                Some(&coverage),
                app.brush.color,
                None,
                None,
                app.tools.opacity,
                kind == ToolKind::FillReference
            ));
        }
        click(&mut app, &ctx, kind, 3.);
        assert!(app.documents.active_session.document.same_edit_state(&before));
        app.tools.anti_alias = false; // The worker uses the clicked property snapshot.
        drain(&mut app, &ctx);
        assert_document(&app.documents.active_session.document, &expected);
        assert_eq!(history(&app).len(), 2);
        app.undo();
        assert!(app.documents.active_session.document.same_edit_state(&before));
        app.redo();
        assert_document(&app.documents.active_session.document, &expected);
        let mut store =
            parfait_storage::Store::open(&dir.path().join("antialias.parfait"))
                .unwrap();
        store.save(&app.documents.active_session.document).unwrap();
        assert_document(&store.load().unwrap().unwrap().document, &expected);
    }
}

fn geometric_drag(
    app: &mut Parfait,
    ctx: &egui::Context,
    kind: ToolKind,
    mode: SelectionMode,
) {
    let (start, end, points) = match kind {
        ToolKind::RectangleSelect => {
            (egui::vec2(-2., 1.), egui::vec2(4., 5.), vec![[-2., 1.]])
        }
        ToolKind::EllipseSelect => {
            (egui::vec2(1., 0.), egui::vec2(7., 6.), vec![[1., 0.]])
        }
        _ => (
            egui::vec2(-2., 1.),
            egui::vec2(4., 5.),
            vec![[-2., 1.], [7., 1.], [4., 5.]],
        ),
    };
    app.tools.drag = Some(ToolDrag {
        owner: app.documents.active_session.key,
        revision: app.documents.active_session.document.revision,
        kind,
        start,
        end: start,
        points,
        mode,
    });
    app.tool_pointer_up(end, false, ctx);
}

#[test]
fn geometric_selections_run_off_thread_and_preserve_modes_artwork_history_and_recovery()
 {
    for kind in
        [ToolKind::RectangleSelect, ToolKind::EllipseSelect, ToolKind::Lasso]
    {
        for mode in [
            SelectionMode::Replace,
            SelectionMode::Add,
            SelectionMode::Subtract,
            SelectionMode::Intersect,
        ] {
            let (dir, mut app, ctx) = setup();
            let coverage = MaskCoverage::Dense(Arc::new(
                match kind {
                    ToolKind::RectangleSelect => [
                        "00000000", "11110000", "11110000", "11110000",
                        "11110000", "00000000",
                    ],
                    ToolKind::EllipseSelect => [
                        "00111100", "01111110", "01111110", "01111110",
                        "01111110", "00111100",
                    ],
                    _ => [
                        "00000000", "11111110", "11111100", "00111000",
                        "00010000", "00000000",
                    ],
                }
                .into_iter()
                .flat_map(|row| {
                    row.bytes().map(|b| if b == b'1' { 255 } else { 0 })
                })
                .collect(),
            ));
            app.documents.active_session.document.set_selection(Some(
                MaskCoverage::Dense(Arc::new(
                    (0..48).map(|i| [0, 128, 255][i % 3]).collect(),
                )),
            ));
            let before = app.documents.active_session.document.clone();
            let mut expected = before.clone();
            assert!(expected.combine_selection(coverage, mode));
            geometric_drag(&mut app, &ctx, kind, mode);
            assert!(app.region_tools_busy());
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
            assert_eq!(
                history(&app).len(),
                0,
                "queueing must not evict history"
            );
            assert_eq!(app.region_tool_reservation(), 48 * 8 + 2 * 1024 * 1024);
            // Changing live properties cannot change the captured geometry/mode.
            app.tools.selection_mode = 2;
            app.tools.area_scaling = 64.;
            app.tools.gap_closing = 16.;
            app.tools.anti_alias = true;
            app.documents.active_session.document.name = "計算中の名前".into();
            expected.name = "計算中の名前".into();
            drain(&mut app, &ctx);
            assert_document(&app.documents.active_session.document, &expected);
            assert!(Arc::ptr_eq(
                &app.documents.active_session.document.layers[1].pixels,
                &before.layers[1].pixels
            ));
            assert_eq!(history(&app).len(), 2);
            assert_eq!(
                app.documents
                    .active_session
                    .history
                    .rows()
                    .last()
                    .unwrap()
                    .label,
                "선택 범위"
            );
            app.undo();
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
            app.redo();
            assert_document(&app.documents.active_session.document, &expected);
            let mut store = parfait_storage::Store::open(
                &dir.path().join("geometry.parfait"),
            )
            .unwrap();
            store.save(&app.documents.active_session.document).unwrap();
            assert_document(
                &store.load().unwrap().unwrap().document,
                &expected,
            );
        }
    }
}

#[test]
fn geometric_cancel_supersede_budget_and_document_switch_never_publish_stale_masks()
 {
    let (_dir, mut app, ctx) = setup();
    app.new_layer();
    app.undo();
    let before = app.documents.active_session.document.clone();
    let rows = history(&app);
    geometric_drag(&mut app, &ctx, ToolKind::Lasso, SelectionMode::Replace);
    app.undo(); // Cancel the pending geometry; preserve the existing redo.
    drain(&mut app, &ctx);
    assert_document(&app.documents.active_session.document, &before);
    assert_eq!(history(&app), rows);
    assert!(app.documents.active_session.history.can_redo());
    let limit = app.documents.retained_limit;
    app.documents.retained_limit = 1;
    geometric_drag(
        &mut app,
        &ctx,
        ToolKind::EllipseSelect,
        SelectionMode::Replace,
    );
    assert!(!app.region_tools_busy());
    assert_eq!(history(&app), rows);
    app.documents.retained_limit = limit;
    geometric_drag(&mut app, &ctx, ToolKind::Lasso, SelectionMode::Replace);
    click(&mut app, &ctx, ToolKind::AutoLayer, 6.);
    drain(&mut app, &ctx);
    let expected = before
        .region_at(6, 2, app.tools.tolerance, true, SampleSource::Active)
        .unwrap();
    assert_eq!(app.documents.active_session.document.selection, Some(expected));
    app.undo();
    let before = app.documents.active_session.document.clone();
    let rows = history(&app);
    let owner = app.documents.active_id().unwrap();
    geometric_drag(
        &mut app,
        &ctx,
        ToolKind::RectangleSelect,
        SelectionMode::Replace,
    );
    app.new_document_tab(Document::new(4, 4)).unwrap();
    assert!(app.activate_document(owner, true));
    drain(&mut app, &ctx);
    assert_document(&app.documents.active_session.document, &before);
    assert_eq!(history(&app), rows);
    geometric_drag(
        &mut app,
        &ctx,
        ToolKind::EllipseSelect,
        SelectionMode::Replace,
    );
    app.execute_command(crate::shortcuts::Command::SelectAll, &ctx);
    let all = app.documents.active_session.document.clone();
    assert_eq!(all.selection, Some(MaskCoverage::Uniform(255)));
    drain(&mut app, &ctx);
    assert_document(&app.documents.active_session.document, &all);
    app.undo();
    assert_document(&app.documents.active_session.document, &before);
}

#[test]
fn geometric_antialias_captures_each_level_and_preserves_partial_modes_undo_and_recovery()
 {
    use parfait_core::{
        SelectionAntialias as AA,
        geometric_selection_with_antialias_cancellable,
    };
    for kind in
        [ToolKind::RectangleSelect, ToolKind::EllipseSelect, ToolKind::Lasso]
    {
        for level in [AA::Weak, AA::Medium, AA::Strong] {
            let modes: &[SelectionMode] =
                if kind == ToolKind::EllipseSelect && level == AA::Strong {
                    &[
                        SelectionMode::Replace,
                        SelectionMode::Add,
                        SelectionMode::Subtract,
                        SelectionMode::Intersect,
                    ]
                } else {
                    &[SelectionMode::Replace]
                };
            for &mode in modes {
                let (dir, mut app, ctx) = setup();
                let before_pixels =
                    app.documents.active_session.document.layers[1]
                        .pixels
                        .clone();
                app.documents.active_session.document.set_selection(Some(
                    MaskCoverage::Dense(Arc::new(
                        (0..48).map(|i| [0, 128, 255][i % 3]).collect(),
                    )),
                ));
                let before = app.documents.active_session.document.clone();
                let start = egui::vec2(0.5, 0.5);
                let end = if kind == ToolKind::Lasso {
                    egui::vec2(4.5, 5.5)
                } else {
                    egui::vec2(6.5, 5.5)
                };
                let gesture = ToolDrag {
                    owner: app.documents.active_session.key,
                    revision: before.revision,
                    kind,
                    start,
                    end,
                    points: vec![[0.5, 0.5], [7.5, 1.5], [4.5, 5.5]],
                    mode,
                };
                let coverage = geometric_selection_with_antialias_cancellable(
                    [8, 6],
                    geometry(&gesture).unwrap(),
                    level,
                    || false,
                )
                .unwrap();
                assert!((0..48).any(|i| (1..255).contains(&coverage.value(i))));
                let mut expected = before.clone();
                assert!(expected.combine_selection(coverage, mode));
                app.tools.selection_antialias = level;
                app.tools.drag = Some(gesture);
                app.tool_pointer_up(end, false, &ctx);
                assert!(
                    app.documents
                        .active_session
                        .document
                        .same_edit_state(&before)
                );
                assert_eq!(
                    app.region_tool_reservation(),
                    48 * 8 + 2 * 1024 * 1024
                );
                app.tools.selection_antialias = AA::None;
                drain(&mut app, &ctx);
                assert_document(
                    &app.documents.active_session.document,
                    &expected,
                );
                assert!(Arc::ptr_eq(
                    &app.documents.active_session.document.layers[1].pixels,
                    &before_pixels
                ));
                app.undo();
                assert!(
                    app.documents
                        .active_session
                        .document
                        .same_edit_state(&before)
                );
                app.redo();
                assert_document(
                    &app.documents.active_session.document,
                    &expected,
                );
                let mut store = parfait_storage::Store::open(
                    &dir.path().join("geometry-aa.parfait"),
                )
                .unwrap();
                store.save(&app.documents.active_session.document).unwrap();
                assert_document(
                    &store.load().unwrap().unwrap().document,
                    &expected,
                );
            }
        }
    }
}
