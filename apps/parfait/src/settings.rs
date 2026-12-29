use crate::file_dialog::GuardedDialog;
use crate::{app::Parfait, display::DisplaySettings, shortcuts::Command};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
mod about;
mod command_bar;
mod command_picker;
mod command_row;
use command_picker::command_list;
pub(crate) use command_row::{CommandRow, command_icon};
mod controllers;
mod density;
use crate::widgets::dialog_keys;
pub(crate) use density::{BrushSamples, Density};
pub(crate) mod gesture_search;
mod gestures;
pub(crate) use gestures::Gesture;
mod preferences_ui;
mod quick_access;
mod quick_menu;
pub(crate) mod search;
mod start;
#[cfg(test)]
mod tests;

/// Interaction preferences are independent of the active workspace.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(default)]
pub(crate) struct DockLocks {
    pub width: bool,
    pub height: bool,
    pub placement: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Options {
    pub layer_density: Density,
    pub subtool_density: Density,
    pub brush_samples: BrushSamples,
    pub dock_locks: DockLocks,
    pub show_command_bar: bool,
    pub toolbar: Vec<Command>,
    /// A separator follows its command, including after reordering.
    pub toolbar_dividers: Vec<Command>,
    /// Ordered, disjoint runs of neighboring commands shown as one popup.
    pub toolbar_groups: Vec<Vec<Command>>,
    pub quick: Vec<Command>,
    pub cycle: Vec<Command>,
    pub spring_tools: bool,
    pub spring_delay_ms: u32,
    pub space_pan: bool,
    pub space_rotate: bool,
    pub space_zoom: bool,
    pub alt_picker: bool,
    pub layer_picker: bool,
    pub middle_pan: bool,
    pub modifier_overrides: gestures::Overrides,
    pub clipboard_read: bool,
    pub remember_recent_files: bool,
    pub show_planned_menu_items: bool,
    pub folder_through: bool,
    pub copy_naming: parfait_core::CopyNaming,
    pub mask_color: [u8; 3],
    pub mask_opacity: u8,
    pub show_new_masks: bool,
    pub clipboard_write: bool,
    pub autosave_delay_ms: u32,
    pub font_path: Option<PathBuf>,
    pub font_size: f32,
    pub skin: crate::theme::Skin,
    pub brightness: crate::theme::Brightness,
    pub accent: crate::theme::Accent,
    pub controllers: ControllerOptions,
    pub new_canvas: crate::new_drawing::Defaults,
}
impl Options {
    fn appearance(&self) -> crate::theme::Appearance {
        crate::theme::Appearance {
            skin: self.skin,
            accent: self.accent,
            brightness: self.brightness,
        }
    }

    pub const SPRING_DELAY: u32 = 300;
    pub const SPRING_RANGE: std::ops::RangeInclusive<u32> = 100..=2000;
    const DIVIDERS: &[Command] = &[Command::SaveProject, Command::Redo];
    const TOOLBAR: &[Command] = &[
        Command::NewDrawing,
        Command::OpenProject,
        Command::SaveProject,
        Command::Undo,
        Command::Redo,
        Command::FitCanvas,
    ];
    const QUICK: &[Command] = &[
        Command::ToolInk,
        Command::ToolEraser,
        Command::ToolPicker,
        Command::Undo,
        Command::Redo,
        Command::FitCanvas,
    ];
    const CYCLE: &[Command] = &[
        Command::ToolInk,
        Command::ToolSketch,
        Command::ToolPaint,
        Command::ToolEraser,
        Command::ToolBlend,
    ];
}
impl Default for Options {
    fn default() -> Self {
        Self {
            dock_locks: DockLocks::default(),
            show_command_bar: true,
            toolbar: Self::TOOLBAR.to_vec(),
            toolbar_groups: Vec::new(),
            toolbar_dividers: Self::DIVIDERS.to_vec(),
            quick: Self::QUICK.to_vec(),
            cycle: Self::CYCLE.to_vec(),
            spring_tools: true,
            spring_delay_ms: Self::SPRING_DELAY,
            space_pan: true,
            space_rotate: true,
            space_zoom: true,
            alt_picker: true,
            layer_picker: true,
            middle_pan: true,
            modifier_overrides: Default::default(),
            clipboard_read: true,
            remember_recent_files: true,
            show_planned_menu_items: false,
            folder_through: false,
            copy_naming: Default::default(),
            mask_color: crate::mask_area::TINT,
            mask_opacity: 50,
            show_new_masks: false,
            clipboard_write: true,
            autosave_delay_ms: 400,
            font_path: None,
            font_size: 12.,
            skin: Default::default(),
            brightness: Default::default(),
            accent: Default::default(),
            layer_density: Default::default(),
            subtool_density: Default::default(),
            brush_samples: Default::default(),
            controllers: Default::default(),
            new_canvas: Default::default(),
        }
    }
}
impl Options {
    #[cfg(test)]
    pub fn validate(&self) -> bool {
        self.validate_with_presets(64)
    }

