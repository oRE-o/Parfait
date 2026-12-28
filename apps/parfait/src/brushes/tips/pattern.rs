//! GIMP pattern v1, one tile as an editable coverage mask.
//! https://developer.gimp.org/core/standards/pat/
use super::{Result, ensure, masks, ui_text};
use anyhow::Context;
use parfait_storage::abr::Sample;

pub(super) fn read(
    data: &[u8],
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<(Sample, masks::Masks, Option<String>)> {
    check()?;
    ensure!(
        data.get(20..24) == Some(b"GPAT"),
        "GIMP PAT v1 파일을 선택하세요. Photoshop PAT는 지원하지 않습니다. 타일을 PNG로 저장해 가져오세요."
    );
    let field =
        |n: usize| u32::from_be_bytes(data[n..n + 4].try_into().unwrap());
    let (header, width, height, channels) =
        (field(0) as usize, field(8), field(12), field(16));
    ensure!(field(4) == 1, "GIMP PAT v1만 지원합니다.");
    ensure!(
        (1..=8192).contains(&width) && (1..=8192).contains(&height),
        "PAT 가로·세로는 1~8192px여야 합니다."
    );
    ensure!(
        (1..=4).contains(&channels),
        "PAT는 8비트 회색조·RGB와 선택적 알파만 지원합니다."
    );
    ensure!(
        (24..=4120).contains(&header),
        "PAT 헤더 길이가 올바르지 않습니다."
    );
    let size = width * height * channels;
    ensure!(
        data.len() == header + size as usize,
        "PAT 크기와 픽셀 수가 맞지 않습니다."
    );
    let name = std::str::from_utf8(&data[24..header])
        .context("PAT 이름은 UTF-8이어야 합니다.")?
        .trim_end_matches('\0')
        .trim();
    ensure!(
        !name.chars().any(char::is_control),
        "PAT 이름에 제어 문자가 있습니다."
    );
    let title = (!name.is_empty()).then(|| ui_text::display_name(name));
    *remaining = remaining
        .checked_sub(u64::from(size))
        .context("이미지 픽셀 데이터 합계는 최대 256 MiB입니다.")?;
    let body = &data[header..];
    // Read directly from the source instead of expanding to an RGBA buffer.
    let pixel = |x, y| {
        let offset = ((y * width + x) * channels) as usize;
        match &body[offset..offset + channels as usize] {
            &[v] => [v, v, v, 255],
            &[v, a] => [v, v, v, a],
            &[r, g, b] => [r, g, b, 255],
            &[r, g, b, a] => [r, g, b, a],
            _ => unreachable!(),
        }
    };
    let (sample, masks) = masks::from_pixels(width, height, pixel, check)?;
    Ok((sample, masks, title))
}
