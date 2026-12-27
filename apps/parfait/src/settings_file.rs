//! Small user-selected settings files. Each caller owns its schema and size cap.
use anyhow::{Context, Result, ensure};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy)]
pub(crate) struct Format {
    pub extension: &'static str,
    pub limit_kib: usize,
}

impl Format {
    fn check(self, path: &Path) -> Result<()> {
        ensure!(
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(self.extension)),
            ".{} 파일을 선택하세요.",
            self.extension
        );
        Ok(())
    }
    fn size(self, len: usize) -> Result<()> {
        ensure!(
            len <= self.limit_kib * 1024,
            "{} KiB 이하의 설정 파일만 사용할 수 있습니다.",
            self.limit_kib
        );
        Ok(())
    }
    pub fn read<T: serde::de::DeserializeOwned>(
        self,
        path: &Path,
    ) -> Result<T> {
        self.check(path)?;
        ensure!(
            path.metadata().context("파일을 찾거나 열 수 없습니다.")?.is_file(),
            "일반 파일을 선택하세요."
        );
        let mut bytes = Vec::new();
        File::open(path)
            .context("파일을 열 수 없습니다.")?
            .take((self.limit_kib * 1024 + 1) as u64)
            .read_to_end(&mut bytes)
            .context("파일을 읽지 못했습니다.")?;
        self.size(bytes.len())?;
        serde_json::from_slice(&bytes).with_context(|| {
            format!(
                ".{} 파일 형식이 잘못되었거나 지원하지 않는 항목이 있습니다.",
                self.extension
            )
        })
    }
    pub fn save(
        self,
        mut path: PathBuf,
        data: &impl serde::Serialize,
    ) -> Result<()> {
        if path.extension().is_none() {
            path.set_extension(self.extension);
        }
        self.check(&path)?;
        ensure!(
            !path.try_exists()?,
            "이미 있는 파일입니다. 새 이름으로 저장하세요."
        );
        let bytes = serde_json::to_vec_pretty(data)?;
        self.size(bytes.len())?;
        crate::file_exports::write_small_export(&path, &bytes, false)
            .context("저장에 실패했습니다. 위치와 파일 이름을 확인하세요.")
    }
}
