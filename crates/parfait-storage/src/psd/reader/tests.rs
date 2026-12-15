use super::*;
use std::io::{Cursor, Write};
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
