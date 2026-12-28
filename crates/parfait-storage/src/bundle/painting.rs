//! Saved projections only. Ignore XML contents, links, thumbnails and layers.
//! https://www.openraster.org/baseline/file-layout-spec.html
//! https://docs.krita.org/en/general_concepts/file_formats/file_kra.html
//! https://pronom.nationalarchives.gov.uk/fmt/999
use super::{MIB, safe_name, unpack};
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashSet,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use zip::{CompressionMethod, unstable::read::ZipIterable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Painting {
    OpenRaster,
    Krita,
}

impl Painting {
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        if ext.eq_ignore_ascii_case("ora") {
            Some(Self::OpenRaster)
        } else if ext.eq_ignore_ascii_case("kra") {
            Some(Self::Krita)
        } else {
            None
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenRaster => "ORA",
            Self::Krita => "KRA",
        }
    }

    /// Return encoded PNG bytes. The caller must bound and validate the pixel
    /// decode separately. No other image is substituted for a missing projection.
    pub fn composite(
        self,
        mut reader: impl Read + Seek,
        check: &impl Fn() -> Result<()>,
    ) -> Result<Vec<u8>> {
        check()?;
        ensure!(
            reader.seek(SeekFrom::End(0))? <= 128 * MIB,
            "ORA·KRA 작업 파일은 최대 128 MiB입니다."
        );
        let (mime, descriptor) = match self {
            Self::OpenRaster => ("image/openraster", "stack.xml"),
            Self::Krita => ("application/x-krita", "maindoc.xml"),
        };
        let mut archive = ZipIterable::try_new(reader, Default::default())
            .context("ORA·KRA 파일 구조를 읽지 못했습니다.")?;
        ensure!(
            archive.len() <= 4096,
            "작업 파일 내부 항목이 4096개를 넘습니다."
        );
        let mut seen = HashSet::new();
        let mut has_descriptor = false;
        let mut has_mime = false;
        let files = archive.files()?;
        while let Some(entry) = files.next() {
            check()?;
            let entry = entry?;
            let name = entry.name()?.into_owned();
            let path = name.strip_suffix('/').unwrap_or(&name);
            ensure!(
                safe_name(path) && !entry.is_symlink() && !entry.encrypted(),
                "작업 파일에 잘못된 경로, 링크 또는 암호화된 항목이 있습니다."
            );
            ensure!(
                seen.insert(path.to_owned()),
                "작업 파일에 중복 경로가 있습니다."
            );
            if name == "mimetype" {
                has_mime = true;
                if self == Self::OpenRaster {
                    ensure!(
                        entry.header_start() == 0
                            && entry.compression() == CompressionMethod::Stored,
                        "OpenRaster 파일의 첫 항목은 압축하지 않은 mimetype이어야 합니다."
                    );
                }
                ensure!(
                    unpack(entry, files.reader_mut(), 64)? == mime.as_bytes(),
                    "{} 파일 형식과 확장자가 일치하지 않습니다.",
                    self.label()
                );
            } else if name == descriptor {
                has_descriptor = entry.is_file() && entry.size() > 0;
            }
        }
        ensure!(
            has_mime && has_descriptor,
            "{} 문서 정보가 없습니다. mimetype과 {descriptor}를 확인하세요.",
            self.label()
        );
        ensure!(
            seen.contains("mergedimage.png"),
            "저장된 통합 이미지가 없습니다. 통합 이미지가 포함된 ORA·KRA 또는 PNG로 저장하세요."
        );
        let files = archive.files()?;
        while let Some(entry) = files.next() {
            check()?;
            let entry = entry?;
            if entry.name()? == "mergedimage.png" {
                let data = unpack(entry, files.reader_mut(), 32 * MIB)
                    .context("통합 PNG를 읽을 수 없습니다. 최대 32 MiB까지 지원합니다.")?;
                check()?;
                ensure!(
                    data.starts_with(b"\x89PNG\r\n\x1a\n"),
                    "통합 이미지가 PNG가 아닙니다."
                );
                return Ok(data);
            }
        }
        anyhow::bail!("작업 파일을 읽는 중에 통합 이미지가 변경되었습니다.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::{ZipWriter, write::SimpleFileOptions};

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
    fn pack(files: &[(&str, &[u8])]) -> Cursor<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, data) in files {
            let method = if name == "mimetype" {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            };
            zip.start_file(
                name,
                SimpleFileOptions::default().compression_method(method),
            )
            .unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap()
    }

    #[test]
    fn reads_only_the_root_composite_and_checks_identity_and_cancel() {
        for (format, mime, xml) in [
            (Painting::OpenRaster, "image/openraster", "stack.xml"),
            (Painting::Krita, "application/x-krita", "maindoc.xml"),
        ] {
            let source = pack(&[
                ("mimetype", mime.as_bytes()),
                (xml, br#"<image src="file:///never-read"/>"#),
                ("other/mergedimage.png", b"other"),
                ("preview.png", b"thumbnail"),
                ("mergedimage.png", PNG),
            ]);
            assert_eq!(
                format.composite(source.clone(), &|| Ok(())).unwrap(),
                PNG
            );
            let wrong = if format == Painting::OpenRaster {
                Painting::Krita
            } else {
                Painting::OpenRaster
            };
            assert!(wrong.composite(source.clone(), &|| Ok(())).is_err());
            let n = std::cell::Cell::new(0);
            assert!(
                format
                    .composite(source, &|| {
                        n.set(n.get() + 1);
                        ensure!(n.get() < 4, "cancelled");
                        Ok(())
                    })
                    .is_err()
            );
        }
    }

    #[test]
    fn rejects_disguised_missing_unsafe_and_oversized_entries() {
        let read = |file| Painting::OpenRaster.composite(file, &|| Ok(()));
        let base: [(&str, &[u8]); 2] =
            [("mimetype", b"image/openraster"), ("stack.xml", b"<image/>")];
        let projection = ("mergedimage.png", PNG);
        assert!(read(pack(&[projection, base[0], base[1]])).is_err());
        assert!(read(pack(&[base[0], projection])).is_err());
        assert!(
            read(pack(&[("mimetype/", b""), base[1], projection])).is_err()
        );
        assert!(
            read(pack(&[base[0], base[1], ("Thumbnails/thumbnail.png", PNG)]))
                .is_err()
        );
        assert!(
            read(pack(&[base[0], base[1], ("mergedimage.png", b"wrong")]))
                .is_err()
        );
        assert!(
            read(pack(&[base[0], base[1], projection, ("../unsafe", b"skip")]))
                .is_err()
        );
        let mut data = pack(&[base[0], base[1], projection]).into_inner();
        let last = data.windows(4).rposition(|b| b == b"PK\x01\x02").unwrap();
        data[last + 24..last + 28]
            .copy_from_slice(&(32 * 1024 * 1024 + 1u32).to_le_bytes());
        assert!(read(Cursor::new(data)).is_err());
    }
}
