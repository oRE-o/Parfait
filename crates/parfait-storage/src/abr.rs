//! Bounded, offline import of 8-bit sampled tips, independent of brush dynamics.
use crate::packbits::packbits;
use anyhow::{Result, bail, ensure};
use std::io::Read;

pub const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_PIXELS: usize = 64 * 1024 * 1024;
const MAX_TIPS: usize = 128;
const MAX_SIDE: usize = 8192;

pub struct Sample {
    pub index: usize,
    pub width: usize,
    pub height: usize,
    /// Centered coverage in a square, since the engine maps masks to a square.
    pub side: usize,
    pub mask: Vec<u8>,
}

pub struct Library {
    pub samples: Vec<Sample>,
    pub skipped: usize,
}

struct Input<'a>(&'a [u8]);
impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let Some((head, rest)) = self.0.split_at_checked(n) else {
            bail!("ABR 데이터가 잘렸습니다.");
        };
        self.0 = rest;
        Ok(head)
    }
    fn short(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn long(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn block(&mut self) -> Result<Input<'a>> {
        let size = self.long()? as usize;
        Ok(Input(self.take(size)?))
    }
}

fn sample(
    mut data: Input<'_>,
    index: usize,
    header: usize,
    budget: &mut usize,
    check: &impl Fn() -> Result<()>,
) -> Result<Option<Sample>> {
    data.take(header)?;
    let mut coord = || data.long().map(|v| i64::from(v as i32));
    let (top, left) = (coord()?, coord()?);
    let (height, width) = (coord()? - top, coord()? - left);
    let depth = data.short()?;
    let compression = data.take(1)?[0];
    let valid = 1..=MAX_SIDE as i64;
    if depth != 8
        || compression > 1
        || !valid.contains(&height)
        || !valid.contains(&width)
    {
        return Ok(None);
    }
    let (height, width) = (height as usize, width as usize);
    ensure!(
        width * height <= *budget,
        "ABR의 전체 픽셀 수가 한도를 넘습니다. 묶음을 나누어 주세요."
    );
    *budget -= width * height;
    let mut lengths =
        Input(if compression == 1 { data.take(height * 2)? } else { &[] });
    let mut row = vec![0; width];
    let longest = width.max(height);
    let side = longest.min(256);
    // Average the entire footprint of each output cell, including the
    // transparent margins of a non-square tip. No full-resolution allocation.
    let mut sums = vec![0u32; side * side];
    let x_offset = (longest - width) / 2;
    let y_offset = (longest - height) / 2;
    let columns: Vec<_> =
        (0..width).map(|x| (x + x_offset) * side / longest).collect();
    for y in 0..height {
        if y % 64 == 0 {
            check()?;
        }
        let pixels = if compression == 0 {
            data.take(width)?
        } else {
            packbits(data.take(lengths.short()? as usize)?, &mut row)?;
            &row
        };
        let start = (y + y_offset) * side / longest * side;
        for (&x, &alpha) in columns.iter().zip(pixels) {
            sums[start + x] += u32::from(alpha);
        }
    }
    let span = |i: usize| {
        ((i + 1) * longest).div_ceil(side) - (i * longest).div_ceil(side)
    };
    let mask: Vec<_> = sums
        .into_iter()
        .enumerate()
        .map(|(i, sum)| {
            let n = (span(i % side) * span(i / side)) as u32;
            ((sum + n / 2) / n) as u8
        })
        .collect();
    if mask.iter().all(|&v| v == 0) {
        return Ok(None);
    }
    Ok(Some(Sample { index, width, height, side, mask }))
}

/// Decode the sample table only. Descriptor and texture sections are opaque.
pub fn read(
    source: impl Read,
    check: impl Fn() -> Result<()>,
) -> Result<Library> {
    let mut bytes = Vec::new();
    check()?;
    source.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    let mut remaining = MAX_PIXELS;
    read_bytes(&bytes, &mut remaining, check)
}

/// Archive imports also bound the total pixels across multiple ABR members.
pub fn read_bytes(
    bytes: &[u8],
    remaining: &mut usize,
    check: impl Fn() -> Result<()>,
) -> Result<Library> {
    ensure!(bytes.len() <= MAX_BYTES, "ABR 파일은 최대 64 MiB입니다.");
    let mut input = Input(bytes);
    let (version, minor) = (input.short()?, input.short()?);
    let header = match (version, minor) {
        (6 | 10, 1) => 47,
        (6 | 10, 2) => 301,
        _ => bail!(
            "지원하지 않는 ABR 버전입니다. v6·v10 샘플 브러시를 사용하세요."
        ),
    };
    let mut budget = MAX_PIXELS.min(*remaining);
    let mut library = Library { samples: Vec::new(), skipped: 0 };
    let mut sections = 0;
    while !input.0.is_empty() {
        check()?;
        sections += 1;
        ensure!(
            sections <= 1024 && input.take(4)? == b"8BIM",
            "ABR 구역을 읽을 수 없습니다."
        );
        let kind = input.take(4)?;
        let mut table = input.block()?;
        if kind != b"samp" {
            continue;
        }
        while !table.0.is_empty() {
            check()?;
            let index = library.samples.len() + library.skipped + 1;
            ensure!(
                index <= MAX_TIPS,
                "한 ABR에 최대 128개까지 지원합니다. 묶음을 나누어 주세요."
            );
            let record = table.block()?;
            let padding = (4 - record.0.len() % 4) % 4;
            if !table.0.is_empty() {
                table.take(padding)?;
            }
            let before = budget;
            let result = sample(record, index, header, &mut budget, &check);
            *remaining -= before - budget;
            match result? {
                Some(tip) => library.samples.push(tip),
                None => library.skipped += 1,
            }
        }
        // A file contains one sample table. Avoid interpreting trailing metadata.
        break;
    }
    ensure!(
        !library.samples.is_empty(),
        "사용할 수 있는 8비트 브러시 끝이 없습니다. 계산형 브러시와 16비트 팁은 지원하지 않습니다."
    );
    Ok(library)
}

#[cfg(test)]
mod tests;
