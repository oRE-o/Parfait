//! Local painting archives and resource bundles. Never extract paths to disk.
//! https://docs.krita.org/en/reference_manual/resource_management.html
use anyhow::{Context, Result, bail, ensure};
use quick_xml::{Reader, XmlVersion, events::Event};
use std::{
    collections::HashSet,
    io::{Read, Seek},
};
use zip::{ZipReadOptions, read::ZipFileEntry, unstable::read::ZipIterable};

pub mod brush_zip;
pub mod painting;
const MIB: u64 = 1024 * 1024;
const MANIFEST: &str = "META-INF/manifest.xml";
const BUNDLE: &str = "application/x-krita-resourcebundle";

fn safe_name(name: &str) -> bool {
    name.len() <= 1024
        && !name.contains(['\\', ':'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn listed(data: &[u8]) -> Result<(HashSet<String>, usize)> {
    let mut xml = Reader::from_str(std::str::from_utf8(data)?);
    xml.config_mut().expand_empty_elements = true;
    let (mut root, mut kind, mut depth) = (false, false, 0usize);
    let mut names = HashSet::new();
    let mut skipped = 0;
    loop {
        match xml.read_event()? {
            Event::Start(e) => {
                if depth == 0 {
                    ensure!(
                        !root && e.local_name().as_ref() == b"manifest",
                        "Krita 목록이 올바르지 않습니다."
                    );
                    root = true;
                }
                depth += 1;
                ensure!(depth <= 16, "목록 구조가 너무 깊습니다.");
                if depth != 2 || e.local_name().as_ref() != b"file-entry" {
                    continue;
                }
                let (mut path, mut media) = (None, None);
                for (i, attr) in e.attributes().enumerate() {
                    ensure!(i < 32, "목록 속성이 너무 많습니다.");
                    let attr = attr?;
                    let value = match attr.key.local_name().as_ref() {
                        b"full-path" => &mut path,
                        b"media-type" => &mut media,
                        _ => continue,
                    };
                    ensure!(value.is_none(), "목록 속성이 중복되었습니다.");
                    *value = Some(
                        attr.normalized_value(XmlVersion::Implicit1_0)?
                            .into_owned(),
                    );
                }
                let path = path.context("목록에 경로가 없습니다.")?;
                if path == "/" {
                    ensure!(
                        !kind && media.as_deref() == Some(BUNDLE),
                        "Krita 자원 묶음이 아닙니다."
                    );
                    kind = true;
                } else if path.starts_with("brushes/")
                    || path.starts_with("patterns/")
                {
                    ensure!(
                        safe_name(&path) && names.len() < 128,
                        "브러시·패턴 경로가 잘못되었거나 128개를 넘습니다."
                    );
                    ensure!(
                        names.insert(path),
                        "브러시·패턴이 목록에 중복되었습니다."
                    );
                }
            }
            Event::End(_) => {
                depth = depth.checked_sub(1).context("잘못된 목록입니다.")?
            }
            Event::DocType(_) => bail!("목록에서 DTD를 사용할 수 없습니다."),
            Event::Eof => break,
            _ => {}
        }
    }
    ensure!(depth == 0 && kind, "Krita 자원 목록이 없거나 잘렸습니다.");
    names.retain(|path| {
        let supported = path.rsplit_once('.').is_some_and(|(_, ext)| {
            let formats: &[&str] = if path.starts_with("patterns/") {
                &["png", "pat"]
            } else {
                &["png", "gbr", "gih"]
            };
            formats.iter().any(|kind| ext.eq_ignore_ascii_case(kind))
        });
        skipped += usize::from(!supported);
        supported
    });
    ensure!(
        !names.is_empty(),
        "PNG·GBR·GIH 브러시 또는 PNG·GIMP PAT 패턴이 없습니다. KPP 프리셋은 지원하지 않습니다."
    );
    Ok((names, skipped))
}

fn unpack<R: Read + Seek>(
    entry: ZipFileEntry<'_>,
    reader: &mut R,
    limit: u64,
) -> Result<Vec<u8>> {
    let size = entry.size();
    ensure!(
        entry.is_file()
            && !entry.encrypted()
            && size <= limit
            && entry.compressed_size() <= limit + 65536,
        "암호화된 파일, 링크 또는 크기 제한을 초과한 항목입니다."
    );
    let mut data = Vec::with_capacity(size as usize);
    let file = entry.with_reader(
        reader,
        ZipReadOptions::default().enforce_header_consistency(true),
    )?;
    file.take(size + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 == size, "압축을 푼 크기가 맞지 않습니다.");
    Ok(data)
}

/// Stream one listed tip at a time in archive order. Returns the number of
/// unsupported brush resources. The caller stages results until this succeeds.
pub fn read<R: Read + Seek>(
    mut reader: R,
    check: &impl Fn() -> Result<()>,
    mut visit: impl FnMut(&str, Vec<u8>) -> Result<()>,
) -> Result<usize> {
    ensure!(
        reader.seek(std::io::SeekFrom::End(0))? <= 128 * MIB,
        "묶음은 최대 128 MiB입니다."
    );
    let mut archive = ZipIterable::try_new(reader, Default::default())
        .context("Krita 묶음을 읽을 수 없습니다.")?;
    ensure!(archive.len() <= 4096, "묶음 항목은 최대 4096개입니다.");
    let mut seen = HashSet::new();
    let mut list = None;
    let files = archive.files()?;
    while let Some(entry) = files.next() {
        check()?;
        let entry = entry?;
        let name = entry.name()?.into_owned();
        ensure!(
            safe_name(name.strip_suffix('/').unwrap_or(&name))
                && !entry.is_symlink(),
            "묶음에 허용되지 않는 경로가 있습니다."
        );
        if name == MANIFEST {
            list = Some(listed(&unpack(entry, files.reader_mut(), MIB)?)?);
        }
        ensure!(seen.insert(name), "묶음 경로가 중복되었습니다.");
    }
    let (mut names, skipped) = list.context("Krita 자원 목록이 없습니다.")?;
    ensure!(
        names.is_subset(&seen),
        "목록의 브러시·패턴 파일이 묶음에 없습니다."
    );
    let mut remaining = 64 * MIB;
    let files = archive.files()?;
    while let Some(entry) = files.next() {
        check()?;
        let entry = entry?;
        let name = entry.name()?.into_owned();
        if names.remove(&name) {
            let data = unpack(entry, files.reader_mut(), remaining.min(16*MIB))
                .with_context(|| {
                    format!("{name} · 팁당 16 MiB, 압축 해제 합계 64 MiB까지 지원합니다.")
                })?;
            remaining -= data.len() as u64;
            check()?;
            visit(&name, data)?;
        }
    }
    ensure!(names.is_empty(), "읽는 중에 묶음이 변경되었습니다.");
    Ok(skipped)
}

#[cfg(test)]
mod tests;
