//! Serial, cancellable PSD reading with an explicit preservation review.
mod review;
use crate::{app::Parfait, file_opens::Kind};
use anyhow::{Context, ensure};
use eframe::egui;
use parfait_core::{Document, LayerKind, PixelRect};
use parfait_storage::psd::{self, Imported};
use std::{
    fs::File,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::JoinHandle,
    time::Duration,
};

const RESERVATION: u64 = 512 * 1024 * 1024;
struct Decoded {
    imported: Imported,
    layered_preview: Option<egui::ColorImage>,
    merged_preview: Option<egui::ColorImage>,
}
struct Job {
    path: PathBuf,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Result<Decoded, String>>,
    thread: Option<JoinHandle<()>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
struct Preview {
    image: egui::ColorImage,
    texture: Option<egui::TextureHandle>,
}
impl Preview {
    fn new(image: egui::ColorImage) -> Self {
        Self { image, texture: None }
    }
}
struct Review {
    path: PathBuf,
    imported: Imported,
    layered: bool,
    large: bool,
    error: Option<String>,
    layered_preview: Option<Preview>,
    merged_preview: Option<Preview>,
}
#[derive(Default)]
pub(crate) struct PsdImport {
    job: Option<Job>,
    review: Option<Review>,
    applying: bool,
    capture_only: bool,
}
impl PsdImport {
    pub(crate) fn reserved_bytes(&self) -> u64 {
        if self.job.is_some() || self.review.is_some() || self.applying {
            RESERVATION
        } else {
            0
        }
    }
    pub(crate) fn dialog_open(&self) -> bool {
        self.review.is_some()
            || self
                .job
                .as_ref()
                .is_some_and(|j| !j.cancel.load(Ordering::Acquire))
    }
    pub(crate) fn preview_pending(&self) -> bool {
        self.job.is_some()
    }
    pub(crate) fn dismiss_capture_preview(&mut self) {
        if self.capture_only {
            self.cancel();
        }
    }
    fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
        self.review = None;
    }
}
fn decode(
    path: &std::path::Path,
    cancel: &AtomicBool,
) -> anyhow::Result<Decoded> {
    let mut file = File::open(path).context("PSD 파일을 열 수 없습니다.")?;
    ensure!(file.metadata()?.is_file(), "일반 PSD 파일을 선택해 주세요.");
    let mut imported = psd::read(&mut file, || cancel.load(Ordering::Acquire))?;
    let name: String = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .take(128)
        .collect();
    for doc in
        [&mut imported.layered, &mut imported.merged].into_iter().flatten()
    {
        doc.name = name.clone();
    }
    let layered_preview = imported
        .layered
        .as_ref()
        .map(|doc| thumbnail(doc, false, cancel))
        .transpose()?;
    let merged_preview = imported
        .merged
        .as_ref()
        .map(|doc| thumbnail(doc, true, cancel))
        .transpose()?;
    Ok(Decoded { imported, layered_preview, merged_preview })
}
fn thumbnail(
    doc: &Document,
    merged: bool,
    cancel: &AtomicBool,
) -> anyhow::Result<egui::ColorImage> {
    let scale = (240. / doc.width as f32).min(160. / doc.height as f32);
    let width = (doc.width as f32 * scale).round().max(1.) as usize;
    let height = (doc.height as f32 * scale).round().max(1.) as usize;
    let mut thumbnail = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        ensure!(
            !cancel.load(Ordering::Acquire),
            "PSD 가져오기를 취소했습니다."
        );
        let source_y = (y * doc.height as usize / height) as u32;
        let row;
        let source = if merged {
            let start = source_y as usize * doc.width as usize * 4;
            &doc.layers[0].pixels[start..start + doc.width as usize * 4]
        } else {
            row = doc.composite_region(PixelRect {
                x0: 0,
                y0: source_y,
                x1: doc.width,
                y1: source_y + 1,
            });
            &row
        };
        for x in 0..width {
            let i = x * doc.width as usize / width * 4;
            thumbnail.extend_from_slice(&source[i..i + 4]);
        }
    }
    Ok(egui::ColorImage::from_rgba_unmultiplied([width, height], &thumbnail))
}
fn preview_ui(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    original: Option<egui::Rect>,
    rect: egui::Rect,
) {
    let painter = ui.painter_at(rect);
    for y in 0..(rect.height() / 10.).ceil() as usize {
        for x in 0..(rect.width() / 10.).ceil() as usize {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    rect.min + egui::vec2(x as f32 * 10., y as f32 * 10.),
                    egui::vec2(10., 10.),
                )
                .intersect(rect),
                0.,
                egui::Color32::from_gray(if (x + y) % 2 == 0 {
                    218
                } else {
                    235
                }),
            );
        }
    }
    painter.image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
        egui::Color32::WHITE,
    );
    if let Some(original) = original {
        painter.rect_stroke(
            egui::Rect::from_min_max(
                rect.min + original.min.to_vec2() * rect.size(),
                rect.min + original.max.to_vec2() * rect.size(),
            ),
            0.,
            egui::Stroke::new(1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
}
fn saved_count(doc: &Document) -> usize {
    doc.layers.iter().filter(|l| l.kind == LayerKind::Selection).count()
}
impl Parfait {
    pub(crate) fn preview_psd_file(
        &mut self,
        path: PathBuf,
    ) -> anyhow::Result<()> {
        self.queue_psd_import(path)?;
        self.psd_import.capture_only = true;
        Ok(())
    }
    pub(crate) fn queue_psd_import(
        &mut self,
        path: PathBuf,
    ) -> anyhow::Result<()> {
        ensure!(
            self.tabs.enabled && !self.dialog_open(),
            "현재 편집 창을 마쳐 주세요."
        );
        ensure!(
            self.image_import.reserved_bytes() == 0
                && self.tabs.in_flight.is_none(),
            "다른 파일을 읽고 있습니다. 잠시 뒤 다시 시도해 주세요."
        );
        ensure!(
            self.psd_import.reserved_bytes() == 0,
            "이전 PSD 가져오기를 마치는 중입니다."
        );
        ensure!(
            self.documents.tab_order.len() + self.tabs.pending.len()
                < self.documents.max_tabs,
            "열 수 있는 그림 수를 초과합니다."
        );
        ensure!(
            self.can_reserve_pixel_headroom(RESERVATION),
            "PSD를 가져올 메모리 여유가 없습니다. 다른 그림을 저장하고 닫은 뒤 다시 시도해 주세요."
        );
        self.finish_stroke();
        self.finish_layer_edit();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let source = path.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        let thread = std::thread::Builder::new()
            .name("parfait-psd-import".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(|| {
                    decode(&source, &worker_cancel)
                })
                .map_err(|_| "PSD 판독기가 예기치 않게 종료되었습니다.".into())
                .and_then(|r| r.map_err(|e| format!("{e:#}")));
                let _ = sender.send(result);
            })?;
        self.psd_import.capture_only = false;
        self.psd_import.job =
            Some(Job { path, cancel, receiver, thread: Some(thread) });
        Ok(())
    }
    pub(crate) fn poll_psd_import(&mut self) {
        let Some(job) = &self.psd_import.job else {
            return;
        };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("PSD 가져오기 작업이 중단되었습니다.".into())
            }
        };
        let job = self.psd_import.job.take().unwrap();
        if job.cancel.load(Ordering::Acquire) {
            return;
        }
        match result {
            Ok(decoded) => {
                let layered = decoded.imported.layered.is_some()
                    && decoded.imported.appearance_matches != Some(false);
                self.psd_import.review = Some(Review {
                    path: job.path.clone(),
                    imported: decoded.imported,
                    layered,
                    large: false,
                    error: None,
                    layered_preview: decoded.layered_preview.map(Preview::new),
                    merged_preview: decoded.merged_preview.map(Preview::new),
                });
            }
            Err(error) => {
                self.fail_artwork_open(&job.path, &error);
            }
        }
    }
    fn accept_psd_import(&mut self) -> anyhow::Result<()> {
        ensure!(!self.psd_import.capture_only, "미리보기 전용입니다.");
        let Some(mut review) = self.psd_import.review.take() else {
            return Ok(());
        };
        self.psd_import.applying = true;
        let result = (|| {
            ensure!(!self.dialog_open(), "현재 편집 창을 마쳐 주세요.");
            let source: &Document = if review.layered {
                &review.imported.layered
            } else {
                &review.imported.merged
            }
            .as_ref()
            .context("선택한 열기 방식을 사용할 수 없습니다.")?;
            // Pure preflight protects Undo/Redo if admission fails. Arc-backed
            // clones retain the review until a new recoverable tab is admitted.
            ensure!(
                self.can_reserve_pixel_headroom(source.logical_pixel_bytes()),
                "그림을 열 메모리 여유가 없습니다."
            );
            self.new_document_tab(source.clone())?;
            Ok(())
        })();
        self.psd_import.applying = false;
        if result.is_ok() {
            self.remember_file(&review.path, Kind::Psd);
            self.notice = Some("PSD를 새 작업 문서로 열었습니다. 저장하면 Parfait 파일로 보존됩니다.".into());
        } else {
            review.error = result.as_ref().err().map(|e| format!("{e:#}"));
            self.psd_import.review = Some(review);
        }
        result
    }
    pub(crate) fn psd_import_ui(&mut self, ctx: &egui::Context) {
        if self.psd_import.job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
            if !self.psd_import.dialog_open() {
                return;
            }
            let response = egui::Modal::new(egui::Id::new("psd_loading")).show(
                ctx,
                |ui| {
                    ui.set_width(
                        (ctx.content_rect().width() - 48.).clamp(1., 380.),
                    );
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("PSD 읽는 중…");
                    });
                    if let Some(job) = &self.psd_import.job {
                        ui.add(
                            egui::Label::new(crate::ui_text::display_name(
                                &job.path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy(),
                            ))
                            .truncate(),
                        )
                        .on_hover_text(job.path.display().to_string());
                    }
                    self.file_opens.hint_ui(ui);
                    crate::widgets::labeled_action(
                        ui,
                        crate::widgets::Icon::Undo,
                        "취소",
                        "현재 PSD와 대기 중인 파일 열기 취소 · Cancel · Esc",
                        false,
                        true,
                    )
                    .clicked()
                },
            );
            if response.inner || response.should_close() {
                self.psd_import.cancel();
                self.file_opens.cancel_waiting();
            }
            return;
        }
        let Some(review) = &mut self.psd_import.review else {
            return;
        };
        let response = egui::Modal::new(egui::Id::new("psd_review"))
            .show(ctx, |ui| review.show(ui, &self.file_opens));
        let (mut accept, cancel) = response.inner;
        accept |= response.is_top_modal
            && !response.any_popup_open
            && ctx.memory(|m| m.focused().is_none())
            && ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
            });
        if cancel || response.should_close() {
            self.psd_import.cancel();
            self.file_opens.cancel_waiting();
        } else if accept && let Err(error) = self.accept_psd_import() {
            self.notice = Some(format!("PSD를 열 수 없습니다: {error:#}"));
        }
    }
}
#[cfg(test)]
mod tests;
