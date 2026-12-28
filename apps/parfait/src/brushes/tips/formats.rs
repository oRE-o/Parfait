//! One bounded, serial decode pass for both the file picker and drops.
use super::super::BrushFile;
use super::{Arc, AtomicBool, Brush, BrushTip, Item, Ordering, Preset};
use crate::{image_import, ui_text};
use anyhow::{Context, Result, bail, ensure};
use image::{GrayImage, ImageDecoder};
use image_import::Painting;
use parfait_storage::abr::{self, Sample};
use std::{
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::atomic::AtomicUsize,
};

pub(super) const MAX_TIPS: usize = 128;
const MAX_INPUT: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Zip,
    Canvas,
    Abr,
    Apng,
    Psd,
    Painting(Painting),
    Bundle,
    Gbr,
    Vbr,
    Pat,
    Gih,
    Netpbm(&'static str),
    Image,
    Preset,
}
// Carry the remaining budgets across successful additions to the same review.
// A cancelled or wholly invalid read never consumes the pending review's quota.
#[derive(Clone, Copy)]
pub(super) struct Budget {
    remaining: u64,
    vbr_remaining: usize,
    composite_remaining: u64,
    tips: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            remaining: MAX_INPUT,
            vbr_remaining: MAX_TIPS,
            composite_remaining: 256 * 1024 * 1024,
            tips: MAX_TIPS,
        }
    }
}
pub(super) struct Batch {
    pub budget: Budget,
    pub raster: Option<image::DynamicImage>,
    pub items: Vec<Item>,
    pub warnings: Vec<String>,
    pub files: usize,
}

