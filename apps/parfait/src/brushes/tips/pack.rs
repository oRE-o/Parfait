//! Export saved presets or convert a reviewed selection without installing it.
use super::{
    Arc, AtomicBool, Item, Ordering, Parfait, Path, Result, Review, egui,
    ensure,
};
use crate::{
    brushes::{
        brush_label,
        export::{self, Format},
    },
    file_dialog::GuardedDialog,
    file_exports,
};
use std::{
    path::PathBuf, sync::atomic::AtomicUsize, thread::JoinHandle,
    time::Duration,
};

mod pipe;
mod sheet;
use pipe::Pipe;
use sheet::Grid;

#[derive(Clone)]
pub(super) enum Layout {
    Sheet(Grid),
    Pipe(Pipe),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Output {
    Zip(Format),
    Single(Format),
    Pipe,
    Sheet,
}

impl Output {
    const CHOICES: [Self; 8] = [
        Self::Zip(Format::Preset),
        Self::Zip(Format::Gbr),
        Self::Zip(Format::Png),
        Self::Pipe,
        Self::Sheet,
        Self::Single(Format::Preset),
        Self::Single(Format::Gbr),
        Self::Single(Format::Png),
    ];

    pub(super) fn single(self) -> bool {
        matches!(self, Self::Single(_))
    }

    pub(super) fn accepts(self, count: usize) -> bool {
        if self.single() { count == 1 } else { (1..=64).contains(&count) }
    }

    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::Single(Format::Preset) | Self::Zip(Format::Preset) => {
                "PBRUSH · 이름, 필압, 간격, 속성 배치 유지 · 분류와 단축키 제외"
            }
            Self::Single(Format::Gbr) | Self::Zip(Format::Gbr) => {
                "GBR · 이미지 팁의 이름과 기본 간격만 유지 · 필압 제외"
            }
            Self::Single(Format::Png) | Self::Zip(Format::Png) => {
                "PNG · 검은색과 투명도로 끝 모양만 저장 · 필압과 간격 제외"
            }
            Self::Pipe => {
                "GIH · 이미지 팁의 순서와 전환 방식 지정 · 필압 곡선 제외"
            }
            Self::Sheet => "PNG 한 장에 이미지 팁 배치 · 이름·필압·간격 제외",
        }
    }
    pub(super) fn picker(
        &mut self,
        ui: &mut egui::Ui,
        converting: bool,
        composing: bool,
    ) {
        let choices =
            if converting { &Self::CHOICES[..] } else { &Self::CHOICES[..5] };
        if !composing && !egui::Popup::is_any_open(ui.ctx()) {
            let next = super::filter::pressed(ui, egui::Key::F6, false);
            let prev = super::filter::pressed(ui, egui::Key::F6, true);
            if next != prev
                && let Some(i) = choices.iter().position(|f| f == self)
            {
                let n = choices.len();
                *self = choices[(i + if next { 1 } else { n - 1 }) % n];
                ui.ctx().request_repaint();
            }
        }
        let title = match self {
            Self::Zip(f) | Self::Single(f) => f.ext().to_uppercase(),
            Self::Sheet => "PNG 시트".to_owned(),
            Self::Pipe => "GIH".to_owned(),
        };
        let picker = egui::ComboBox::from_id_salt("pack-format")
            .width(133.)
            .height(260.)
            .selected_text(title)
            .show_ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                for &output in choices {
                    if matches!(
                        output,
                        Self::Pipe | Self::Single(Format::Preset)
                    ) {
                        ui.separator();
                    }
                    let label = match output {
                        Self::Zip(f) => {
                            format!("ZIP · {}", f.ext().to_uppercase())
                        }
                        Self::Single(f) => {
                            format!("단일 · {}", f.ext().to_uppercase())
                        }
                        Self::Pipe => "GIMP · GIH".to_owned(),
                        Self::Sheet => "PNG 시트".to_owned(),
                    };
                    let _action = ui
                        .selectable_value(self, output, label)
                        .on_hover_text(output.hint());
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        let id = match output {
                            Self::Pipe => ("pack", "pipe"),
                            Self::Sheet => ("pack", "sheet"),
                            Self::Single(f) => ("single", f.ext()),
                            Self::Zip(f) => ("zip", f.ext()),
                        };
                        d.insert_temp(egui::Id::new(id), _action.rect)
                    });
                }
            })
            .response;
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(egui::Id::new(("pack", "output")), picker.rect)
        });
        picker.on_hover_text("저장 형식 · Output format\nF6 다음 · Next   Shift+F6 이전 · Previous");
    }
}

