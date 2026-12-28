//! Single-sample formats share aspect-preserving tip conversion and review.
use crate::{image_import, ui_text};
use anyhow::{Context, Result, ensure};
use image::{GrayImage, ImageDecoder};
use parfait_storage::abr::{self, Library, Sample};
use std::{
    io::{Cursor, Read},
    path::Path,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Abr,
    Gbr,
    Image,
}
pub(super) struct Batch {
    pub source: Source,
    pub library: Library,
    pub title: Option<String>,
    pub spacing: Option<f32>,
}
pub(in crate::brushes) fn is_image(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        image_import::EXTENSIONS.iter().any(|s| ext.eq_ignore_ascii_case(s))
    })
}
impl Source {
    pub fn of(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        if ext.eq_ignore_ascii_case("abr") {
            Some(Self::Abr)
        } else if ext.eq_ignore_ascii_case("gbr") {
            Some(Self::Gbr)
        } else if is_image(path) {
            Some(Self::Image)
        } else {
            None
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Abr => "ABR",
            Self::Gbr => "GBR",
            Self::Image => "이미지",
        }
    }
    pub fn read(
        self,
        path: &Path,
        check: impl Fn() -> Result<()>,
    ) -> Result<Batch> {
        check()?;
        let meta = path.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= abr::MAX_BYTES as u64,
            "64 MiB 이하의 일반 파일을 선택하세요."
        );
        let mut batch = Batch {
            source: self,
            title: None,
            spacing: None,
            library: Library { samples: vec![], skipped: 0 },
        };
        match self {
            Self::Abr => {
                batch.library = abr::read(std::fs::File::open(path)?, &check)?
            }
            Self::Image => batch.library.samples.push(image_sample(path)?),
            Self::Gbr => {
                let (tip, name, spacing) = gbr(&bytes(path)?)?;
                batch.library.samples.push(tip);
                batch.title = name;
                batch.spacing = spacing;
            }
        }
        check()?;
        Ok(batch)
    }
}

fn bytes(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 16 * 1024 * 1024;
    let mut data = vec![];
    std::fs::File::open(path)?.take(LIMIT + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= LIMIT, "이미지와 GBR은 최대 16 MiB입니다.");
    Ok(data)
}
fn centered(width: u32, height: u32, coverage: Vec<u8>) -> Result<Sample> {
    let mut image = GrayImage::from_raw(width, height, coverage)
        .context("잘못된 팁 크기입니다.")?;
    let longest = width.max(height);
    let side = longest.min(256);
    if side < longest {
        let scale = |n: u32| ((n * side + longest / 2) / longest).max(1);
        image = image::imageops::thumbnail(&image, scale(width), scale(height));
    }
    let mut square = GrayImage::new(side, side);
    image::imageops::replace(
        &mut square,
        &image,
        ((side - image.width()) / 2).into(),
        ((side - image.height()) / 2).into(),
    );
    let mask = square.into_raw();
    ensure!(
        mask.iter().any(|&a| a != 0),
        "색을 칠할 부분이 없는 빈 브러시 끝입니다."
    );
    Ok(Sample {
        index: 1,
        width: width as usize,
        height: height as usize,
        side: side as usize,
        mask,
    })
}

// https://developer.gimp.org/core/standards/gbr/
fn gbr(data: &[u8]) -> Result<(Sample, Option<String>, Option<f32>)> {
    ensure!(data.len() >= 20, "GBR 헤더가 잘렸습니다.");
    let value =
        |n: usize| u32::from_be_bytes(data[n..n + 4].try_into().unwrap());
    let (header, version, w, h, channels) =
        (value(0) as usize, value(4), value(8), value(12), value(16));
    ensure!(
        (1..=8192).contains(&w) && (1..=8192).contains(&h),
        "GBR 한 변은 1~8192px여야 합니다."
    );
    ensure!(
        matches!(version, 1 | 2) && matches!(channels, 1 | 4),
        "회색조 또는 RGBA 방식의 GBR v1·v2 파일을 선택하세요."
    );
    let start = if version == 2 { 28 } else { 20 };
    ensure!(
        (start..=start + 4096).contains(&header)
            && header + (w * h * channels) as usize == data.len(),
        "GBR 헤더나 픽셀 크기가 맞지 않습니다."
    );
    let spacing = if version == 2 {
        ensure!(&data[20..24] == b"GIMP", "GBR 서명이 올바르지 않습니다.");
        let percent = value(24);
        // GIMP specifies percent of width. Parfait uses the padded diameter.
        Some(
            (percent as f32 * w as f32 / w.max(h) as f32 / 100.)
                .clamp(0.01, 10.),
        )
    } else {
        None
    };
    let title = std::str::from_utf8(&data[start..header])
        .ok()
        .map(|s| ui_text::display_name(s.trim_end_matches('\0').trim()))
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control));
    let pixels = &data[header..];
    let mask = if channels == 1 {
        pixels.to_vec()
    } else {
        pixels.chunks_exact(4).map(|p| p[3]).collect()
    };
    Ok((centered(w, h, mask)?, title, spacing))
}

pub(in crate::brushes) fn image_sample(path: &Path) -> Result<Sample> {
    let data = bytes(path)?;
    let (format, associated) = image_import::formats::inspect(&data, path)?;
    let mut reader =
        image::ImageReader::with_format(Cursor::new(&data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    ensure!(
        decoder.total_bytes() <= 64 * 1024 * 1024,
        "이미지 팁의 픽셀 데이터가 너무 큽니다."
    );
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    drop(data);
    if associated {
        image_import::formats::straighten(&mut img)?;
    }
    img.apply_orientation(orientation);
    let width = img.width();
    let height = img.height();
    let img =
        if width.max(height) > 256 { img.thumbnail(256, 256) } else { img }
            .into_rgba8();
    let alpha = img.pixels().any(|p| p[3] < 255);
    let mask = img
        .pixels()
        .map(|p| {
            if alpha {
                p[3]
            } else {
                255 - ((u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]))
                    / 3) as u8
            }
        })
        .collect();
    let mut sample = centered(img.width(), img.height(), mask)?;
    sample.width = width as usize;
    sample.height = height as usize;
    Ok(sample)
}