pub(crate) fn is_image(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        super::netpbm::label(path).is_some()
            || ext.eq_ignore_ascii_case("psd")
            || image_import::EXTENSIONS
                .iter()
                .any(|s| ext.eq_ignore_ascii_case(s))
    })
}
impl Source {
    pub fn of(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        if ext.eq_ignore_ascii_case("zip") {
            Some(Self::Zip)
        } else if ext.eq_ignore_ascii_case("abr") {
            Some(Self::Abr)
        } else if ext.eq_ignore_ascii_case("apng") {
            Some(Self::Apng)
        } else if ext.eq_ignore_ascii_case("bundle") {
            Some(Self::Bundle)
        } else if ext.eq_ignore_ascii_case("pat") {
            Some(Self::Pat)
        } else if ext.eq_ignore_ascii_case("vbr") {
            Some(Self::Vbr)
        } else if ext.eq_ignore_ascii_case("gbr") {
            Some(Self::Gbr)
        } else if ext.eq_ignore_ascii_case("gih") {
            Some(Self::Gih)
        } else if ext.eq_ignore_ascii_case("pbrush") {
            Some(Self::Preset)
        } else if ext.eq_ignore_ascii_case("psd") {
            Some(Self::Psd)
        } else if let Some(kind) = Painting::from_path(path) {
            Some(Self::Painting(kind))
        } else if let Some(label) = super::netpbm::label(path) {
            Some(Self::Netpbm(label))
        } else if is_image(path) {
            Some(Self::Image)
        } else {
            None
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Zip => "ZIP",
            Self::Canvas => "레이어",
            Self::Abr => "ABR",
            Self::Apng => "APNG",
            Self::Psd => "PSD",
            Self::Painting(kind) => kind.label(),
            Self::Bundle => "Krita",
            Self::Vbr => "VBR",
            Self::Gbr => "GBR",
            Self::Pat => "PAT",
            Self::Gih => "GIH",
            Self::Netpbm(label) => label,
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
    budget: Budget,
) -> Result<Batch> {
    let check = || {
        ensure!(!stop.load(Ordering::Relaxed), "가져오기 취소");
        Ok(())
    };
    let mut out = Batch {
        budget,
        raster: None,
        items: vec![],
        warnings: vec![],
        files: paths.len(),
    };
    let Budget {
        mut remaining,
        mut vbr_remaining,
        mut composite_remaining,
        tips,
    } = budget;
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
                if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("kpp"))
                {
                    bail!(
                        "KPP 설정은 지원하지 않습니다. Krita BUNDLE의 팁 또는 PNG를 선택하세요."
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
            let data = if matches!(source, Source::Apng | Source::Image) {
                Some(bytes(&target)?)
            } else {
                None
            };
            let (items, skipped) = if let Some(raw) = &data
                && (source == Source::Apng || super::apng::animated(raw))
            {
                super::apng::read(
                    raw,
                    &stem,
                    &file,
                    &check,
                    &mut composite_remaining,
                )
                .context("APNG 프레임 읽기")?
            } else if is_image(path) {
                // A single sheet can be split after preview. Retain only this
                // bounded decode, never reopen a potentially changed file.
                let img = if let Some(data) = data {
                    decode_image(path, data, &mut (64 * 1024 * 1024u64))?
                } else {
                    read_raster(
                        source,
                        &target,
                        &check,
                        &mut composite_remaining,
                    )?
                };
                let (sample, masks) = super::masks::prepare(&img, &check)?;
                if tips == MAX_TIPS
                    && paths.len() == 1
                    && (img.width() > 1 || img.height() > 1)
                {
                    out.raster = Some(img);
                }
                (
                    make_items(
                        source,
                        &stem,
                        &file,
                        vec![(sample, None, None)],
                        Some(masks),
                    ),
                    0,
                )
            } else {
                read_file(
                    source,
                    &target,
                    &stem,
                    &file,
                    &check,
                    &mut warnings,
                    &mut composite_remaining,
                    &mut vbr_remaining,
                )?
            };
            ensure!(
                items.len() + out.items.len() <= tips,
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
    out.budget = Budget {
        remaining,
        vbr_remaining,
        composite_remaining,
        tips: tips - out.items.len(),
    };
    Ok(out)
}
fn read_file(
    source: Source,
    path: &Path,
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
    warnings: &mut Vec<String>,
    composite_remaining: &mut u64,
    vbr_remaining: &mut usize,
) -> Result<(Vec<Item>, usize)> {
    if source == Source::Vbr {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(super::vbr::LIMIT + 1)
            .read_to_end(&mut bytes)?;
        return Ok((
            super::vbr::read(&bytes, filename, check, vbr_remaining)?,
            0,
        ));
    }
    if matches!(source, Source::Bundle | Source::Zip) {
        let mut items = Vec::new();
        let mut decoded = 256 * 1024 * 1024;
        let mut rejected = 0;
        let mut abr_pixels = 64 * 1024 * 1024;
        let mut empty = 0;
        let visit = |name: &str, data: Vec<u8>| {
            let path = Path::new(name);
            let inner =
                Source::of(path).context("지원하지 않는 묶음의 팁입니다.")?;
            let stem = display(path.file_stem().unwrap_or_default());
            // The storage layer already validated the archive member.
            // A bad brush payload should not hide unrelated tips.
            let frames = inner == Source::Apng
                || (inner == Source::Image && super::apng::animated(&data));
            let result = if inner == Source::Abr {
                abr::read_bytes(&data, &mut abr_pixels, check).map(|library| {
                    empty += library.skipped;
                    abr_items(library, &stem, name)
                })
            } else if inner == Source::Vbr {
                super::vbr::read(&data, name, check, vbr_remaining)
            } else if frames || matches!(inner, Source::Psd | Source::Netpbm(_))
            {
                // Count work against both the archive and the whole job.
                let limit = decoded.min(*composite_remaining);
                let mut left = limit;
                let result = if frames {
                    super::apng::read(&data, &stem, name, check, &mut left)
                        .context("APNG 프레임 읽기")
                        .map(|(items, skipped)| {
                            empty += skipped;
                            items
                        })
                } else if inner == Source::Psd {
                    psd_tip(Cursor::new(data), &stem, name, check, &mut left)
                } else {
                    from_bytes(inner, path, data, &stem, name, check, &mut left)
                };
                decoded -= limit - left;
                *composite_remaining -= limit - left;
                result
            } else {
                from_bytes(inner, path, data, &stem, name, check, &mut decoded)
            };
            let mut tips = match result {
                Ok(tips) => tips,
                Err(error) => {
                    check()?;
                    rejected += 1;
                    if rejected <= 8 {
                        let why = format!("{error:#}")
                            .chars()
                            .take(240)
                            .collect::<String>();
                        warnings.push(format!("{filename} · {name}\n{why}"));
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
                tip.in_zip = source == Source::Zip;
            }
            items.append(&mut tips);
            Ok(())
        };
        let file = std::fs::File::open(path)?;
        let skipped = if source == Source::Bundle {
            parfait_storage::bundle::read(file, check, visit)?
        } else {
            let ignored = parfait_storage::bundle::brush_zip::read(
                file,
                check,
                |name| {
                    matches!(
                        Source::of(Path::new(name)),
                        Some(
                            Source::Abr
                                | Source::Apng
                                | Source::Netpbm(_)
                                | Source::Image
                                | Source::Psd
                                | Source::Vbr
                                | Source::Gbr
                                | Source::Gih
                                | Source::Pat
                                | Source::Preset
                        )
                    )
                },
                visit,
            )?;
            if ignored > 0 {
                warnings.push(format!(
                    "{filename} · 미지원 파일 {ignored}개 제외 (중첩 압축 포함)"
                ));
            }
            0
        };
        if rejected > 8 {
            warnings.push(format!(
                "{filename} · 그 밖에 읽지 못한 팁 파일 {}개",
                rejected - 8
            ));
        }
        return Ok((items, skipped + empty));
    }
    if source == Source::Abr {
        let library = abr::read(std::fs::File::open(path)?, check)?;
        let skipped = library.skipped;
        return Ok((abr_items(library, stem, filename), skipped));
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

fn read_raster(
    source: Source,
    path: &Path,
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<image::DynamicImage> {
    match source {
        Source::Painting(kind) => {
            let png = kind.composite(std::fs::File::open(path)?, check)?;
            decode_image(Path::new("mergedimage.png"), png, remaining)
                .context("통합 PNG를 브러시로 변환할 수 없습니다.")
        }
        Source::Psd => {
            let file = std::fs::File::open(path)?;
            ensure!(
                file.metadata()?.len() <= MAX_INPUT,
                "PSD는 최대 128 MiB입니다."
            );
            psd_image(file, check, remaining)
        }
        Source::Netpbm(label) => {
            super::netpbm::decode(label, &bytes(path)?, check, remaining)
        }
        _ => bail!("지원하지 않는 이미지입니다."),
    }
}

fn psd_image(
    mut input: impl Read + std::io::Seek,
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<image::DynamicImage> {
    let mut doc = parfait_storage::psd::read_composite(
        &mut input, remaining, || check().is_err()
    ).context("PSD 통합 이미지를 읽지 못했습니다. RGB 8비트, 한 변 4096px 이하를 확인하세요.")?;
    let layer = doc.layers.pop().context("PSD 통합 이미지가 없습니다.")?;
    let image = image::RgbaImage::from_raw(
        doc.width,
        doc.height,
        Arc::unwrap_or_clone(layer.pixels),
    )
    .context("PSD 통합 이미지 크기가 올바르지 않습니다.")?;
    Ok(image::DynamicImage::ImageRgba8(image))
}

fn psd_tip(
    input: impl Read + std::io::Seek,
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
    remaining: &mut u64,
) -> Result<Vec<Item>> {
    let image = psd_image(input, check, remaining)?;
    let (sample, masks) = super::masks::prepare(&image, check)?;
    Ok(make_items(
        Source::Psd,
        stem,
        filename,
        vec![(sample, None, None)],
        Some(masks),
    ))
}

fn abr_items(library: abr::Library, stem: &str, filename: &str) -> Vec<Item> {
    let samples =
        library.samples.into_iter().map(|s| (s, None, None)).collect();
    make_items(Source::Abr, stem, filename, samples, None)
}

impl Item {
    pub(super) fn preset(preset: Preset, filename: &str) -> Self {
        let original = match &preset.brush.tip {
            BrushTip::Image { width, height, .. } => {
                [*width as usize, *height as usize]
            }
            _ => [0, 0],
        };
        Self {
            bundle: None,
            source_info: None,
            in_zip: false,
            shapes: Default::default(),
            duplicate: None,
            masks: None,
            source: Source::Preset,
            filename: filename.into(),
            original,
            preset,
            initial: None,
            texture: None,
            stroke: None,
            selected: false,
        }
    }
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
    if source == Source::Preset {
        let file: BrushFile = serde_json::from_slice(&data)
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
        return Ok(vec![Item::preset(preset, filename)]);
    }
    let mut masks = None;
    let samples = match source {
        Source::Gbr => vec![gbr(&data)?],
        Source::Gih => return gih(&data, stem, filename, check),
        Source::Pat => {
            let (sample, choices, title) =
                super::pattern::read(&data, check, decoded)?;
            masks = Some(choices);
            vec![(sample, title, None)]
        }
        Source::Image | Source::Netpbm(_) => {
            let (sample, choices) = if let Source::Netpbm(label) = source {
                let img = super::netpbm::decode(label, &data, check, decoded)?;
                super::masks::prepare(&img, check)?
            } else {
                image_sample(path, data, check, decoded)?
            };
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
    // Distinct named pipe cells can be reused by portable shortcuts.
    // Keep numbering unnamed cells and repeated labels such as "Brush".
    let mut counts = std::collections::HashMap::new();
    if source == Source::Gih {
        for (_, name, _) in &samples {
            if let Some(name) = name {
                *counts.entry(ui_text::search_text(name)).or_insert(0usize) +=
                    1;
            }
        }
    }
    samples
        .into_iter()
        .map(|(sample, title, spacing)| {
            let numbered = source == Source::Abr
                || (source == Source::Gih
                    && title
                        .as_ref()
                        .is_none_or(|s| counts[&ui_text::search_text(s)] != 1));
            let limit =
                if source == Source::Gih && !numbered { 32 } else { 25 };
            let base = title
                .as_deref()
                .unwrap_or(stem)
                .trim()
                .chars()
                .take(limit)
                .collect::<String>();
            let base = if base.is_empty() { source.label() } else { &base };
            let name = if numbered {
                format!("{base} {:02}", sample.index)
            } else {
                base.to_owned()
            };
            make_item(source, name, filename, sample, spacing, masks.take())
        })
        .collect()
}

pub(super) fn make_item(
    source: Source,
    name: String,
    filename: &str,
    sample: Sample,
    spacing: Option<f32>,
    masks: Option<super::masks::Masks>,
) -> Item {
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
        source_info: None,
        in_zip: false,
        shapes: Default::default(),
        duplicate: None,
        masks,
        source,
        filename: filename.into(),
        original: [sample.width, sample.height],
        selected: false,
        texture: None,
        stroke: None,
        initial: None,
        preset: Preset {
            name,
            brush,
            favorite: false,
            properties: Default::default(),
        },
    }
}

// https://developer.gimp.org/core/standards/gih/
fn gih(
    data: &[u8],
    stem: &str,
    filename: &str,
    check: &impl Fn() -> Result<()>,
) -> Result<Vec<Item>> {
    let mut parts = data.splitn(3, |&b| b == b'\n');
    let title = parts.next().unwrap_or_default();
    let params = parts.next().context("GIH 정보가 없습니다.")?;
    ensure!(
        title.len() <= 4096 && params.len() <= 4096,
        "GIH 헤더가 너무 깁니다."
    );
    let mut fields = std::str::from_utf8(params)?.split_ascii_whitespace();
    let count =
        fields.next().context("GIH 브러시 수가 없습니다.")?.parse::<usize>()?;
    ensure!(
        (1..=MAX_TIPS).contains(&count),
        "GIH는 1~128개의 팁을 지원합니다."
    );
    let mut selection = None;
    let mut dimensions = 1;
    for field in fields {
        if let Some(mode) = field
            .strip_prefix("sel0:")
            .or_else(|| field.strip_prefix("selection:"))
        {
            selection = Some(mode);
        }
        if let Some(dim) = field.strip_prefix("dim:") {
            dimensions = dim.parse::<usize>().unwrap_or(0);
        }
        if let Some(declared) = field.strip_prefix("ncells:") {
            ensure!(
                declared.parse::<usize>().ok() == Some(count),
                "GIH 헤더의 칸 수가 일치하지 않습니다."
            );
        }
    }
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
    let title = std::str::from_utf8(title)
        .ok()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
        .unwrap_or(stem);
    let title =
        ui_text::display_name(title).chars().take(80).collect::<String>();
    let mode = match (dimensions, selection) {
        (1, Some("incremental")) => "순서 · Incremental",
        (1, Some("random")) => "무작위 · Random",
        (1, Some("pressure")) => "필압 · Pressure",
        (2.., _) => "다차원 · Multi-axis",
        _ => "이미지 파이프 · Image pipe",
    };
    let info: Arc<str> = format!("{title} · {mode}").into();
    let mut items = make_items(Source::Gih, stem, filename, cells, None);
    for item in &mut items {
        item.source_info = Some(info.clone());
    }
    Ok(items)
}
fn bytes(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 16 * 1024 * 1024;
    let mut data = vec![];
    std::fs::File::open(path)?.take(LIMIT + 1).read_to_end(&mut data)?;
    ensure!(
        data.len() as u64 <= LIMIT,
        "이미지·APNG·GBR·GIH·PAT·PBRUSH 파일은 최대 16 MiB입니다."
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
    let img = decode_image(path, data, decoded)?;
    super::masks::prepare(&img, check)
}

fn decode_image(
    path: &Path,
    data: Vec<u8>,
    decoded: &mut u64,
) -> Result<image::DynamicImage> {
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
        .context("이미지 픽셀 데이터 합계는 최대 256 MiB입니다.")?;
    let orientation = decoder.orientation()?;
    let mut img = image::DynamicImage::from_decoder(decoder)?;
    drop(data);
    if associated {
        image_import::formats::straighten(&mut img)?;
    }
    img.apply_orientation(orientation);
    Ok(img)
}
