//! Portable RGB tables. ACT indices are read as colors, not transparency.
//! https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/
//! JASC-PAL 0100: https://p2infohouse.org/ref/33/32014.pdf#page=330
use super::{Ink, exchange::Pages, hex_text};
use anyhow::{Context, Result, ensure};
use std::fmt::Write;

pub(super) fn act(data: &[u8]) -> Result<Pages> {
    let count = match data.len() {
        768 => 256,
        772 => {
            let count = u16::from_be_bytes([data[768], data[769]]);
            let alpha = u16::from_be_bytes([data[770], data[771]]);
            ensure!(
                (1..=256).contains(&count),
                "ACT 색상 수는 1~256이어야 합니다."
            );
            ensure!(
                alpha == u16::MAX || alpha < count,
                "ACT 투명색 번호가 범위를 벗어납니다."
            );
            usize::from(count)
        }
        _ => anyhow::bail!("ACT 파일 길이는 768 또는 772바이트여야 합니다."),
    };
    let mut pages = Pages::default();
    for rgb in data[..count * 3].chunks_exact(3) {
        pages.push([rgb[0], rgb[1], rgb[2]])?;
    }
    Ok(pages)
}

pub(super) fn encode_act(colors: &[Ink]) -> Vec<u8> {
    let mut data = Vec::with_capacity(772);
    for color in colors {
        data.extend(color);
    }
    data.resize(768, 0);
    data.extend((colors.len() as u16).to_be_bytes());
    data.extend(u16::MAX.to_be_bytes());
    data
}

pub(super) fn jasc(text: &str) -> Result<Pages> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    ensure!(
        lines.next() == Some("JASC-PAL") && lines.next() == Some("0100"),
        "텍스트 형식의 JASC-PAL 0100만 지원합니다."
    );
    let count = lines.next().context("PAL 색상 수가 없습니다.")?.trim();
    ensure!(
        count.bytes().all(|b| b.is_ascii_digit()),
        "PAL 색상 수를 확인하세요."
    );
    let count: usize = count.parse().context("PAL 색상 수를 확인하세요.")?;
    ensure!((1..=256).contains(&count), "PAL 색상 수는 1~256이어야 합니다.");
    let mut pages = Pages::default();
    for i in 0..count {
        let line = lines.next().context("PAL 색상 수보다 행이 적습니다.")?;
        let mut parts = line.split_ascii_whitespace();
        let mut rgb = [0; 3];
        for c in &mut rgb {
            *c = parts
                .next()
                .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|s| s.parse().ok())
                .with_context(|| {
                    format!("{}행의 RGB 값을 확인하세요. 범위 0~255", i + 4)
                })?;
        }
        ensure!(
            parts.next().is_none(),
            "{}행에는 RGB 값 세 개만 필요합니다.",
            i + 4
        );
        pages.push(rgb)?;
    }
    ensure!(
        lines.all(|s| s.trim().is_empty()),
        "PAL 색상 수보다 행이 많습니다."
    );
    Ok(pages)
}

pub(super) fn encode_jasc(colors: &[Ink]) -> Result<Vec<u8>> {
    let mut text = format!("JASC-PAL\r\n0100\r\n{}\r\n", colors.len());
    for [r, g, b] in colors {
        write!(text, "{r} {g} {b}\r\n")?;
    }
    Ok(text.into_bytes())
}

pub(super) fn hex(text: &str) -> Result<Pages> {
    let mut pages = Pages::default();
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let rgb =
            crate::color_settings::parse_hex(line).with_context(|| {
                format!("{}행에 RRGGBB 또는 #RRGGBB 한 색만 입력하세요.", i + 1)
            })?;
        pages.push(rgb)?;
    }
    Ok(pages)
}

pub(super) fn encode_hex(colors: &[Ink]) -> Result<Vec<u8>> {
    let mut text = String::new();
    for &ink in colors {
        writeln!(text, "{}", hex_text(ink).trim_start_matches('#'))?;
    }
    Ok(text.into_bytes())
}
