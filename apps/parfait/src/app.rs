use crate::file_dialog::GuardedDialog;
use crate::{
    document_session::SessionKey, documents::DocumentManager,
    window_render_cache::WindowRenderCache,
};
use eframe::egui;
#[cfg(test)]
use parfait_core::Stroke;
use parfait_core::{Brush, Document};
use parfait_storage::{Autosave, SaveEvent, Store, lock_session};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub struct Parfait {
    pub(crate) documents: DocumentManager,
    pub(crate) source_saves: crate::source_saves::SourceSaves,
    pub(crate) exports: crate::file_exports::Exports,
    pub(crate) project_revert: crate::project_revert::ProjectRevert,
    pub(crate) file_opens: crate::file_opens::FileOpens,
    pub(crate) recent_files: crate::recent_files::RecentFiles,
    pub(crate) recent_finder: crate::recent_files::Finder,
    pub(crate) new_drawing: Option<crate::new_drawing::NewDrawing>,
    pub(crate) recovery_runtime:
        Option<crate::recovery_runtime::RecoveryRuntime>,
    pub(crate) options: crate::settings::Options,
    pub(crate) settings: crate::settings::SettingsState,
    pub(crate) screen_picker: Option<crate::screen_picker::ScreenPicker>,
    pub(crate) screen_capture_busy:
        std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub(crate) native_dialog: Option<crate::native_content::NativeDialog>,
    pub(crate) tip_import: crate::brushes::TipImport,
    pub(crate) psd_import: crate::psd_import::PsdImport,
    pub(crate) image_import: crate::image_import::ImageImport,
    pub(crate) image_edit: crate::image_edit::ImageEditState,
    pub(crate) region_tools: crate::region_tools::RegionTools,
    pub(crate) tabs: crate::document_tabs::DocumentTabs,
    pub(crate) render_cache: WindowRenderCache,
    pub(crate) navigator: crate::navigator::State,
    pub calibration: parfait_core::PressureCalibration,
    pub calibration_dialog: Option<crate::calibration::CalibrationDialog>,
    pub workspace: crate::workspace::Workspace,
    pub(crate) layouts: crate::workspace::saved::Layouts,
    pub presets: Vec<crate::brushes::Preset>,
    pub brush_library: crate::brushes::BrushLibrary,
    pub preferences_saved: Option<crate::preferences::Preferences>,
    pub preferences_tick: Instant,
    pub preferences_read_failed: bool,
    pub pressure_seen: bool,
    pub pressure_tab: bool,
    pub brush_details: crate::brush_details::BrushDetails,
    pub capture: Option<crate::diagnostics::Capture>,
    pub navigation_tool: u8,
    pub tools: crate::tools::ToolSettings,
    pub brush: Brush,
    pub display: crate::display::DisplaySettings,
    pub(crate) work_info: Option<crate::work_info::Readout>,
    pub(crate) selection_launcher: crate::selection_launcher::Launcher,
    pub show_display_settings: bool,
    pub keymap: crate::shortcuts::Keymap,
    pub(crate) spring_tool: Option<Box<crate::shortcuts::SpringTool>>,
    pub shortcut_editor: Option<crate::shortcuts::ShortcutEditor>,
    pub(crate) palette_shortcuts: crate::shortcuts::PaletteShortcuts,
    pub autosave: Autosave,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub recovery_path: PathBuf,
    pub show_help: bool,
    pub(crate) guide_search: crate::shortcuts::GuideSearch,
    pub show_licenses: bool,
    pub confirm_new: bool,
    pub tip_name: String,
    pub hide_panels: bool,
    pub pressure: f32,
    close_pending: bool,
    _lock: File,
}
impl Parfait {
    pub fn open(dir: PathBuf) -> anyhow::Result<Self> {
        Self::open_mode(dir, true)
    }
    #[cfg(test)]
    pub fn open_legacy(dir: PathBuf) -> anyhow::Result<Self> {
        Self::open_mode(dir, false)
    }
    #[cfg(test)]
    pub fn open_document_tabs(dir: PathBuf) -> anyhow::Result<Self> {
        Self::open_mode(dir, true)
    }
    fn open_mode(dir: PathBuf, multi: bool) -> anyhow::Result<Self> {
        let fresh = multi
            && ["preferences.sqlite", "session.sqlite", "recovery.parfait"]
                .iter()
                .all(|file| matches!(dir.join(file).try_exists(), Ok(false)));
        let lock = lock_session(&dir.join("session.lock"))?;
        let path = dir.join("recovery.parfait");
        let (doc, unclean, fallback, existed, autosave) = if multi {
            (Document::new(1, 1), false, false, false, Autosave::disabled())
        } else {
            let store = Store::open(&path)?;
            let unclean = store.unclean()?;
            let loaded = store.load()?;
            let fallback = loaded.as_ref().is_some_and(|l| l.fell_back);
            let existed = loaded.is_some();
            let doc = loaded
                .map(|l| l.document)
                .unwrap_or_else(|| Document::new(1024, 768));
            drop(store);
            (doc, unclean, fallback, existed, Autosave::start(path.clone())?)
        };
        let notice = if fallback {
            Some("Recovered an earlier valid save. The newest snapshot was damaged.".into())
        } else if existed && unclean {
            Some("Recovered your drawing after an unexpected exit.".into())
        } else if existed {
            Some("Welcome back. Your previous drawing is restored.".into())
        } else {
            None
        };
        if !multi {
            autosave.submit(doc.clone());
        }
        let submitted = doc.revision;
        let mut documents = DocumentManager::new(doc)?;
        documents.active_session.recovery.submitted = submitted;
        documents.active_session.untouched_new = !existed;
        let mut app = Self {
            documents,
            source_saves: Default::default(),
            exports: Default::default(),
            project_revert: Default::default(),
            file_opens: Default::default(),
            recent_files: Default::default(),
            recent_finder: Default::default(),
            new_drawing: None,
            recovery_runtime: None,
            options: Default::default(),
            settings: Default::default(),
            screen_picker: None,
            screen_capture_busy: Default::default(),
            native_dialog: None,
            image_edit: Default::default(),
            region_tools: Default::default(),
            image_import: Default::default(),
            tip_import: Default::default(),
            psd_import: Default::default(),
            tabs: Default::default(),
            render_cache: WindowRenderCache::default(),
            navigator: Default::default(),
            calibration: Default::default(),
            calibration_dialog: None,
            workspace: Default::default(),
            layouts: Default::default(),
            presets: crate::brushes::defaults(),
            brush_library: Default::default(),
            preferences_saved: None,
            preferences_tick: Instant::now(),
            preferences_read_failed: false,
            pressure_seen: false,
            pressure_tab: false,
            brush_details: Default::default(),
            capture: None,
            navigation_tool: 0,
            tools: Default::default(),
            brush: Brush::default(),
            display: Default::default(),
            selection_launcher: Default::default(),
            work_info: None,
            show_display_settings: false,
            keymap: Default::default(),
            spring_tool: None,
            shortcut_editor: None,
            palette_shortcuts: Default::default(),
            autosave,
            error: None,
            notice,
            recovery_path: path,
            show_help: false,
            guide_search: Default::default(),
            show_licenses: false,
            confirm_new: false,
            tip_name: "Round pen".into(),
            hide_panels: false,
            pressure: 1.,
            close_pending: false,
            _lock: lock,
        };
        app.restore_preferences();
        app.settings.offer_start = fresh && !app.preferences_read_failed;
        if multi {
            app.tabs.loader =
                Some(crate::project_loader::ProjectLoader::new()?);
            app.start_document_recovery()?;
            app.tabs.enabled = true;
        }
        Ok(app)
    }
    pub fn dialog_open(&self) -> bool {
        let document_dialog = self
            .documents
            .active_key()
            .and_then(|key| self.documents.get_by_key(key))
            .is_some_and(|session| {
                session.layer_ui.rename.is_some()
                    || session.layer_ui.details.is_some()
            });
        self.selection_launcher.settings_open
            || self.project_revert.dialog_open()
            || self.psd_import.dialog_open()
            || self.image_import.dialog_open()
            || self.tab_close_dialog_open()
            || self.settings.dialog.is_some()
            || self.layouts.dialog.is_some()
            || self.settings.color_dialog.is_some()
            || self.settings.color_sliders.is_some()
            || self.settings.swatches.is_some()
            || self.settings.color_grid.is_some()
            || self.settings.mixing.is_some()
            || self.settings.layer_search.is_some()
            || self.exports.dialog.is_some()
            || self.new_drawing.is_some()
            || self.settings.quick_open
            || self.settings.about_open
            || self.settings.start_open
            || self.screen_picker.is_some()
            || self.native_dialog.is_some()
            || self.image_edit.dialog.is_some()
            || document_dialog
            || !self.source_saves.prompts.is_empty()
            || self.calibration_dialog.is_some()
            || self.brush_details.dialog_open()
            || self.brush_name_open()
            || self.tip_import.is_open()
            || self.brush_export_open()
            || self.shortcut_editor.is_some()
            || self.show_display_settings
            || self.show_help
            || self.show_licenses
            || self.confirm_new
            || self.error.is_some()
    }
    #[cfg(test)]
    pub fn edit(&mut self, action: impl FnOnce(&mut Document)) {
        self.edit_named("Edit", action);
    }
    pub(crate) fn edit_named(
        &mut self,
        label: &str,
        action: impl FnOnce(&mut Document),
    ) -> bool {
        let Some(target) = self.documents.active_key() else {
            return false;
        };
        self.edit_named_for(target, label, action)
    }
    pub(crate) fn edit_named_for(
        &mut self,
        target: SessionKey,
        label: &str,
        action: impl FnOnce(&mut Document),
    ) -> bool {
        self.finish_stroke_for(target);
        self.finish_layer_edit_for(target);
        if !self.begin_history_for(target, label) {
            return false;
        }
        let logical = self.documents.logical_bytes();
        let limit = self.documents.logical_limit;
        let session = self.documents.get_by_key_mut(target).unwrap();
        let before_bytes = session.document.logical_pixel_bytes();
        let revision = session.document.revision;
        action(&mut session.document);
        session.document.prune_layer_colors();
        if self.tabs.enabled
            && logical - before_bytes + session.document.logical_pixel_bytes()
                > limit
        {
            session.cancel_pending();
            self.notice = Some(
                "Edit exceeds the open-document logical pixel budget.".into(),
            );
            return false;
        }
        let changed = session.commit_edit();
        if changed && session.document.revision == revision {
            session.document.touch();
        }
        let initial_recovery = changed && !session.recovery.registered;
        if initial_recovery && self.recovery_runtime.is_some() {
            self.force_save_for(target);
        }
        changed
    }
    #[cfg(test)]
    pub(crate) fn begin_history(&mut self, label: &str) -> bool {
        let Some(target) = self.documents.active_key() else {
            return false;
        };
        self.begin_history_for(target, label)
    }
    pub(crate) fn begin_history_for(
        &mut self,
        target: SessionKey,
        label: &str,
    ) -> bool {
        self.cancel_region_tools_for(target);
        if !self.preflight_edit(target, label) {
            return false;
        }
        let session = self.documents.get_by_key_mut(target).unwrap();
        match session.history.try_begin(&session.document, label) {
            Ok(()) => true,
            Err(error) => {
                session.edit_reservation = 0;
                self.error = Some(format!("Could not start edit: {error}"));
                false
            }
        }
    }
    pub fn undo(&mut self) {
        if self.cancel_polyline_selection() {
            return;
        }
        if self.undo_pending_region() {
            return;
        }
        let Some(target) = self.documents.active_key() else {
            return;
        };
        let session = self.documents.get_by_key_mut(target).unwrap();
        if session.editing.stroke.is_some() {
            return;
        }
        self.finish_layer_edit_for(target);
        self.navigate_history(target, |history, document| {
            history.undo(document)
        });
    }
    pub fn redo(&mut self) {
        if self.cancel_polyline_selection() {
            return;
        }
        let Some(target) = self.documents.active_key() else {
            return;
        };
        let session = self.documents.get_by_key_mut(target).unwrap();
        if session.editing.stroke.is_some() {
            return;
        }
        self.finish_layer_edit_for(target);
        self.navigate_history(target, |history, document| {
            history.redo(document)
        });
    }
    pub fn force_save(&mut self) {
        let Some(target) = self.documents.active_key() else {
            return;
        };
        self.force_save_for(target);
    }
    pub(crate) fn force_save_for(&mut self, target: SessionKey) {
        if self.recovery_runtime.is_some() {
            self.submit_document_recovery(target);
            return;
        }
        if self.tabs.enabled {
            return;
        }
        let Some(session) = self.documents.get_by_key_mut(target) else {
            return;
        };
        self.autosave.submit(session.document.clone());
        session.recovery.submitted = session.document.revision;
        session.recovery.last_submit = Instant::now();
    }
    fn maintenance_interval(&self) -> Duration {
        if self.tabs.enabled {
            let busy = !self.tabs.pending.is_empty()
                || self
                    .recovery_runtime
                    .as_ref()
                    .is_some_and(|runtime| runtime.worker.pending())
                || self.documents.sessions().any(|s| {
                    !s.pristine()
                        && (s.recovery.failed
                            || s.document.revision != s.recovery.submitted)
                });
            return Duration::from_millis(if busy { 100 } else { 1000 });
        }
        let session = &*self.documents.active_session;
        if session.editing.stroke.is_some()
            || self.close_pending
            || session.recovery.saved < session.recovery.submitted
            || session.recovery.saved < session.document.revision
        {
            Duration::from_millis(100)
        } else {
            Duration::from_secs(1)
        }
    }
    pub fn request_close(&mut self, ctx: &egui::Context) {
        if self.exports.pending.is_some() {
            self.notice=Some("복제 저장·내보내기 작업이 진행 중입니다. 완료를 기다리거나 취소한 뒤 종료해 주세요.".into());
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            return;
        }
        self.file_opens.cancel_waiting();
        if self.recovery_runtime.is_some() {
            match self.flush_document_recovery(true) {
                Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                Err(error) => {
                    self.notice = Some(format!("Exit cancelled: {error:#}"));
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            }
            return;
        }
        if self.tabs.enabled {
            if !self.documents.is_empty() {
                self.finish_stroke();
                self.finish_layer_edit();
            }
            if !self.tabs.pending.is_empty()
                || self
                    .documents
                    .sessions()
                    .any(|s| s.modified() && !s.pristine())
            {
                self.notice = Some("Save all drawings and finish/cancel pending opens before exiting.".into());
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        if self.documents.active_session.recovery.saved
            < self.documents.active_session.document.revision
            || self.documents.active_session.recovery.failed
        {
            self.finish_stroke();
            self.finish_layer_edit();
            self.close_pending = true;
            self.force_save();
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    pub fn save_project(&mut self, save_as: bool, ctx: &egui::Context) {
        let Some(target) = self.documents.active_key() else {
            return;
        };
        self.save_project_for(target, save_as, ctx);
    }
    pub(crate) fn save_project_for(
        &mut self,
        target: SessionKey,
        save_as: bool,
        ctx: &egui::Context,
    ) {
        self.finish_layer_edit_for(target);
        let session = self.documents.get_by_key(target).unwrap();
        let path = if !save_as { session.project.clone() } else { None }
            .or_else(|| {
                rfd::FileDialog::new()
                    .add_filter("Parfait project", &["parfait"])
                    .set_file_name(format!("{}.parfait", session.document.name))
                    .guarded(ctx)
                    .save_file()
            });
        if let Some(path) = path {
            match self.save_project_to_for(target, path) {
                Ok(()) => {
                    self.notice = if self.recovery_runtime.is_some() {
                        None
                    } else {
                        Some("Project saved.".into())
                    };
                }
                Err(error) => {
                    self.error = Some(format!("Save failed: {error:#}"))
                }
            }
        }
    }
    fn write_project(&self, path: &Path) -> anyhow::Result<()> {
        Self::write_project_document(
            &self.documents.active_session.document,
            path,
        )
    }
    pub fn open_project(&mut self, ctx: &egui::Context) {
        if self.dialog_open() {
            return;
        }
        if !self.tabs.enabled {
            self.finish_layer_edit();
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Parfait project", &["parfait"])
                .guarded(ctx)
                .pick_file()
                && let Err(error) = self.open_project_from(path)
            {
                self.error = Some(format!("파일 열기 실패: {error:#}"));
            }
            return;
        }
        let mut extensions = vec!["parfait", "psd"];
        extensions.extend_from_slice(crate::image_import::EXTENSIONS);
        if let Some(paths) = rfd::FileDialog::new()
            .set_title("그림 열기")
            .add_filter("지원하는 그림", &extensions)
            .add_filter("Parfait 작업 파일", &["parfait"])
            .add_filter("Photoshop 문서", &["psd"])
            .add_filter("OpenRaster · Krita 통합 이미지", &["ora", "kra"])
            .add_filter(
                crate::image_import::FILTER,
                crate::image_import::EXTENSIONS,
            )
            .guarded(ctx)
            .pick_files()
            && let Err(error) = self.queue_artwork_files(paths)
        {
            self.error = Some(format!("파일 열기 실패: {error:#}"));
        }
    }
    pub fn new_document(&mut self) {
        if self.tabs.enabled {
            const NEW_PIXELS: u64 = 1024 * 768 * 8;
            if self.documents.tab_order.len() + self.tabs.pending.len()
                >= self.documents.max_tabs
                || self.documents.logical_bytes().saturating_add(NEW_PIXELS)
                    > self.documents.logical_limit
                || !self.reserve_pixel_headroom(NEW_PIXELS)
            {
                self.notice = Some(
                    "Not enough tab or pixel budget for a new drawing.".into(),
                );
                return;
            }
            match self.new_document_tab_as(Document::new(1024, 768), true) {
                Ok(id) => {
                    self.documents.get_mut(id).unwrap().untouched_new = true
                }
                Err(error) => self.error = Some(error.to_string()),
            }
            return;
        }
        self.finish_layer_edit();
        match self.write_project(
            &self.recovery_path.with_file_name("before-new.parfait"),
        ) {
            Ok(()) => {
                let mut document = Document::new(1024, 768);
                document.revision =
                    self.documents.active_session.document.revision + 1;
                match crate::document_session::DocumentSession::new(document) {
                    Ok(session) => self.documents.replace_single(session),
                    Err(error) => {
                        self.error = Some(format!(
                            "Could not create drawing: {error:#}"
                        ));
                        return;
                    }
                }
                self.force_save();
            }
            Err(e) => {
                self.error = Some(format!(
                    "Could not back up the current drawing: {e:#}"
                ))
            }
        }
    }
    pub fn export(&mut self, ctx: &egui::Context) {
        if self.documents.is_empty() {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG image", &["png"])
            .set_file_name(format!(
                "{}.png",
                self.documents.active_session.document.name
            ))
            .guarded(ctx)
            .save_file()
            && let Err(error) = self.queue_export(
                path,
                crate::file_exports::Format::Png,
                parfait_storage::psd::Options::default(),
                ctx,
            )
        {
            self.error = Some(error.to_string());
        }
    }
    fn saving(&mut self) {
        if self.recovery_runtime.is_some() {
            self.maintain_document_recovery();
            return;
        }
        if self.tabs.enabled {
            self.poll_project_opens();
            return;
        }
        let Some(target) = self.documents.active_key() else {
            return;
        };
        let session = self.documents.get_by_key_mut(target).unwrap();
        while let Some(event) = self.autosave.poll() {
            match event {
                SaveEvent::Saved(rev) => {
                    session.recovery.saved = session.recovery.saved.max(rev);
                    session.recovery.failed = false;
                }
                SaveEvent::Failed(e) => {
                    self.error = Some(format!(
                        "Automatic save failed. Your drawing is still in memory. {e}"
                    ));
                    session.recovery.failed = true;
                    self.close_pending = false;
                    session.recovery.submitted = 0;
                    session.recovery.last_submit = Instant::now();
                }
            }
        }
        let interval = if session.recovery.failed {
            Duration::from_secs(3)
        } else {
            Duration::from_millis(u64::from(self.options.autosave_delay_ms))
        };
        if session.document.revision != session.recovery.submitted
            && session.recovery.last_submit.elapsed() > interval
        {
            self.force_save_for(target);
        }
    }
}
impl Parfait {
    pub(crate) fn draw_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        crate::file_dialog::drain_return_input(&ctx);
        if crate::file_dialog::input_blocked(&ctx) {
            self.tabs.input_barrier = true;
        }
        self.saving();
        self.poll_image_import();
        self.process_reference_open(&ctx);
        self.poll_psd_import();
        self.file_drop_input(&ctx);
        self.poll_artwork_opens(&ctx);
        self.poll_exports(&ctx);
        self.poll_transform_preview(&ctx);
        self.poll_local_preview(&ctx);
        self.poll_region_tools(&ctx);
        self.poll_controllers(&ctx);
        if !self.documents.is_empty() {
            self.prepare_layer_list(&ctx);
        }
        if self.documents.is_empty() {
            self.settings.cancel_bar_drag();
        }
        self.process_palette_shortcuts(&ctx);
        self.shortcuts(&ctx);
        // Native window controls remain usable while an editor dialog is open.
        self.menu_bar(ui);
        self.process_pending_window_focus(&ctx);
        self.brush_library.sample_pending = false;
        ui.add_enabled_ui(
            !self.dialog_open() && !crate::file_dialog::input_blocked(&ctx),
            |ui| {
                if self.documents.is_empty() {
                    if self.tabs.enabled
                        && (!self.tabs.pending.is_empty()
                            || self
                                .recovery_runtime
                                .as_ref()
                                .is_some_and(|r| !r.pending_restore.is_empty()))
                    {
                        self.document_tabs_ui(ui);
                    }
                    egui::CentralPanel::default().show(ui, |ui| {
                        self.empty_workspace(ui);
                    });
                    return;
                }
                self.workspace_ui(ui);
                self.settle_layer_edit(&ctx);
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(egui::Color32::from_gray(
                        self.display.background,
                    )))
                    .show(ui, |ui| {
                        self.top_panel(ui);
                        self.bottom_panel(ui);
                        self.canvas_document_strip(ui);
                        self.canvas(ui);
                    });
            },
        );
        // Keep suspended editors intact while a failure is acknowledged.
        // Draw the error last so its closing input cannot reach an editor.
        if self.error.is_none() {
            self.settings_ui(&ctx);
            self.workspace_dialog_ui(&ctx);
            self.color_settings_ui(&ctx);
            self.color_sliders_ui(&ctx);
            self.swatches_ui(&ctx);
            self.color_grid_ui(&ctx);
            self.mixing_ui(&ctx);
            self.layer_search_ui(&ctx);
            self.new_drawing_ui(&ctx);
            self.export_ui(&ctx);
            self.project_revert_ui(&ctx);
            self.screen_picker_ui(&ctx);
            self.image_edit_dialog_ui(&ctx);
            self.native_content_ui(&ctx);
            self.image_import_ui(&ctx);
            self.psd_import_ui(&ctx);
            self.source_save_dialogs(&ctx);
            self.tab_close_prompt_ui(&ctx);
            self.brush_details_ui(&ctx);
            self.brush_name_ui(&ctx);
            self.tip_import_ui(&ctx);
            self.brush_export_ui(&ctx);
            self.calibration_ui(&ctx);
            self.display_settings_ui(&ctx);
            self.selection_launcher_settings_ui(&ctx);
            self.shortcut_settings_ui(&ctx);
            if !self.documents.is_empty() {
                self.layer_rename_ui(&ctx);
                self.layer_details_ui(&ctx);
            }
            self.shortcut_guide_ui(&ctx);
            if self.confirm_new {
                egui::Window::new("New drawing")
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    ui.label(
                        "Start a fresh 1024 × 768 drawing? Your current drawing will be backed up.",
                    );
                    ui.separator();
                    crate::widgets::action_row(ui, |ui| {
                        if crate::widgets::action_button(ui, "Create", 72.).clicked() {
                            self.new_document();
                            self.confirm_new = false;
                        }
                        if crate::widgets::action_button(ui, "Cancel", 72.).clicked() {
                            self.confirm_new = false;
                        }
                    });
                });
            }
            if self.show_licenses {
                let mut licenses_open = true;
                egui::Window::new("오픈소스 라이선스")
                .open(&mut licenses_open)
                .default_width(600.)
                .show(&ctx, |ui| {
                    ui.label("포함된 라이브러리와 글꼴");
                    egui::ScrollArea::vertical()
                        .max_height((ctx.content_rect().height() - 180.).clamp(100., 450.))
                        .show(ui, |ui| {
                            ui.collapsing("eframe 0.36.2 · Emil Ernerfeldt · MIT", |ui| {
                                ui.hyperlink_to("eframe upstream source", "https://github.com/emilk/egui/tree/0.36.2/crates/eframe");
                                ui.label("Parfait 수정: 독립 팔레트 창의 접근성 연결.");
                                ui.label(include_str!("../../../vendor/eframe/LICENSE-MIT"));
                            });
                            ui.collapsing("egui-winit 0.36.2 · Emil Ernerfeldt · MIT", |ui| {
                                ui.hyperlink_to("egui-winit upstream source", "https://github.com/emilk/egui/tree/0.36.2/crates/egui-winit");
                                ui.label("Parfait 수정: 클립보드 단축키의 원래 키 입력 보존.");
                                ui.label(include_str!("../../../vendor/egui-winit/LICENSE-MIT"));
                            });
                            ui.separator();
                            ui.label("Pretendard · Kil Hyung-jin · SIL Open Font License 1.1");
                            ui.hyperlink_to(
                                "Pretendard upstream source",
                                "https://github.com/orioncactus/pretendard",
                            );
                            ui.label(include_str!("../assets/pretendard/LICENSE.txt"));
                            ui.separator();
                            ui.label("Font Awesome Free 6.7.2 · Fonticons, Inc.");
                            ui.hyperlink_to(
                                "Font Awesome upstream source",
                                "https://github.com/FortAwesome/Font-Awesome/tree/6.7.2",
                            );
                            ui.label(include_str!("../assets/fontawesome/LICENSE.txt"));
                        });
                    ui.separator();
                    crate::widgets::action_row(ui, |ui| {
                        if crate::widgets::action_button(ui, "닫기", 64.).clicked() {
                            self.show_licenses = false;
                        }
                    });
                });
                self.show_licenses &= licenses_open
                    && !ctx.input(|i| i.key_pressed(egui::Key::Escape));
                if !self.show_licenses {
                    self.tabs.input_barrier = true;
                }
            }
        }
        self.update_spring_tool(&ctx);
        self.error_dialog_ui(&ctx);
        self.file_open_ui(&ctx);
        ctx.request_repaint_after(self.maintenance_interval());
        crate::chrome::resize_edges(ui);
        if !ctx.input(|i| i.pointer.any_down()) {
            self.persist_preferences(false);
        }
        if !self.image_edit_preview_pending()
            && !self.image_import.preview_pending()
            && !self.psd_import.preview_pending()
            && !self.export_preview_pending()
            && !self.tip_import.preview_pending()
            && !self.brush_library.sample_pending
            && let Some(mut capture) = self.capture.take()
        {
            match capture.update(&ctx) {
                Ok(false) => self.capture = Some(capture),
                Ok(true) if capture.close_after_save => {
                    self.image_import.dismiss_capture_preview();
                    self.psd_import.dismiss_capture_preview();
                    self.tip_import = Default::default();
                    self.dismiss_brush_export();
                    self.exports.dialog = None;
                    self.request_close(&ctx)
                }
                Ok(true) => {}
                Err(error) => {
                    self.error = Some(format!("Screenshot failed: {error}"))
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.exports.pending.is_some()
        {
            self.request_close(&ctx);
            return;
        }
        if self.tabs.enabled {
            if ctx.input(|i| i.viewport().close_requested()) {
                self.request_close(&ctx);
            }
            return;
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.documents.active_session.recovery.saved
                < self.documents.active_session.document.revision
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.finish_stroke();
            self.finish_layer_edit();
            self.close_pending = true;
            self.force_save();
        }
        if self.close_pending
            && self.documents.active_session.recovery.saved
                >= self.documents.active_session.document.revision
            && !self.documents.active_session.recovery.failed
        {
            self.close_pending = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
impl eframe::App for Parfait {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw_ui(ui);
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.exports.pending.take();
        self.persist_preferences(true);
        if self.recovery_runtime.is_some() {
            if !self.recovery_runtime.as_ref().unwrap().shutdown_ready
                && let Err(error) = self.flush_document_recovery(true)
            {
                eprintln!("Final recovery failed: {error:#}");
            }
            self.recovery_runtime.as_mut().unwrap().worker.finish();
        } else if !self.tabs.enabled {
            self.autosave
                .finish(self.documents.active_session.document.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_limit_commands_do_not_edit_revision_or_consume_undo() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(4, 4);
        while app.documents.active_session.document.layers.len() < 64 {
            app.documents.active_session.document.add_layer();
        }
        app.edit(|document| document.layers[1].opacity = 0.5);
        let before = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        app.execute_command(crate::shortcuts::Command::NewLayer, &ctx);
        app.duplicate_layer();
        assert_eq!(app.documents.active_session.document, before);
        app.undo();
        assert_eq!(app.documents.active_session.document.layers[1].opacity, 1.);
    }

    #[test]
    fn idle_maintenance_slows_down_without_delaying_pending_saves_or_strokes() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_path_buf()).unwrap();
        app.documents.active_session.document = Document::new(16, 16);
        app.documents.active_session.recovery.saved =
            app.documents.active_session.document.revision;
        app.documents.active_session.recovery.submitted =
            app.documents.active_session.recovery.saved;
        assert_eq!(app.maintenance_interval(), Duration::from_secs(1));
        app.documents.active_session.document.touch();
        assert_eq!(app.maintenance_interval(), Duration::from_millis(100));
        app.documents.active_session.recovery.saved =
            app.documents.active_session.document.revision;
        app.documents.active_session.recovery.submitted =
            app.documents.active_session.recovery.saved + 1;
        assert_eq!(app.maintenance_interval(), Duration::from_millis(100));
        app.documents.active_session.recovery.submitted =
            app.documents.active_session.recovery.saved;
        app.close_pending = true;
        assert_eq!(app.maintenance_interval(), Duration::from_millis(100));
        app.close_pending = false;
        app.documents.active_session.editing.stroke = Some(Stroke::begin(
            &mut app.documents.active_session.document,
            Brush::default(),
            parfait_core::Point { x: 4., y: 4., pressure: 1. },
        ));
        app.documents.active_session.recovery.saved =
            app.documents.active_session.document.revision;
        assert_eq!(app.maintenance_interval(), Duration::from_millis(100));
    }
}
