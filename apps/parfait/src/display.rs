pub(crate) mod grid;
use crate::{app::Parfait, canvas::ViewZoom, widgets};
use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    pub transform_launcher: bool,
    pub always_show_tabs: bool,
    pub scrollbars: bool,
    pub selection_launcher: crate::selection_launcher::Options,
    pub rulers: bool,
    pub pixel_grid: bool,
    pub(crate) grid: grid::Grid,
    pub brush_cursor: bool,
    pub background: u8,
    pub rotation_step: f32,
    pub navigator_frame: bool,
    pub navigator_controls: bool,
    pub zoom_levels: crate::zoom_levels::ZoomLevels,
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Pos2, Rect, Vec2};

    #[test]
    fn menu_actions_and_settings_footer_work_at_minimum_workspace_size() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        let artwork = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let bounds = Rect::from_min_size(Pos2::ZERO, Vec2::new(960., 640.));
        let frame = |app: &mut Parfait, events, menu| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(bounds),
                    events,
                    ..Default::default()
                },
                |ui| {
                    if menu {
                        app.display_menu(ui);
                    }
                    app.display_settings_ui(ui.ctx());
                },
            );
            output.textures_delta.clear();
        };
        let click = |app: &mut Parfait, target: Rect, menu| {
            let position = target.center();
            frame(app, vec![Event::PointerMoved(position)], menu);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    }],
                    menu,
                );
            }
        };
        frame(&mut app, vec![], true);
        let menu_path =
            egui::Id::new(("catalog_root", crate::menus::TopMenu::View));
        for _ in 0..20 {
            let target = ctx.data(|data| {
                data.get_temp::<Rect>(egui::Id::new((
                    "menu_item",
                    "Display settings…",
                )))
                .unwrap()
            });
            let viewport = ctx.data(|data| {
                data.get_temp::<Rect>(egui::Id::new((
                    "catalog_viewport",
                    menu_path,
                )))
                .unwrap()
            });
            if viewport.contains(target.center()) {
                break;
            }
            frame(
                &mut app,
                vec![
                    Event::PointerMoved(viewport.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        phase: egui::TouchPhase::Start,
                        delta: Vec2::ZERO,
                        modifiers: Default::default(),
                    },
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        phase: egui::TouchPhase::Move,
                        delta: egui::vec2(0., -240.),
                        modifiers: Default::default(),
                    },
                ],
                true,
            );
        }
        frame(
            &mut app,
            vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::End,
                delta: Vec2::ZERO,
                modifiers: Default::default(),
            }],
            true,
        );
        let settings = ctx
            .data_mut(|data| {
                data.get_temp::<Rect>(egui::Id::new((
                    "menu_item",
                    "Display settings…",
                )))
            })
            .unwrap();
        click(&mut app, settings, true);
        assert!(app.show_display_settings);
        frame(&mut app, vec![], false);
        let button = |label: &str| {
            ctx.data_mut(|data| {
                data.get_temp::<Rect>(egui::Id::new(("action_button", label)))
            })
            .unwrap()
        };
        assert!(bounds.contains_rect(button("닫기")), "{:?}", button("닫기"));
        assert!(
            bounds.contains_rect(button("표시 설정 전체 초기화")),
            "{:?}",
            button("표시 설정 전체 초기화")
        );
        app.display.rotation_step = 17.;
        app.display.pixel_grid = true;
        click(&mut app, button("표시 설정 전체 초기화"), false);
        assert_eq!(app.display, Default::default());
        click(&mut app, button("닫기"), false);
        assert!(!app.show_display_settings);
        assert_eq!(app.documents.active_session.document, artwork);
    }
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            transform_launcher: true,
            always_show_tabs: true,
            scrollbars: false,
            selection_launcher: Default::default(),
            rulers: true,
            pixel_grid: false,
            grid: Default::default(),
            brush_cursor: true,
            background: 44,
            rotation_step: 5.,
            navigator_frame: true,
            navigator_controls: true,
            zoom_levels: Default::default(),
        }
    }
}

impl DisplaySettings {
    pub fn validate(self) -> bool {
        self.grid.validate()
            && self.selection_launcher.validate()
            && self.zoom_levels.validate()
            && (20..=96).contains(&self.background)
            && self.rotation_step.is_finite()
            && (1.0..=90.).contains(&self.rotation_step)
    }
}

#[derive(Clone, Copy)]
pub enum ViewCommand {
    Fit,
    FitToNavigator,
    Reset,
    ActualSize,
    DoubleSize,
    RotateLeft,
    RotateRight,
    QuarterTurns(i8),
    ResetRotation,
    ResetOrientation,
    FlipHorizontal,
    FlipVertical,
}

