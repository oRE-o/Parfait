//! A bounded, serial opening queue shared by the picker and native file drops.
use crate::{app::Parfait, theme::ACCENT};
use eframe::egui::{self, Color32};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub(crate) enum Kind {
    Project,
    Image,
    Psd,
}
impl Kind {
    fn for_path(path: &Path) -> anyhow::Result<Self> {
        match path
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("parfait") => Ok(Self::Project),
            Some("psd") => Ok(Self::Psd),
            Some("png" | "jpg" | "jpeg") => Ok(Self::Image),
            _ => {
                anyhow::bail!("Parfait, PSD, PNG, JPEG 파일을 열 수 있습니다.")
            }
        }
    }
}
struct Request {
    path: PathBuf,
    kind: Kind,
}
#[derive(Default)]
pub(crate) struct FileOpens {
    pending: VecDeque<Request>,
}
impl FileOpens {
    pub(crate) fn cancel_waiting(&mut self) {
        self.pending.clear();
    }
}
impl Parfait {
    pub(crate) fn queue_artwork_files(
        &mut self,
        paths: Vec<PathBuf>,
    ) -> anyhow::Result<()> {
        let requests = paths
            .into_iter()
            .map(|path| Kind::for_path(&path).map(|kind| (path, kind)))
            .collect::<anyhow::Result<_>>()?;
        self.queue_typed_files(requests)
    }
    pub(crate) fn queue_recent_file(
        &mut self,
        path: PathBuf,
        kind: Kind,
    ) -> anyhow::Result<()> {
        self.queue_typed_files(vec![(path, kind)])
    }
    fn queue_typed_files(
        &mut self,
        paths: Vec<(PathBuf, Kind)>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.tabs.enabled,
            "여러 그림을 여는 작업 공간에서 사용할 수 있습니다."
        );
        anyhow::ensure!(
            !self.dialog_open(),
            "현재 편집 창을 마친 뒤 파일을 열어 주세요."
        );
        anyhow::ensure!(
            !self.workspace.resizing && self.workspace.dragging.is_none(),
            "팔레트 이동·크기 조절을 마쳐 주세요."
        );
        anyhow::ensure!(!paths.is_empty(), "열 파일을 선택해 주세요.");
        anyhow::ensure!(
            paths.len() + self.file_opens.pending.len()
                <= self.documents.max_tabs,
            "한 번에 최대 {}개 파일을 열 수 있습니다. 현재 열기 작업을 마친 뒤 다시 시도해 주세요.",
            self.documents.max_tabs
        );
        let mut requests: Vec<Request> = Vec::with_capacity(paths.len());
        // Validate the whole submission before changing the queue. Keep the
        // requested type when resolving an alias whose target has no extension.
        for (path, kind) in paths {
            anyhow::ensure!(
                path.as_os_str().len() <= 4096,
                "파일 경로가 너무 깁니다."
            );
            let path = crate::project_paths::allowed(
                &path,
                self.recovery_path.parent().unwrap(),
            )?;
            anyhow::ensure!(
                path.metadata()?.is_file(),
                "일반 그림 파일을 선택해 주세요."
            );
            if !requests
                .iter()
                .chain(self.file_opens.pending.iter())
                .any(|r| crate::project_paths::same_source(&r.path, &path))
            {
                requests.push(Request { path, kind });
            }
        }
        self.finish_stroke();
        self.finish_layer_edit();
        self.file_opens.pending.extend(requests);
        Ok(())
    }
    pub(crate) fn poll_artwork_opens(&mut self, ctx: &egui::Context) {
        if self.file_opens.pending.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if self.dialog_open()
            || self.image_import.reserved_bytes() != 0
            || self.psd_import.reserved_bytes() != 0
            || !self.tabs.pending.is_empty()
            || self.workspace.resizing
            || self.workspace.dragging.is_some()
        {
            return;
        }
        let request = self.file_opens.pending.pop_front().unwrap();
        let result = match request.kind {
            Kind::Project => self.open_project_from(request.path),
            Kind::Image => self.queue_image_import(request.path, false),
            Kind::Psd => self.queue_psd_import(request.path),
        };
        if let Err(error) = result {
            self.file_opens.cancel_waiting();
            self.error = Some(format!("파일 열기 실패: {error:#}"));
        }
    }
    pub(crate) fn file_drop_input(&mut self, ctx: &egui::Context) {
        let files = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        if files.is_empty() {
            return;
        }
        let paths =
            files.into_iter().map(|file| file.path().to_path_buf()).collect();
        let result = self.queue_artwork_files(paths);
        if let Err(error) = result {
            // A rejected drop must not replace or close an existing edit dialog.
            self.notice = Some(format!("파일을 열 수 없습니다: {error:#}"));
        }
    }
    pub(crate) fn file_open_ui(&mut self, ctx: &egui::Context) {
        if !self.file_opens.pending.is_empty() {
            egui::Area::new(egui::Id::new("file_open_queue"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-18., 42.))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "파일 열기 · {}개 대기",
                                self.file_opens.pending.len()
                            ));
                            if ui.button("대기 취소").clicked() {
                                self.file_opens.cancel_waiting();
                            }
                        });
                    });
                });
        }
        let count = ctx.input(|i| i.raw.hovered_files.len());
        if count == 0 {
            return;
        }
        let rect = ctx.content_rect().shrink(8.);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("file_drop_target"),
        ));
        painter.rect_filled(rect, 0., Color32::from_black_alpha(170));
        painter.rect_stroke(
            rect,
            0.,
            egui::Stroke::new(2., ACCENT),
            egui::StrokeKind::Inside,
        );
        let allowed = !self.dialog_open() && self.tabs.enabled;
        painter.text(
            rect.center() - egui::vec2(0., 14.),
            egui::Align2::CENTER_CENTER,
            if allowed {
                format!("{count}개 파일을 새 탭으로 열기")
            } else {
                "현재 편집 창을 마친 뒤 파일을 놓아 주세요".into()
            },
            egui::FontId::proportional(20.),
            Color32::WHITE,
        );
        painter.text(
            rect.center() + egui::vec2(0., 20.),
            egui::Align2::CENTER_CENTER,
            "Parfait · PSD · PNG · JPEG",
            egui::FontId::proportional(13.),
            Color32::LIGHT_GRAY,
        );
    }
}

#[cfg(test)]
mod tests;
