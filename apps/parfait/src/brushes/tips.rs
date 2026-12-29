//! Tip imports are staged outside the saved library until the user confirms.
mod apng;
mod append;
mod canvas;
mod duplicates;
mod edit;
mod filter;
mod formats;
pub(crate) use formats::is_image;
use formats::{Batch, Source};
mod guide;
mod masks;
mod netpbm;
pub(super) use netpbm::EXTENSIONS as NETPBM;
mod pack;
mod pattern;
mod ranges;
mod review;
mod sheet;
mod spacing;
mod vbr;
use super::{Brush, BrushTip, Parfait, Preset, widgets};
use crate::{tools::ToolCategory, ui_text};
use anyhow::{Result, ensure};
use eframe::egui;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

pub(crate) fn is_tip_file(path: &Path) -> bool {
    matches!(
        Source::of(path),
        Some(
            Source::Abr
                | Source::Apng
                | Source::Netpbm(_)
                | Source::Vbr
                | Source::Gbr
                | Source::Pat
                | Source::Gih
                | Source::Zip
                | Source::Bundle
                | Source::Preset
        )
    ) || path.extension().is_some_and(|e| {
        e.eq_ignore_ascii_case("sut") || e.eq_ignore_ascii_case("kpp")
    })
}

struct Job {
    append: bool,
    cancel: Arc<AtomicBool>,
    thread: JoinHandle<Result<Batch>>,
    progress: Arc<std::sync::atomic::AtomicUsize>,
    total: usize,
}
#[derive(Default)]
pub(crate) struct TipImport {
    job: Option<Job>,
    saving: Option<pack::Saving>,
    review: Option<Review>,
    guide: Option<guide::Guide>,
}
impl TipImport {
    pub(crate) fn is_open(&self) -> bool {
        self.loading() || self.review.is_some() || self.guide.is_some()
    }
    pub(crate) fn browsing_formats(&self) -> bool {
        self.guide.is_some() && self.review.is_none()
    }
    pub(crate) fn preview_pending(&self) -> bool {
        self.loading()
            || self.review.as_ref().is_some_and(|r| r.preview_pending)
    }
    pub(crate) fn loading(&self) -> bool {
        self.job.is_some() || self.saving.is_some()
    }
}
impl Drop for TipImport {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
            let _ = job.thread.join();
        }
    }
}
struct Item {
    shapes: [Option<duplicates::Shape>; 3],
    duplicate: Option<String>,
    masks: Option<masks::Masks>,
    source: Source,
    bundle: Option<String>,
    source_info: Option<Arc<str>>,
    in_zip: bool,
    filename: String,
    preset: Preset,
    initial: Option<edit::Values>,
    original: [usize; 2],
    selected: bool,
    texture: Option<egui::TextureHandle>,
    stroke: Option<egui::TextureHandle>,
}
struct Review {
    additions: append::Additions,
    sheet: Option<sheet::Sheet>,
    original_sheet: Option<Box<Review>>,
    preview_pending: bool,
    canvas: Option<canvas::Draft>,
    edit: Option<edit::Draft>,
    spacing: Option<spacing::Draft>,
    pack: Option<pack::Output>,
    converted: Option<String>,
    previous_output: Option<pack::Output>,
    previous_selection: Option<Vec<bool>>,
    output_layout: Option<pack::Layout>,
    keys: widgets::dialog_keys::DialogKeys,
    repeats: usize,
    filter: filter::Filter,
    items: Vec<Item>,
    files: usize,
    warnings: Vec<String>,
    details: bool,
    copied: bool,
    strokes: bool,
    list_view: bool,
    category: ToolCategory,
}

impl Parfait {
    pub(crate) fn start_tip_import(
        &mut self,
        paths: &[PathBuf],
        ctx: &egui::Context,
    ) {
        let guide = if self.tip_import.browsing_formats() {
            self.tip_import.guide.take()
        } else {
            None
        };
        if let Err(error) = self.queue_tips(paths, ctx) {
            if let Some(guide) = guide {
                self.tip_import.guide = Some(guide);
            }
            self.notice = Some(format!("브러시 가져오기 · {error:#}"));
        }
    }

