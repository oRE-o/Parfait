//! Validate format-specific metadata before allocating a full image.
use super::*;
use image::DynamicImage;
use tiff::tags::Tag;

pub(super) fn inspect(
    bytes: &[u8],
    path: &Path,
) -> anyhow::Result<(ImageFormat, bool)> {
    let format = image::guess_format(bytes).ok();
    match format {
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Bmp) => {}
        Some(ImageFormat::Tiff) => {
            return Ok((ImageFormat::Tiff, tiff_alpha(bytes)?));
        }
        Some(ImageFormat::WebP) => check_webp(bytes)?,
        // Targa has no mandatory signature. An alias in Recent can point to
        // an extensionless file. Only accept a fully checked Targa header.
        None if path
            .extension()
            .is_none_or(|ext| ext.eq_ignore_ascii_case("tga")) =>
        {
            check_targa(bytes)?;
            return Ok((ImageFormat::Tga, false));
        }
        _ => anyhow::bail!(
            "PNG, JPEG, BMP, TIFF, Targa, WebP 이미지를 선택해 주세요."
        ),
    }
    Ok((format.unwrap(), false))
}

fn check_targa(bytes: &[u8]) -> anyhow::Result<()> {
    let message = "지원하지 않거나 손상된 Targa입니다. RGB 또는 회색조 TGA를 선택해 주세요.";
    ensure!(
        bytes.len() >= 18 && bytes[1] == 0 && bytes[17] & 0xc0 == 0,
        message
    );
    let depth = bytes[16];
    ensure!(
        matches!(
            (bytes[2], depth, bytes[17] & 15),
            (2 | 10, 16, 0 | 1)
                | (2 | 10, 24, 0)
                | (2 | 10, 32, 0 | 8)
                | (3 | 11, 8, 0)
                | (3 | 11, 16, 8)
        ),
        message
    );
    let w = u16::from_le_bytes([bytes[12], bytes[13]]);
    let h = u16::from_le_bytes([bytes[14], bytes[15]]);
    check_dimensions(w.into(), h.into())?;
    let mut remaining = usize::from(w) * usize::from(h);
    let mut start = 18 + usize::from(bytes[0]);
    let stride = usize::from(depth / 8);
    if bytes[2] < 8 {
        ensure!(start + remaining * stride <= bytes.len(), message);
    } else {
        // The decoder clamps an overlong RLE packet to the image bounds.
        while remaining != 0 {
            let packet = *bytes.get(start).context(message)?;
            let pixels = usize::from(packet & 127) + 1;
            start += 1 + stride * if packet & 128 == 0 { pixels } else { 1 };
            ensure!(pixels <= remaining && start <= bytes.len(), message);
            remaining -= pixels;
        }
    }
    Ok(())
}

fn tiff_alpha(bytes: &[u8]) -> anyhow::Result<bool> {
    let mut reader = tiff::decoder::Decoder::new(Cursor::new(bytes))
        .context("TIFF 헤더를 읽지 못했습니다.")?;
    ensure!(
        !reader.more_images(),
        "여러 페이지가 있는 TIFF입니다. 필요한 페이지를 별도 이미지로 저장해 주세요."
    );
    let (w, h) = reader.dimensions()?;
    check_dimensions(w, h)?;
    // ImageSourceData may contain an editable layer stack.
    ensure!(
        reader
            .image_ifd()
            .find_entry(Tag::from_u16_exhaustive(37724))
            .is_none(),
        "레이어 정보가 있는 TIFF입니다. 통합 이미지를 저장하거나 레이어를 유지한 PSD로 가져와 주세요."
    );
    let channels = match reader.colortype()? {
        tiff::ColorType::Gray(1 | 8 | 16) => 1,
        tiff::ColorType::RGB(8 | 16) => 3,
        tiff::ColorType::RGBA(8 | 16) => 4,
        _ => anyhow::bail!("RGB 또는 회색조 8·16비트 TIFF를 선택해 주세요."),
    };
    let samples =
        reader.find_tag_unsigned::<u16>(Tag::SamplesPerPixel)?.unwrap_or(1);
    let extras = reader
        .find_tag_unsigned_vec::<u16>(Tag::ExtraSamples)?
        .unwrap_or_default();
    ensure!(
        samples == channels
            && (extras.is_empty()
                || channels == 4 && matches!(extras.as_slice(), [1 | 2])),
        "추가 채널이 있는 TIFF입니다. RGB와 투명도만 남긴 사본을 선택해 주세요."
    );
    Ok(extras == [1])
}

// TIFF ExtraSamples=1 stores premultiplied RGB. Convert before reducing
// 16-bit channels so translucent edges keep their original brightness.
pub(super) fn straighten(image: &mut DynamicImage) -> anyhow::Result<()> {
    fn convert<T: Copy + Into<u64> + TryFrom<u64>>(data: &mut [T], max: u64) {
        for [r, g, b, a] in data.as_chunks_mut::<4>().0 {
            let alpha = (*a).into();
            if alpha != 0 && alpha != max {
                for channel in [r, g, b] {
                    let value = ((*channel).into() * max + alpha / 2) / alpha;
                    if let Ok(v) = T::try_from(value.min(max)) {
                        *channel = v;
                    }
                }
            }
        }
    }
    match image {
        DynamicImage::ImageRgba8(img) => convert(img.as_mut(), 255),
        DynamicImage::ImageRgba16(img) => convert(img.as_mut(), 65535),
        _ => anyhow::bail!("TIFF 투명도 채널을 해석할 수 없습니다."),
    }
    Ok(())
}

fn check_webp(bytes: &[u8]) -> anyhow::Result<()> {
    // Reject invalid EXIF lengths before orientation() requests the chunk.
    // VP8X canvas dimensions alone do not bound the nested lossy VP8 frame.
    let message = "WebP 파일 크기 또는 이미지 정보가 올바르지 않습니다.";
    let animation =
        "애니메이션 WebP입니다. 원하는 프레임을 정지 이미지로 저장해 주세요.";
    let size =
        |b: &[u8]| u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
    ensure!(bytes.len() >= 20 && size(bytes) == bytes.len() - 8, message);
    let mut rest = &bytes[12..];
    let mut frame = false;
    while !rest.is_empty() {
        ensure!(rest.len() >= 8, message);
        let len = size(rest);
        let data = &rest[8..];
        ensure!(len <= data.len(), message);
        match &rest[..4] {
            b"ANIM" | b"ANMF" => anyhow::bail!(animation),
            b"VP8X" => {
                ensure!(len == 10, message);
                ensure!(data[0] & 2 == 0, animation);
            }
            b"VP8 " | b"VP8L" => {
                ensure!(!frame, message);
                frame = true;
                if &rest[..4] == b"VP8 " {
                    ensure!(len >= 10, message);
                    let dim = |i| {
                        u32::from(
                            u16::from_le_bytes([data[i], data[i + 1]]) & 0x3fff,
                        )
                    };
                    check_dimensions(dim(6), dim(8))?;
                }
            }
            _ => {}
        }
        rest = data.get(len + len % 2..).context(message)?;
    }
    ensure!(frame, message);
    Ok(())
}
