//! Flatten each displayed APNG frame into independent brush mask choices.
//! https://www.w3.org/TR/png-3/#animated-png
use super::{Item, Source, formats, masks};
use anyhow::{Context, Result, bail, ensure};
use png::{BlendOp, ColorType, DisposeOp};
use std::io::Cursor;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const MIB: u64 = 1024 * 1024;

// Do not search compressed pixels or text for chunk names. A static PNG
// leaves this path at IDAT and keeps its full-resolution sheet workflow.
pub(super) fn animated(data: &[u8]) -> bool {
    let Some(mut chunks) = data.strip_prefix(SIGNATURE) else { return false };
    while chunks.len() >= 12 {
        match &chunks[4..8] {
            b"acTL" => return true,
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        let len = word(chunks) as usize;
        if len > chunks.len() - 12 {
            break;
        }
        chunks = &chunks[len + 12..];
    }
    false
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes[..4].try_into().unwrap())
}

// Preflight the count before the decoder adds a possible separate poster.
// A stream declaring fewer frames than it contains must not silently succeed.
fn count(data: &[u8]) -> Result<usize> {
    let mut chunks =
        data.strip_prefix(SIGNATURE).context("PNG 헤더가 없습니다.")?;
    let mut declared = None;
    let mut actual = 0;
    while chunks.len() >= 12 {
        let len = word(chunks) as usize;
        ensure!(len <= chunks.len() - 12, "APNG 청크가 잘렸습니다.");
        match &chunks[4..8] {
            b"acTL" => {
                ensure!(declared.is_none() && len == 8, "APNG 제어 정보 오류");
                let n = word(&chunks[8..]) as usize;
                ensure!(
                    (1..=formats::MAX_TIPS).contains(&n),
                    "APNG는 1~128프레임만 지원합니다."
                );
                declared = Some(n);
            }
            b"fcTL" => {
                actual += 1;
                ensure!(
                    len == 26 && actual <= formats::MAX_TIPS,
                    "APNG 프레임 정보 오류"
                );
            }
            b"IEND" => {
                ensure!(len == 0 && chunks.len() == 12, "APNG 끝 표시 오류");
                ensure!(declared == Some(actual), "APNG 프레임 수가 다릅니다.");
                return Ok(actual);
            }
            _ => {}
        }
        chunks = &chunks[len + 12..];
    }
    bail!("APNG 끝 표시가 없습니다.")
}

// Source-over on straight 8-bit samples. Keep alpha unrounded until the
// final division so that very faint marks retain their color.
fn over(dst: [u8; 4], src: [u8; 4]) -> [u8; 4] {
    let a = u32::from(src[3]);
    if a == 0 {
        return dst;
    }
    let back = u32::from(dst[3]) * (255 - a);
    let coverage = a * 255 + back;
    let color = |i: usize| {
        ((u32::from(src[i]) * a * 255
            + u32::from(dst[i]) * back
            + coverage / 2)
            / coverage) as u8
    };
    [color(0), color(1), color(2), ((coverage + 127) / 255) as u8]
}

pub(super) fn read(
    data: &[u8],
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<(Vec<Item>, usize)> {
    check()?;
    ensure!(data.len() as u64 <= 16 * MIB, "APNG는 최대 16 MiB입니다.");
    let n = count(data)?;
    let mut options = png::DecodeOptions::default();
    options.set_skip_ancillary_crc_failures(false);
    options.set_ignore_adler32(false);
    let mut decoder =
        png::Decoder::new_with_options(Cursor::new(data), options);
    decoder.set_limits(png::Limits { bytes: 16 * 1024 * 1024 });
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::EXPAND);
    let header = decoder.read_header_info()?;
    let (w, h) = (header.width, header.height);
    ensure!(w <= 2048 && h <= 2048, "APNG 각 변은 최대 2048 px입니다.");
    ensure!(
        header.bit_depth != png::BitDepth::Sixteen,
        "APNG를 채널당 8비트로 저장하세요."
    );
    let mut reader = decoder.read_info()?;
    ensure!(
        reader.info().animation_control.map(|c| c.num_frames as usize)
            == Some(n),
        "APNG 제어 정보를 확인하세요."
    );
    let poster = reader.info().frame_control.is_none();
    let pixels = (w * h) as usize;
    let cost = pixels as u64 * 4 * (n as u64 + u64::from(poster));
    ensure!(cost <= 64 * MIB, "APNG 전체 프레임이 64 MiB를 넘습니다.");
    *remaining = remaining
        .checked_sub(cost)
        .context("누적 이미지 용량을 초과했습니다.")?;
    let mut buf = vec![0; pixels * 4];
    if poster {
        reader.next_frame(&mut buf)?;
    }
    let mut canvas = vec![[0u8; 4]; pixels];
    let mut items = Vec::new();
    let base = stem.trim().chars().take(25).collect::<String>();
    let base = if base.is_empty() { "APNG" } else { &base };
    for index in 1..=n {
        check()?;
        let out = reader.next_frame(&mut buf)?;
        let fc = reader
            .info()
            .frame_control
            .context("APNG 프레임 제어 정보가 없습니다.")?;
        ensure!(
            out.width == fc.width
                && out.height == fc.height
                && fc.width <= w
                && fc.height <= h
                && fc.x_offset <= w - fc.width
                && fc.y_offset <= h - fc.height,
            "APNG 프레임 위치가 잘못되었습니다."
        );
        let channels = out.color_type.samples();
        let row_start = |y: u32| ((fc.y_offset + y) * w + fc.x_offset) as usize;
        let previous =
            (fc.dispose_op == DisposeOp::Previous).then(|| canvas.clone());
        for y in 0..fc.height {
            check()?;
            let row = row_start(y);
            for x in 0..fc.width as usize {
                let p = &buf[y as usize * out.line_size + x * channels..];
                let src = match out.color_type {
                    ColorType::Rgba => [p[0], p[1], p[2], p[3]],
                    ColorType::Rgb => [p[0], p[1], p[2], 255],
                    ColorType::GrayscaleAlpha => [p[0], p[0], p[0], p[1]],
                    ColorType::Grayscale => [p[0], p[0], p[0], 255],
                    ColorType::Indexed => {
                        bail!("APNG 팔레트를 변환하지 못했습니다.")
                    }
                };
                let dst = &mut canvas[row + x];
                *dst = if fc.blend_op == BlendOp::Source {
                    src
                } else {
                    over(*dst, src)
                };
            }
        }
        if let Some((sample, choices)) =
            masks::cell(w, h, |x, y| canvas[(y * w + x) as usize], check)?
        {
            let mut item = formats::make_item(
                Source::Apng,
                format!("{base} {index:02}"),
                filename,
                sample,
                None,
                Some(choices),
            );
            item.source_info = Some(
                format!("APNG · {index} / {n} 프레임 · {w} × {h} px").into(),
            );
            items.push(item);
        }
        if let Some(saved) = previous {
            canvas = saved;
        } else if fc.dispose_op == DisposeOp::Background {
            for y in 0..fc.height {
                let start = row_start(y);
                canvas[start..start + fc.width as usize].fill([0; 4]);
            }
        }
    }
    reader.finish()?;
    ensure!(!items.is_empty(), "APNG에 칠할 모양이 없습니다.");
    let skipped = n - items.len();
    Ok((items, skipped))
}
