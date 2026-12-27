//! Serial, cancellable PSD reading with an explicit preservation review.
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
    error: Option<String>,
    layered_preview: Option<Preview>,
    merged_preview: Option<Preview>,
}
#[derive(Default)]
pub(crate) struct PsdImport {
    job: Option<Job>,
    review: Option<Review>,
    applying: bool,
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
) {
    let (rect, _) =
        ui.allocate_exact_size(texture.size_vec2(), egui::Sense::hover());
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
                    ui.set_width((ctx.content_rect().width() - 48.).clamp(1., 380.));
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("PSD 읽는 중…");
                    });
                    if let Some(job) = &self.psd_import.job {
                        ui.add(egui::Label::new(crate::ui_text::display_name(&job.path.file_name().unwrap_or_default().to_string_lossy())).truncate())
                            .on_hover_text(job.path.display().to_string());
                    }
                    self.file_opens.hint_ui(ui);
                    ui.button("취소").on_hover_text("현재 PSD와 나머지 대기 파일을 취소합니다. 열린 그림은 유지합니다.").clicked()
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
        let preview = if review.layered {
            &mut review.layered_preview
        } else {
            &mut review.merged_preview
        };
        let Some(preview) = preview else {
            return;
        };
        let texture = preview
            .texture
            .get_or_insert_with(|| {
                ctx.load_texture(
                    "psd_import_preview",
                    preview.image.clone(),
                    egui::TextureOptions::LINEAR,
                )
            })
            .clone();
        let original = review
            .imported
            .layered
            .as_ref()
            .filter(|doc| {
                review.layered
                    && [doc.width, doc.height] != review.imported.original_size
            })
            .map(|doc| {
                let [x, y] = review.imported.origin;
                let [w, h] = review.imported.original_size;
                egui::Rect::from_min_max(
                    egui::pos2(
                        x as f32 / doc.width as f32,
                        y as f32 / doc.height as f32,
                    ),
                    egui::pos2(
                        (x + w) as f32 / doc.width as f32,
                        (y + h) as f32 / doc.height as f32,
                    ),
                )
            });
        let mut accept = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::new("psd_review")).show(ctx, |ui| {
            ui.set_width(460.);
            ui.heading("PSD 열기");
            ui.label(crate::ui_text::display_name(&review.path.file_name().unwrap_or_default().to_string_lossy())).on_hover_text(review.path.display().to_string());
            self.file_opens.hint_ui(ui);
            ui.horizontal(|ui| {
                preview_ui(ui, &texture, original);
                ui.vertical(|ui| {
                    let [width, height] = review.imported.original_size;
                    ui.label(format!("원본  {width} × {height} px"));
                    ui.weak(if review.layered { "가져올 레이어의 합성 미리보기" } else { "PSD에 저장된 통합 이미지" });
                    if original.is_some() { ui.weak("테두리: 원래 캔버스 영역"); }
                });
            });
            ui.separator();
            if let Some(doc) = &review.imported.layered {
                let saved = saved_count(doc);
                let count = doc.layers.len() - saved;
                let selection = if saved == 0 { String::new() } else { format!(" · 저장 선택 {saved}개") };
                ui.radio_value(&mut review.layered, true, format!("레이어 유지 · {count}개{selection} · {} × {} px", doc.width, doc.height));
                if [doc.width, doc.height] != review.imported.original_size {
                    ui.label("캔버스 밖의 픽셀을 보존하도록 작업 크기를 넓힙니다.");
                }
            }
            if let Some(doc) = &review.imported.merged {
                let saved = saved_count(doc);
                let selection = if saved == 0 { "한 개의 레이어".to_owned() } else { format!("저장 선택 {saved}개") };
                ui.radio_value(&mut review.layered, false, format!("통합 이미지 · 원본 크기 · {selection}"));
            }
            let chosen = if review.layered { &review.imported.layered } else { &review.imported.merged };
            if chosen.as_ref().is_some_and(|doc| saved_count(doc) > 0) {
                ui.weak("저장 선택은 숨겨진 선택 레이어로 보관합니다. 레이어 메뉴에서 선택 영역으로 복원할 수 있습니다.");
            }
            if !review.imported.warnings.is_empty() {
                ui.add_space(4.);
                egui::ScrollArea::vertical().max_height(140.).show(ui, |ui| {
                    for warning in &review.imported.warnings { ui.label(format!("• {warning}")); }
                });
            }
            if let Some(error) = &review.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
            ui.add_space(6.);
            ui.weak("원본 PSD는 변경하지 않습니다. 편집 내용은 Parfait 파일에 저장합니다.");
            ui.separator();
            crate::widgets::action_row(ui, |ui| {
                accept = ui.add_sized([90., 24.], egui::Button::new(egui::RichText::new("열기").color(egui::Color32::WHITE)).fill(ui.visuals().selection.bg_fill)).clicked();
                cancel = crate::widgets::action_button(ui, "취소", 80.).clicked();
            });
        });
        accept |= response.is_top_modal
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
