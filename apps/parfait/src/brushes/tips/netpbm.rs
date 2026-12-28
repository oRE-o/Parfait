//! One Netpbm image per brush. See https://netpbm.sourceforge.net/doc/
//! The delimiter before raw data is significant. Even '#' can be a pixel.
use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, GrayAlphaImage, GrayImage, RgbImage, RgbaImage};
use std::path::Path;

pub(crate) const EXTENSIONS: &[&str] = &["pbm", "pgm", "ppm", "pam", "pnm"];

pub(super) fn label(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?;
    ["PBM", "PGM", "PPM", "PAM", "PNM"]
        .into_iter()
        .find(|s| ext.eq_ignore_ascii_case(s))
}

fn space(b: u8) -> bool {
    b.is_ascii_whitespace() || b == 11
}

fn skip(data: &mut &[u8]) {
    loop {
        match data.first() {
            Some(b'#') => {
                let end = data.iter().position(|b| matches!(b, b'\n' | b'\r'));
                *data = &data[end.unwrap_or(data.len())..];
            }
            Some(b) if space(*b) => *data = &data[1..],
            _ => break,
        }
    }
}

fn number(data: &mut &[u8]) -> Result<u32> {
    skip(data);
    let mut n = 0u32;
    let start = data.len();
    while let Some(&b) = data.first().filter(|b| b.is_ascii_digit()) {
        n = n
            .checked_mul(10)
            .and_then(|v| v.checked_add(u32::from(b - b'0')))
            .context("Netpbm 숫자가 너무 큽니다.")?;
        *data = &data[1..];
    }
    ensure!(
        start != data.len()
            && data.first().is_none_or(|&b| space(b) || b == b'#'),
        "Netpbm 숫자 또는 구분자를 확인하세요."
    );
    Ok(n)
}

struct Header {
    w: u32,
    h: u32,
    channels: usize,
    max: u32,
}

fn line<'a>(data: &mut &'a [u8]) -> Result<&'a str> {
    let n = data
        .iter()
        .position(|&b| b == b'\n')
        .context("PAM 헤더가 잘렸습니다.")?;
    let (line, rest) = data.split_at(n);
    *data = &rest[1..];
    Ok(std::str::from_utf8(line)
        .context("PAM 헤더를 읽을 수 없습니다.")?
        .trim_ascii())
}

fn pam(data: &mut &[u8]) -> Result<Header> {
    ensure!(line(data)?.is_empty(), "PAM 시작 줄을 확인하세요.");
    let (mut w, mut h, mut depth, mut max, mut tuple) =
        (None, None, None, None, None);
    let start = data.len();
    loop {
        let s = line(data)?;
        ensure!(start - data.len() <= 65536, "PAM 헤더는 최대 64 KiB입니다.");
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        if s == "ENDHDR" {
            break;
        }
        let mut words = s.split_ascii_whitespace();
        let key = words.next().unwrap();
        let value = words.next().context("PAM 항목 값이 없습니다.")?;
        ensure!(words.next().is_none(), "PAM 헤더 값을 확인하세요.");
        let fresh = match key {
            "TUPLTYPE" => tuple.replace(value).is_none(),
            "WIDTH" | "HEIGHT" | "DEPTH" | "MAXVAL" => {
                let field = match key {
                    "WIDTH" => &mut w,
                    "HEIGHT" => &mut h,
                    "DEPTH" => &mut depth,
                    _ => &mut max,
                };
                ensure!(
                    value.bytes().all(|b| b.is_ascii_digit()),
                    "PAM 숫자를 확인하세요."
                );
                field.replace(value.parse::<u32>()?).is_none()
            }
            _ => bail!("지원하지 않는 PAM 헤더 항목입니다."),
        };
        ensure!(fresh, "중복된 PAM 헤더 항목입니다.");
    }
    let max = max.context("PAM MAXVAL 값이 없습니다.")?;
    let channels = match tuple {
        Some("BLACKANDWHITE") if max == 1 => 1,
        Some("BLACKANDWHITE_ALPHA") if max == 1 => 2,
        Some("GRAYSCALE") => 1,
        Some("GRAYSCALE_ALPHA") => 2,
        Some("RGB") => 3,
        Some("RGB_ALPHA") => 4,
        _ => {
            bail!("PAM은 흑백·회색조·RGB와 알파를 명시한 이미지만 지원합니다.")
        }
    };
    ensure!(depth == Some(channels as u32), "PAM 채널 수와 형식이 다릅니다.");
    Ok(Header {
        w: w.context("PAM WIDTH 값이 없습니다.")?,
        h: h.context("PAM HEIGHT 값이 없습니다.")?,
        max,
        channels,
    })
}

