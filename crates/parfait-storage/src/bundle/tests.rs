use super::*;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

fn manifest(paths: &[&str]) -> String {
    let mut s = format!(
        r#"<m:manifest xmlns:m="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><m:file-entry m:full-path="/" m:media-type="{BUNDLE}"/>"#
    );
    for path in paths {
        s.push_str(&format!(r#"<m:file-entry m:full-path="{path}"/>"#));
    }
    s + "</m:manifest>"
}
fn pack(xml: &str, files: &[(&str, &[u8])]) -> Cursor<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in
        files.iter().copied().chain([(MANIFEST, xml.as_bytes())])
    {
        zip.start_file(
            name,
            SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap()
}
#[test]
fn stream_listed_resources_only() {
    let doc = manifest(&[
        "brushes/A&amp;B.PNG",
        "brushes/1.gbr",
        "brushes/2.gih",
        "brushes/vector.svg",
        "patterns/tile.png",
        "patterns/spot.PAT",
        "patterns/invalid.gih",
    ]);
    let file = pack(
        &doc,
        &[
            ("brushes/1.gbr", b"a"),
            ("brushes/unlisted.png", b"b"),
            ("brushes/A&B.PNG", b"c"),
            ("patterns/tile.png", b"d"),
            ("brushes/2.gih", b"e"),
            ("patterns/spot.PAT", b"f"),
            ("patterns/invalid.gih", b"g"),
            ("patterns/unlisted.pat", b"h"),
        ],
    );
    let mut bytes = vec![];
    let skipped = read(file.clone(), &|| Ok(()), |_, data| {
        bytes.extend(data);
        Ok(())
    })
    .unwrap();
    assert_eq!(bytes, b"acdef");
    assert_eq!(skipped, 2);
    assert!(read(file, &|| bail!("cancel"), |_, _| panic!()).is_err());
}
#[test]
fn malformed_or_ambiguous_lists_do_not_import() {
    for xml in [
        manifest(&["brushes/../a.png"]),
        manifest(&["patterns/../a.pat"]),
        manifest(&["brushes/a.png", "brushes/a.png"]),
        manifest(&["brushes/missing.png"]),
        manifest(&["paintoppresets/ink.kpp"]),
        manifest(&["brushes/a.png"]).replace(BUNDLE, "other"),
        format!("<!DOCTYPE foo>{}", manifest(&["brushes/a.png"])),
        "<manifest>".into(),
    ] {
        assert!(
            read(
                pack(&xml, &[("brushes/a.png", b"a")]),
                &|| Ok(()),
                |_, _| panic!()
            )
            .is_err()
        );
    }
}
#[test]
fn reject_cut_archive_and_oversized_tip() {
    let doc = manifest(&["brushes/tip.png"]);
    let mut file =
        pack(&doc, &[("brushes/tip.png", &vec![0; 16 * 1024 * 1024 + 1])]);
    assert!(read(file.clone(), &|| Ok(()), |_, _| panic!()).is_err());
    file.get_mut().truncate(30);
    assert!(read(file, &|| Ok(()), |_, _| panic!()).is_err());
}

#[test]
fn corrupt_member_and_excess_count_are_rejected_before_visit() {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    archive.start_file("brushes/data.gbr", opts).unwrap();
    archive.write_all(b"FAKEPIXELS").unwrap();
    archive.start_file(MANIFEST, opts).unwrap();
    archive.write_all(manifest(&["brushes/data.gbr"]).as_bytes()).unwrap();
    let mut data = archive.finish().unwrap().into_inner();
    let pixel = data.windows(10).position(|v| v == b"FAKEPIXELS").unwrap();
    data[pixel] ^= 1;
    assert!(read(Cursor::new(data), &|| Ok(()), |_, _| panic!()).is_err());
    let paths: Vec<_> = (0..129).map(|i| format!("brushes/{i}.gbr")).collect();
    let refs: Vec<_> = paths.iter().map(String::as_str).collect();
    assert!(listed(manifest(&refs[..128]).as_bytes()).is_ok());
    assert!(listed(manifest(&refs).as_bytes()).is_err());
}
