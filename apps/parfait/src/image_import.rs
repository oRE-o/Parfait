//! Bounded, local raster decoding and session-targeted import transactions.
use crate::file_dialog::GuardedDialog;
use crate::shortcuts::Command;
use crate::{app::Parfait, document_session::SessionKey};
use anyhow::{Context, ensure};
use eframe::egui;
use image::{ImageDecoder, ImageFormat, ImageReader};
use parfait_core::{Document, EditStateId, LayerId};
pub(crate) use parfait_storage::bundle::painting::Painting;
use std::{
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::mpsc,
};

pub(crate) mod formats;
mod placement;
mod reference;

pub(crate) const EXTENSIONS: &[&str] =
    &["png", "jpg", "jpeg", "bmp", "tif", "tiff", "tga", "webp", "ora", "kra"];
pub(crate) const FILTER: &str =
    "PNG · JPEG · BMP · TIFF · Targa · WebP · ORA/KRA 통합 이미지";
const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const IMPORT_RESERVATION: u64 = 320 * 1024 * 1024;

#[derive(Clone, Copy)]
enum Target {
    New,
    Reference,
    Layer {
        key: SessionKey,
        state: EditStateId,
        layer: LayerId,
        origin: Option<[u32; 2]>,
    },
}
struct DecodedImage {
    reference_preview: Option<egui::ColorImage>,
    name: String,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}
struct ImportJob {
    target: Target,
    path: Option<PathBuf>,
    receiver: mpsc::Receiver<Result<DecodedImage, String>>,
    cancelled: bool,
    request_placement: bool,
}
#[derive(Default)]
pub(crate) struct ImageImport {
    reference: Option<reference::Reference>,
    open_reference: bool,
    job: Option<ImportJob>,
    placement: Option<placement::Placement>,
    applying: bool,
}
impl ImageImport {
    pub fn reserved_bytes(&self) -> u64 {
        if self.job.is_some() || self.applying || self.placement.is_some() {
            IMPORT_RESERVATION
        } else {
            0
        }
    }
    pub(crate) fn preview_pending(&self) -> bool {
        self.job
            .as_ref()
            .is_some_and(|job| matches!(job.target, Target::Reference))
            || self
                .placement
                .as_ref()
                .is_some_and(placement::Placement::waiting)
    }
    pub(crate) fn dismiss_capture_preview(&mut self) {
        if self.placement.as_ref().is_some_and(|p| p.capture_only) {
            self.placement = None;
        }
    }
    pub fn clipboard_busy(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.path.is_none())
    }
    pub fn dialog_open(&self) -> bool {
        self.placement.is_some()
            || self.job.as_ref().is_some_and(|j| !j.cancelled)
    }
}
fn check_dimensions(width: u32, height: u32) -> anyhow::Result<()> {
    ensure!(
        width > 0 && height > 0 && width <= 4096 && height <= 4096,
        "이미지의 가로·세로는 1~4096 픽셀이어야 합니다."
    );
    Ok(())
}

