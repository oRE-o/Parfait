use super::*;
use std::io::{Cursor, Write};
fn alpha_resources(ids: &[u32], name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for (id, bytes) in [
        (1053u16, ids.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<_>>()),
        (1045, {
            let units: Vec<_> = name.encode_utf16().collect();
            let mut bytes = (units.len() as u32).to_be_bytes().to_vec();
            bytes.extend(units.iter().flat_map(|n| n.to_be_bytes()));
            bytes
        }),
    ] {
        out.extend(b"8BIM");
        u16be(&mut out, id);
        out.extend([0, 0]);
        block(&mut out, &bytes);
        if bytes.len() % 2 != 0 {
            out.push(0);
        }
    }
    out
}
#[test]
fn named_alpha_is_not_composite_transparency_and_ids_locate_other_alpha_slots()
{
    for compression in 0..=3 {
        for transparent in [false, true] {
            let mut out = b"8BPS".to_vec();
            u16be(&mut out, 1);
            out.extend([0; 6]);
            u16be(&mut out, if transparent { 5 } else { 4 });
            u32be(&mut out, 2);
            u32be(&mut out, 3);
            u16be(&mut out, 8);
            u16be(&mut out, 3);
            block(&mut out, &[]);
            let resources = alpha_resources(
                if transparent { &[7, 0] } else { &[7] },
                "영역 🖌",
            );
            block(&mut out, &resources);
            block(&mut out, &[]);
            let coverage = vec![0, 16, 64, 128, 200, 255];
            // Deliberately put the composite alpha AFTER the named alpha.
            let mut planes = vec![
                vec![127; 6],
                vec![127; 6],
                vec![127; 6],
                coverage.clone(),
            ];
            if transparent {
                planes.push(vec![128; 6]);
            }
            out.extend(encoded(&planes, 3, compression));
            let mut remaining = 30;
            let composite =
                read_composite(&mut Cursor::new(&out), &mut remaining, || {
                    false
                })
                .unwrap();
            let imported = read(&mut Cursor::new(out), || false).unwrap();
            let doc = imported.merged.unwrap();
            assert_eq!(doc.layers.len(), 2);
            assert_eq!(composite.layers.len(), 1);
            assert_eq!(composite.layers[0].pixels, doc.layers[0].pixels);
            assert_eq!(remaining, if transparent { 0 } else { 6 });
            let l = &doc.layers[1];
            assert_eq!(l.kind, LayerKind::Selection);
            assert_eq!(l.name, "영역 🖌");
            assert!(!l.visible && l.parent.is_none());
            assert_eq!(
                (0..6)
                    .map(|i| l.mask.as_ref().unwrap().coverage.value(i))
                    .collect::<Vec<_>>(),
                coverage
            );
            assert_eq!(
                &doc.layers[0].pixels[..4],
                if transparent {
                    &[0, 0, 0, 128]
                } else {
                    &[127, 127, 127, 255]
                }
            );
            assert_eq!(doc.active, 0);
            assert!(doc.validate() && doc.selection.is_none());
            assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
        }
    }
}
#[test]
fn alpha_coverage_tracks_original_canvas_inside_expanded_layered_import() {
    for compression in 0..=3 {
        let mut bytes = fixture(0, -1, -1, false);
        bytes.truncate(bytes.len() - 50); // Replace the RAW four-channel cache.
        bytes[12..14].copy_from_slice(&5u16.to_be_bytes());
        let resources = alpha_resources(&[9], "Region");
        bytes[30..34].copy_from_slice(&(resources.len() as u32).to_be_bytes());
        bytes.splice(34..34, resources);
        let values: Vec<_> = (0..12).map(|i| i * 20).collect();
        bytes.extend(encoded(
            &[
                vec![80; 12],
                vec![120; 12],
                vec![160; 12],
                vec![255; 12],
                values.clone(),
            ],
            4,
            compression,
        ));
        let imported = read(&mut Cursor::new(bytes), || false).unwrap();
        let layered = imported.layered.unwrap();
        let merged = imported.merged.unwrap();
        assert_eq!(imported.origin, [1, 1]);
        assert_eq!([layered.width, layered.height], [5, 4]);
        let coverage =
            &layered.layers.last().unwrap().mask.as_ref().unwrap().coverage;
        for y in 0..4 {
            for x in 0..5 {
                let expected = if x > 0 && y > 0 {
                    values[(y - 1) * 4 + x - 1]
                } else {
                    0
                };
                assert_eq!(coverage.value(y * 5 + x), expected);
            }
        }
        let coverage = &merged.layers[1].mask.as_ref().unwrap().coverage;
        assert_eq!(
            (0..12).map(|i| coverage.value(i)).collect::<Vec<_>>(),
            values
        );
        assert_eq!(layered.active, 0);
        assert!(layered.validate() && merged.validate());
    }
}
#[test]
fn merged_transparency_tag_and_alpha_budgets_do_not_change_artwork_layers() {
    let mut bytes = fixture(0, 0, 0, false);
    bytes[42..44].copy_from_slice(&1i16.to_be_bytes());
    let n = u32::from_be_bytes(bytes[34..38].try_into().unwrap());
    bytes[34..38].copy_from_slice(&(n + 12).to_be_bytes());
    let end = bytes.len() - 50;
    bytes.splice(end..end, *b"8BIMMtrn\0\0\0\0");
    let doc = read(&mut Cursor::new(bytes), || false).unwrap().merged.unwrap();
    assert_eq!(doc.layers.len(), 1);
    assert_eq!(doc.layers[0].pixels[3], 255);

    let mut state = State {
        warnings: Vec::new(),
        editable: true,
        check_cache: false,
        merged_valid: true,
    };
    let meta = channels::Metadata::default();
    assert!(
        channels::prepare(&meta, 56, Some(3), 4096 * 4096, 0, &mut state)
            .is_empty()
    );
    assert!(state.warnings.iter().any(|s| s.contains("메모리")));
    let saved = channels::prepare(&meta, 4, None, 1, 0, &mut state);
    let layers = (0..64)
        .map(|i| {
            let mut l = layer(i);
            l.pixels = Arc::new(vec![1; 4]);
            l
        })
        .collect();
    let mut doc = document(1, 1, layers).unwrap();
    let before = doc.clone();
    let mut retained = 0;
    channels::attach(
        &mut doc,
        &saved,
        [1, 1],
        [0, 0],
        &mut retained,
        &mut state,
        &|| Ok(()),
    )
    .unwrap();
    assert!(doc.same_edit_state(&before));
    assert!(state.warnings.iter().any(|s| s.contains("레이어 수")));
    let mut doc = Document::new(2, 2);
    let before = doc.clone();
    retained = 384 * 1024 * 1024 - 3;
    channels::attach(
        &mut doc,
        &saved,
        [1, 1],
        [1, 1],
        &mut retained,
        &mut state,
        &|| Ok(()),
    )
    .unwrap();
    assert!(doc.same_edit_state(&before));
    retained = 0;
    assert!(
        channels::attach(
            &mut doc,
            &saved,
            [1, 1],
            [1, 1],
            &mut retained,
            &mut state,
            &|| anyhow::bail!("cancelled")
        )
        .is_err()
    );
    assert!(doc.same_edit_state(&before));
    // A corrupt bounded name cannot consume the following resource or pixels.
    let mut input =
        Input { inner: Cursor::new(vec![0, 0, 16, 1]), pos: 0, end: 4 };
    assert!(
        channels::Metadata::default()
            .resource(1045, &mut input, &mut state)
            .is_err()
    );
}
fn u16be(out: &mut Vec<u8>, value: u16) {
    out.extend(value.to_be_bytes());
}
fn u32be(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_be_bytes());
}
fn block(out: &mut Vec<u8>, data: &[u8]) {
    u32be(out, data.len() as u32);
    out.extend(data);
}
fn packed(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in bytes.chunks(128) {
        out.push(part.len() as u8 - 1);
        out.extend(part);
    }
    out
}
fn encoded(planes: &[Vec<u8>], width: usize, compression: u16) -> Vec<u8> {
    let mut out = Vec::new();
    u16be(&mut out, compression);
    match compression {
        0 => {
            for p in planes {
                out.extend(p);
            }
        }
        1 => {
            let rows: Vec<_> = planes
                .iter()
                .flat_map(|p| p.chunks(width).map(packed))
                .collect();
            for r in &rows {
                u16be(&mut out, r.len() as u16);
            }
            for r in rows {
                out.extend(r);
            }
        }
        2 | 3 => {
            let mut zip = flate2::write::ZlibEncoder::new(
                Vec::new(),
                flate2::Compression::fast(),
            );
            for p in planes {
                for r in p.chunks(width) {
                    let mut row = r.to_vec();
                    if compression == 3 {
                        for i in (1..row.len()).rev() {
                            row[i] = row[i].wrapping_sub(row[i - 1]);
                        }
                    }
                    zip.write_all(&row).unwrap();
                }
            }
            out.extend(zip.finish().unwrap());
        }
        _ => unreachable!(),
    }
    out
}
fn fixture(compression: u16, left: i32, top: i32, special: bool) -> Vec<u8> {
    // A 3×2 layer in a 4×3 document. This independent public-format fixture
    // exercises signed offsets, mask origin/default/inversion and all codecs.
    let planes = [
        vec![20, 40, 60, 80, 100, 120],
        vec![30; 6],
        vec![200; 6],
        vec![128, 255, 0, 64, 255, 200],
    ];
    let mask = vec![0, 80, 160, 255, 200, 40];
    let data: Vec<_> = planes
        .iter()
        .chain(std::iter::once(&mask))
        .map(|p| encoded(std::slice::from_ref(p), 3, compression))
        .collect();
    let mut rec = Vec::new();
    for n in [top, left, top + 2, left + 3] {
        rec.extend(n.to_be_bytes());
    }
    u16be(&mut rec, 5);
    for (id, p) in [0i16, 1, 2, -1, -2].into_iter().zip(&data) {
        rec.extend(id.to_be_bytes());
        u32be(&mut rec, p.len() as u32);
    }
    rec.extend(b"8BIMnorm");
    rec.extend([255, 0, 0, 0]);
    let mut extra = Vec::new();
    let mut mask_record = Vec::new();
    for n in [0i32, 0, 2, 3] {
        mask_record.extend(n.to_be_bytes());
    }
    mask_record.extend([255, 1 | 4, 0, 0]);
    block(&mut extra, &mask_record);
    block(&mut extra, &[]);
    extra.extend([3, b'r', b'g', b'b']);
    if special {
        extra.extend(b"8BIMlfx2");
        block(&mut extra, &[0; 8]);
    }
    block(&mut rec, &extra);
    let mut info = Vec::new();
    info.extend((-1i16).to_be_bytes());
    info.extend(rec);
    for p in data {
        info.extend(p);
    }
    if info.len() % 2 != 0 {
        info.push(0);
    }
    let mut layers = Vec::new();
    block(&mut layers, &info);
    block(&mut layers, &[]);
    let mut out = b"8BPS".to_vec();
    u16be(&mut out, 1);
    out.extend([0; 6]);
    u16be(&mut out, 4);
    u32be(&mut out, 3);
    u32be(&mut out, 4);
    u16be(&mut out, 8);
    u16be(&mut out, 3);
    block(&mut out, &[]);
    block(&mut out, &[]);
    block(&mut out, &layers);
    // Stored compatibility RGB over white with opaque alpha. It intentionally
    // differs from editable layers, so callers must see the comparison warning.
    out.extend(encoded(
        &[vec![80; 12], vec![120; 12], vec![160; 12], vec![255; 12]],
        4,
        compression,
    ));
    out
}
#[test]
fn all_compressions_preserve_signed_bounds_masks_and_merged_preview() {
    for compression in 0..=3 {
        let mut cursor = Cursor::new(fixture(compression, -1, -1, false));
        let imported = read(&mut cursor, || false).unwrap();
        let doc = imported.layered.unwrap();
        assert_eq!((doc.width, doc.height), (5, 4));
        assert_eq!(imported.origin, [1, 1]);
        assert!(doc.validate());
        let layer = &doc.layers[0];
        assert_eq!(&layer.pixels[..4], &[20, 30, 200, 128]);
        assert_eq!(&layer.pixels[8..12], &[60, 30, 200, 0]);
        let mask = layer.mask.as_ref().unwrap();
        assert!(mask.enabled);
        assert_eq!(mask.coverage.value(0), 255);
        assert_eq!(mask.coverage.value(1), 175);
        assert_eq!(mask.coverage.value(4 * 5 - 1), 0);
        assert_eq!(
            &imported.merged.unwrap().layers[0].pixels[..4],
            &[80, 120, 160, 255]
        );
        assert!(!imported.warnings.is_empty());
    }
}
#[test]
fn layered_writer_roundtrip_keeps_folders_unicode_masks_flags_and_pixels() {
    let mut source = Document::new_with_paper(3, 2);
    source.layers[1].name = "한글 🖌".into();
    source.layers[1].pixels = Arc::new([20, 70, 120, 128].repeat(6));
    source.layers[1].mask =
        Some(LayerMask { enabled: true, coverage: MaskCoverage::Uniform(128) });
    source.group_layers_in_folder(1 << 1, "폴더".into()).unwrap();
    let mut bytes = Vec::new();
    crate::psd::write(
        &source,
        &mut bytes,
        crate::psd::Options { layered: true, include_drafts: true },
        || false,
    )
    .unwrap();
    let imported = read(&mut Cursor::new(bytes), || false).unwrap();
    let actual = imported.layered.unwrap();
    assert!(actual.validate());
    assert_eq!(
        actual.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(),
        source.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>()
    );
    let child = actual.layers.iter().find(|l| l.name == "한글 🖌").unwrap();
    let parent = actual.layers.iter().find(|l| l.name == "폴더").unwrap();
    assert_eq!(child.parent, Some(parent.id));
    assert_eq!(child.mask.as_ref().unwrap().coverage.value(4), 128);
    assert_eq!(actual.composite(), source.composite());
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
}
#[test]
fn unsupported_effects_offer_only_real_merged_pixels_and_bad_inputs_are_rejected()
 {
    let imported =
        read(&mut Cursor::new(fixture(1, 0, 0, true)), || false).unwrap();
    assert!(imported.layered.is_none());
    assert!(imported.merged.is_some());
    assert!(!imported.warnings.is_empty());
    // Pascal resource names include their length byte in even padding; 255
    // must not overflow in debug builds or change the following section offset.
    let mut named = fixture(0, 0, 0, false);
    let mut resource = b"8BIM".to_vec();
    u16be(&mut resource, 1039);
    resource.push(255);
    resource.extend([b'n'; 255]);
    block(&mut resource, &[]);
    named[30..34].copy_from_slice(&(resource.len() as u32).to_be_bytes());
    named.splice(34..34, resource);
    assert!(
        read(&mut Cursor::new(named), || false)
            .unwrap()
            .warnings
            .iter()
            .any(|s| s.contains("ICC"))
    );
    let mut legacy = fixture(0, 0, 0, false);
    let index = legacy.windows(4).position(|s| s == b"\x03rgb").unwrap();
    legacy[index + 1..index + 4].copy_from_slice(&[0xc2, 0xa9, b'r']);
    let imported = read(&mut Cursor::new(legacy), || false).unwrap();
    assert_eq!(imported.layered.unwrap().layers[0].name, "¬©r");
    let bytes = fixture(2, 0, 0, false);
    assert!(read(&mut Cursor::new(&bytes), || true).is_err());
    for length in [0, 25, 40, bytes.len() - 3] {
        assert!(read(&mut Cursor::new(&bytes[..length]), || false).is_err());
    }
    let mut bad = bytes.clone();
    bad[22..24].copy_from_slice(&16u16.to_be_bytes());
    assert!(read(&mut Cursor::new(bad), || false).is_err());
    let mut bad = bytes;
    bad[34..38].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(read(&mut Cursor::new(bad), || false).is_err());
    let mut out = [0; 3];
    assert!(packbits(&[5, 1], &mut out).is_err());
    assert!(packbits(&[254, 9, 0, 1], &mut out).is_err());
    let mut zipped = flate2::write::ZlibEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    );
    zipped.write_all(&[1; 100]).unwrap();
    let bytes = zipped.finish().unwrap();
    assert!(
        rows(bytes.as_slice(), 2, 2, 2, 1, &|| Ok(()), |_, _, _| {}).is_err()
    );
}

