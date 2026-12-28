//! An explicit allowlist. Never serialize Options, the workspace or recovery state.
use super::*;
use crate::{
    color_settings::hex,
    named_presets::{Change, Manager},
    theme::{Accent, Brightness, Skin},
    tools::ToolCategory,
    widgets,
};
use anyhow::{Result, ensure};
use parfait_core::CopyNaming;
mod portable;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    skin: Skin,
    brightness: Brightness,
    accent: Accent,
    font_size: f32,
    layer_density: Density,
    subtool_density: Density,
    #[serde(default)]
    brush_samples: BrushSamples,
    spring_tools: bool,
    spring_delay_ms: u32,
    gestures: [bool; 6],
    overrides: gestures::Overrides,
    brush_cursor: bool,
    rulers: bool,
    pixel_grid: bool,
    scrollbars: bool,
    background: u8,
    rotation_step: f32,
    navigator_frame: bool,
    navigator_controls: bool,
    copy_naming: CopyNaming,
    folder_through: bool,
    mask_color: [u8; 3],
    mask_opacity: u8,
    show_new_masks: bool,
}

const GROUPS: [&str; 4] = ["화면", "도구", "캔버스", "레이어"];
type Scope = [bool; 4];

impl Profile {
    fn capture(dialog: &SettingsDialog) -> Self {
        let o = &dialog.candidate;
        let v = &dialog.display;
        Self {
            skin: o.skin,
            brightness: o.brightness,
            accent: o.accent,
            font_size: o.font_size,
            layer_density: o.layer_density,
            subtool_density: o.subtool_density,
            brush_samples: o.brush_samples,
            spring_tools: o.spring_tools,
            spring_delay_ms: o.spring_delay_ms,
            gestures: Gesture::ALL.map(|g| g.enabled(o)),
            overrides: o.modifier_overrides.clone(),
            brush_cursor: v.brush_cursor,
            rulers: v.rulers,
            pixel_grid: v.pixel_grid,
            scrollbars: v.scrollbars,
            background: v.background,
            rotation_step: v.rotation_step,
            navigator_frame: v.navigator_frame,
            navigator_controls: v.navigator_controls,
            copy_naming: o.copy_naming,
            folder_through: o.folder_through,
            mask_color: o.mask_color,
            mask_opacity: o.mask_opacity,
            show_new_masks: o.show_new_masks,
        }
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            (8. ..=24.).contains(&self.font_size)
                && Options::SPRING_RANGE.contains(&self.spring_delay_ms)
                && self.overrides.valid()
                && self.mask_opacity <= 100
                && (20..=96).contains(&self.background)
                && (1. ..=90.).contains(&self.rotation_step),
            "프리셋에 허용 범위를 벗어난 값이 있습니다."
        );
        Ok(())
    }

    fn apply(&self, dialog: &mut SettingsDialog, scope: Scope) {
        let o = &mut dialog.candidate;
        let v = &mut dialog.display;
        if scope[0] {
            o.skin = self.skin;
            o.brightness = self.brightness;
            o.accent = self.accent;
            o.font_size = self.font_size;
            o.layer_density = self.layer_density;
            o.subtool_density = self.subtool_density;
            o.brush_samples = self.brush_samples;
            dialog.accent_hex = None;
            dialog.skin_exchange = Default::default();
        }
        if scope[1] {
            o.spring_tools = self.spring_tools;
            o.spring_delay_ms = self.spring_delay_ms;
            for (g, enabled) in Gesture::ALL.into_iter().zip(self.gestures) {
                *g.value(o) = enabled;
            }
            o.modifier_overrides = self.overrides.clone();
            v.brush_cursor = self.brush_cursor;
        }
        if scope[2] {
            v.rulers = self.rulers;
            v.pixel_grid = self.pixel_grid;
            v.scrollbars = self.scrollbars;
            v.background = self.background;
            v.rotation_step = self.rotation_step;
            v.navigator_frame = self.navigator_frame;
            v.navigator_controls = self.navigator_controls;
        }
        if scope[3] {
            o.copy_naming = self.copy_naming;
            o.folder_through = self.folder_through;
            o.mask_color = self.mask_color;
            o.mask_opacity = self.mask_opacity;
            o.show_new_masks = self.show_new_masks;
        }
    }

    fn rows(&self, group: usize) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        let mut add =
            |title: &str, value: String| rows.push((title.to_owned(), value));
        let on = |v: bool| if v { "켬" } else { "끔" };
        let density = |d: Density| match d {
            Density::Compact => "좁게",
            Density::Standard => "기본",
            Density::Large => "크게",
        };
        match group {
            0 => {
                add("스킨", self.skin.name().into());
                add("패널 밝기", self.brightness.label().into());
                add(
                    "강조색",
                    match self.accent {
                        Accent::Custom(rgb) => hex(rgb),
                        a => a.label().into(),
                    },
                );
                add("글꼴 크기", format!("{} pt", self.font_size));
                add("레이어 목록", density(self.layer_density).into());
                add("보조 도구 목록", density(self.subtool_density).into());
                add("브러시 견본", self.brush_samples.label().into());
            }
            1 => {
                add("브러시 커서", on(self.brush_cursor).into());
                add("단축키 길게 누르기", on(self.spring_tools).into());
                add("전환 대기", format!("{} ms", self.spring_delay_ms));
                for (g, enabled) in Gesture::ALL.into_iter().zip(self.gestures)
                {
                    add(g.labels().0, on(enabled).into());
                }
                for category in ToolCategory::ALL {
                    for gesture in Gesture::ALL {
                        let value = self.overrides.get(category, gesture);
                        add(
                            &format!(
                                "{} · {}",
                                category.label(),
                                gesture.labels().0
                            ),
                            value.map_or("공통", on).into(),
                        );
                    }
                }
            }
            2 => {
                add("눈금자", on(self.rulers).into());
                add("픽셀 격자", on(self.pixel_grid).into());
                add("스크롤 바", on(self.scrollbars).into());
                add("배경 밝기", self.background.to_string());
                add("회전 단계", format!("{}°", self.rotation_step));
                add("내비게이터 프레임", on(self.navigator_frame).into());
                add("내비게이터 조작부", on(self.navigator_controls).into());
            }
            _ => {
                add(
                    "복제 이름",
                    match self.copy_naming {
                        CopyNaming::Copy => "copy",
                        CopyNaming::Korean => "복사",
                        CopyNaming::Number => "번호",
                        CopyNaming::Keep => "이름 유지",
                    }
                    .into(),
                );
                add("새 폴더 통과", on(self.folder_through).into());
                add("마스크 표시 색", hex(self.mask_color));
                add("표시 불투명도", format!("{}%", self.mask_opacity));
                add("새 마스크 영역 표시", on(self.show_new_masks).into());
            }
        }
        rows
    }
}

