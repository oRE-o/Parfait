//! One cancellable export worker. Exports never rebind or mark a project saved.
use crate::file_dialog::GuardedDialog;
use crate::{app::Parfait, document_session::SessionKey};
use eframe::egui;
use image::ImageEncoder;
use parfait_core::Document;
use parfait_storage::psd;
use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::JoinHandle,
    time::{Duration, SystemTime},
};
#[cfg(test)]
mod copy_tests;
mod flat;
use flat::{Codec, Flat};
mod jpeg;
mod options;
mod preview;
mod project;
use jpeg::JpegOptions;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    Project,
    Png,
    Flat(Flat),
    Psd(psd::SelectionChannels),
    Jpeg(JpegOptions),
}
impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Project => "parfait",
            Self::Png => "png",
            Self::Flat(flat) => flat.codec.extensions()[0],
            Self::Psd(_) => "psd",
            Self::Jpeg(_) => "jpg",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Project => "Parfait",
            Self::Png => "PNG",
            Self::Flat(flat) => flat.codec.label(),
            Self::Psd(_) => "PSD",
            Self::Jpeg(_) => "JPEG",
        }
    }
}
pub(crate) struct ExportDialog {
    preview: preview::Preview,
    keys: crate::widgets::dialog_keys::DialogKeys,
    owner: SessionKey,
    copy: bool,
    initial_layered: bool,
    pub options: psd::Options,
    format: Format,
}
pub(crate) struct ExportJob {
    pub snapshot: Document,
    pub reserved_bytes: u64,
    pub path: PathBuf,
    copy: bool,
    format: Format,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Result<(), String>>,
    thread: Option<JoinHandle<()>>,
}
impl Drop for ExportJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
#[derive(Default)]
pub(crate) struct Exports {
    pub pending: Option<ExportJob>,
    pub dialog: Option<ExportDialog>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    length: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
}
impl Fingerprint {
    pub(crate) fn read(path: &Path) -> anyhow::Result<Option<Self>> {
        match path.metadata() {
            Ok(meta) => {
                anyhow::ensure!(
                    meta.is_file(),
                    "내보내기 대상이 일반 파일이 아닙니다."
                );
                Ok(Some(Self {
                    length: meta.len(),
                    modified: meta.modified()?,
                    created: meta.created().ok(),
                }))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}
pub(crate) fn atomic_write(
    path: &Path,
    expected: Option<Fingerprint>,
    cancel: &AtomicBool,
    write: impl FnOnce(&mut File) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("대상 폴더가 없습니다."))?;
    let mut temporary = tempfile::Builder::new()
        .prefix(".parfait-export-")
        .tempfile_in(parent)?;
    write(temporary.as_file_mut())?;
    temporary.as_file().sync_all()?;
    anyhow::ensure!(
        !cancel.load(Ordering::Acquire),
        "내보내기를 취소했습니다."
    );
    anyhow::ensure!(
        Fingerprint::read(path)? == expected,
        "대상 파일이 내보내기 중 변경되었습니다. 다른 이름을 선택해 주세요."
    );
    if expected.is_some() {
        temporary.persist(path)?;
    } else {
        temporary.persist_noclobber(path)?;
    }
    Ok(())
}
/// Small, synchronous exports chosen in a native Save dialog. A suffix added
/// after the picker returns must never replace a file the user did not select.
pub(crate) fn write_small_export(
    path: &Path,
    bytes: &[u8],
    exact_target: bool,
) -> anyhow::Result<()> {
    let expected = if exact_target { Fingerprint::read(path)? } else { None };
    atomic_write(path, expected, &AtomicBool::new(false), |file| {
        file.write_all(bytes)?;
        Ok(())
    })
}

struct CancelWriter<'a, W> {
    inner: W,
    cancel: &'a AtomicBool,
}
impl<W: Write> Write for CancelWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(io::Error::other("내보내기를 취소했습니다."));
        }
        self.inner.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
