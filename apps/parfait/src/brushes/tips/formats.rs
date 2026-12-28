//! One bounded, serial decode pass for both the file picker and drops.
use super::super::BrushFile;
use super::{Arc, AtomicBool, Brush, BrushTip, Item, Ordering, Preset};
use crate::{image_import, ui_text};
use anyhow::{Context, Result, bail, ensure};
use image::{GrayImage, ImageDecoder};
use parfait_storage::abr::{self, Sample};
use std::{
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::atomic::AtomicUsize,
};

const MAX_TIPS: usize = 128;
const MAX_INPUT: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Canvas,
    Abr,
    Bundle,
    Gbr,
    Gih,
    Image,
    Preset,
}
pub(super) struct Batch {
    pub items: Vec<Item>,
    pub warnings: Vec<String>,
    pub files: usize,
}

pub(super) fn is_image(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        image_import::EXTENSIONS.iter().any(|s| ext.eq_ignore_ascii_case(s))
    })
}
impl Source {
    pub fn of(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        if ext.eq_ignore_ascii_case("abr") {
            Some(Self::Abr)
        } else if ext.eq_ignore_ascii_case("bundle") {
            Some(Self::Bundle)
        } else if ext.eq_ignore_ascii_case("gbr") {
            Some(Self::Gbr)
        } else if ext.eq_ignore_ascii_case("gih") {
            Some(Self::Gih)
        } else if ext.eq_ignore_ascii_case("pbrush") {
            Some(Self::Preset)
        } else if is_image(path) {
            Some(Self::Image)
        } else {
            None
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Canvas => "레이어",
            Self::Abr => "ABR",
            Self::Bundle => "Krita",
            Self::Gbr => "GBR",
            Self::Gih => "GIH",
            Self::Image => "이미지",
            Self::Preset => "PBRUSH",
        }
    }
}

fn display(path: &std::ffi::OsStr) -> String {
    ui_text::display_name(&path.to_string_lossy())
        .chars()
        .filter(|c| !c.is_control())
        .take(128)
        .collect()
}