struct Preview {
    filename: Option<String>,
    value: Profile,
    rows: [Vec<(String, String, String)>; 4],
    scope: Scope,
}
impl Preview {
    fn new(before: &Profile, after: &Profile) -> Self {
        let rows = std::array::from_fn(|group| {
            before
                .rows(group)
                .into_iter()
                .zip(after.rows(group))
                .filter_map(|((label, old), (_, new))| {
                    (old != new).then_some((label, old, new))
                })
                .collect()
        });
        Self { filename: None, value: after.clone(), rows, scope: [true; 4] }
    }
}

pub(in crate::settings) struct Profiles {
    manager: Manager<Profile>,
    keys: dialog_keys::DialogKeys,
    current: Profile,
    summary: [Vec<(String, String)>; 4],
    preview: Option<Preview>,
    message: Option<Result<&'static str>>,
    reset_scroll: bool,
}

pub(in crate::settings) struct Restore(Profile, Scope);

impl SettingsDialog {
    pub(crate) fn open_preference_profiles(
        &mut self,
        profile: &std::path::Path,
    ) {
        if self.command == Command::EditPreferences
            && self.validate_accent_input()
        {
            let current = Profile::capture(self);
            let summary = std::array::from_fn(|i| {
                current
                    .rows(i)
                    .into_iter()
                    .filter(|(_, value)| value != "공통")
                    .collect()
            });
            self.profiles = Some(Box::new(Profiles {
                current,
                summary,
                keys: Default::default(),
                manager: Manager::open(
                    profile.with_file_name("preference-presets.json"),
                ),
                preview: None,
                message: None,
                reset_scroll: true,
            }));
        }
    }