    pub(crate) fn validate_with_presets(&self, count: usize) -> bool {
        let valid = |items: &[Command], presets: usize| {
            items.len() <= 16
                && items.iter().enumerate().all(|(i, c)| {
                    !items[..i].contains(c)
                        && match c {
                            Command::BrushPreset(index) => {
                                usize::from(*index) < presets
                            }
                            _ => Command::ALL.contains(c),
                        }
                })
        };
        valid(&self.toolbar, count)
            && valid(&self.toolbar_dividers, count)
            && self.toolbar_groups.len() <= self.toolbar.len() / 2
            && self.toolbar_groups.iter().enumerate().all(|(i, group)| {
                group.len() >= 2
                    && group.len() <= self.toolbar.len()
                    && self.toolbar.windows(group.len()).any(|w| w == group)
                    && self.toolbar_groups[..i]
                        .iter()
                        .flatten()
                        .all(|c| !group.contains(c))
            })
            && valid(&self.quick, count)
            && valid(&self.cycle, 0)
            && !self.cycle.is_empty()
            && self.cycle.iter().all(|c| c.is_tool())
            && self.font_size.is_finite()
            && (8. ..=24.).contains(&self.font_size)
            && (100..=2000).contains(&self.autosave_delay_ms)
            && self
                .font_path
                .as_ref()
                .is_none_or(|p| p.as_os_str().len() <= 4096)
            && Self::SPRING_RANGE.contains(&self.spring_delay_ms)
            && self.modifier_overrides.valid()
            && self.mask_opacity <= 100
            && self.controllers.validate()
            && self.new_canvas.validate()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ControllerOptions {
    pub enabled: bool,
    pub registered: Vec<String>,
    pub bindings: Vec<ControllerBinding>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct ControllerBinding {
    pub device: String,
    pub button: String,
    pub command: Command,
}

pub(crate) struct SettingsDialog {
    command: Command,
    candidate: Options,
    display: DisplaySettings,
    filter: String,
    registered: command_picker::Registered,
    available: command_picker::Available,
    error: Option<String>,
    page: preferences_ui::Page,
    page_search: preferences_ui::PageSearch,
    accent_hex: Option<String>,
    skin_exchange: preferences_ui::SkinExchange,
    profiles: Option<Box<preferences_ui::profiles::Profiles>>,
    restore_profile: Option<preferences_ui::profiles::Restore>,
    keys: dialog_keys::DialogKeys,
    pub(crate) modifier_scope: Option<crate::tools::ToolCategory>,
    pub(crate) reveal_gesture: Option<Gesture>,
    mask_preview: bool,
    workspace: crate::workspace::Workspace,
    calibration: parfait_core::PressureCalibration,
    pressure_point: Option<usize>,
    zoom_editor: crate::zoom_levels::Editor,
}
#[derive(Default)]
pub(crate) struct SettingsState {
    bar: command_bar::BarState,
    pub(crate) color_dialog: Option<crate::color_settings::Dialog>,
    pub(crate) color_keys: dialog_keys::DialogKeys,
    pub(crate) color_sliders: Option<crate::color_settings::Sliders>,
    pub(crate) live_inks: Option<crate::color_settings::Sliders>,
    pub(crate) swatches: Option<crate::tools::SwatchDialog>,
    pub(crate) layer_search: Option<crate::layers::LayerSearch>,
    pub(crate) mixing: Option<crate::tools::Mixing>,
    pub(crate) mixed_sheet: Option<crate::tools::MixedSheet>,
    pub(crate) color_grid: Option<crate::tools::ColorGrid>,
    pub(crate) display_zoom_editor: crate::zoom_levels::Editor,
    pub dialog: Option<SettingsDialog>,
    pub quick_open: bool,
    quick_focus: Option<usize>,
    quick_offset: f32,
    pub about_open: bool,
    about_copied: bool,
    about_path: bool,
    pub(crate) start_open: bool,
    pub(crate) offer_start: bool,
    gilrs: Option<gilrs::Gilrs>,
    controller_failed: bool,
    controller_error: Option<String>,
    controller_was_active: bool,
    controller_armed_at: Option<std::time::SystemTime>,
}
impl Parfait {
    pub(crate) fn apply_font_options(
        &mut self,
        ctx: &egui::Context,
    ) -> anyhow::Result<()> {
        self.options.appearance().install(ctx);
        apply_font(ctx, &self.options)
    }
    pub(crate) fn edit_brush_registration(
        &mut self,
        command: Command,
        quick: bool,
        ctx: &egui::Context,
    ) {
        let editor = if quick {
            Command::EditQuickSettings
        } else {
            Command::EditCommandBarSettings
        };
        if self.dialog_open() || self.command_disabled_reason(editor).is_some()
        {
            return;
        }
        self.execute_settings(editor, ctx);
        let Some(dialog) = self.settings.dialog.as_mut() else { return };
        dialog.preselect_brush(command, &self.keymap);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    pub(crate) fn execute_settings(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        // Open the same drafts as the nested buttons. Choosing a route
        // must never apply a stored profile or change existing bindings.
        if command == Command::PreferencePresets {
            self.execute_settings(Command::EditPreferences, ctx);
            if let Some(dialog) = self.settings.dialog.as_mut() {
                dialog.open_preference_profiles(&self.recovery_path);
            }
            return;
        }
        if matches!(command, Command::ShortcutPresets | Command::ToolKeyPresets)
        {
            self.open_shortcut_settings();
            if let Some(editor) = &mut self.shortcut_editor {
                if command == Command::ShortcutPresets {
                    editor.show_exchange();
                } else {
                    editor.show_tool_presets();
                }
            }
            return;
        }
        if command == Command::ShowQuickMenu {
            self.settings.quick_open = true;
            self.settings.quick_focus = None;
            self.settings.quick_offset = 0.;
            return;
        }
        if command == Command::CycleTools {
            let current = self.active_tool_command();
            let next = self
                .options
                .cycle
                .iter()
                .position(|c| Some(*c) == current)
                .map_or(0, |i| (i + 1) % self.options.cycle.len());
            self.execute_command(self.options.cycle[next], ctx);
            return;
        }
        if command == Command::EditWirelessSearch {
            if let Err(error) = controllers::open_bluetooth_settings() {
                self.error = Some(error.to_string());
            }
            return;
        }
        if matches!(
            command,
            Command::EditControllerSettings
                | Command::EditControllerAdd
                | Command::EditExternalDevice
        ) {
            self.ensure_controllers();
        }
        self.settings.dialog = Some(SettingsDialog {
            command,
            candidate: self.options.clone(),
            display: self.display,
            filter: String::new(),
            registered: Default::default(),
            available: Default::default(),
            error: None,
            page: preferences_ui::Page::Interface,
            page_search: Default::default(),
            accent_hex: None,
            skin_exchange: Default::default(),
            profiles: None,
            restore_profile: None,
            keys: Default::default(),
            modifier_scope: None,
            reveal_gesture: None,
            mask_preview: !self.documents.is_empty()
                && self.active_mask_overlay().is_some(),
            workspace: self.workspace.clone(),
            calibration: self.calibration.clone(),
            pressure_point: None,
            zoom_editor: Default::default(),
        });
    }
    pub(crate) fn preview_options(&self) -> &Options {
        self.settings
            .dialog
            .as_ref()
            .filter(|d| d.command == Command::EditPreferences)
            .map_or(&self.options, |d| &d.candidate)
    }

    pub(crate) fn settings_ui(&mut self, ctx: &egui::Context) {
        let previous = self.preview_options().appearance();
        self.settings_contents(ctx);
        let appearance = self.preview_options().appearance();
        if appearance != previous {
            appearance.install(ctx);
        }
    }

    fn settings_contents(&mut self, ctx: &egui::Context) {
        if self.settings.start_open {
            self.start_guide_ui(ctx);
            return;
        }
        if self.settings.about_open {
            self.about_ui(ctx);
            return;
        }
        if self.settings.quick_open {
            self.quick_menu_ui(ctx);
            return;
        }
        let Some(mut dialog) = self.settings.dialog.take() else {
            return;
        };
        if let Some(mut profiles) = dialog.profiles.take() {
            if !profiles.show(ctx, &mut dialog) {
                dialog.profiles = Some(profiles);
            } else {
                ctx.memory_mut(|m| m.stop_text_input());
                ctx.request_repaint();
            }
            self.settings.dialog = Some(dialog);
            return;
        }
        let popup_open = egui::Popup::is_any_open(ctx);
        let apply_shortcut = dialog.keys.apply_shortcut(ctx);
        let mut accept = false;
        let mut cancel = false;
        let mut open = true;
        let preferred_width: f32 = if dialog.command == Command::EditPreferences
        {
            800.
        } else {
            480.
        };
        let width =
            preferred_width.min((ctx.content_rect().width() - 40.).max(200.));
        crate::editor_window::window(ctx,dialog.command,width).open(&mut open).show(ctx,|ui|{
            ui.set_width(width);
            // Keep the command picker footer stationary during window sizing.
            let picker = matches!(dialog.command, Command::EditCommandBarSettings | Command::EditQuickSettings | Command::EditToolCycleSettings);
            let height = if picker {
                (ctx.content_rect().height() - 200.).clamp(120., 620.)
            } else if dialog.command == Command::EditPreferences {
                (ctx.content_rect().bottom()-ui.cursor().top()-60.).clamp(120.,720.)
            } else {
                (ctx.content_rect().bottom()-ui.cursor().top()-60.).clamp(120.,620.)
            };
            if dialog.command == Command::EditPreferences {
                self.preferences_contents(ui, &mut dialog, height);
            } else {
            let mut scroll = egui::ScrollArea::both().max_height(height).max_width(width);
            if picker {
                scroll = scroll.min_scrolled_height(height).auto_shrink([false, false]);
            }
            scroll.show(ui,|ui|{
                use Command::*;
                match dialog.command {
                    EditModifierSettings=>dialog.candidate.gesture_controls(ui, &mut dialog.reveal_gesture, &Gesture::ALL, &mut dialog.modifier_scope, self.tools.category),
                    EditCommandBarSettings|EditQuickSettings|EditToolCycleSettings=>{
                        command_list(ui, &mut dialog, &self.keymap, height);
                    }
                    EditFontSettings=>{
                        ui.label("기본 UI 글꼴은 Pretendard입니다. 다른 TTF/OTF 파일을 선택하면 기본 글꼴 앞에 추가합니다.");
                        ui.label(dialog.candidate.font_path.as_ref().map_or("기본 글꼴".into(),|p|p.display().to_string()));
                        if ui.button("글꼴 파일 추가 / 선택…").clicked()&&let Some(path)=rfd::FileDialog::new().add_filter("OpenType", &["ttf","otf"]).guarded(ctx).pick_file(){dialog.candidate.font_path=Some(path);}
                        if ui.button("기본 글꼴로 복원").clicked(){dialog.candidate.font_path=None;}
                        crate::widgets::numeric_slider(ui,&mut dialog.candidate.font_size,8. ..=24.,"UI 글꼴 크기",1,"");
                    }
                    EditPrivacySettings=>{
                        ui.label("클립보드 이미지·SVG 읽기와 쓰기를 허용할지 정합니다. 계정이나 원격 전송 서비스는 사용하지 않습니다.");
                        ui.checkbox(&mut dialog.candidate.remember_recent_files,"최근 사용 파일 기록 (끄면 기존 목록도 비웁니다)");
                        ui.checkbox(&mut dialog.candidate.clipboard_read,"운영체제 클립보드에서 읽기 허용");ui.checkbox(&mut dialog.candidate.clipboard_write,"운영체제 클립보드에 쓰기 허용");
                    }
                    EditSystemServices=>{
                        ui.label("로컬 복구 저장 지연을 조절합니다. 종료 시 강제 저장과 오류 후 재시도는 유지됩니다.");
                        crate::widgets::numeric_slider(ui,&mut dialog.candidate.autosave_delay_ms,100..=2000,"복구 제출 지연",0," ms");
                        ui.label(format!("복구 위치: {}",self.recovery_path.parent().unwrap().display()));ui.label("저장 오류 재시도: 3초");
                    }
                    EditControllerSettings|EditControllerAdd|EditExternalDevice=>self.controller_controls(ui,&mut dialog.candidate.controllers,ctx),
                    _=>{}
                }
                if let Some(error)=&dialog.error{ui.colored_label(egui::Color32::LIGHT_RED,error);}
            });
            }
            ui.separator();
            crate::widgets::action_row(ui, |ui| {
                let no = crate::widgets::action_button(ui, "취소", 80.).on_hover_text("변경 취소 · Esc");
                let ok = crate::widgets::primary_button(ui, "확인", 80.).on_hover_text(format!("설정 적용 · {}", dialog_keys::APPLY));
                if dialog.command == Command::EditPreferences {
                    self.preference_changes(ui, &mut dialog);
                    dialog.profiles_button(ui,&self.recovery_path);
                }
                if ui.available_width() > ui.text_style_height(&egui::TextStyle::Button) * 5.8 {
                    ui.weak(dialog_keys::APPLY);
                }
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(egui::Id::new("settings_accept"), ok.rect);
                    d.insert_temp(egui::Id::new("settings_cancel"), no.rect);
                });
                accept |= ok.clicked();
                cancel |= no.clicked();
            });
        });
        if crate::file_dialog::input_blocked(ctx) {
            self.settings.dialog = Some(dialog);
            return;
        }
        cancel |= !open;
        if !popup_open && !egui::Popup::is_any_open(ctx) {
            accept |= apply_shortcut;
            cancel |= ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            });
        }
        if cancel {
            ctx.request_repaint();
            return;
        }
        if accept {
            ctx.request_repaint();
            if !dialog.validate_accent_input() {
                self.settings.dialog = Some(dialog);
                return;
            }
            if !dialog.candidate.validate_with_presets(self.presets.len())
                || !dialog.display.validate()
                || !dialog.calibration.validate()
                || !dialog.workspace.validate()
            {
                dialog.error =
                    Some("설정 범위나 명령 목록을 확인해 주세요.".into());
            } else {
                if self.preferences_read_failed {
                    dialog.error=Some("기존 설정 파일을 읽지 못해 보호 중입니다. 설정을 적용하지 않았습니다.".into());
                    self.settings.dialog = Some(dialog);
                    return;
                }
                let previous_options = self.options.clone();
                let previous_recent = self.recent_files.clone();
                let previous_display = self.display;
                let previous_calibration = self.calibration.clone();
                let previous_workspace = self.workspace.clone();
                let previous_fonts = ctx.fonts(|f| f.definitions().clone());
                let previous_style = ctx.style_of(egui::Theme::Dark);
                let font_changed = self.options.font_path
                    != dialog.candidate.font_path
                    || self.options.font_size != dialog.candidate.font_size;
                let result = if font_changed {
                    apply_font(ctx, &dialog.candidate)
                } else {
                    Ok(())
                };
                if let Err(error) = result {
                    dialog.error = Some(error.to_string());
                } else {
                    self.options = dialog.candidate.clone();
                    if !self.options.remember_recent_files {
                        self.recent_files = Default::default();
                    }
                    self.display = dialog.display;
                    if dialog.command == Command::EditPreferences {
                        // Native viewport geometry can change while preferences
                        // are open. Only opacity is editable in this draft.
                        self.workspace.copy_opacities_from(&dialog.workspace);
                        self.calibration = dialog.calibration.clone();
                    }
                    self.persist_preferences(true);
                    if self
                        .preferences_saved
                        .as_ref()
                        .is_some_and(|saved| saved.matches(self))
                    {
                        return;
                    }
                    self.options = previous_options;
                    self.recent_files = previous_recent;
                    self.display = previous_display;
                    self.calibration = previous_calibration;
                    self.workspace = previous_workspace;
                    if font_changed {
                        ctx.set_fonts(previous_fonts);
                        ctx.set_style_of(egui::Theme::Dark, previous_style);
                    }
                    dialog.error=Some(self.error.take().unwrap_or_else(||"설정을 저장하지 못했습니다. 이전 값은 유지되며 다시 시도할 수 있습니다.".into()));
                }
            }
        }
        self.settings.dialog = Some(dialog);
    }
}
fn apply_font(ctx: &egui::Context, options: &Options) -> anyhow::Result<()> {
    let mut fonts = crate::theme::font_definitions();
    if let Some(path) = &options.font_path {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(16 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        anyhow::ensure!(
            bytes.len() <= 16 * 1024 * 1024,
            "글꼴은 16 MiB 이하여야 합니다."
        );
        ttf_parser::Face::parse(&bytes, 0)
            .map_err(|e| anyhow::anyhow!("글꼴을 읽지 못했습니다: {e:?}"))?;
        fonts.font_data.insert(
            "custom_ui".into(),
            egui::FontData::from_owned(bytes).into(),
        );
        for family in
            [egui::FontFamily::Proportional, egui::FontFamily::Monospace]
        {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, "custom_ui".into());
        }
    }
    ctx.set_fonts(fonts);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        for text in [
            egui::TextStyle::Body,
            egui::TextStyle::Button,
            egui::TextStyle::Monospace,
        ] {
            style
                .text_styles
                .insert(text, egui::FontId::proportional(options.font_size));
        }
    });
    Ok(())
}
