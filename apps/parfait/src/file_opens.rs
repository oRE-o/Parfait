//! A bounded, serial opening queue shared by the picker and native file drops.
use crate::app::Parfait;
use anyhow::Context;
use eframe::egui;
mod ui;
use crate::shortcuts::Command;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    time::Duration,
};

fn is_layout(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("playout"))
}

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
            Some(ext) if crate::image_import::EXTENSIONS.contains(&ext) => {
                Ok(Self::Image)
            }
            _ => {
                anyhow::bail!(
                    "Parfait · PSD · {} 파일을 열 수 있습니다.",
                    crate::image_import::FILTER
                )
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
    paused: bool,
}
impl FileOpens {
    pub(crate) fn waiting(&self) -> bool {
        !self.pending.is_empty()
    }
    pub(crate) fn cancel_waiting(&mut self) {
        self.pending.clear();
        self.paused = false;
    }
    fn pause_after_failure(&mut self) -> usize {
        self.paused = !self.pending.is_empty();
        self.pending.len()
    }
}
impl Parfait {
    pub(crate) fn queue_artwork_files(
        &mut self,
        paths: Vec<PathBuf>,
    ) -> anyhow::Result<()> {
        let requests = paths
            .into_iter()
            .map(|path| {
                Kind::for_path(&path)
                    .with_context(|| {
                        format!("파일 확인 실패: {}", path.display())
                    })
                    .map(|kind| (path, kind))
            })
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
            !self.workspace.resizing && !self.workspace.has_drag(),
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
            let path = (|| -> anyhow::Result<PathBuf> {
                let target = crate::project_paths::allowed(
                    &path,
                    self.recovery_path.parent().unwrap(),
                )?;
                anyhow::ensure!(
                    target.metadata()?.is_file(),
                    "일반 그림 파일을 선택해 주세요."
                );
                Ok(target)
            })()
            .with_context(|| format!("파일 확인 실패: {}", path.display()))?;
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
        if self.file_opens.pending.is_empty() || self.file_opens.paused {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if self.dialog_open()
            || self.image_import.reserved_bytes() != 0
            || self.psd_import.reserved_bytes() != 0
            || !self.tabs.pending.is_empty()
            || self.workspace.resizing
            || self.workspace.has_drag()
        {
            return;
        }
        let request = self.file_opens.pending.pop_front().unwrap();
        let result = match request.kind {
            Kind::Project => self.open_project_from(request.path.clone()),
            Kind::Image => self.queue_image_import(request.path.clone(), false),
            Kind::Psd => self.queue_psd_import(request.path.clone()),
        };
        if let Err(error) = result {
            self.fail_artwork_open(&request.path, &format!("{error:#}"));
        }
    }
    fn layout_drop_reason(&self, count: usize) -> Option<&'static str> {
        if count != 1 {
            return Some("배치 파일 하나만 따로 놓아 주세요.");
        }
        if !self.file_opens.pending.is_empty() || !self.tabs.pending.is_empty()
        {
            return Some("파일 열기를 마친 뒤 배치를 놓아 주세요.");
        }
        self.command_disabled_reason(Command::WorkspaceFiles)
    }

    pub(crate) fn file_drop_input(&mut self, ctx: &egui::Context) {
        let files = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        if files.is_empty() {
            return;
        }
        if files.iter().any(|f| crate::brushes::is_tip_file(f.path())) {
            if !files.iter().all(|f| crate::brushes::is_tip_file(f.path())) {
                self.notice=Some("그림과 브러시를 따로 놓아 주세요. 이미지를 팁으로 쓰려면 보조 도구에서 함께 가져오세요.".into());
                return;
            }
            let paths: Vec<_> =
                files.iter().map(|f| f.path().to_owned()).collect();
            self.start_tip_import(&paths, ctx);
            return;
        }
        if files.iter().any(|file| is_layout(file.path())) {
            if let Some(reason) = self.layout_drop_reason(files.len()) {
                self.notice = Some(reason.into());
                return;
            }
            self.execute_command(Command::WorkspaceFiles, ctx);
            if let Some(dialog) = self.layouts.dialog.as_mut() {
                dialog.preview_file(files[0].path(), ctx.content_rect());
            }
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
    pub(crate) fn fail_artwork_open(&mut self, path: &Path, reason: &str) {
        let remaining = self.file_opens.pause_after_failure();
        let hint = if remaining > 0 {
            format!(
                "\n\n나머지 {remaining}개 파일은 대기 중입니다. 이 창을 닫은 뒤 계속 열거나 대기를 취소할 수 있습니다."
            )
        } else {
            String::new()
        };
        self.error = Some(format!(
            "파일 열기 실패: {}\n{}\n{reason}{hint}",
            crate::ui_text::display_name(
                &path.file_name().unwrap_or_default().to_string_lossy()
            ),
            path.display()
        ));
    }
}

#[cfg(test)]
mod tests;