impl Parfait {
    pub fn view_command(&mut self, command: ViewCommand) {
        let session = &mut *self.documents.active_session;
        if session.editing.stroke.is_some() {
            return;
        }
        match command {
            ViewCommand::Fit => session.view.request_zoom(ViewZoom::Fit),
            ViewCommand::FitToNavigator => {
                let enabled = !session.view.auto_fit;
                session.view.set_auto_fit(enabled);
            }
            ViewCommand::Reset => {
                session.view = Default::default();
                session.view.request_zoom(ViewZoom::Fit);
            }
            ViewCommand::ActualSize => {
                session.view.request_zoom(ViewZoom::Scale(1.))
            }
            ViewCommand::DoubleSize => {
                session.view.request_zoom(ViewZoom::Scale(2.))
            }
            ViewCommand::RotateLeft | ViewCommand::RotateRight => {
                let direction = if matches!(command, ViewCommand::RotateLeft) {
                    -1.
                } else {
                    1.
                };
                let angle = session.view.angle
                    + direction * self.display.rotation_step.to_radians();
                session.view.rotate_to(angle % std::f32::consts::TAU);
            }
            ViewCommand::QuarterTurns(turns) => session
                .view
                .rotate_to(f32::from(turns) * std::f32::consts::FRAC_PI_2),
            ViewCommand::ResetRotation => session.view.rotate_to(0.),
            ViewCommand::ResetOrientation => {
                session.view.rotate_to(0.);
                session.view.flip_horizontal = false;
                session.view.flip_vertical = false;
            }
            ViewCommand::FlipHorizontal => {
                session.view.flip_horizontal = !session.view.flip_horizontal
            }
            ViewCommand::FlipVertical => {
                session.view.flip_vertical = !session.view.flip_vertical
            }
        }
    }

    pub fn display_menu(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(
            self.documents.is_empty()
                || self.documents.active_session.editing.stroke.is_none(),
            |ui| self.expanded_view_menu(ui),
        );
    }

    pub fn display_settings_ui(&mut self, ctx: &egui::Context) {
        if !self.show_display_settings {
            return;
        }
        let mut open = true;
        let body_height =
            (ctx.content_rect().height() - 180.).clamp(100., 400.);
        egui::Window::new("표시 설정")
            .id(egui::Id::new("Display settings"))
            .open(&mut open)
            .collapsible(false)
            .default_pos(ctx.content_rect().center() - egui::vec2(170., (body_height + 96.) * 0.5))
            .default_width(340.)
            .min_width(280.)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(body_height)
                    .show(ui, |ui| {
                        ui.small("변경 사항은 즉시 적용되며 이 기기에 저장됩니다.");
                        ui.separator();
                        ui.checkbox(&mut self.display.rulers, "눈금자 표시 (문서 픽셀)");
                        ui.checkbox(&mut self.display.scrollbars, "캔버스 스크롤 바");
                        ui.checkbox(&mut self.display.pixel_grid, "픽셀 격자 표시 (800% 이상)")
                            .on_hover_text("확대했을 때 픽셀 경계를 표시합니다. 스냅에는 영향을 주지 않습니다.");
                        ui.collapsing("그리드 설정",|ui|self.display.grid.controls(ui));
                        ui.checkbox(&mut self.display.brush_cursor, "브러시 커서 윤곽 표시");
                        ui.checkbox(&mut self.display.navigator_frame, "내비게이터 캔버스 표시 테두리");
                        ui.checkbox(&mut self.display.navigator_controls, "내비게이터 하단 조작 바");
                        ui.separator();
                        widgets::numeric_slider(ui, &mut self.display.background, 20..=96, "캔버스 바깥 밝기", 0, "");
                        widgets::numeric_slider(ui, &mut self.display.rotation_step, 1.0..=90., "보기 회전 간격", 1, "°");
                        ui.separator();
                        ui.strong("확대·축소 배율 단계");
                        self.settings.display_zoom_editor.ui(ui, &mut self.display.zoom_levels);
                        ui.weak("그림 크기와 픽셀은 변경하지 않습니다.");
                    });
                ui.separator();
                widgets::action_row(ui, |ui| {
                    if widgets::action_button(ui, "닫기", 64.).clicked() {
                        self.show_display_settings = false;
                    }
                    if widgets::action_button(ui, "표시 설정 전체 초기화", 146.)
                        .on_hover_text("배율 목록을 포함한 이 창의 모든 표시 설정을 기본값으로 되돌립니다.")
                        .clicked() {
                        self.display = Default::default();
                        self.settings.display_zoom_editor = Default::default();
                    }
                });
            });
        self.show_display_settings &=
            open && !ctx.input(|input| input.key_pressed(egui::Key::Escape));
    }
}
