use super::*;

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h))
}

#[test]
fn directions_and_limits_keep_the_opposite_window_edge_fixed() {
    use ResizeDirection::*;
    let initial = rect(100., 200., 360., 240.);
    let minimum = egui::vec2(180., 89.);
    let maximum = egui::vec2(800., 600.);
    for (direction, expected) in [
        (North, rect(100., 230., 360., 210.)),
        (South, rect(100., 200., 360., 270.)),
        (West, rect(150., 200., 310., 240.)),
        (East, rect(100., 200., 410., 240.)),
        (NorthWest, rect(150., 230., 310., 210.)),
        (NorthEast, rect(100., 230., 410., 210.)),
        (SouthWest, rect(150., 200., 310., 270.)),
        (SouthEast, rect(100., 200., 410., 270.)),
    ] {
        assert_eq!(
            resized(initial, egui::vec2(50., 30.), direction, minimum, maximum),
            expected,
            "{direction:?}"
        );
    }
    for (direction, delta, expected) in [
        (NorthWest, Vec2::splat(10000.), rect(280., 351., 180., 89.)),
        (NorthWest, Vec2::splat(-10000.), rect(-340., -160., 800., 600.)),
        (SouthEast, Vec2::splat(10000.), rect(100., 200., 800., 600.)),
        (SouthEast, Vec2::splat(-10000.), rect(100., 200., 180., 89.)),
    ] {
        assert_eq!(
            resized(initial, delta, direction, minimum, maximum),
            expected
        );
    }
    assert_eq!(
        resized(
            rect(100., 200., 360., 23.),
            egui::vec2(50., 30.),
            NorthWest,
            egui::vec2(180., 23.),
            egui::vec2(800., 23.)
        ),
        rect(150., 200., 310., 23.)
    );
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

fn frame(
    ctx: &egui::Context,
    bounds: Rect,
    direction: ResizeDirection,
    events: Vec<Event>,
    focused: bool,
) -> Option<Rect> {
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, bounds.size())),
        events,
        focused,
        ..Default::default()
    };
    input.viewports.entry(egui::ViewportId::ROOT).or_default().inner_rect =
        Some(bounds);
    let mut result = None;
    let mut output = ctx.run_ui(input, |ui| {
        let edges = [(
            Rect::from_min_size(Pos2::ZERO, bounds.size()),
            direction,
            CursorIcon::ResizeNwSe,
        )];
        result =
            track(ui, &edges, egui::vec2(180., 89.), egui::vec2(800., 600.));
        // A discarded/repeated layout pass must not replay input or lose a
        // terminal result after the button release cleared active ownership.
        assert_eq!(
            track(ui, &edges, egui::vec2(180., 89.), egui::vec2(800., 600.)),
            result
        );
    });
    output.textures_delta.clear();
    result
}

#[test]
fn batched_and_repositioned_events_preserve_resize_ownership_and_cancel() {
    use ResizeDirection::*;
    let ctx = egui::Context::default();
    let initial = rect(100., 200., 360., 240.);
    let start = egui::pos2(359., 239.);
    let end = egui::pos2(409., 269.);
    assert_eq!(
        frame(
            &ctx,
            initial,
            SouthEast,
            vec![
                Event::PointerMoved(start),
                button(start, true),
                Event::PointerMoved(end),
                button(end, false),
            ],
            true
        ),
        Some(rect(100., 200., 410., 270.))
    );
    assert_eq!(
        frame(&ctx, initial, SouthEast, vec![Event::PointerMoved(start)], true),
        None
    );

    let start = egui::pos2(1., 1.);
    assert_eq!(
        frame(&ctx, initial, NorthWest, vec![button(start, true)], true),
        None
    );
    let moved = frame(
        &ctx,
        initial,
        NorthWest,
        vec![Event::PointerMoved(egui::pos2(31., 21.))],
        true,
    )
    .unwrap();
    assert_eq!(moved, rect(130., 220., 330., 220.));
    let moved = frame(
        &ctx,
        moved,
        NorthWest,
        vec![Event::PointerMoved(egui::pos2(21., 11.))],
        true,
    )
    .unwrap();
    assert_eq!(moved, rect(150., 230., 310., 210.));
    assert_eq!(
        frame(&ctx, moved, NorthWest, vec![button(start, false)], true),
        Some(moved)
    );
    assert_eq!(
        frame(&ctx, moved, NorthWest, vec![Event::PointerMoved(start)], true),
        None
    );

    for lost_focus in [false, true] {
        frame(&ctx, initial, NorthWest, vec![button(start, true)], true);
        let cancel_event = if lost_focus {
            Event::WindowFocused(false)
        } else {
            Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }
        };
        assert_eq!(
            frame(
                &ctx,
                initial,
                NorthWest,
                vec![Event::PointerMoved(end), cancel_event],
                !lost_focus
            ),
            None
        );
        assert_eq!(
            frame(
                &ctx,
                initial,
                NorthWest,
                vec![Event::PointerMoved(end)],
                true
            ),
            None
        );
    }

    frame(&ctx, initial, NorthWest, vec![button(start, true)], true);
    frame(&ctx, initial, NorthWest, vec![Event::PointerGone], true);
    let outside = egui::pos2(-49., -29.);
    assert_eq!(
        frame(
            &ctx,
            initial,
            NorthWest,
            vec![Event::PointerMoved(outside), button(outside, false)],
            true
        ),
        Some(rect(50., 170., 410., 270.))
    );
    cancel(&ctx);
    assert_eq!(
        frame(&ctx, initial, NorthWest, vec![Event::PointerMoved(end)], true),
        None
    );
}

#[cfg(target_os = "macos")]
#[test]
fn production_edges_emit_geometry_after_a_complete_batched_drag() {
    let ctx = egui::Context::default();
    let mut input = egui::RawInput {
        screen_rect: Some(rect(0., 0., 360., 240.)),
        focused: true,
        events: vec![
            Event::PointerMoved(egui::pos2(180., 237.)),
            button(egui::pos2(180., 237.), true),
            Event::PointerMoved(egui::pos2(180., 287.)),
            button(egui::pos2(180., 287.), false),
        ],
        ..Default::default()
    };
    input.viewports.entry(egui::ViewportId::ROOT).or_default().inner_rect =
        Some(rect(100., 200., 360., 240.));
    let mut output = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            ui.label("palette body");
        });
        crate::chrome::resize_edges_with_limits(
            ui,
            egui::vec2(180., 89.),
            egui::vec2(800., 600.),
        );
    });
    let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(commands.contains(&egui::ViewportCommand::OuterPosition(
        egui::pos2(100., 200.)
    )));
    assert!(
        commands.contains(&egui::ViewportCommand::InnerSize(egui::vec2(
            360., 290.
        )))
    );
    output.textures_delta.clear();
}
