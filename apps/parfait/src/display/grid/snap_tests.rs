use super::*;
#[test]
fn snap_uses_visible_step_and_fixed_screen_radius_only_for_supported_tools() {
    use ToolKind::*;
    let mut grid =
        Grid { origin: 4, spacing: 8, divisions: 4, ..Default::default() };
    let size = vec2(16001., 10001.);
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(640., 480.));
    assert!(grid.snapping(Some(Line), 8., rect, size).is_none());
    grid.toggle_snap();
    for kind in [
        None,
        Some(Lasso),
        Some(SelectionPen),
        Some(SelectionEraser),
        Some(Hand),
        Some(Picker),
        Some(MoveLayer),
    ] {
        assert!(grid.snapping(kind, 8., rect, size).is_none());
    }
    let center = size * 0.5;
    for kind in [
        Line,
        Rectangle,
        Ellipse,
        RectangleSelect,
        EllipseSelect,
        PolylineSelect,
    ] {
        let fine = grid.snapping(Some(kind), 12., rect, size).unwrap();
        assert_eq!(fine.step, Some(2.));
        let offset = vec2(2.5, 0.);
        assert_eq!(
            fine.target(center + offset, egui::Modifiers::NONE),
            Some(center + vec2(2., 0.))
        );
        assert_eq!(
            fine.target(center + offset, egui::Modifiers::COMMAND),
            None
        );
        assert_eq!(
            fine.target(center + vec2(1., 0.), egui::Modifiers::NONE),
            None
        );
        let coarse = grid.snapping(Some(kind), 1., rect, size).unwrap();
        assert_eq!(coarse.step, Some(8.));
        assert_eq!(
            coarse.target(center + offset, egui::Modifiers::ALT),
            Some(center)
        );
        assert_eq!(coarse.target(vec2(-10., 0.), egui::Modifiers::NONE), None);
    }
    grid.toggle_visible();
    assert!(!grid.snap);
}

#[test]
fn independent_canvas_axes_beat_only_more_distant_grid_candidates() {
    let mut grid = Grid {
        snap_edges: true,
        spacing: 20,
        divisions: 1,
        ..Default::default()
    };
    let size = vec2(86., 66.);
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.));
    let test = |grid: Grid, x: f32, y: f32| {
        grid.snapping(Some(ToolKind::Line), 1., rect, size)
            .unwrap()
            .target(vec2(x, y), egui::Modifiers::NONE)
    };
    assert_eq!(test(grid, 41., 31.), None);
    assert_eq!(test(grid, 2., 31.), Some(vec2(0., 31.)));
    assert_eq!(test(grid, 84., 65.), Some(size));
    assert_eq!(test(grid, 5., 8.), Some(vec2(0., 8.)));
    assert_eq!(test(grid, -20., 2.), None);
    grid.snap_center = true;
    assert_eq!(test(grid, 41., 31.), Some(size * 0.5));
    assert_eq!(test(grid, 46., 2.), Some(vec2(43., 0.)));
    grid.toggle_snap();
    assert_eq!(test(grid, 41., 39.), Some(vec2(40., 40.)));
    assert_eq!(test(grid, 43., 34.), Some(size * 0.5));
    grid.toggle_visible();
    grid.show_guides = false;
    grid.snap_edges = false;
    assert_eq!(test(grid, 46., 2.), Some(vec2(43., 2.)));
    assert_eq!(test(grid, 2., 1.), None);
    assert!(grid.snapping(Some(ToolKind::Lasso), 1., rect, size).is_none());
    let snap =
        grid.snapping(Some(ToolKind::Rectangle), 3., rect, size).unwrap();
    assert_eq!(snap.target(vec2(39., 12.), egui::Modifiers::NONE), None);
    assert_eq!(snap.target(vec2(42., 12.), egui::Modifiers::COMMAND), None);
}
