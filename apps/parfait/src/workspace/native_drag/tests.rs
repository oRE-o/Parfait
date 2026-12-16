use super::*;

fn rect(x: f32, y: f32) -> Rect {
    Rect::from_min_size(egui::pos2(x, y), egui::vec2(270., 219.))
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
    events: Vec<Event>,
    focused: bool,
) -> Output {
    let mut raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, bounds.size())),
        events,
        focused,
        ..Default::default()
    };
    raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().inner_rect =
        Some(bounds);
    let mut result = Output::default();
    let mut output = ctx.run_ui(raw, |ui| {
        let header = Rect::from_min_size(Pos2::ZERO, egui::vec2(228., 23.));
        result = track(ui, header).unwrap();
        assert_eq!(
            track(ui, header).unwrap(),
            result,
            "layout replay must not restart a gesture"
        );
    });
    if let Some(rect) = result.requested {
        assert!(output.viewport_output[&egui::ViewportId::ROOT].commands.iter().any(|c| matches!(c, ViewportCommand::OuterPosition(p) if *p == rect.min)));
    }
    output.textures_delta.clear();
    result
}
#[test]
fn native_drag_batched_release_and_click_threshold_are_distinct() {
    let ctx = egui::Context::default();
    let start = egui::pos2(30., 12.);
    let end = egui::pos2(220., 140.);
    let output = frame(
        &ctx,
        rect(100., 200.),
        vec![button(start, true), Event::PointerMoved(end), button(end, false)],
        true,
    );
    assert_eq!(output.requested, Some(rect(290., 328.)));
    assert_eq!(
        output.pointer,
        Some(Pointer { point: egui::pos2(320., 340.), released: true })
    );
    assert_eq!(frame(&ctx, rect(290., 328.), vec![], true), Output::default());
    let output = frame(
        &ctx,
        rect(100., 200.),
        vec![button(start, true), button(start + egui::vec2(2., 1.), false)],
        true,
    );
    assert_eq!(output, Output::default());
    // Resize edges and title buttons cannot initiate a header gesture.
    for pos in
        [egui::pos2(2., 12.), egui::pos2(100., 2.), egui::pos2(250., 12.)]
    {
        assert_eq!(
            frame(
                &ctx,
                rect(100., 200.),
                vec![
                    button(pos, true),
                    Event::PointerMoved(end),
                    button(end, false)
                ],
                true
            ),
            Output::default()
        );
    }
}
#[test]
fn native_drag_release_survives_later_focus_loss_but_active_drag_is_cancelled()
{
    for released in [true, false] {
        let ctx = egui::Context::default();
        let mut events = vec![
            button(egui::pos2(30., 12.), true),
            Event::PointerMoved(egui::pos2(80., 42.)),
        ];
        if released {
            events.push(button(egui::pos2(80., 42.), false));
        }
        events.push(Event::WindowFocused(false));
        let output = frame(&ctx, rect(100., 200.), events, false);
        if released {
            assert_eq!(output.requested, Some(rect(150., 230.)));
            assert_eq!(
                output.pointer,
                Some(Pointer { point: egui::pos2(180., 242.), released: true })
            );
        } else {
            assert_eq!(output.requested, Some(rect(100., 200.)));
            assert!(output.pointer.is_none());
        }
    }
}
#[test]
fn native_drag_keeps_screen_anchor_and_cancels_on_escape_or_focus_loss() {
    for lose_focus in [false, true] {
        let ctx = egui::Context::default();
        let start = egui::pos2(30., 12.);
        frame(&ctx, rect(-400., 200.), vec![button(start, true)], true);
        let moved = frame(
            &ctx,
            rect(-400., 200.),
            vec![Event::PointerMoved(egui::pos2(80., 42.))],
            true,
        );
        assert_eq!(moved.requested, Some(rect(-350., 230.)));
        // OS origin changed; this local position still represents the same pointer.
        let stable = frame(
            &ctx,
            rect(-350., 230.),
            vec![Event::PointerMoved(start)],
            true,
        );
        assert_eq!(stable.requested, Some(rect(-350., 230.)));
        let outside =
            frame(&ctx, rect(-350., 230.), vec![Event::PointerGone], true);
        assert_eq!(outside.pointer, stable.pointer);
        let cancelled = frame(
            &ctx,
            rect(-350., 230.),
            vec![if lose_focus {
                Event::WindowFocused(false)
            } else {
                Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }
            }],
            !lose_focus,
        );
        assert_eq!(cancelled.requested, Some(rect(-400., 200.)));
        assert!(cancelled.pointer.is_none());
        assert!(
            frame(&ctx, rect(-400., 200.), vec![button(start, false)], true)
                .pointer
                .is_none()
        );
    }
}