fn decode(path: &Path) -> anyhow::Result<DecodedImage> {
    let file =
        std::fs::File::open(path).context("이미지 파일을 열 수 없습니다.")?;
    let metadata = file.metadata()?;
    ensure!(metadata.is_file(), "일반 이미지 파일만 가져올 수 있습니다.");
    let painting = Painting::from_path(path);
    let encoded = if let Some(kind) = painting {
        kind.composite(file, &|| Ok(()))?
    } else {
        ensure!(
            metadata.len() <= MAX_FILE_BYTES,
            "이미지 파일은 32 MiB 이하여야 합니다."
        );
        let mut encoded = Vec::new();
        file.take(MAX_FILE_BYTES + 1).read_to_end(&mut encoded)?;
        ensure!(
            encoded.len() as u64 <= MAX_FILE_BYTES,
            "이미지 파일은 32 MiB 이하여야 합니다."
        );
        encoded
    };
    let (format, associated_alpha) = formats::inspect(&encoded, path)?;
    let mut reader = ImageReader::with_format(Cursor::new(&encoded), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .context("이미지 크기 또는 형식을 지원하지 않습니다.")?;
    let (width, height) = decoder.dimensions();
    check_dimensions(width, height)?;
    ensure!(
        decoder.total_bytes() <= 128 * 1024 * 1024,
        "이미지 디코딩 메모리 한도를 초과합니다."
    );
    let orientation = decoder.orientation()?;
    let mut image = image::DynamicImage::from_decoder(decoder)?;
    drop(encoded);
    if associated_alpha {
        formats::straighten(&mut image)?;
    }
    image.apply_orientation(orientation);
    let image = image.into_rgba8();
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .take(if painting.is_some() { 108 } else { 128 })
        .collect::<String>();
    let name = match painting {
        Some(kind) => format!("{name} · {} 통합 이미지", kind.label()),
        None => name,
    };
    Ok(DecodedImage {
        reference_preview: None,
        name,
        width: image.width(),
        height: image.height(),
        pixels: image.into_raw(),
    })
}
impl Parfait {
    pub(crate) fn clipboard_import_reason(&self) -> Option<&'static str> {
        if !self.options.clipboard_read {
            return Some("개인정보 설정에서 클립보드 읽기를 허용해 주세요.");
        }
        if let Some(reason) = self.image_import_reason(false) {
            return Some(reason);
        }
        if !self.documents.is_empty()
            && (self.documents.active_session.editing.stroke.is_some()
                || self.documents.active_session.layer_ui.list.owns_pointer()
                || self
                    .documents
                    .active_session
                    .layer_ui
                    .list
                    .has_name_editor())
        {
            return Some("현재 그리기·레이어 편집을 마쳐 주세요.");
        }
        None
    }
    pub(crate) fn new_from_clipboard(&mut self) {
        if let Err(error) = self.queue_clipboard_import_with(|| {
            arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.get_image())
                .map_err(|error| {
                    format!("클립보드 이미지를 읽지 못했습니다: {error}")
                })
        }) {
            self.notice =
                Some(format!("새 그림을 만들 수 없습니다: {error:#}"));
        }
    }
    fn queue_clipboard_import_with(
        &mut self,
        read: impl FnOnce() -> Result<arboard::ImageData<'static>, String>
        + Send
        + 'static,
    ) -> anyhow::Result<()> {
        if let Some(reason) = self.clipboard_import_reason() {
            anyhow::bail!(reason);
        }
        // A failed/empty clipboard must not evict another drawing's Undo/Redo.
        ensure!(
            self.can_reserve_pixel_headroom(IMPORT_RESERVATION),
            "클립보드 이미지를 가져올 메모리 여유가 없습니다."
        );
        let (sender, receiver) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("parfait-clipboard-import".into()).spawn(
            move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(read))
                    .map_err(|_| "클립보드 읽기 작업이 예기치 않게 종료되었습니다.".into())
                    .and_then(|result| result)
                    .and_then(|image| {
                        if image.width == 0 || image.height == 0
                            || image.width > 4096 || image.height > 4096
                            || image.bytes.len() != image.width * image.height * 4
                        {
                            return Err("1~4096픽셀 크기의 RGBA 이미지만 새 그림으로 열 수 있습니다.".into());
                        }
                        Ok(DecodedImage {
 reference_preview:None,
                            name: "클립보드 이미지".into(),
                            width: image.width as u32,
                            height: image.height as u32,
                            pixels: image.bytes.into_owned(),
                        })
                    });
                let _ = sender.send(result);
            },
        )?;
        self.image_import.job = Some(ImportJob {
            target: Target::New,
            path: None,
            request_placement: false,
            receiver,
            cancelled: false,
        });
        Ok(())
    }
    pub(crate) fn import_image(
        &mut self,
        command: Command,
        ctx: &egui::Context,
    ) {
        if self.dialog_open()
            || self.image_import.job.is_some()
            || self.psd_import.reserved_bytes() != 0
        {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .set_title(command.label().trim_end_matches('…'))
            .add_filter(FILTER, EXTENSIONS)
            .guarded(ctx)
            .pick_file()
            && let Err(error) = self.queue_import_command(path, command)
        {
            self.error = Some(format!("이미지 가져오기 실패: {error:#}"));
        }
    }
    pub(crate) fn image_import_reason(
        &self,
        as_layer: bool,
    ) -> Option<&'static str> {
        if !self.tabs.enabled {
            return Some("여러 그림을 여는 작업 공간에서 사용할 수 있습니다.");
        }
        if self.dialog_open()
            || self.image_import.job.is_some()
            || self.psd_import.reserved_bytes() != 0
        {
            return Some("현재 작업을 마쳐 주세요.");
        }
        if self.workspace.has_drag() || self.workspace.resizing {
            return Some("팔레트 이동·크기 조절을 마쳐 주세요.");
        }
        if as_layer {
            let Some(key) = self.documents.active_key() else {
                return Some("열린 그림이 없습니다.");
            };
            let doc = &self.documents.get_by_key(key).unwrap().document;
            if let Some(reason) = doc.layer_insertion_reason() {
                return Some(reason);
            }
            return parfait_storage::layer_growth_error(doc, 512);
        }
        if self.documents.tab_order.len() + self.tabs.pending.len()
            >= self.documents.max_tabs
        {
            return Some("열 수 있는 그림 수를 초과합니다.");
        }
        None
    }
    fn image_layer_target(&self) -> anyhow::Result<Target> {
        let key =
            self.documents.active_key().context("열린 그림이 없습니다.")?;
        let session = self.documents.get_by_key(key).unwrap();
        Ok(Target::Layer {
            origin: None,
            key,
            state: session.history.state_id(),
            layer: session.document.layers[session.document.active].id,
        })
    }

    /// Synchronous startup for isolated screenshot checks. Never enqueue an edit.
    pub(crate) fn preview_layer_file(
        &mut self,
        path: PathBuf,
    ) -> anyhow::Result<()> {
        if let Some(reason) = self.image_import_reason(true) {
            anyhow::bail!(reason);
        }
        ensure!(
            self.can_reserve_pixel_headroom(IMPORT_RESERVATION),
            "Insufficient image preview memory"
        );
        let target = self.image_layer_target()?;
        let doc = &self.documents.active_session.document;
        let image = decode(&path)?;
        let mut preview =
            placement::Placement::new(target, Some(path), image, doc);
        preview.capture_only = true;
        self.image_import.placement = Some(preview);
        Ok(())
    }
    pub(crate) fn queue_image_import(
        &mut self,
        path: PathBuf,
        as_layer: bool,
    ) -> anyhow::Result<()> {
        self.queue_import_command(
            path,
            if as_layer {
                Command::ImportImageLayer
            } else {
                Command::ImportImage
            },
        )
    }

    fn queue_import_command(
        &mut self,
        path: PathBuf,
        command: Command,
    ) -> anyhow::Result<()> {
        let as_layer = command != Command::ImportImage;
        if let Some(reason) = self.image_import_reason(as_layer) {
            anyhow::bail!(reason);
        }
        self.finish_stroke();
        self.finish_layer_edit();
        let target =
            if as_layer { self.image_layer_target()? } else { Target::New };
        self.start_image_decode(
            path,
            target,
            command == Command::PlaceImageLayer,
        )
    }

    fn start_image_decode(
        &mut self,
        path: PathBuf,
        target: Target,
        request_placement: bool,
    ) -> anyhow::Result<()> {
        ensure!(
            self.can_reserve_pixel_headroom(IMPORT_RESERVATION),
            "이미지를 가져올 메모리 여유가 없습니다."
        );
        let source_path = path.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("parfait-image-import".into()).spawn(
            move || {
                let result = std::panic::catch_unwind(|| {
                    let mut image = decode(&path)?;
                    if matches!(target, Target::Reference) {
                        image.reference_preview =
                            Some(reference::preview(&image));
                    }
                    Ok::<_, anyhow::Error>(image)
                })
                .map_err(|_| {
                    "이미지 디코더가 예기치 않게 종료되었습니다.".into()
                })
                .and_then(|result| result.map_err(|e| format!("{e:#}")));
                let _ = sender.send(result);
            },
        )?;
        self.image_import.job = Some(ImportJob {
            target,
            path: Some(source_path),
            request_placement,
            receiver,
            cancelled: false,
        });
        Ok(())
    }
    pub(crate) fn poll_image_import(&mut self) {
        let Some(job) = &self.image_import.job else {
            return;
        };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("이미지 가져오기 작업이 중단되었습니다.".into())
            }
        };
        let job = self.image_import.job.take().unwrap();
        if job.cancelled || (job.path.is_none() && !self.options.clipboard_read)
        {
            return;
        }
        if let Target::Layer { key, state, layer, origin: None } = job.target
            && let Ok(image) = &result
            && let Some(session) = self.documents.get_by_key(key)
            && session.history.state_id() == state
            && session.document.layer_index(layer).is_some()
            && (job.request_placement
                || image.width > session.document.width
                || image.height > session.document.height)
            && !self.dialog_open()
        {
            self.image_import.placement = Some(placement::Placement::new(
                job.target,
                job.path,
                result.unwrap(),
                &session.document,
            ));
            return;
        }
        self.complete_image_import(job.target, job.path, result);
    }
    fn complete_image_import(
        &mut self,
        target: Target,
        path: Option<PathBuf>,
        result: Result<DecodedImage, String>,
    ) {
        self.image_import.applying = true;
        let result = result
            .map_err(anyhow::Error::msg)
            .and_then(|image| self.apply_import(target, image));
        self.image_import.applying = false;
        match result {
            Ok(()) => {
                if let Some(path) = path {
                    if matches!(target, Target::New) {
                        self.remember_file(
                            &path,
                            crate::file_opens::Kind::Image,
                        );
                    }
                    if let Some(kind) = Painting::from_path(&path) {
                        self.notice = Some(format!(
                            "{}에 저장된 통합 이미지 한 장을 가져왔습니다. 원본 레이어와 애니메이션은 제외됩니다.",
                            kind.label()
                        ));
                    }
                }
            }
            Err(error) => {
                if matches!(target, Target::New)
                    && let Some(path) = &path
                {
                    self.fail_artwork_open(path, &format!("{error:#}"));
                } else {
                    self.error = Some(format!(
                        "이미지 가져오기 실패: {}\n{error:#}",
                        path.as_ref().map_or_else(
                            || "클립보드".into(),
                            |path| path.display().to_string()
                        )
                    ));
                }
            }
        }
    }
    fn apply_import(
        &mut self,
        target: Target,
        image: DecodedImage,
    ) -> anyhow::Result<()> {
        ensure!(!self.dialog_open(), "현재 편집 창을 마쳐 주세요.");
        match target {
            Target::Reference => {
                self.image_import.reference =
                    Some(reference::Reference::new(image)?);
            }
            Target::New => {
                ensure!(
                    self.documents.logical_bytes().saturating_add(
                        u64::from(image.width) * u64::from(image.height) * 4
                    ) <= self.documents.logical_limit,
                    "열린 그림의 픽셀 메모리 한도를 초과합니다."
                );
                let doc = Document::from_rgba_image(
                    image.name,
                    image.width,
                    image.height,
                    image.pixels,
                )
                .context("이미지 픽셀 자료가 올바르지 않습니다.")?;
                self.new_document_tab(doc)?;
            }
            Target::Layer { key, state, layer, origin } => {
                let session = self
                    .documents
                    .get_by_key(key)
                    .context("가져올 대상 그림이 닫혔습니다.")?;
                ensure!(
                    session.history.state_id() == state,
                    "가져오는 동안 대상 그림이 변경되었습니다."
                );
                let doc = &session.document;
                let index = doc
                    .layer_index(layer)
                    .context("가져올 대상 레이어가 없습니다.")?;
                ensure!(
                    image.width <= doc.width && image.height <= doc.height,
                    "이미지가 캔버스보다 큽니다. 새 그림으로 가져오거나 캔버스 크기를 늘려 주세요."
                );
                ensure!(
                    self.documents.logical_bytes().saturating_add(
                        u64::from(doc.width) * u64::from(doc.height) * 4
                    ) <= self.documents.logical_limit,
                    "열린 그림의 픽셀 메모리 한도를 초과합니다."
                );
                let mut candidate = doc.clone();
                candidate.active = index;
                if let Some(reason) =
                    candidate.layer_insertion_reason().or_else(|| {
                        parfait_storage::layer_growth_error(
                            &candidate,
                            image.name.len(),
                        )
                    })
                {
                    anyhow::bail!(reason);
                }
                ensure!(
                    candidate.import_raster_layer_at(
                        image.name,
                        image.width,
                        image.height,
                        &image.pixels,
                        origin.unwrap_or([
                            (doc.width - image.width) / 2,
                            (doc.height - image.height) / 2
                        ])
                    ),
                    "레이어를 추가할 수 없습니다."
                );
                self.edit_named_for(key, "Import image layer", |doc| {
                    *doc = candidate
                });
                let session = self.documents.get_by_key_mut(key).unwrap();
                ensure!(
                    session.history.state_id() != state,
                    "이미지 가져오기를 확정할 수 없습니다."
                );
                session.editing.mask_target = None;
                session.reset_layer_selection_view();
                session.reveal_layer(session.document.active);
                self.force_save_for(key);
            }
        }
        Ok(())
    }
    pub(crate) fn image_import_ui(&mut self, ctx: &egui::Context) {
        if self.image_import.placement.is_some() {
            self.placement_ui(ctx);
            return;
        }
        if self.image_import.job.is_none() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        if !self.image_import.dialog_open() {
            return;
        }
        let response =
            egui::Modal::new(egui::Id::new("image_import")).show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 48.).clamp(1., 380.));
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(if self.image_import.clipboard_busy() {
                        "클립보드 이미지 읽는 중"
                    } else if self.image_import.job.as_ref().is_some_and(|j|matches!(j.target,Target::Reference)){
                        "참조 그림 읽는 중"
                    } else {
                        "이미지 가져오는 중"
                    });
                });
                if let Some(path) = self.image_import.job.as_ref().and_then(|j| j.path.as_ref()) {
                    ui.add(egui::Label::new(crate::ui_text::display_name(&path.file_name().unwrap_or_default().to_string_lossy())).truncate())
                        .on_hover_text(path.display().to_string());
                }
                self.file_opens.hint_ui(ui);
                ui.button("취소").on_hover_text("현재 가져오기와 나머지 대기 파일을 취소합니다. 열린 그림은 유지합니다.").clicked()
            });
        if response.inner
            || (response.is_top_modal
                && !response.any_popup_open
                && ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                }))
        {
            self.image_import.job.as_mut().unwrap().cancelled = true;
            self.file_opens.cancel_waiting();
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::painting_fixture;