impl Item {
    // Imported images may be padded and downsampled. Use the selected mask,
    // never the dimensions of the file, for layout and output sizes.
    fn mask_size(&self) -> [u32; 2] {
        match &self.preset.brush.tip {
            super::BrushTip::Image { width, height, .. } => [*width, *height],
            _ => [0, 0],
        }
    }
}

pub(super) fn unsupported(items: &[Item], format: Output) -> usize {
    items
        .iter()
        .filter(|i| {
            i.selected
                && !matches!(
                    format,
                    Output::Zip(Format::Preset)
                        | Output::Single(Format::Preset)
                )
                && i.mask_size() == [0, 0]
        })
        .count()
}

pub(super) fn remove_incompatible(
    ui: &mut egui::Ui,
    items: &mut [Item],
    format: Output,
) -> usize {
    let missing = unsupported(items, format);
    if missing == 0 {
        return 0;
    }
    let remove = ui
        .horizontal_wrapped(|ui| {
            let warning = format!("이미지 팁이 없는 브러시 {missing}개");
            ui.colored_label(ui.visuals().warn_fg_color, warning);
            let button = ui.button("해당 선택 해제").on_hover_text(concat!(
                "검색 결과 밖의 선택도 포함 · ",
                "Deselect all incompatible brushes"
            ));
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("brush-zip", "incompatible")),
                    button.rect,
                )
            });
            button.clicked()
        })
        .inner;
    if !remove {
        return 0;
    }
    for item in items {
        if item.mask_size() == [0, 0] {
            item.selected = false;
        }
    }
    ui.ctx().request_repaint();
    missing
}

pub(super) struct Saving {
    path: PathBuf,
    count: usize,
    progress: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<()>>>,
}
impl Drop for Saving {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.stop.store(true, Ordering::Release);
            let _ = worker.join();
        }
    }
}