pub(super) fn read_files(
    paths: &[PathBuf],
    data: &Path,
    stop: &AtomicBool,
    finished: &AtomicUsize,
) -> Result<Batch> {
    let check = || {
        ensure!(!stop.load(Ordering::Relaxed), "가져오기 취소");
        Ok(())
    };
    let mut out = Batch { items: vec![], warnings: vec![], files: paths.len() };
    let mut remaining = MAX_INPUT;
    for (index, path) in paths.iter().enumerate() {
        check()?;
        let file = display(path.file_name().unwrap_or_default());
        let result = (|| -> Result<_> {
            let Some(source) = Source::of(path) else {
                if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sut"))
                {
                    bail!(
                        "SUT 설정은 지원하지 않습니다. 보조 도구에서 끝 모양 이미지 또는 원본 ABR을 선택하세요."
                    );
                }
                bail!("지원하지 않는 브러시 형식입니다.");
            };
            let target = crate::project_paths::allowed(path, data)?;
            let meta = target.metadata()?;
            ensure!(meta.is_file(), "일반 파일을 선택하세요.");
            ensure!(
                meta.len() <= remaining,
                "전체 파일 용량이 128 MiB를 넘습니다. 나누어 가져오세요."
            );
            remaining -= meta.len();
            let stem = display(path.file_stem().unwrap_or_default());
            let mut warnings = Vec::new();
            let (items, skipped) = read_file(
                source,
                &target,
                &stem,
                &file,
                &check,
                &mut warnings,
            )?;
            ensure!(
                items.len() + out.items.len() <= MAX_TIPS,
                "총 128개를 초과합니다. 이 파일은 따로 가져오세요."
            );
            out.items.extend(items);
            out.warnings.extend(warnings);
            if skipped > 0 {
                out.warnings.push(format!(
                    "{file} · 빈 팁 또는 미지원 팁 {skipped}개 제외"
                ));
            }
            Ok(())
        })();
        if let Err(error) = result {
            out.warnings.push(format!("{file} · {error:#}"));
        }
        finished.store(index + 1, Ordering::Relaxed);
    }
    check()?;
    if out.items.is_empty() {
        let mut message =
            out.warnings.iter().take(3).cloned().collect::<Vec<_>>().join("\n");
        if out.warnings.len() > 3 {
            message.push_str(&format!("\n외 {}건", out.warnings.len() - 3));
        }
        bail!("{message}");
    }
    Ok(out)
}
fn read_file(
    source: Source,
    path: &Path,
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
    warnings: &mut Vec<String>,
) -> Result<(Vec<Item>, usize)> {
    if source == Source::Preset {
        let file: BrushFile = serde_json::from_slice(&bytes(path)?)
            .context("프리셋 파일을 읽을 수 없습니다.")?;
        ensure!((1..=9).contains(&file.version), "지원하지 않는 버전입니다.");
        let mut preset = file.preset;
        preset.name = ui_text::display_name(preset.name.trim());
        ensure!(
            preset.brush.validate()
                && !preset.name.is_empty()
                && preset.name.len() <= 128
                && !preset.name.chars().any(char::is_control),
            "브러시 이름이나 설정이 올바르지 않습니다."
        );
        let original = match &preset.brush.tip {
            BrushTip::Image { width, height, .. } => {
                [*width as usize, *height as usize]
            }
            _ => [0, 0],
        };
        return Ok((
            vec![Item {
                bundle: None,
                shapes: Default::default(),
                duplicate: None,
                masks: None,
                source,
                filename: filename.into(),
                original,
                preset,
                texture: None,
                stroke: None,
                selected: false,
            }],
            0,
        ));
    }
    if source == Source::Bundle {
        let mut items = Vec::new();
        let mut decoded = 256 * 1024 * 1024;
        let mut rejected = 0;
        let skipped = parfait_storage::bundle::read(
            std::fs::File::open(path)?,
            check,
            |name, data| {
                let path = Path::new(name);
                let inner = Source::of(path)
                    .context("지원하지 않는 묶음의 팁입니다.")?;
                let stem = display(path.file_stem().unwrap_or_default());
                // The storage layer already validated the archive member.
                // A bad brush payload should not hide unrelated tips.
                let mut tips = match from_bytes(
                    inner,
                    path,
                    data,
                    &stem,
                    name,
                    check,
                    &mut decoded,
                ) {
                    Ok(tips) => tips,
                    Err(error) => {
                        check()?;
                        rejected += 1;
                        if rejected <= 8 {
                            let why = format!("{error:#}")
                                .chars()
                                .take(240)
                                .collect::<String>();
                            warnings
                                .push(format!("{filename} · {name}\n{why}"));
                        }
                        return Ok(());
                    }
                };
                ensure!(
                    items.len() + tips.len() <= MAX_TIPS,
                    "묶음의 팁이 128개를 넘습니다."
                );
                for tip in &mut tips {
                    tip.bundle = Some(filename.to_owned());
                }
                items.append(&mut tips);
                Ok(())
            },
        )?;
        if rejected > 8 {
            warnings.push(format!(
                "{filename} · 그 밖에 읽지 못한 팁 파일 {}개",
                rejected - 8
            ));
        }
        return Ok((items, skipped));
    }
    if source == Source::Abr {
        let library = abr::read(std::fs::File::open(path)?, check)?;
        let samples =
            library.samples.into_iter().map(|s| (s, None, None)).collect();
        return Ok((
            make_items(source, stem, filename, samples, None),
            library.skipped,
        ));
    }
    let mut decoded = 64 * 1024 * 1024;
    Ok((
        from_bytes(
            source,
            path,
            bytes(path)?,
            stem,
            filename,
            check,
            &mut decoded,
        )?,
        0,
    ))
}

fn from_bytes(
    source: Source,
    path: &Path,
    data: Vec<u8>,
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
    decoded: &mut u64,
) -> Result<Vec<Item>> {
    let mut masks = None;
    let samples = match source {
        Source::Gbr => vec![gbr(&data)?],
        Source::Gih => gih(&data, check)?,
        Source::Image => {
            let (sample, choices) = image_sample(path, data, check, decoded)?;
            masks = Some(choices);
            vec![(sample, None, None)]
        }
        _ => bail!("지원하지 않는 팁입니다."),
    };
    Ok(make_items(source, stem, filename, samples, masks))
}