fn write_output(
    target: PathBuf,
    source: Document,
    format: Format,
    options: psd::Options,
    expected: Option<Fingerprint>,
    stop: Arc<AtomicBool>,
) -> anyhow::Result<()> {
    if format == Format::Project {
        return project::write_copy(&target, source, &stop);
    }
    atomic_write(&target, expected, &stop, |file| {
        let mut writer =
            BufWriter::new(CancelWriter { inner: file, cancel: &stop });
        match format {
            Format::Project => unreachable!("handled before image output"),
            Format::Psd(channels) => psd::write_with_channels(
                &source,
                &mut writer,
                options,
                channels,
                || stop.load(Ordering::Acquire),
            )?,
            Format::Png | Format::Flat(_) => {
                anyhow::ensure!(
                    !stop.load(Ordering::Acquire),
                    "내보내기를 취소했습니다."
                );
                let pixels = if options.include_drafts {
                    source.composite()
                } else {
                    source.composite_for_export()
                };
                if let Format::Flat(flat) = format {
                    flat.encode(
                        &mut writer,
                        pixels,
                        source.width,
                        source.height,
                        &stop,
                    )?;
                } else {
                    image::codecs::png::PngEncoder::new(&mut writer)
                        .write_image(
                            &pixels,
                            source.width,
                            source.height,
                            image::ExtendedColorType::Rgba8,
                        )?;
                }
            }
            Format::Jpeg(jpeg) => jpeg::write(
                &source,
                &mut writer,
                jpeg,
                options.include_drafts,
                &stop,
            )?,
        }
        writer.flush()?;
        Ok(())
    })
}

