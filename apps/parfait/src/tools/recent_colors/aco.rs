//! Photoshop ACO. The two sections describe the same colors. Verify both
//! at source precision before reducing the RGB values to the editor's 8 bits.
use super::{Ink, LIMIT, exchange::Pages, hex_text, sets::MAX_SETS};
use anyhow::{Result, ensure};
use std::io::Read;

fn word(data: &mut &[u8]) -> Result<u16> {
    let mut bytes = [0; 2];
    data.read_exact(&mut bytes)
        .map_err(|_| anyhow::anyhow!("ACO 파일이 중간에 끊겼습니다."))?;
    Ok(u16::from_be_bytes(bytes))
}

fn skip_name(data: &mut &[u8]) -> Result<()> {
    let len = (usize::from(word(data)?) << 16) | usize::from(word(data)?);
    ensure!(len <= data.len() / 2, "ACO 견본 이름 길이가 잘못되었습니다.");
    if len == 0 {
        return Ok(());
    }
    let (bytes, tail) = data.split_at(len * 2);
    let mut units =
        bytes.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    ensure!(
        units.next_back() == Some(0)
            && char::decode_utf16(units).all(|c| c.is_ok_and(|s| s != '\0')),
        "ACO 견본 이름이 손상되었습니다."
    );
    *data = tail;
    Ok(())
}

fn section(data: &mut &[u8], version: u16) -> Result<Vec<[u16; 3]>> {
    ensure!(matches!(version, 1 | 2), "ACO 버전 1과 2만 지원합니다.");
    let count = usize::from(word(data)?);
    ensure!(
        (1..=LIMIT * MAX_SETS).contains(&count),
        "ACO 견본 수가 허용 범위를 벗어납니다."
    );
    let mut inks = Vec::with_capacity(count);
    for index in 1..=count {
        ensure!(
            word(data)? == 0,
            "{index}번째 색이 RGB가 아닙니다. RGB 견본만 가져올 수 있습니다."
        );
        inks.push([word(data)?, word(data)?, word(data)?]);
        word(data)?; // Unused fourth component.
        if version == 2 {
            skip_name(data)?;
        }
    }
    Ok(inks)
}

pub(super) fn parse(mut data: &[u8]) -> Result<Pages> {
    let version = word(&mut data)?;
    let colors = section(&mut data, version)?;
    if version == 1 && !data.is_empty() {
        ensure!(
            word(&mut data)? == 2 && section(&mut data, 2)? == colors,
            "ACO의 두 버전에 기록된 색이 일치하지 않습니다."
        );
    }
    ensure!(data.is_empty(), "ACO 끝에 예상하지 못한 데이터가 있습니다.");
    let mut pages = Pages::default();
    for rgb in colors {
        pages.push(rgb.map(|c| ((u32::from(c) + 128) / 257) as u8))?;
    }
    Ok(pages)
}

pub(super) fn encode(colors: &[Ink]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut put = |v: u16| bytes.extend_from_slice(&v.to_be_bytes());
    for version in [1, 2] {
        put(version);
        put(colors.len() as u16);
        for &ink in colors {
            put(0);
            for channel in ink {
                put(u16::from(channel) * 257);
            }
            put(0);
            if version == 2 {
                let name = hex_text(ink);
                put(0);
                put((name.encode_utf16().count() + 1) as u16);
                for unit in name.encode_utf16() {
                    put(unit);
                }
                put(0);
            }
        }
    }
    bytes
}