    // Use the same checks before opening the native picker and again
    // after it returns, including for drops that bypass the picker.
    pub(crate) fn tip_import_reason(&self) -> Option<&'static str> {
        if let Some(reason) = self.brush_exchange_reason() {
            return Some(reason);
        }
        self.tip_capacity_reason()
    }
    pub(crate) fn tip_capacity_reason(&self) -> Option<&'static str> {
        if self.preferences_read_failed {
            return Some("설정을 읽지 못해 브러시를 추가할 수 없습니다.");
        }
        None
    }
    pub(crate) fn brush_exchange_reason(&self) -> Option<&'static str> {
        if self.dialog_open() {
            return Some("현재 편집 창을 마쳐 주세요.");
        }
        if self.file_opens.waiting()
            || !self.tabs.pending.is_empty()
            || self.tabs.in_flight.is_some()
            || self.image_import.reserved_bytes() != 0
            || self.psd_import.reserved_bytes() != 0
        {
            return Some("파일 열기를 마친 뒤 다시 시도하세요.");
        }
        if self.workspace.has_drag()
            || self.workspace.resizing
            || self.tools.drag.is_some()
            || self.spring_tool.is_some()
            || self.settings.reordering_bar()
            || (!self.documents.is_empty() && {
                let session = &self.documents.active_session;
                session.editing.stroke.is_some()
                    || session.editing.layer_edit.is_some()
                    || session.layer_ui.list.owns_pointer()
                    || session.view.canvas_gesture_active()
            })
        {
            return Some("그리기와 이동을 먼저 마쳐 주세요.");
        }
        None
    }

    pub(crate) fn queue_tips(
        &mut self,
        paths: &[PathBuf],
        ctx: &egui::Context,
    ) -> Result<()> {
        ensure!(
            (1..=64).contains(&paths.len()),
            "브러시 파일은 한 번에 1~64개를 선택하세요."
        );
        // Exclude only this review from the modal guard. No other editor,
        // file operation or active stroke may be bypassed by a drop.
        let (budget, retained) = if self.tip_import.reviewing_files() {
            if let Some(reason) =
                self.tip_import.additional_file_reason(paths.len())
            {
                anyhow::bail!(reason);
            }
            let review = self.tip_import.review.take().unwrap();
            let reason = self.tip_import_reason();
            let values = (review.additions.budget, review.retained_bytes());
            self.tip_import.review = Some(review);
            if let Some(reason) = reason {
                anyhow::bail!(reason);
            }
            values
        } else {
            if let Some(reason) = self.tip_import_reason() {
                anyhow::bail!(reason);
            }
            (formats::Budget::default(), 0)
        };
        ensure!(
            self.can_reserve_pixel_headroom(
                retained
                    + if paths.iter().any(|p| is_image(p)
                        || matches!(
                            Source::of(p),
                            Some(Source::Zip | Source::Bundle)
                        ))
                    {
                        192 * 1024 * 1024
                    } else {
                        96 * 1024 * 1024
                    }
            ),
            "브러시를 읽을 메모리 여유가 없습니다."
        );
        let data = self.recovery_path.parent().unwrap().to_owned();
        let paths = paths.to_vec();
        self.spawn_tip_job(paths.len(), ctx, move |stop, finished| {
            formats::read_files(&paths, &data, stop, finished, budget)
        })
    }

    fn spawn_tip_job(
        &mut self,
        total: usize,
        ctx: &egui::Context,
        read: impl FnOnce(
            &AtomicBool,
            &std::sync::atomic::AtomicUsize,
        ) -> Result<Batch>
        + Send
        + 'static,
    ) -> Result<()> {
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let progress = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let finished = progress.clone();
        // Snapshot the tiny headers only. Comparing mask bytes belongs on the worker.
        let library: Vec<_> = self
            .presets
            .iter()
            .filter_map(|p| {
                matches!(p.brush.tip, BrushTip::Image { .. })
                    .then(|| (p.name.clone(), p.brush.tip.clone()))
            })
            .collect();
        // A sheet split owns its parent outside TipImport while it spawns.
        let append = self.tip_import.review.is_some();
        let pending = self
            .tip_import
            .review
            .as_ref()
            .map(|r| duplicates::pending(&r.items))
            .unwrap_or_default();
        let thread = std::thread::Builder::new()
            .name("tip-import".into())
            .spawn(move || {
                let mut batch = read(&stop, &finished)?;
                duplicates::index(&mut batch.items, library, pending, &stop)?;
                Ok(batch)
            })?;
        self.tip_import.job =
            Some(Job { append, cancel, thread, progress, total });
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        Ok(())
    }

    fn prepare_names(
        &self,
        batch: &mut Batch,
        previous: Option<&Review>,
    ) -> std::collections::HashSet<String> {
        let mut taken = std::collections::HashSet::new();
        taken.insert(ui_text::search_text(&self.tip_name));
        for preset in &self.presets {
            let (ko, en) = super::finder::names(&preset.name);
            taken.extend([ui_text::search_text(ko), ui_text::search_text(en)]);
        }
        taken.extend(
            self.tools
                .subtools
                .iter()
                .map(|tool| ui_text::search_text(&tool.name)),
        );
        if let Some(review) = previous {
            for item in &review.items {
                taken.insert(ui_text::search_text(&item.preset.name));
                if let Some(original) = &item.initial {
                    taken.insert(ui_text::search_text(&original.name));
                }
            }
        }
        let single = previous.is_none() && batch.items.len() == 1;
        for item in &mut batch.items {
            let base = &item.preset.name;
            let mut label = base.clone();
            let mut suffix = 1;
            while !taken.insert(ui_text::search_text(&label)) {
                suffix += 1;
                let tail = format!(" ({suffix})");
                let prefix: String =
                    base.chars().take(32 - tail.len()).collect();
                label = format!("{prefix}{tail}");
            }
            item.preset.name = label;
            item.selected = single && !item.already_saved();
        }
        taken
    }

    fn review_tips(&self, mut batch: Batch) -> Review {
        let taken = self.prepare_names(&mut batch, None);
        let full = self.presets.len() >= 64;
        let canvas = (batch.items[0].source == Source::Canvas)
            .then(|| canvas::Draft::new(&batch.items[0], taken));
        Review {
            additions: append::Additions::new(batch.budget),
            sheet: batch.raster.map(|image| {
                sheet::Sheet::new(image, &batch.items[0].filename)
            }),
            original_sheet: None,
            canvas,
            edit: None,
            spacing: None,
            preview_pending: true,
            pack: full
                .then_some(pack::Output::Zip(super::export::Format::Preset)),
            converted: None,
            previous_output: None,
            previous_selection: None,
            output_layout: None,
            keys: Default::default(),
            repeats: duplicates::annotate(&mut batch.items),
            filter: Default::default(),
            files: batch.files,
            warnings: batch.warnings,
            details: false,
            copied: false,
            strokes: false,
            list_view: false,
            category: if batch.items[0].source == Source::Canvas {
                ToolCategory::Decoration
            } else {
                self.tools.category
            },
            items: batch.items,
        }
    }

    fn apply_tips(&mut self, review: &Review) -> Result<usize> {
        ensure!(review.pack.is_none(), "파일 변환 중에는 등록할 수 없습니다.");
        let start = self.presets.len();
        let count = review.items.iter().filter(|i| i.selected).count();
        ensure!(
            count > 0
                && start + count <= 64
                && !self.preferences_read_failed
                && self.spring_tool.is_none(),
            "선택 개수와 저장 가능 여부를 확인하세요."
        );
        for item in review.items.iter().filter(|i| i.selected) {
            ensure!(
                item.preset.brush.validate()
                    && !self.brush_name_taken(&item.preset.name, None),
                "브러시가 변경되었습니다. 파일을 다시 열어 주세요."
            );
        }
        let old_tools = self.tools.clone();
        let old_library = self.brush_library.preferences();
        let old = (
            self.brush.clone(),
            self.tip_name.clone(),
            self.navigation_tool,
            self.brush_details.properties,
        );
        let remembered = self.brush_library.remembered.clone();
        for item in review.items.iter().filter(|i| i.selected) {
            self.tools.assign(item.preset.name.clone(), review.category);
            self.presets.push(item.preset.clone());
        }
        self.keymap.set_presets(&self.presets);
        self.tools.category = review.category;
        self.select_preset(start);
        self.brush_library.group = None;
        self.brush_library.favorites_only = false;
        self.persist_preferences(true);
        if !self.preferences_saved.as_ref().is_some_and(|p| p.matches(self)) {
            self.presets.truncate(start);
            self.tools = old_tools;
            self.brush_library.group = old_library.group;
            self.brush_library.favorites_only = old_library.favorites_only;
            self.brush_library.remembered = remembered;
            (
                self.brush,
                self.tip_name,
                self.navigation_tool,
                self.brush_details.properties,
            ) = old;
            self.keymap.set_presets(&self.presets);
            anyhow::bail!("브러시를 저장하지 못해 가져오기를 되돌렸습니다.");
        }
        self.brush_library.query.clear();
        self.brush_library.imported = (start..self.presets.len()).collect();
        self.brush_library.reveal = Some(start);
        Ok(count)
    }

    fn poll_tips(&mut self) {
        if !self
            .tip_import
            .job
            .as_ref()
            .is_some_and(|job| job.thread.is_finished())
        {
            return;
        }
        let job = self.tip_import.job.take().unwrap();
        let result = job.thread.join();
        if job.append
            && let Some(r) = &mut self.tip_import.review
        {
            r.filter.refocus();
        }
        if job.cancel.load(Ordering::Relaxed) {
            return;
        }
        match result {
            Ok(Ok(mut batch)) if job.append => {
                self.prepare_names(&mut batch, self.tip_import.review.as_ref());
                if let Some(previous) = &mut self.tip_import.review {
                    previous.append(batch);
                }
            }
            Ok(Ok(library)) => {
                let mut next = self.review_tips(library);
                if let Some(mut original) = self.tip_import.review.take() {
                    // A split keeps the original review for an explicit return.
                    next.category = original.category;
                    next.pack = original.pack;
                    next.previous_output = original.previous_output;
                    next.strokes = original.strokes;
                    next.list_view = original.list_view;
                    if let Some(sheet) = &mut original.sheet {
                        sheet.open = false;
                    }
                    next.original_sheet = Some(Box::new(original));
                }
                self.tip_import.review = Some(next)
            }
            Ok(Err(error)) => {
                if let Some(sheet) = self
                    .tip_import
                    .review
                    .as_mut()
                    .and_then(|r| r.sheet.as_mut())
                    .filter(|s| s.open)
                {
                    sheet.error = Some(format!("{error:#}"));
                } else {
                    self.error = Some(format!("브러시 가져오기\n{error:#}"));
                }
            }
            Err(_) => {
                self.error = Some("브러시 끝 읽기가 중단되었습니다.".into())
            }
        }
    }

    pub(crate) fn tip_import_ui(&mut self, ctx: &egui::Context) {
        if self.tip_import.guide.is_some() {
            self.brush_formats_ui(ctx);
            return;
        }
        if self.tip_import.saving.is_some() {
            self.pack_progress(ctx);
            return;
        }
        // Escape in the frame in which the worker finishes cancels only
        // that read, never the previously open review underneath it.
        if let Some(job) = &self.tip_import.job
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
            })
        {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.poll_tips();
        if self.tip_import.reviewing_files()
            && let Some(paths) = ctx.data_mut(|d| {
                d.remove_temp::<Vec<PathBuf>>(egui::Id::new(
                    "preview-tip-append",
                ))
            })
        {
            self.queue_tips(&paths, ctx)
                .unwrap_or_else(|e| self.error = Some(e.to_string()));
        }
        let modal = egui::Modal::new(egui::Id::new("tip-import"));
        if let Some(job) = &self.tip_import.job {
            modal.show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!(
                        "브러시 읽는 중   {} / {}",
                        job.progress.load(Ordering::Relaxed),
                        job.total
                    ));
                    if ui.button("취소").clicked() {
                        job.cancel.store(true, Ordering::Relaxed);
                    }
                });
            });
            ctx.request_repaint_after(Duration::from_millis(32));
        } else if let Some(mut review) = self.tip_import.review.take() {
            if ctx
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("preview-tip-list"))
                })
                .unwrap_or(false)
            {
                review.list_view = true;
                review.strokes = true;
            }
            if ctx
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("preview-tip-edit"))
                })
                .unwrap_or_default()
            {
                review.edit_tip(0);
                review.preview_pending = false;
            }
            if ctx
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("preview-tip-spacing"))
                })
                .unwrap_or_default()
            {
                for item in
                    review.items.iter_mut().take(64 - self.presets.len())
                {
                    item.selected = true;
                }
                review.edit_spacing(&review.filter.matches(&review.items));
                review.preview_pending = false;
            }
            if let Some(grid) = ctx.data_mut(|d| {
                d.remove_temp::<[u32; 2]>(egui::Id::new("preview-sheet"))
            }) && let Some(sheet) = &mut review.sheet
            {
                sheet.grid = grid;
                if let Some(insets) = ctx.data_mut(|d| {
                    d.remove_temp::<[u32; 6]>(egui::Id::new("preview-insets"))
                }) {
                    sheet.set_insets(insets);
                }
                sheet.open = true;
                review.preview_pending = false;
            }
            if ctx
                .data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("preview-tip-convert"))
                })
                .unwrap_or_default()
            {
                review.pack = Some(if review.items.len() == 1 {
                    pack::Output::Single(super::export::Format::Gbr)
                } else {
                    pack::Output::Zip(super::export::Format::Gbr)
                });
                for item in review.items.iter_mut().take(64) {
                    item.selected = item.original != [0, 0];
                }
            }
            if let Some(index) = ctx.data_mut(|d| {
                d.remove_temp::<usize>(egui::Id::new("preview-tip-solo"))
            }) && index < review.items.len()
                && review.converting()
            {
                review.pack =
                    Some(pack::Output::Single(super::export::Format::Gbr));
                review.select_only(index);
            }
            if review.output_layout.is_some() {
                review.output_layout_ui(self, ctx);
                self.tip_import.review = Some(review);
                return;
            }
            if review.sheet.as_ref().is_some_and(|sheet| sheet.open) {
                review.sheet_ui(self, ctx);
                self.tip_import.review = Some(review);
                return;
            }
            if review.spacing.is_some() {
                review.spacing_ui(ctx);
                self.tip_import.review = Some(review);
                return;
            }
            if review.edit.is_some() {
                review.edit_ui(self, ctx);
                self.tip_import.review = Some(review);
                return;
            }
            let result = modal.show(ctx, |ui| {
                if review.canvas.is_some() {
                    return review.canvas_ui(ui);
                }
                review.ui(
                    ui,
                    64usize.saturating_sub(self.presets.len()),
                    self.options.clipboard_write,
                    &mut self.tip_import.guide,
                )
            });
            if std::mem::take(&mut review.additions.pick) {
                self.tip_import.review = Some(review);
                self.pick_more_tips(ctx);
                return;
            }
            match result.inner {
                None if !result.should_close() => {
                    self.tip_import.review = Some(review);
                    return;
                }
                Some(true) if review.pack.is_some() => {
                    if matches!(
                        review.pack,
                        Some(pack::Output::Sheet | pack::Output::Pipe)
                    ) {
                        review.start_layout();
                    } else {
                        self.pick_pack_path(&review, ctx);
                    }
                    self.tip_import.review = Some(review);
                    ctx.request_repaint();
                    return;
                }
                Some(true) => match self.apply_tips(&review) {
                    Ok(count) => {
                        self.notice = Some(format!(
                            "{}에 브러시 {count}개를 추가했습니다. 보조 도구의 시계 아이콘에서 시험해 보세요.",
                            review.category.label()
                        ))
                    }
                    Err(e) => {
                        // Persistence rolled back the library. Retain staged
                        // masks and edits so a retry needs no source files.
                        review.filter.refocus();
                        self.tip_import.review = Some(review);
                        self.error.get_or_insert_with(|| e.to_string());
                    }
                },
                _ => {}
            }
            self.tabs.input_barrier = true;
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests;
