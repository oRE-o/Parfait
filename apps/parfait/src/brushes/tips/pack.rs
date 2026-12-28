//! Export saved presets, without including current edits, favorites or key bindings.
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

pub(super) fn hint(format: Format) -> &'static str {
    match format {
        Format::Preset => {
            "PBRUSH · 이름, 필압, 간격, 속성 배치 유지 · 분류와 단축키 제외"
        }
        Format::Gbr => "GBR · 이미지 팁의 이름과 기본 간격만 유지 · 필압 제외",
        Format::Png => {
            "PNG · 검은색과 투명도로 끝 모양만 저장 · 필압과 간격 제외"
        }
    }
}

pub(super) fn format_picker(ui: &mut egui::Ui, format: &mut Format) {
    egui::ComboBox::from_id_salt("pack-format")
        .width(133.)
        .selected_text(format.ext().to_uppercase())
        .show_ui(ui, |ui| {
            for f in [Format::Preset, Format::Gbr, Format::Png] {
                ui.selectable_value(format, f, f.title())
                    .on_hover_text(hint(f));
            }
        })
        .response
        .on_hover_text("ZIP 안의 형식 · Format inside ZIP");
}

pub(super) fn unsupported(items: &[Item], format: Format) -> usize {
    items
        .iter()
        .filter(|i| {
            i.selected && format != Format::Preset && i.original == [0, 0]
        })
        .count()
}

pub(super) fn remove_incompatible(
    ui: &mut egui::Ui,
    items: &mut [Item],
    format: Format,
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
        if item.original == [0, 0] {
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
            preview_pending: true,
            pack: Some(Format::Preset),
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
        let Some(path) = rfd::FileDialog::new()
            .add_filter("브러시 묶음 · ZIP", &["zip"])
            .set_file_name("Parfait-brushes.zip")
            .guarded(ctx)
            .save_file()
        else {
            return;
        };
        match self.queue_pack(review, &path) {
            Ok(saving) => self.tip_import.saving = Some(saving),
            Err(e) => self.error = Some(format!("브러시 묶음 내보내기\n{e:#}")),
        }
    }
    fn queue_pack(&self, review: &Review, picked: &Path) -> Result<Saving> {
        let format = review.pack.unwrap();
        ensure!(
            unsupported(&review.items, format) == 0,
            "이미지 브러시 끝이 필요합니다."
        );
        let selected: Vec<_> = review
            .items
            .iter()
            .filter(|i| i.selected)
            .map(|i| i.preset.clone())
            .collect();
        let count = selected.len();
        ensure!((1..=64).contains(&count), "저장할 브러시를 선택하세요.");
        let (path, exact) = export::destination(self, picked, "zip")?;
        let expected =
            if exact { file_exports::Fingerprint::read(&path)? } else { None };
        let stop = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicUsize::new(0));
        let cancel = stop.clone();
        let done = progress.clone();
        let destination = path.clone();
        let worker = std::thread::Builder::new()
            .name("brush-zip".into())
            .spawn(move || {
                file_exports::atomic_write(
                    &destination,
                    expected,
                    &cancel,
                    |file| {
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
                            "브러시 묶음 저장 중   {} / {}",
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
                self.tip_import.review = None;
                self.notice = Some(format!(
                    "브러시 {}개 저장 완료 · {}",
                    saving.count,
                    saving
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ));
            }
            Ok(Err(_)) if saving.stop.load(Ordering::Acquire) => {}
            Ok(Err(e)) => self.error = Some(format!("브러시 저장 실패\n{e:#}")),
            Err(_) => self.error = Some("브러시 저장이 중단되었습니다.".into()),
        }
        self.tabs.input_barrier = true;
        ctx.request_repaint();
    }
}