pub(super) fn decode(
    extension: &str,
    mut data: &[u8],
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<DynamicImage> {
    check()?;
    let [b'P', kind @ b'1'..=b'7', delimiter, ..] = data else {
        bail!("Netpbm P1~P7 이미지를 선택하세요.");
    };
    let kind = *kind;
    let format = match kind {
        b'1' | b'4' => "PBM",
        b'2' | b'5' => "PGM",
        b'3' | b'6' => "PPM",
        _ => "PAM",
    };
    ensure!(
        (extension == "PNM" || format == extension) && space(*delimiter),
        "Netpbm 확장자와 이미지 형식을 확인하세요."
    );
    data = &data[2..];
    let Header { w, h, max, channels } = if kind == b'7' {
        pam(&mut data)?
    } else {
        Header {
            w: number(&mut data)?,
            h: number(&mut data)?,
            max: if format == "PBM" { 1 } else { number(&mut data)? },
            channels: if format == "PPM" { 3 } else { 1 },
        }
    };
    ensure!(
        (1..=8192).contains(&w) && (1..=8192).contains(&h),
        "Netpbm 크기는 각 변 1~8192 px입니다."
    );
    ensure!((1..=65535).contains(&max), "Netpbm 최댓값은 1~65535입니다.");
    let stride = w as usize * channels;
    let len = stride * h as usize;
    ensure!(len <= 64 * 1024 * 1024, "Netpbm 픽셀 데이터는 최대 64 MiB입니다.");
    let plain = kind <= b'3';
    let bytes = if max > 255 { 2 } else { 1 };
    let raw_stride =
        if kind == b'4' { stride.div_ceil(8) } else { stride * bytes };
    if plain {
        ensure!(data.len() >= len, "Netpbm 픽셀 데이터가 잘렸습니다.");
    } else {
        let expected = raw_stride * h as usize;
        if kind != b'7' {
            if data.starts_with(b"#") {
                let end = data
                    .iter()
                    .position(|b| matches!(b, b'\r' | b'\n'))
                    .context("Netpbm 헤더가 잘렸습니다.")?;
                data = &data[end..];
            }
            ensure!(
                data.first().is_some_and(|&b| space(b)),
                "Netpbm 헤더 구분자가 없습니다."
            );
            // Accept CRLF writers only if the exact remaining size agrees.
            let crlf = data.starts_with(b"\r\n") && data.len() == expected + 2;
            data = &data[1 + usize::from(crlf)..];
        }
        ensure!(
            data.len() == expected,
            "Netpbm 데이터 길이를 확인하세요. 한 파일에 한 장만 지원합니다."
        );
    }
    *remaining = remaining
        .checked_sub(len as u64)
        .context("이미지 픽셀 데이터 합계는 최대 256 MiB입니다.")?;
    let mut out = Vec::with_capacity(len);
    for _ in 0..h {
        check()?;
        if kind == b'4' {
            let (row, rest) = data.split_at(raw_stride);
            data = rest;
            // PBM alone stores black as 1. Ignore the padding of each row.
            out.extend((0..stride).map(|x| {
                if row[x / 8] & (128 >> (x % 8)) == 0 { 255 } else { 0 }
            }));
        } else if kind == b'1' {
            for _ in 0..stride {
                skip(&mut data);
                out.push(match data.first() {
                    Some(b'0') => 255,
                    Some(b'1') => 0,
                    _ => bail!("PBM 픽셀은 0 또는 1이어야 합니다."),
                });
                data = &data[1..];
            }
        } else if !plain && max == 255 {
            out.extend_from_slice(&data[..stride]);
            data = &data[stride..];
        } else {
            for _ in 0..stride {
                let n = if plain {
                    number(&mut data)?
                } else {
                    let n = if bytes == 2 {
                        u16::from_be_bytes([data[0], data[1]])
                    } else {
                        data[0] as u16
                    };
                    data = &data[bytes..];
                    u32::from(n)
                };
                ensure!(n <= max, "Netpbm 픽셀이 최댓값을 초과합니다.");
                out.push(((n * 255 + max / 2) / max) as u8);
            }
        }
    }
    if plain {
        skip(&mut data);
        ensure!(data.is_empty(), "Netpbm은 한 파일에 한 장만 지원합니다.");
    }
    match channels {
        1 => GrayImage::from_raw(w, h, out).map(DynamicImage::ImageLuma8),
        2 => GrayAlphaImage::from_raw(w, h, out).map(DynamicImage::ImageLumaA8),
        3 => RgbImage::from_raw(w, h, out).map(DynamicImage::ImageRgb8),
        _ => RgbaImage::from_raw(w, h, out).map(DynamicImage::ImageRgba8),
    }
    .context("Netpbm 픽셀 크기가 올바르지 않습니다.")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(bytes: &[u8]) -> Result<DynamicImage> {
        decode("PNM", bytes, &|| Ok(()), &mut 64)
    }

    #[test]
    fn plain_and_raw_images_keep_order_polarity_precision_and_alpha() {
        for input in
            [b"P1\n# ink\n3 2\n101\n010".as_slice(), b"P4\n3 2\n\xbf\x5f"]
        {
            assert_eq!(
                read(input).unwrap().as_bytes(),
                [0, 255, 0, 255, 0, 255]
            );
        }
        for input in [
            b"P2\r\n3 1\n1000\n0 500 # half\n1000\n".as_slice(),
            b"P5\n3 1\n65535\n\0\0\x80\0\xff\xff",
        ] {
            assert_eq!(read(input).unwrap().as_bytes(), [0, 128, 255]);
        }
        for input in [
            b"P3\n1 1\n15\n0 5 15\n".as_slice(),
            b"P6\r\n1 1\r\n15\r\n\0\x05\x0f",
        ] {
            assert_eq!(read(input).unwrap().as_bytes(), [0, 85, 255]);
        }
        for &first in &[0u8, b'#', b' ', b'\n', b'\r', 255] {
            let mut input = b"P5\n1 1\n255\n".to_vec();
            input.push(first);
            assert_eq!(read(&input).unwrap().as_bytes(), [first]);
        }
        let pam = b"P7\n# sample\nWIDTH 1\nHEIGHT 1\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nDEPTH 4\nENDHDR\n#\x00\xff\x81";
        assert_eq!(read(pam).unwrap().to_rgba8().as_raw(), &[35, 0, 255, 129]);
        for i in 0..pam.len() {
            assert!(read(&pam[..i]).is_err());
        }
    }

    #[test]
    fn invalid_headers_samples_sizes_and_extra_frames_are_rejected() {
        for bad in [
            b"P1\n1 1\n2".as_slice(), b"P2\n0 1\n255\n0",
            b"P2\n1 1\n255\n0 1", b"P3\n1 1\n0\n0 0 0",
            b"P4\n8193 1\n", b"P4\n9999999999999999999999 1\n",
            b"P5\n1 1\n65536\n\x00\x01", b"P5\n1 1\n5\n\x06",
            b"P5\n1 1\n511\n\x02\x00", b"P5\n1 1\n255\n\x01P5\n1 1\n255\n\x02",
            b"P6\n1 1\n255\n\x10\x11",
            b"P7\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nMAXVAL 1\nTUPLTYPE RGB\nENDHDR\n\0",
            b"P7\nWIDTH 1\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nMAXVAL 1\nTUPLTYPE GRAYSCALE\nENDHDR\n\0",
            b"P7\nWIDTH 1\nHEIGHT 1\nDEPTH 1\nMAXVAL 1\nTUPLTYPE DEPTH\nENDHDR\n\0",
        ] { assert!(read(bad).is_err(), "{bad:?}"); }
        let mut budget = 2;
        let img = b"P5\n2 1\n255\n\x02\x04";
        assert!(decode("PBM", img, &|| Ok(()), &mut budget).is_err());
        assert!(decode("PGM", img, &|| bail!("cancel"), &mut budget).is_err());
        decode("PGM", img, &|| Ok(()), &mut budget).unwrap();
        assert_eq!(budget, 0);
        assert!(decode("PGM", img, &|| Ok(()), &mut budget).is_err());
    }
}