impl Parfait {
    pub(crate) fn pack_reason(&self) -> Option<&'static str> {
        if self.documents.is_empty() {
            return Some("먼저 그림을 여세요.");
        }
        if self.presets.is_empty() || self.preferences_read_failed {
            return Some("저장된 브러시 목록을 확인하세요.");
        }
        self.brush_exchange_reason()
    }
    pub(crate) fn begin_pack(&mut self, ctx: &egui::Context) {
        if self.pack_reason().is_some() {
            return;
        }
        let items = self
            .presets
            .iter()
            .map(|p| {
                let group = self.tools.preset_category(p);
                let mut item = Item::preset(
                    p.clone(),
                    &format!("{} · {}", group.label(), brush_label(&p.name)),
                );
                item.selected =
                    p.name == self.tip_name && self.navigation_tool == 0;
                item
            })
            .collect();
        self.tip_import.review = Some(Review {
            additions: Default::default(),
            preview_pending: true,
            pack: Some(Output::Zip(Format::Preset)),
            converted: None,
            previous_output: None,
            previous_selection: None,
            output_layout: None,
            sheet: None,
            original_sheet: None,
            canvas: None,
            edit: None,
            spacing: None,
            items,
            files: 0,
            filter: Default::default(),
            keys: Default::default(),
            details: false,
            copied: false,
            strokes: true,
            list_view: false,
            repeats: 0,
            warnings: vec![],
            category: self.tools.category,
        });
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    pub(super) fn pick_pack_path(
        &mut self,
        review: &Review,
        ctx: &egui::Context,
    ) {
        if crate::file_dialog::input_blocked(ctx) {
            return;
        }
        let picker = rfd::FileDialog::new();
        let picker = match (&review.output_layout, review.pack) {
            (Some(Layout::Sheet(grid)), _) => picker
                .add_filter("브러시 시트 · PNG", &["png"])
                .set_file_name(grid.filename()),
            (Some(Layout::Pipe(_)), _) => picker
                .add_filter("GIMP 이미지 파이프 · GIH", &["gih"])
                .set_file_name("Parfait-brushes.gih"),
            (None, Some(Output::Single(f))) => {
                let Some(item) = review.items.iter().find(|i| i.selected)
                else {
                    return;
                };
                picker
                    .add_filter(f.title(), &[f.ext()])
                    .set_file_name(export::filename(&item.preset.name, f))
            }
            (None, _) => picker
                .add_filter("브러시 묶음 · ZIP", &["zip"])
                .set_file_name("Parfait-brushes.zip"),
        };
        let Some(path) = picker.guarded(ctx).save_file() else {
            return;
        };
        match self.queue_pack(review, &path) {
            Ok(saving) => self.tip_import.saving = Some(saving),
            Err(e) => self.error = Some(format!("브러시 내보내기\n{e:#}")),
        }
    }
    fn queue_pack(&self, review: &Review, picked: &Path) -> Result<Saving> {
        let output = review.pack.unwrap();
        ensure!(
            unsupported(&review.items, output) == 0,
            "이미지 브러시 끝이 필요합니다."
        );
        let layout = review.output_layout.clone();
        let ext = match (output, &layout) {
            (Output::Sheet, Some(Layout::Sheet(_))) => "png",
            (Output::Pipe, Some(Layout::Pipe(_))) => "gih",
            (Output::Zip(_), None) => "zip",
            (Output::Single(f), None) if review.converting() => f.ext(),
            _ => anyhow::bail!("내보내기 형식을 다시 선택하세요."),
        };
        let selected = if let Some(Layout::Pipe(pipe)) = &layout {
            pipe.selected(&review.items)?
        } else {
            review
                .items
                .iter()
                .filter(|i| i.selected)
                .map(|i| i.preset.clone())
                .collect()
        };
        let count = selected.len();
        ensure!(output.accepts(count), "저장할 브러시 수를 확인하세요.");
        let (path, exact) = export::destination(self, picked, ext)?;
        // Conversion is a copy operation. Never overwrite an input (including
        // a ZIP loaded earlier in the review), or another existing file.
        if review.converting() {
            ensure!(
                !path.try_exists()?,
                "변환한 파일은 새 이름으로 저장하세요."
            );
        }
        let expected = if exact && !review.converting() {
            file_exports::Fingerprint::read(&path)?
        } else {
            None
        };
        let stop = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicUsize::new(0));
        let cancel = stop.clone();
        let done = progress.clone();
        let destination = path.clone();
        let worker = std::thread::Builder::new()
            .name("brush-pack".into())
            .spawn(move || {
                file_exports::atomic_write(
                    &destination,
                    expected,
                    &cancel,
                    |file| {
                        let format = match layout {
                            Some(Layout::Sheet(grid)) => {
                                return grid
                                    .write(file, &selected, &cancel, &done);
                            }
                            Some(Layout::Pipe(pipe)) => {
                                return pipe
                                    .write(file, &selected, &cancel, &done);
                            }
                            None => match output {
                                Output::Zip(f) => f,
                                Output::Single(f) => {
                                    use std::io::Write;
                                    let (_, bytes) = export::pack_member(
                                        selected[0].clone(),
                                        f,
                                    )?;
                                    file.write_all(&bytes)?;
                                    done.store(1, Ordering::Relaxed);
                                    return Ok(());
                                }
                                _ => anyhow::bail!(
                                    "내보내기 형식이 일치하지 않습니다."
                                ),
                            },
                        };
                        parfait_storage::bundle::brush_zip::write(
                            file,
                            count,
                            |index| {
                                ensure!(
                                    !cancel.load(Ordering::Acquire),
                                    "저장을 취소했습니다."
                                );
                                let member = export::pack_member(
                                    selected[index].clone(),
                                    format,
                                )?;
                                done.store(index + 1, Ordering::Relaxed);
                                Ok(member)
                            },
                        )?;
                        Ok(())
                    },
                )
            })?;
        Ok(Saving { path, count, progress, stop, worker: Some(worker) })
    }
    pub(super) fn pack_progress(&mut self, ctx: &egui::Context) {
        let mut saving = self.tip_import.saving.take().unwrap();
        if !saving.worker.as_ref().unwrap().is_finished() {
            egui::Modal::new(egui::Id::new("brush-zip-progress")).show(
                ctx,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!(
                            "브러시 저장 중   {} / {}",
                            saving.progress.load(Ordering::Relaxed),
                            saving.count
                        ));
                        if ui.button("취소").clicked()
                            || ui.input(|i| i.key_pressed(egui::Key::Escape))
                        {
                            saving.stop.store(true, Ordering::Release);
                        }
                    });
                },
            );
            self.tip_import.saving = Some(saving);
            ctx.request_repaint_after(Duration::from_millis(32));
            return;
        }
        match saving.worker.take().unwrap().join() {
            Ok(Ok(())) => {
                let message = format!(
                    "브러시 {}개 저장 완료 · {}",
                    saving.count,
                    saving
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                );
                if let Some(review) =
                    self.tip_import.review.as_mut().filter(|r| r.converting())
                {
                    review.output_layout = None;
                    review.converted = Some(message);
                    review.filter.refocus();
                } else {
                    self.tip_import.review = None;
                    self.notice = Some(message);
                }
            }
            Ok(Err(_)) if saving.stop.load(Ordering::Acquire) => {}
            Ok(Err(e)) => self.error = Some(format!("브러시 저장 실패\n{e:#}")),
            Err(_) => self.error = Some("브러시 저장이 중단되었습니다.".into()),
        }
        self.tabs.input_barrier = true;
        ctx.request_repaint();
    }
}

