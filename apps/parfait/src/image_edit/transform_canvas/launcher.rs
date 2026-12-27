//! A compact second route to the transform dialog's single transaction.
use super::Handle;
use crate::{
    shortcuts::{Command, Keymap},
    widgets::{self, Icon},
};
use eframe::egui::{self, Rect, Vec2};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Apply,
    Cancel,
    Reset,
}

const SIZE: Vec2 = egui::vec2(96., 36.);

fn placement(
    canvas: Rect,
    target: Rect,
    window: Rect,
    handles: &[(Handle, egui::Pos2)],
) -> Option<Rect> {
    let safe = canvas.shrink(6.);
    if safe.width() < SIZE.x || safe.height() < SIZE.y {
        return None;
    }
    let half = SIZE * 0.5;
    let center = target.center();
    let x = center.x.clamp(safe.left() + half.x, safe.right() - half.x);
    let y = center.y.clamp(safe.top() + half.y, safe.bottom() - half.y);
    let gap = 13.;
    let candidates = [
        egui::pos2(x, target.bottom() + half.y + gap),
        egui::pos2(x, target.top() - half.y - gap),
        egui::pos2(target.left() - half.x - gap, y),
        egui::pos2(target.right() + half.x + gap, y),
        egui::pos2(x, safe.bottom() - half.y),
        egui::pos2(x, safe.top() + half.y),
        safe.left_bottom() + egui::vec2(half.x, -half.y),
        safe.left_top() + half,
        safe.right_bottom() - half,
        safe.right_top() + egui::vec2(-half.x, half.y),
    ];
    // If the document fills the entire viewport, prefer a clear corner
    // over covering a handle or the movable numeric controls.
    candidates.into_iter().map(|p| Rect::from_center_size(p, SIZE)).find(|r| {
        safe.contains_rect(*r)
            && !r.intersects(window.expand(4.))
            && !handles.iter().any(|(_, p)| r.expand(10.).contains(*p))
    })
}

pub(super) fn show(
    ctx: &egui::Context,
    keys: &Keymap,
    canvas: Rect,
    target: Rect,
    window: Rect,
    handles: &[(Handle, egui::Pos2)],
) -> Option<Action> {
    let rect = placement(canvas, target, window, handles)?;
    let mut result = None;
    egui::Area::new(egui::Id::new("transform_launcher"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .movable(false)
        .constrain_to(canvas)
        .show(ctx, |ui| {
            let v = ui.visuals();
            egui::Frame::NONE
                .fill(v.window_fill)
                .stroke(v.window_stroke)
                .corner_radius(v.menu_corner_radius)
                .shadow(v.popup_shadow)
                .inner_margin(4)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.horizontal(|ui| {
                        for (action, icon, tip) in [
                            (
                                Action::Reset,
                                Icon::ResetTransform,
                                "변형 초기화 · Reset transform",
                            ),
                            (
                                Action::Cancel,
                                Icon::Close,
                                keys.tooltip(Command::EditTransformCancel),
                            ),
                            (
                                Action::Apply,
                                Icon::Check,
                                keys.tooltip(Command::EditTransformApply),
                            ),
                        ] {
                            let r = widgets::flat_icon(
                                ui,
                                icon,
                                matches!(action, Action::Apply),
                                tip,
                                26.,
                            );
                            if r.clicked() {
                                result = Some(action);
                            }
                        }
                    });
                });
        });
    result
}

#[test]
fn compact_placement_keeps_clear_of_the_dialog_and_handle() {
    let canvas = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(244., 180.));
    let target = Rect::from_center_size(canvas.center(), egui::vec2(96., 40.));
    let window =
        Rect::from_min_size(egui::pos2(180., 10.), egui::vec2(300., 200.));
    let bar = placement(canvas, target, window, &[]).unwrap();
    assert!(canvas.contains_rect(bar));
    assert!(!bar.intersects(target.expand(10.)));
    assert!(!bar.intersects(window));
    let other =
        placement(canvas, target, window, &[(Handle::Node(0), bar.center())])
            .unwrap();
    assert!(!other.contains(bar.center()));
    assert!(placement(canvas, target, canvas, &[]).is_none());
}
