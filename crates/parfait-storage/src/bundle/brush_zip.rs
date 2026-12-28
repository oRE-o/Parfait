//! General brush ZIPs are a flat stream of resources, never an extraction job.
use super::{MIB, safe_name, unpack};
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashSet,
    io::{Read, Seek, Write},
};
use zip::{ZipWriter, unstable::read::ZipIterable, write::SimpleFileOptions};

/// Only read explicitly recognized members. No recursion or external lookups.
/// A directory or integrity failure discards the caller's entire staged batch.
pub fn read<R: Read + Seek>(
    mut reader: R,
    check: &impl Fn() -> Result<()>,
    accept: impl Fn(&str) -> bool,
    mut visit: impl FnMut(&str, Vec<u8>) -> Result<()>,
) -> Result<usize> {
    ensure!(
        reader.seek(std::io::SeekFrom::End(0))? <= 128 * MIB,
        "ZIP은 최대 128 MiB입니다."
    );
    let mut archive = ZipIterable::try_new(reader, Default::default())
        .context("ZIP을 열 수 없습니다.")?;
    ensure!(archive.len() <= 1024, "ZIP 항목은 최대 1024개입니다.");
    let files = archive.files()?;
    let mut seen = HashSet::new();
    let mut remaining = 64 * MIB;
    let mut count = 0;
    let mut skipped = 0;
    while let Some(entry) = files.next() {
        check()?;
        let entry = entry?;
        let name = entry.name()?.into_owned();
        let path = name.strip_suffix('/').unwrap_or(&name);
        ensure!(
            safe_name(path) && !entry.is_symlink() && !entry.encrypted(),
            "ZIP에 잘못된 경로, 링크 또는 암호화된 항목이 있습니다."
        );
        ensure!(seen.insert(path.to_owned()), "ZIP 경로가 중복되었습니다.");
        if name.ends_with('/')
            || path.split('/').any(|p| p == "__MACOSX" || p.starts_with('.'))
        {
            continue;
        }
        if !accept(&name) {
            skipped += 1;
            continue;
        }
        count += 1;
        ensure!(count <= 128, "한 ZIP에서 최대 128개 파일을 읽을 수 있습니다.");
        let data=unpack(entry,files.reader_mut(),remaining.min(16*MIB))
            .with_context(||format!("{name} · ZIP 항목을 읽을 수 없습니다. 파일당 16 MiB, 합계 64 MiB까지 지원합니다."))?;
        remaining -= data.len() as u64;
        check()?;
        visit(&name, data)?;
    }
    ensure!(count > 0, "ZIP에 지원하는 브러시나 이미지가 없습니다.");
    Ok(skipped)
}

/// Write one member at a time. The caller owns cancellation and atomic commit.
pub fn write<W: Write + Seek>(
    target: W,
    count: usize,
    mut encode: impl FnMut(usize) -> Result<(String, Vec<u8>)>,
) -> Result<W> {
    ensure!((1..=64).contains(&count), "브러시를 1~64개 선택하세요.");
    let mut zip = ZipWriter::new(target);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for index in 0..count {
        let (name, bytes) = encode(index)?;
        ensure!(
            safe_name(&name)
                && !name.contains('/')
                && !name.starts_with('.')
                && bytes.len() <= MIB as usize,
            "브러시 파일 이름이나 크기가 올바르지 않습니다."
        );
        zip.start_file(format!("{:02}-{name}", index + 1), options)?;
        zip.write_all(&bytes)?;
    }
    Ok(zip.finish()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::bail;
    use std::io::Cursor;
    #[test]
    fn ordered_members_skip_junk_and_stop_on_cancellation() {
        let archive = write(Cursor::new(vec![]), 3, |i| {
            Ok((
                if i == 1 { "skip.txt" } else { "꽃.pbrush" }.into(),
                vec![i as u8],
            ))
        })
        .unwrap();
        let mut visited = vec![];
        let skipped = read(
            archive.clone(),
            &|| Ok(()),
            |s| s.ends_with(".pbrush"),
            |name, bytes| {
                visited.push((name.to_owned(), bytes));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(
            visited,
            [
                ("01-꽃.pbrush".into(), vec![0]),
                ("03-꽃.pbrush".into(), vec![2])
            ]
        );
        assert_eq!(skipped, 1);
        assert!(
            read(archive, &|| bail!("stop"), |_| true, |_, _| panic!())
                .is_err()
        );
        assert!(
            write(Cursor::new(vec![]), 1, |_| Ok(("../oops".into(), vec![])))
                .is_err()
        );
    }
    #[test]
    fn unsafe_paths_truncated_payloads_and_oversized_entries_fail() {
        let archive = |name: &str, bytes: &[u8]| {
            let mut z = ZipWriter::new(Cursor::new(vec![]));
            z.start_file(
                name,
                SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
            z.write_all(bytes).unwrap();
            z.finish().unwrap()
        };
        let reject = |a| {
            assert!(read(a, &|| Ok(()), |_| true, |_, _| panic!()).is_err())
        };
        for name in ["../bad.png", "/bad.abr", "C:/bad.png", "x\\bad.png"] {
            reject(archive(name, b"bad"));
        }
        let mut bad = archive("ink.png", b"CORRUPT");
        let start =
            bad.get_ref().windows(7).position(|s| s == b"CORRUPT").unwrap();
        bad.get_mut()[start] ^= 1;
        reject(bad.clone());
        bad.get_mut().truncate(12);
        reject(bad);
        reject(archive("huge.png", &vec![0; 16 * MIB as usize + 1]));
    }
}
