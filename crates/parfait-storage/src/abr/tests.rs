use super::*;

fn block(data: &[u8]) -> Vec<u8> {
    let mut out = (data.len() as u32).to_be_bytes().to_vec();
    out.extend(data);
    out
}
fn tip(
    header: usize,
    width: i32,
    height: i32,
    rle: u8,
    pixels: &[u8],
) -> Vec<u8> {
    let mut record = vec![0; header];
    for value in [-3, -2, height - 3, width - 2] {
        record.extend(value.to_be_bytes());
    }
    record.extend([0, 8, rle]);
    record.extend(pixels);
    let mut out = block(&record);
    out.resize(out.len().next_multiple_of(4), 0);
    out
}
fn library(version: u8, minor: u8, table: &[u8]) -> Vec<u8> {
    let mut file = vec![0, version, 0, minor];
    file.extend(b"8BIMdesc");
    file.extend(block(b"8BIMsamp"));
    file.extend(b"8BIMsamp");
    file.extend(block(table));
    file
}

#[test]
fn raw_and_packbits_tips_keep_index_and_bounds() {
    for (version, minor, header) in [(6, 1, 47), (6, 2, 301), (10, 2, 301)] {
        let mut table = tip(header, 3, 1, 0, &[0, 128, 255]);
        table.extend(tip(header, 1, 1, 0, &[0]));
        table.extend(tip(header, 2, 2, 1, &[0, 2, 0, 3, 255, 64, 1, 0, 255]));
        let file = library(version, minor, &table);
        let l = read(file.as_slice(), || Ok(())).unwrap();
        assert_eq!(l.skipped, 1);
        assert_eq!(l.samples.len(), 2);
        assert_eq!(l.samples[0].mask, [0, 0, 0, 0, 128, 255, 0, 0, 0]);
        assert_eq!(l.samples[1].index, 3);
        assert_eq!(l.samples[1].mask, [64, 64, 0, 255]);
    }
}
#[test]
fn bad_lengths_rows_floods_and_cancellation_do_not_yield_partial_imports() {
    let first = tip(47, 2, 1, 0, &[1, 2]);
    let file = library(6, 1, &first);
    for i in 0..file.len() {
        assert!(read(&file[..i], || Ok(())).is_err());
    }
    for bad in [
        tip(47, 2, 1, 1, &[0, 2, 254, 1]),
        tip(47, 2, 1, 0, &[1]),
        vec![255; 4],
        first.repeat(128),
    ] {
        let bytes = library(6, 1, &[first.as_slice(), &bad].concat());
        assert!(read(bytes.as_slice(), || Ok(())).is_err());
    }
    assert!(read(file.as_slice(), || bail!("cancel")).is_err());
    assert!(read(library(10, 3, &first).as_slice(), || Ok(())).is_err());
}
#[test]
fn large_sample_averages_coverage_without_stretching() {
    let file =
        library(10, 2, &tip(301, 512, 256, 0, &[0, 254].repeat(256 * 256)));
    let sample =
        read(file.as_slice(), || Ok(())).unwrap().samples.pop().unwrap();
    assert_eq!(sample.side, 256);
    assert_eq!(sample.mask[0], 0);
    assert_eq!(sample.mask[128 * 256], 127);
    assert_eq!(sample.mask.len(), 256 * 256);
}