    pub(in crate::settings) fn profiles_button(
        &mut self,
        ui: &mut egui::Ui,
        path: &std::path::Path,
    ) {
        let label =
            "환경 설정 프리셋과 .pprefs 파일 · Preference presets and files";
        let button = if ui.available_width()
            > ui.text_style_height(&egui::TextStyle::Button) * 5.
        {
            ui.button("프리셋…").on_hover_text(label)
        } else {
            widgets::icon(ui, widgets::Icon::SaveAs, false, label)
        };
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new("preference_profiles"), button.rect)
        });
        if button.clicked() {
            ui.ctx().memory_mut(|m| m.stop_text_input());
            self.open_preference_profiles(path);
        }
    }
}

impl Profiles {
    fn heading(ui: &mut egui::Ui, group: usize) {
        use widgets::Icon;
        let icon =
            [Icon::Palette, Icon::Tools, Icon::Display, Icon::Layers][group];
        ui.separator();
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::Vec2::splat(20.),
                egui::Sense::hover(),
            );
            widgets::paint_flat_icon(ui, rect, icon, true, 18.);
            ui.strong(GROUPS[group]);
        });
    }

    fn row(ui: &mut egui::Ui, label: &str, before: Option<&str>, value: &str) {
        let values = |ui: &mut egui::Ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(old) = before {
                    ui.weak(old);
                    ui.label("→");
                }
                if let Some(rgb) = crate::color_settings::parse_hex(value)
                    .filter(|_| value.starts_with('#'))
                {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::Vec2::splat(13.),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        rect,
                        3.,
                        egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                    );
                }
                ui.strong(value);
            });
        };
        let width = ui.available_width();
        if width > ui.text_style_height(&egui::TextStyle::Button) * 20. {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(width * 0.41);
                    ui.label(label);
                });
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    values(ui);
                });
            });
        } else {
            ui.label(label);
            values(ui);
        }
    }

    fn review(&self, ui: &mut egui::Ui) {
        ui.set_width(ui.available_width());
        ui.add_space(2.);
        if let Some(message) = &self.message {
            match message {
                Ok(text) => {
                    ui.label(*text);
                }
                Err(e) => {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        e.to_string(),
                    );
                }
            }
            ui.separator();
        }
        if let Some(preview) = &self.preview {
            if preview.rows.iter().all(Vec::is_empty) {
                return;
            }
            if !preview
                .rows
                .iter()
                .zip(preview.scope)
                .any(|(rows, yes)| yes && !rows.is_empty())
            {
                ui.label("초안에 반영할 분류를 선택하세요.");
                return;
            }
            ui.weak("선택한 분류만 초안에 반영합니다. 환경 설정에서 확인을 눌러야 저장됩니다.");
            for (i, rows) in preview.rows.iter().enumerate() {
                if rows.is_empty() || !preview.scope[i] {
                    continue;
                }
                Self::heading(ui, i);
                for (name, before, after) in rows {
                    Self::row(ui, name, Some(before), after);
                }
            }
        } else {
            ui.label("‘초안 저장’은 아래 네 분류를 이 기기에 저장합니다.");
            ui.weak("개인정보, 파일 경로, 복구 설정, 장치 필압, 단축키와 팔레트 배치는 유지됩니다.");
            for (group, summary) in self.summary.iter().enumerate() {
                Self::heading(ui, group);
                for (key, value) in summary {
                    Self::row(ui, key, None, value);
                }
            }
        }
    }

    fn select(&mut self, ui: &mut egui::Ui) {
        let change = self.manager.show(ui, || {
            self.current.validate()?;
            Ok(self.current.clone())
        });
        self.message = match change {
            Change::None => return,
            Change::Preview(value) => {
                self.preview = None;
                match value.validate() {
                    Ok(()) => {
                        self.preview = Some(Preview::new(&self.current, value));
                        None
                    }
                    Err(e) => Some(Err(e)),
                }
            }
            Change::Saved => {
                self.preview = None;
                Some(Ok("현재 초안을 새 프리셋으로 저장했습니다."))
            }
            Change::Deleted => {
                self.preview = None;
                Some(Ok("프리셋을 삭제했습니다. 현재 초안은 유지됩니다."))
            }
            Change::Clear => {
                self.preview = None;
                None
            }
            Change::Failed(e) => Some(Err(e)),
        };
        self.reset_scroll = true;
    }

    fn groups(&mut self, ui: &mut egui::Ui) -> usize {
        let Some(preview) = &mut self.preview else {
            ui.strong("현재 초안");
            return 0;
        };
        let mut count = 0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 10.;
            if preview.rows.iter().any(|rows| !rows.is_empty()) {
                let all = preview
                    .rows
                    .iter()
                    .zip(preview.scope)
                    .all(|(rows, yes)| rows.is_empty() || yes);
                let toggle = widgets::icon(
                    ui,
                    widgets::Icon::Check,
                    all,
                    if all {
                        "전체 해제 · Clear selection"
                    } else {
                        "전체 선택 · Select all"
                    },
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("pprefs_all"), toggle.rect)
                });
                if toggle.clicked() {
                    preview.scope.fill(!all);
                    self.reset_scroll = true;
                }
            }
            for (i, label) in GROUPS.iter().enumerate() {
                let n = preview.rows[i].len();
                if n == 0 {
                    continue;
                }
                let check = ui
                    .checkbox(&mut preview.scope[i], format!("{label} {n}"))
                    .on_hover_text(
                        ["Interface", "Tools", "Canvas", "Layers"][i],
                    );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("preset_scope", i)),
                        check.rect,
                    )
                });
                if check.changed() {
                    self.reset_scroll = true;
                }
                if preview.scope[i] {
                    count += n;
                }
            }
            if preview.rows.iter().all(Vec::is_empty) {
                ui.strong("현재 초안과 같습니다.");
            }
        });
        count
    }

    pub(in crate::settings) fn show(
        &mut self,
        ctx: &egui::Context,
        dialog: &mut SettingsDialog,
    ) -> bool {
        let popup = egui::Popup::is_any_open(ctx);
        let confirming = self.manager.confirming();
        let screen = ctx.content_rect();
        let width = (screen.width() - 40.).clamp(240., 624.);
        let height = (screen.height() - 84.).clamp(290., 530.);
        let mut open = true;
        let mut close = false;
        let editing = ctx.text_edit_focused();
        let apply_key = !confirming
            && self.preview.is_some()
            && self.keys.apply_shortcut(ctx)
            && !editing;
        let mut apply = false;
        let mut undo = false;
        egui::Window::new("환경 설정 프리셋")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_pos(screen.center() - egui::vec2(width, height + 40.) * 0.5)
            .constrain_to(screen.shrink(6.))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 4.;
                let top = ui.cursor().top();
                if !confirming {self.files(ui);}
                if !self.file_header(ui){self.select(ui);}
                ui.separator();
                let count = self.groups(ui);
                let line = ui.text_style_height(&egui::TextStyle::Button).max(24.);
                let remaining = (height - (ui.cursor().top() - top) - line - 28.).max(56.);
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt("preference_profile_rows")
                    .auto_shrink([false, false])
                    .max_height(remaining);
                if std::mem::take(&mut self.reset_scroll) {
                    scroll = scroll.vertical_scroll_offset(0.);
                }
                scroll.show(ui, |ui| self.review(ui));
                ui.separator();
                let active = !self.manager.confirming();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    let w = ((width - 12.) / 3.).min(154.);
                    close = widgets::action_button(ui, "돌아가기", w).clicked();
                    let tip = format!("선택한 설정 {count}개 변경 · Apply to draft · {}",dialog_keys::APPLY);
                    apply = ui.add_enabled_ui(count > 0 && active, |ui| {
                        widgets::primary_button(ui, "초안 반영", w)
                            .on_hover_text(tip).clicked()
                    }).inner;
                    apply |= apply_key && count>0 && active && !crate::file_dialog::input_blocked(ctx);
                    let restore = dialog.restore_profile.is_some() && active;
                    undo = ui.add_enabled_ui(restore, |ui| {
                        widgets::action_button(ui, "복원", w)
                            .on_hover_text("최근 반영 직전으로 복원 · Restore previous settings")
                            .clicked()
                    }).inner;
                });
            });
        if !open
            || close
            || (!popup
                && !confirming
                && ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                }))
        {
            return true;
        }
        if undo
            && let Some(Restore(before, scope)) = dialog.restore_profile.take()
        {
            before.apply(dialog, scope);
            return true;
        }
        if apply && let Some(preview) = &self.preview {
            let scope = std::array::from_fn(|i| {
                preview.scope[i] && !preview.rows[i].is_empty()
            });
            dialog.restore_profile = Some(Restore(self.current.clone(), scope));
            preview.value.apply(dialog, scope);
            return true;
        }
        false
    }
}