impl Review {
    // A library export has no source files. A conversion uses the same
    // bounded writer on the staged presets, without copying the review.
    pub(super) fn library_export(&self) -> bool {
        self.files == 0 && self.pack.is_some()
    }

    pub(super) fn converting(&self) -> bool {
        self.files != 0 && self.pack.is_some()
    }

    pub(super) fn start_layout(&mut self) {
        self.output_layout = match self.pack {
            Some(Output::Sheet) => Some(Layout::Sheet(Grid::new(&self.items))),
            Some(Output::Pipe) => Some(Layout::Pipe(Pipe::new(&self.items))),
            _ => None,
        };
        self.preview_pending = true;
    }
    pub(super) fn output_layout_ui(
        &mut self,
        app: &mut Parfait,
        ctx: &egui::Context,
    ) {
        let apply = self.keys.apply_shortcut(ctx);
        let result = egui::Modal::new(egui::Id::new("brush-output-layout"))
            .show(ctx, |ui| match self.output_layout.as_mut().unwrap() {
                Layout::Sheet(grid) => grid.ui(
                    ui,
                    &mut self.items,
                    &mut self.preview_pending,
                    apply,
                ),
                Layout::Pipe(pipe) => pipe.ui(
                    ui,
                    &mut self.items,
                    &mut self.preview_pending,
                    apply,
                ),
            });
        if self.preview_pending {
            ctx.request_repaint();
        }
        if result.inner == Some(true) {
            app.pick_pack_path(self, ctx);
        } else if result.inner == Some(false) || result.should_close() {
            self.output_layout = None;
            ctx.request_repaint();
        }
    }
}

impl Parfait {
    pub(crate) fn preview_pack_layout(&mut self, pipe: bool) {
        if let Some(review) = &mut self.tip_import.review
            && review.pack.is_some()
        {
            review.pack = Some(if pipe { Output::Pipe } else { Output::Sheet });
            for item in &mut review.items {
                item.selected = item.mask_size() != [0, 0];
            }
            if review.items.iter().any(|item| item.selected) {
                review.start_layout();
            }
        }
    }
}