pub(super) fn make_items(
    source: Source,
    stem: &str,
    filename: &str,
    samples: Vec<GimpTip>,
    mut masks: Option<super::masks::Masks>,
) -> Vec<Item> {
    samples
        .into_iter()
        .map(|(sample, title, spacing)| {
            let base = title
                .as_deref()
                .unwrap_or(stem)
                .trim()
                .chars()
                .take(25)
                .collect::<String>();
            let base = if base.is_empty() { source.label() } else { &base };
            let name = if matches!(source, Source::Abr | Source::Gih) {
                format!("{base} {:02}", sample.index)
            } else {
                base.to_owned()
            };
            let side = sample.side as u32;
            let mut brush = Brush {
                tip: BrushTip::Image {
                    width: side,
                    height: side,
                    mask: Arc::new(sample.mask),
                },
                size: (side as f32).clamp(1., 128.),
                ..Default::default()
            };
            if let Some(spacing) = spacing {
                brush.spacing = spacing;
            }
            Item {
                bundle: None,
                shapes: Default::default(),
                duplicate: None,
                masks: masks.take(),
                source,
                filename: filename.into(),
                original: [sample.width, sample.height],
                selected: false,
                texture: None,
                stroke: None,
                preset: Preset {
                    name,
                    brush,
                    favorite: false,
                    properties: Default::default(),
                },
            }
        })
        .collect()
}

// https://developer.gimp.org/core/standards/gih/
fn gih(data: &[u8], check: &impl Fn() -> Result<()>) -> Result<Vec<GimpTip>> {
    let mut parts = data.splitn(3, |&b| b == b'\n');
    let title = parts.next().unwrap_or_default();
    let params = parts.next().context("GIH 정보가 없습니다.")?;
    ensure!(
        title.len() <= 4096 && params.len() <= 4096,
        "GIH 헤더가 너무 깁니다."
    );
    let count = std::str::from_utf8(params)?
        .split_ascii_whitespace()
        .next()
        .context("GIH 브러시 수가 없습니다.")?
        .parse::<usize>()?;
    ensure!(
        (1..=MAX_TIPS).contains(&count),
        "GIH는 1~128개의 팁을 지원합니다."
    );
    let mut rest = parts.next().context("GIH 픽셀이 없습니다.")?;
    let mut cells = Vec::with_capacity(count);
    for i in 1..=count {
        check()?;
        let mut tip =
            next_gbr(&mut rest).with_context(|| format!("GIH {i}번째 팁"))?;
        tip.0.index = i;
        cells.push(tip);
    }
    ensure!(rest.is_empty(), "GIH 브러시 수와 실제 데이터가 다릅니다.");
    Ok(cells)
}
fn bytes(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 16 * 1024 * 1024;
    let mut data = vec![];
    std::fs::File::open(path)?.take(LIMIT + 1).read_to_end(&mut data)?;
    ensure!(
        data.len() as u64 <= LIMIT,
        "이미지·GBR·GIH·PBRUSH 파일은 최대 16 MiB입니다."
    );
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
type GimpTip = (Sample, Option<String>, Option<f32>);

pub(super) fn gbr(data: &[u8]) -> Result<GimpTip> {
    let mut remaining = data;
    let tip = next_gbr(&mut remaining)?;
    ensure!(remaining.is_empty(), "GBR 픽셀 뒤에 추가 데이터가 있습니다.");
    Ok(tip)
}

fn next_gbr(remaining: &mut &[u8]) -> Result<GimpTip> {
    let data = *remaining;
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
            && header + (w * h * channels) as usize <= data.len(),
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
    let end = header + (w * h * channels) as usize;
    let pixels = &data[header..end];
    *remaining = &data[end..];
    let mask = if channels == 1 {
        pixels.to_vec()
    } else {
        pixels.chunks_exact(4).map(|p| p[3]).collect()
    };
    Ok((centered(w, h, mask)?, title, spacing))
}

pub(super) fn image_sample(
    path: &Path,
    data: Vec<u8>,
    check: &impl Fn() -> Result<()>,
    decoded: &mut u64,
) -> Result<(Sample, super::masks::Masks)> {
    let (format, associated) = image_import::formats::inspect(&data, path)?;
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        ensure!(format == image::ImageFormat::Png, "PNG 형식이 아닙니다.");
    }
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
    *decoded = decoded
        .checked_sub(decoder.total_bytes())
        .context("묶음의 PNG 픽셀 데이터 합계는 최대 256 MiB입니다.")?;
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    drop(data);
    if associated {
        image_import::formats::straighten(&mut img)?;
    }
    img.apply_orientation(orientation);
    super::masks::prepare(&img, check)
}