#[test]
fn composite_only_uses_stored_pixels_and_bounds_each_decode() {
    for compression in 0..=3 {
        let data = fixture(compression, -1, -1, false);
        let mut remaining = 48;
        let doc =
            read_composite(&mut Cursor::new(&data), &mut remaining, || false)
                .unwrap();
        assert_eq!((doc.width, doc.height), (4, 3));
        assert_eq!(doc.layers.len(), 1);
        assert_eq!(*doc.layers[0].pixels, [80, 120, 160, 255].repeat(12));
        assert_eq!(remaining, 0);
        assert!(
            read_composite(&mut Cursor::new(&data), &mut remaining, || false)
                .is_err()
        );
        let mut remaining = 48;
        let times = std::cell::Cell::new(0);
        assert!(
            read_composite(&mut Cursor::new(&data), &mut remaining, || {
                times.set(times.get() + 1);
                times.get() == 4
            })
            .is_err()
        );
        assert_eq!(remaining, 0);
        let mut remaining = 48;
        assert!(
            read_composite(
                &mut Cursor::new(&data[..data.len() - 7]),
                &mut remaining,
                || false
            )
            .is_err()
        );
        assert_eq!(remaining, 0);
    }
    let mut data = fixture(0, 0, 0, false);
    data[12..14].copy_from_slice(&5u16.to_be_bytes());
    data[14..18].copy_from_slice(&4096u32.to_be_bytes());
    data[18..22].copy_from_slice(&4096u32.to_be_bytes());
    let mut remaining = u64::MAX;
    let result =
        read_composite(&mut Cursor::new(&data), &mut remaining, || false);
    assert!(result.err().unwrap().to_string().contains("64 MiB"));
    assert_eq!(remaining, u64::MAX);
}

#[test]
fn composite_only_never_falls_back_to_layers_or_invalid_cache() {
    let data = fixture(0, 0, 0, false);
    let mut missing = data.clone();
    missing.truncate(data.len() - 50);
    let mut flagged = data;
    let mut version = b"8BIM".to_vec();
    u16be(&mut version, 1057);
    version.extend([0, 0]);
    block(&mut version, &[0, 0, 0, 1, 0]);
    version.push(0);
    flagged[30..34].copy_from_slice(&(version.len() as u32).to_be_bytes());
    flagged.splice(34..34, version);
    for bytes in [missing, flagged] {
        let mut remaining = 48;
        assert!(
            read(&mut Cursor::new(&bytes), || false).unwrap().layered.is_some()
        );
        let result =
            read_composite(&mut Cursor::new(&bytes), &mut remaining, || false);
        assert!(result.err().unwrap().to_string().contains("통합 이미지"));
        assert_eq!(remaining, 48);
    }
}