impl Parfait {
    pub(crate) fn psd_export_dialog(&mut self, layered: bool) {
        if let Some(owner) = self.documents.active_key() {
            self.exports.dialog = Some(ExportDialog {
                preview: Default::default(),
                keys: Default::default(),
                owner,
                copy: layered,
                initial_layered: layered,
                options: psd::Options { layered, include_drafts: false },
                format: Format::Psd(psd::SelectionChannels::Preserve),
            });
        }
    }
    pub(crate) fn queue_export(
        &mut self,
        path: PathBuf,
        format: Format,
        options: psd::Options,
        ctx: &egui::Context,
    ) -> anyhow::Result<()> {
        self.queue_output(path, format, options, false, ctx)
    }
    fn queue_output(
        &mut self,
        path: PathBuf,
        format: Format,
        options: psd::Options,
        copy: bool,
        ctx: &egui::Context,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.exports.pending.is_none(),
            "진행 중인 복제 저장·내보내기 작업이 있습니다."
        );
        self.project_path_allowed(&path)?;
        let path = crate::project_paths::resolved(&path)?;
        anyhow::ensure!(
            path.extension().and_then(|s| s.to_str()).is_some_and(
                |extension| format
                    .extensions()
                    .iter()
                    .any(|e| extension.eq_ignore_ascii_case(e))
            ),
            "선택한 출력 형식과 파일 확장자가 다릅니다."
        );
        anyhow::ensure!(
            !self.documents.sessions().any(|s| s.project.as_ref().is_some_and(
                |source| crate::project_paths::same_source(source, &path)
            )),
            "열린 작업 파일을 덮어쓸 수 없습니다. 다른 이름을 선택해 주세요."
        );
        let document = &self.documents.active_session.document;
        if let Format::Psd(channels) = format {
            psd::estimated_bytes_with_channels(document, options, channels)?;
        }
        if let Format::Jpeg(options) = format {
            options.validate()?;
        }
        if let Format::Flat(flat) = format {
            flat.codec.validate_size(document.width, document.height)?;
        }
        let reservation = if format == Format::Project {
            anyhow::ensure!(
                copy && !self.has_pending_region_edit()
                    && self.documents.active_session.editing.stroke.is_none(),
                "현재 편집을 마친 뒤 복제 저장해 주세요."
            );
            project::check_destination(&path)?;
            // The snapshot shares pixel buffers. Store gates encoding memory
            // separately and never composites a project into a flat image.
            0
        } else {
            let bytes_per_pixel = if matches!(
                format,
                Format::Flat(Flat { codec: Codec::WebP, .. })
            ) {
                32
            } else {
                16
            };
            u64::from(document.width)
                * u64::from(document.height)
                * bytes_per_pixel
                + 8 * 1024 * 1024
        };
        // Exporting must not discard Undo just to find temporary memory.
        anyhow::ensure!(
            self.can_reserve_pixel_headroom(reservation),
            "내보내기에 필요한 메모리가 부족합니다. 다른 그림을 닫은 뒤 다시 시도해 주세요."
        );
        let expected = if format == Format::Project {
            None
        } else {
            Fingerprint::read(&path)?
        };
        let snapshot = document.clone();
        let source = snapshot.clone();
        let target = path.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let (sender, receiver) = mpsc::sync_channel(1);
        let repaint = ctx.clone();
        let thread = std::thread::Builder::new()
            .name("parfait-file-output".into())
            .spawn(move || {
                let result = write_output(
                    target, source, format, options, expected, stop,
                )
                .map_err(|error| format!("{error:#}"));
                let _ = sender.send(result);
                repaint.request_repaint();
            })?;
        self.exports.pending = Some(ExportJob {
            snapshot,
            copy,
            reserved_bytes: reservation,
            path,
            format,
            cancel,
            receiver,
            thread: Some(thread),
        });
        ctx.request_repaint();
        Ok(())
    }
    pub(crate) fn poll_exports(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.exports.pending else {
            return;
        };
        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
                return;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("내보내기 작업이 예기치 않게 종료되었습니다.".into())
            }
        };
        let job = self.exports.pending.take().unwrap();
        let action = if job.copy { "복제 저장" } else { "내보내기" };
        let format = job.format.label();
        // Cancellation can arrive after the atomic rename but before polling.
        // A committed file must still be reported as successfully saved.
        match result {
            Ok(()) => {
                self.notice = Some(format!(
                    "{format} {action} 완료 · {}",
                    job.path.display()
                ));
            }
            Err(_) if job.cancel.load(Ordering::Acquire) => {
                self.notice = Some(format!(
                    "{format} {action} 취소 · 작업 그림은 유지됩니다."
                ));
            }
            Err(error) => {
                self.error = Some(format!("{format} {action} 실패 · {error}"))
            }
        }
    }
    pub(crate) fn export_preview_pending(&self) -> bool {
        self.exports.dialog.as_ref().is_some_and(|d| d.preview.pending())
    }
    pub(crate) fn export_ui(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.exports.pending {
            egui::Area::new(egui::Id::new("export_progress"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18., -42.))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(format!(
                                "{} {}",
                                job.format.label(),
                                if job.cancel.load(Ordering::Acquire) {
                                    "취소하는 중…"
                                } else if job.copy {
                                    "복제 저장 중…"
                                } else {
                                    "내보내는 중…"
                                }
                            ));
                            if ui
                                .add_enabled(
                                    !job.cancel.load(Ordering::Acquire),
                                    egui::Button::new("취소"),
                                )
                                .clicked()
                            {
                                job.cancel.store(true, Ordering::Release);
                            }
                        });
                    });
                });
        }
        let Some(mut dialog) = self.exports.dialog.take() else {
            return;
        };
        if self.documents.active_key() != Some(dialog.owner) {
            return;
        }
        let (accept, cancel) =
            dialog.controls(ctx, &self.documents.active_session.document);
        if cancel {
            return;
        }
        if accept
            && let Some(path) = rfd::FileDialog::new()
                .add_filter(dialog.format.label(), dialog.extensions())
                .set_file_name(
                    dialog
                        .filename(&self.documents.active_session.document.name),
                )
                .guarded(ctx)
                .save_file()
        {
            match self.queue_output(
                path,
                dialog.format,
                dialog.options,
                dialog.copy,
                ctx,
            ) {
                Ok(()) => return,
                Err(error) => self.error = Some(error.to_string()),
            }
        }
        self.exports.dialog = Some(dialog);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_cancelled_and_changed_targets_preserve_existing_export() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("image.png");
        std::fs::write(&path, b"original").unwrap();
        let expected = Fingerprint::read(&path).unwrap();
        let stop = AtomicBool::new(false);
        assert!(
            atomic_write(&path, expected.clone(), &stop, |file| {
                file.write_all(b"partial")?;
                anyhow::bail!("encoding failed")
            })
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        stop.store(true, Ordering::Release);
        assert!(
            atomic_write(&path, expected.clone(), &stop, |file| {
                file.write_all(b"new")?;
                Ok(())
            })
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        stop.store(false, Ordering::Release);
        std::fs::write(&path, b"changed outside").unwrap();
        assert!(
            atomic_write(&path, expected, &stop, |file| {
                file.write_all(b"new")?;
                Ok(())
            })
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"changed outside");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn async_png_captures_original_pixels_without_marking_later_edits_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(3, 2);
        app.documents.active_session.document.layers[1].pixels =
            Arc::new([200, 10, 40, 255].repeat(6));
        let expected =
            app.documents.active_session.document.composite_for_export();
        let path = dir.path().join("image.png");
        let ctx = egui::Context::default();
        app.queue_export(
            path.clone(),
            Format::Png,
            psd::Options::default(),
            &ctx,
        )
        .unwrap();
        assert!(
            !app.dialog_open(),
            "An export must leave drawing input available"
        );
        app.documents.active_session.document.layers[1].pixels =
            Arc::new([20, 200, 60, 255].repeat(6));
        app.documents.active_session.document.touch();
        let modified = app.documents.active_session.document.clone();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while app.exports.pending.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.poll_exports(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(image::open(&path).unwrap().to_rgba8().as_raw(), &expected);
        assert!(
            app.documents.active_session.document.same_edit_state(&modified)
        );
        assert!(app.documents.active_session.project.is_none());
    }
    #[test]
    fn export_preflight_preserves_sources_and_undo_when_memory_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(2, 2);
        let path = dir.path().join("owned.png");
        std::fs::write(&path, b"original source").unwrap();
        app.documents.active_session.project = Some(path.clone());
        let ctx = egui::Context::default();
        assert!(
            app.queue_export(
                path.clone(),
                Format::Png,
                psd::Options::default(),
                &ctx
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"original source");
        app.edit(|doc| doc.layers[1].opacity = 0.5);
        app.undo();
        assert!(app.documents.active_session.history.can_redo());
        app.documents.retained_limit = 0;
        let before = app.documents.active_session.document.clone();
        assert!(
            app.queue_export(
                dir.path().join("new.png"),
                Format::Png,
                psd::Options::default(),
                &ctx
            )
            .is_err()
        );
        assert!(app.exports.pending.is_none());
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert!(!dir.path().join("new.png").exists());
        assert!(app.documents.active_session.history.can_redo());
    }
    #[test]
    fn export_guards_keep_dialog_options_pending_jobs_and_history_intact() {
        use crate::shortcuts::Command;
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(2, 2);
        app.edit(|doc| doc.layers[1].opacity = 0.5);
        app.undo();
        let before = app.documents.active_session.document.clone();
        let state = app.documents.active_session.history.state_id();
        let ctx = egui::Context::default();
        let owner = app.documents.active_session.key;
        let commands = [
            Command::ExportPng,
            Command::SaveCopyBmp,
            Command::SaveCopyTiff,
            Command::SaveCopyTarga,
            Command::SaveCopyWebP,
            Command::ExportBmp,
            Command::ExportTiff,
            Command::ExportTarga,
            Command::ExportWebP,
            Command::SaveCopyProject,
            Command::SaveCopyPng,
            Command::SaveCopyJpeg,
            Command::ExportJpeg,
            Command::ExportPsd,
            Command::ExportPsdFlattened,
        ];
        for blocker in 0..6 {
            app.settings.about_open = blocker == 0;
            app.workspace.resizing = blocker == 1;
            app.workspace.dragging =
                (blocker == 2).then_some(crate::workspace::Palette::Color);
            if blocker == 3 {
                app.documents.active_session.editing.stroke =
                    Some(parfait_core::Stroke::begin(
                        &mut app.documents.active_session.document,
                        parfait_core::Brush {
                            opacity: 0.,
                            ..Default::default()
                        },
                        parfait_core::Point { x: 1., y: 1., pressure: 1. },
                    ));
            }
            if blocker == 4 {
                app.exports.dialog = Some(ExportDialog {
                    preview: Default::default(),
                    keys: Default::default(),
                    owner,
                    copy: false,
                    initial_layered: false,
                    options: psd::Options {
                        layered: false,
                        include_drafts: true,
                    },
                    format: Format::Jpeg(JpegOptions {
                        quality: 37,
                        background: [3, 6, 9],
                    }),
                });
            }
            let (_sender, receiver) = mpsc::channel();
            if blocker == 5 {
                app.exports.pending = Some(ExportJob {
                    snapshot: before.clone(),
                    copy: false,
                    reserved_bytes: 1234,
                    path: dir.path().join("pending.jpg"),
                    format: Format::Jpeg(JpegOptions::default()),
                    cancel: Arc::new(AtomicBool::new(false)),
                    receiver,
                    thread: None,
                });
            }
            let during = app.documents.active_session.document.clone();
            for command in commands {
                assert!(
                    app.command_disabled_reason(command).is_some(),
                    "{command:?}/{blocker}"
                );
                // Both dispatch paths must return before opening an OS picker
                // or replacing an in-progress export dialog.
                app.execute_command(command, &ctx);
                app.execute_command_for(owner, command, &ctx);
                assert!(
                    app.documents
                        .active_session
                        .document
                        .same_edit_state(&during)
                );
                assert_eq!(
                    app.documents.active_session.history.state_id(),
                    state
                );
                assert!(app.documents.active_session.history.can_redo());
                if blocker == 4 {
                    let dialog = app.exports.dialog.as_ref().unwrap();
                    assert_eq!(dialog.owner, owner);
                    assert!(dialog.options.include_drafts);
                    assert!(!dialog.options.layered);
                    assert!(
                        dialog.format
                            == Format::Jpeg(JpegOptions {
                                quality: 37,
                                background: [3, 6, 9]
                            })
                    );
                } else {
                    assert!(app.exports.dialog.is_none());
                }
                if blocker == 5 {
                    let job = app.exports.pending.as_ref().unwrap();
                    assert_eq!(job.reserved_bytes, 1234);
                    assert!(!job.cancel.load(Ordering::Acquire));
                    assert!(job.snapshot.same_edit_state(&before));
                    assert!(!job.path.exists());
                } else {
                    assert!(app.exports.pending.is_none());
                }
            }
            if blocker == 3 {
                assert!(app.documents.active_session.editing.stroke.is_some());
                app.documents.active_session.editing.stroke = None;
                app.documents.active_session.document = before.clone();
            }
            app.exports.dialog = None;
            app.exports.pending = None;
        }
        for command in commands {
            assert!(app.command_disabled_reason(command).is_none());
        }
    }
    #[test]
    fn psd_and_jpeg_commands_open_cancellable_export_choices() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(2, 2);
        let before = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        for command in [
            crate::shortcuts::Command::ExportPsd,
            crate::shortcuts::Command::ExportPsdFlattened,
            crate::shortcuts::Command::ExportJpeg,
        ] {
            app.execute_command(command, &ctx);
            assert_eq!(
                app.exports.dialog.as_ref().unwrap().options.layered,
                command == crate::shortcuts::Command::ExportPsd
            );
            for escape in [false, true] {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(960., 640.),
                        )),
                        events: if escape {
                            vec![egui::Event::Key {
                                key: egui::Key::Escape,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Default::default(),
                            }]
                        } else {
                            vec![]
                        },
                        ..Default::default()
                    },
                    |ui| app.export_ui(ui.ctx()),
                );
                output.textures_delta.clear();
            }
            assert!(app.exports.dialog.is_none());
            assert!(app.exports.pending.is_none());
            assert!(
                app.documents.active_session.document.same_edit_state(&before)
            );
        }
    }
}
