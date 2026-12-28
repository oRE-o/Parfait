//! Bounded RGB/8 PSD decoding from the public format; never executes embedded data.
use super::MAX_FILE_BYTES;
use crate::packbits::packbits;
use anyhow::{Context, Result, ensure};
use parfait_core::{
    BlendMode, Document, Layer, LayerId, LayerKind, LayerMask, MaskCoverage,
    PixelRect,
};
use std::{
    io::{Read, Seek, SeekFrom},
    sync::Arc,
};

pub const MAX_DECODED_BYTES: u64 = 256 * 1024 * 1024;
const MAX_INFLATED_BYTES: u64 = 1024 * 1024 * 1024;
mod channels;
/// Layered content includes all off-canvas pixels within the supported budget.
/// `origin` locates the original canvas inside that document. A merged image
/// always keeps the original canvas dimensions. Neither document binds a source.
pub struct Imported {
    pub layered: Option<Document>,
    pub merged: Option<Document>,
    pub original_size: [u32; 2],
    pub origin: [u32; 2],
    pub warnings: Vec<String>,
    /// None means no stored merged image was available for comparison.
    pub appearance_matches: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
struct Bounds {
    top: i64,
    left: i64,
    bottom: i64,
    right: i64,
}
impl Bounds {
    fn width(self) -> usize {
        (self.right - self.left) as usize
    }
    fn height(self) -> usize {
        (self.bottom - self.top) as usize
    }
    fn empty(self) -> bool {
        self.width() == 0 || self.height() == 0
    }
    fn union(self, other: Self) -> Self {
        if other.empty() {
            return self;
        }
        Self {
            top: self.top.min(other.top),
            left: self.left.min(other.left),
            bottom: self.bottom.max(other.bottom),
            right: self.right.max(other.right),
        }
    }
}
struct Mask {
    rect: Bounds,
    background: u8,
    flags: u8,
}
struct Record {
    layer: Layer,
    rect: Bounds,
    mask: Option<Mask>,
    section: u32,
    channels: Vec<(i16, u32)>,
    label: Option<[u8; 3]>,
}
struct State {
    warnings: Vec<String>,
    editable: bool,
    check_cache: bool,
    merged_valid: bool,
}
impl State {
    fn warn(&mut self, text: &str) {
        if !self.warnings.iter().any(|s| s == text) {
            self.warnings.push(text.into());
        }
    }
    fn unsupported(&mut self, text: &str) {
        self.editable = false;
        self.warn(text);
    }
}
struct Input<R> {
    inner: R,
    pos: u64,
    end: u64,
}
impl<R: Read + Seek> Input<R> {
    fn after(&self, n: u64) -> Result<u64> {
        let end =
            self.pos.checked_add(n).context("PSD section length overflow")?;
        ensure!(end <= self.end, "PSD section exceeds its enclosing data");
        Ok(end)
    }
    fn read(&mut self, out: &mut [u8]) -> Result<()> {
        let next = self.after(out.len() as u64)?;
        self.inner.read_exact(out)?;
        self.pos = next;
        Ok(())
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut b = [0; N];
        self.read(&mut b)?;
        Ok(b)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.bytes()?))
    }
    fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_be_bytes(self.bytes()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.bytes()?))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.bytes()?))
    }
    fn seek(&mut self, pos: u64) -> Result<()> {
        ensure!(pos <= self.end, "Invalid PSD offset");
        self.inner.seek(SeekFrom::Start(pos))?;
        self.pos = pos;
        Ok(())
    }
    fn skip(&mut self, n: u64) -> Result<()> {
        self.seek(self.after(n)?)
    }
    fn section<T>(
        &mut self,
        size: u64,
        f: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let old = self.end;
        self.end = self.after(size)?;
        let value = f(self)?;
        self.seek(self.end)?;
        self.end = old;
        Ok(value)
    }
    fn section32<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let n = self.u32()?;
        self.section(u64::from(n), f)
    }
    fn rect(&mut self) -> Result<Bounds> {
        let r = Bounds {
            top: self.i32()?.into(),
            left: self.i32()?.into(),
            bottom: self.i32()?.into(),
            right: self.i32()?.into(),
        };
        ensure!(
            r.bottom >= r.top && r.right >= r.left,
            "Invalid PSD rectangle"
        );
        ensure!(
            r.width() <= 4096 && r.height() <= 4096,
            "PSD layer or mask dimensions exceed 4096 pixels"
        );
        Ok(r)
    }
}
fn blend(key: &[u8; 4]) -> Option<BlendMode> {
    Some(match key {
        b"norm" => BlendMode::Normal,
        b"mul " => BlendMode::Multiply,
        b"scrn" => BlendMode::Screen,
        b"over" => BlendMode::Overlay,
        b"dark" => BlendMode::Darken,
        b"lite" => BlendMode::Lighten,
        b"div " => BlendMode::ColorDodge,
        b"idiv" => BlendMode::ColorBurn,
        b"hLit" => BlendMode::HardLight,
        b"sLit" => BlendMode::SoftLight,
        b"diff" => BlendMode::Difference,
        b"smud" => BlendMode::Exclusion,
        b"lddg" => BlendMode::Add,
        b"fsub" => BlendMode::Subtract,
        b"pass" => BlendMode::Through,
        _ => return None,
    })
}
fn layer(id: usize) -> Layer {
    Layer {
        id: LayerId(id as u64 + 1),
        name: format!("레이어 {}", id + 1),
        visible: true,
        locked: false,
        alpha_locked: false,
        clipped: false,
        opacity: 1.,
        blend_mode: BlendMode::Normal,
        pixels: Arc::new(Vec::new()),
        mask: None,
        reference: false,
        draft: false,
        kind: LayerKind::Raster,
        parent: None,
    }
}
fn document(width: u32, height: u32, layers: Vec<Layer>) -> Result<Document> {
    let mut doc = Document::new_with_paper(1, 1);
    doc.width = width;
    doc.height = height;
    doc.layers = layers;
    doc.active = doc
        .layers
        .iter()
        .rposition(|l| l.kind == LayerKind::Raster)
        .unwrap_or(0);
    doc.next_layer_id =
        doc.layers.iter().map(|l| l.id.0).max().unwrap_or(0) + 1;
    ensure!(doc.validate(), "PSD cannot be represented as a valid drawing");
    if let Some(index) = (0..doc.layers.len()).rev().find(|&i| {
        doc.layers[i].kind == LayerKind::Raster
            && doc.layer_ancestors_allow_edit(i)
    }) {
        doc.active = index;
    }
    Ok(doc)
}
fn tag<R: Read + Seek>(
    r: &mut Input<R>,
    state: &mut State,
    record: &mut Record,
) -> Result<()> {
    let signature = r.bytes::<4>()?;
    ensure!(
        signature == *b"8BIM" || signature == *b"8B64",
        "Invalid PSD layer tag signature"
    );
    let key = r.bytes::<4>()?;
    let size = r.u32()?;
    r.section(size.into(), |r| {
        match &key {
            b"luni" => {
                let count = r.u32()?; ensure!(count <= 4096, "PSD layer name is too long");
                let units = (0..count).map(|_| r.u16()).collect::<Result<Vec<_>>>()?;
                record.layer.name = String::from_utf16(&units).context("Invalid UTF-16 PSD layer name")?;
            }
            b"lsct" | b"lsdk" => {
                record.section = r.u32()?; ensure!(record.section <= 3, "Unknown PSD group divider");
                if r.end - r.pos >= 8 {
                    ensure!(r.bytes::<4>()? == *b"8BIM", "Invalid PSD group blend signature");
                    if let Some(mode) = blend(&r.bytes()?) { record.layer.blend_mode = mode; }
                    else { state.unsupported("지원하지 않는 폴더 합성 모드가 있습니다."); }
                }
            }
            b"lspf" => {
                let flags = r.u32()?; record.layer.alpha_locked |= flags & 1 != 0;
                record.layer.locked = flags & 6 != 0 || flags & 0x8000_0000 != 0;
            }
            b"lclr" => {
                let value = r.u16()?;
                record.label = match value { 0 => None, 1 => Some([220,80,80]),2 => Some([225,145,70]),3 => Some([225,200,80]),4 => Some([100,180,100]),5 => Some([90,145,220]),6 => Some([160,115,210]),7 => Some([150;3]), _ => None };
            }
            b"TySh" | b"tySh" => { state.check_cache = true; state.warn("글자는 저장된 픽셀 모양으로 가져옵니다. 글자 원본은 PSD에 남습니다."); }
            b"iOpa" => { if r.u8()? != 255 { state.unsupported("레이어 채우기 불투명도는 통합 이미지에서 유지됩니다."); } }
            b"knko" => { if r.u8()? != 0 { state.unsupported("녹아웃 효과는 통합 이미지에서 유지됩니다."); } }
            b"clbl" => { if r.u8()? != 1 { state.unsupported("특수 클리핑 합성 설정은 통합 이미지에서 유지됩니다."); } }
            b"tsly" => { if r.u8()? != 1 { state.unsupported("특수 투명도 합성은 통합 이미지에서 유지됩니다."); } }
            b"lyid" | b"lyvr" | b"lnsr" | b"shmd" | b"fxrp" | b"infx" => {}
            b"SoCo"|b"GdFl"|b"PtFl"|b"brit"|b"levl"|b"curv"|b"expA"|b"vibA"|b"hue "|b"hue2"|b"blnc"|b"blwh"|b"phfl"|b"mixr"|b"clrL"|b"nvrt"|b"post"|b"thrs"|b"grdm"|b"selc" => state.unsupported("조정·채우기 레이어는 통합 이미지에서 유지됩니다."),
            b"lrFX"|b"lfx2"|b"lfxs"|b"vmsk"|b"vsms"|b"SoLd"|b"SoLE"|b"PlLd"|b"plLd" => state.unsupported("레이어 효과·벡터 마스크·스마트 개체는 통합 이미지에서 유지됩니다."),
            _ => { state.check_cache = true; state.warn("추가 PSD 편집 정보는 원본에 남으며 픽셀 합성을 확인해 가져옵니다."); }
        } Ok(())
    })?;
    r.skip(u64::from(size % 2))
}
fn record<R: Read + Seek>(
    r: &mut Input<R>,
    state: &mut State,
    id: usize,
) -> Result<Record> {
    let rect = r.rect()?;
    let count = r.u16()?;
    ensure!(count <= 56, "Too many PSD layer channels");
    let mut channels = Vec::with_capacity(count.into());
    for _ in 0..count {
        let channel = r.i16()?;
        let length = r.u32()?;
        ensure!(length >= 2, "Truncated PSD channel");
        ensure!(
            !channels.iter().any(|(id, _)| *id == channel),
            "Duplicate PSD channel"
        );
        channels.push((channel, length));
    }
    ensure!(r.bytes::<4>()? == *b"8BIM", "Invalid PSD layer blend signature");
    let mode = blend(&r.bytes()?);
    if mode.is_none() {
        state.unsupported("지원하지 않는 레이어 합성 모드가 있습니다.");
    }
    let mut l = layer(id);
    l.opacity = f32::from(r.u8()?) / 255.;
    l.clipped = r.u8()? != 0;
    let flags = r.u8()?;
    l.visible = flags & 2 == 0;
    l.alpha_locked = flags & 1 != 0;
    if flags & 24 == 24 {
        state.check_cache = true;
    }
    r.u8()?;
    l.blend_mode = mode.unwrap_or(BlendMode::Normal);
    let mut record = Record {
        layer: l,
        rect,
        channels,
        mask: None,
        section: 0,
        label: None,
    };
    r.section32(|r| {
        record.mask = r.section32(|r| {
            if r.pos == r.end {
                return Ok(None);
            }
            let mut rect = r.rect()?;
            let background = r.u8()?;
            let flags = r.u8()?;
            if flags & 1 != 0 {
                rect.top += record.rect.top;
                rect.bottom += record.rect.top;
                rect.left += record.rect.left;
                rect.right += record.rect.left;
            }
            if flags & 16 != 0 {
                state.unsupported(
                    "마스크 농도·페더 설정은 통합 이미지에서 유지됩니다.",
                );
            }
            Ok(Some(Mask { rect, background, flags }))
        })?;
        r.section32(|r| {
            if r.end != r.pos {
                let size = (r.end - r.pos) as usize;
                ensure!(size <= 512, "Invalid PSD blend ranges");
                ensure!(
                    size.is_multiple_of(8),
                    "Invalid PSD blend ranges length"
                );
                let mut bytes = vec![0; size];
                r.read(&mut bytes)?;
                if !bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|v| *v == [0, 0, 255, 255])
                {
                    state.unsupported(
                        "고급 혼합 범위는 통합 이미지에서 유지됩니다.",
                    );
                }
            }
            Ok(())
        })?;
        let count = usize::from(r.u8()?);
        let mut name = vec![0; count];
        r.read(&mut name)?;
        // The legacy Pascal field uses MacRoman; a later `luni` tag overrides
        // it. Guessing UTF-8 can corrupt coincidentally valid byte sequences.
        record.layer.name = encoding_rs::MACINTOSH.decode(&name).0.into_owned();
        r.skip(((4 - (count + 1) % 4) % 4) as u64)?;
        let mut tags = 0;
        while r.end - r.pos >= 12 {
            ensure!(tags < 256, "Too many PSD layer tags");
            tag(r, state, &mut record)?;
            tags += 1;
        }
        Ok(())
    })?;
    if record.section == 1 || record.section == 2 {
        record.layer.kind = LayerKind::Folder;
        record.layer.alpha_locked = false;
    }
    if record.layer.kind != LayerKind::Folder
        && record.layer.blend_mode == BlendMode::Through
    {
        state.unsupported("픽셀 레이어의 통과 합성은 지원하지 않습니다.");
    }
    if record.section == 0
        && !rect.empty()
        && !(0..3)
            .all(|id| record.channels.iter().any(|(channel, _)| *channel == id))
    {
        state.unsupported(
            "픽셀 모양이 없는 레이어는 통합 이미지에서 유지됩니다.",
        );
    }
    if record.channels.iter().any(|(id, _)| *id > 2 || *id < -3) {
        state.warn("추가 알파·별색 채널은 원본 PSD에 남습니다.");
    }
    if record.channels.iter().any(|(id, _)| *id == -3) {
        state.unsupported(
            "복합 사용자/벡터 마스크는 통합 이미지에서 유지됩니다.",
        );
    }
    Ok(record)
}
fn rows<R: Read>(
    source: R,
    compression: u16,
    width: usize,
    height: usize,
    channels: usize,
    check: &dyn Fn() -> Result<()>,
    mut put: impl FnMut(usize, usize, &[u8]),
) -> Result<u64> {
    ensure!(compression <= 3, "Unsupported PSD compression");
    let mut row = vec![0; width];
    if compression >= 2 {
        let mut decoder = flate2::read::ZlibDecoder::new(source);
        for channel in 0..channels {
            for y in 0..height {
                check()?;
                decoder.read_exact(&mut row)?;
                if compression == 3 {
                    for x in 1..width {
                        row[x] = row[x].wrapping_add(row[x - 1]);
                    }
                }
                put(channel, y, &row);
            }
        }
        ensure!(
            decoder.read(&mut [0])? == 0,
            "PSD ZIP data exceeds declared dimensions"
        );
        return Ok(decoder.total_in());
    }
    let mut source = source;
    let mut lengths = Vec::new();
    let mut used = 0;
    if compression == 1 {
        for _ in 0..height * channels {
            let mut b = [0; 2];
            source.read_exact(&mut b)?;
            lengths.push(u16::from_be_bytes(b));
        }
        used += (height * channels * 2) as u64;
    }
    let mut encoded = Vec::new();
    for channel in 0..channels {
        for y in 0..height {
            check()?;
            if compression == 0 {
                source.read_exact(&mut row)?;
                used += width as u64;
            } else {
                let n = usize::from(lengths[channel * height + y]);
                encoded.resize(n, 0);
                source.read_exact(&mut encoded)?;
                packbits(&encoded, &mut row)?;
                used += n as u64;
            }
            put(channel, y, &row);
        }
    }
    Ok(used)
}
fn channel<R: Read + Seek>(
    r: &mut Input<R>,
    length: u64,
    rect: Bounds,
    check: &dyn Fn() -> Result<()>,
    put: impl FnMut(usize, usize, &[u8]),
) -> Result<()> {
    let end = r.after(length)?;
    let compression = r.u16()?;
    let payload = length - 2;
    if rect.empty() {
        ensure!(compression <= 3, "Unsupported PSD compression");
        return r.seek(end);
    }
    let used = rows(
        (&mut r.inner).take(payload),
        compression,
        rect.width(),
        rect.height(),
        1,
        check,
        put,
    )?;
    ensure!(
        used == payload
            || (used + 1 == payload && rect.width() * rect.height() % 2 == 1),
        "Invalid PSD channel data length"
    );
    r.seek(end)
}
fn put_row(
    dst: &mut [u8],
    global: Bounds,
    rect: Bounds,
    y: usize,
    layout: (usize, usize),
    values: &[u8],
    invert: bool,
) {
    let start = ((rect.top - global.top) as usize + y) * global.width()
        + (rect.left - global.left) as usize;
    for (x, value) in values.iter().enumerate() {
        dst[(start + x) * layout.1 + layout.0] =
            if invert { 255 - *value } else { *value };
    }
}
fn read_layers<R: Read + Seek>(
    r: &mut Input<R>,
    state: &mut State,
    width: u32,
    height: u32,
    check: &dyn Fn() -> Result<()>,
    inflated: &mut u64,
    composite_only: bool,
) -> Result<(Option<Document>, [u32; 2], bool, bool)> {
    let count = r.i16()?;
    let alpha = count < 0;
    let count = usize::from(count.unsigned_abs());
    if composite_only {
        // Only the sign and presence of records affect the stored composite.
        // Input::section will seek past layer records, masks and pixel data.
        return Ok((None, [0, 0], alpha, count > 0));
    }
    if count > 128 {
        state.unsupported(
            "현재 레이어 한도를 넘었습니다. 통합 이미지로 열 수 있습니다.",
        );
        return Ok((None, [0, 0], alpha, count > 0));
    }
    let mut records = Vec::with_capacity(count);
    for id in 0..count {
        check()?;
        records.push(record(r, state, id)?);
    }
    let mut global =
        Bounds { top: 0, left: 0, bottom: height.into(), right: width.into() };
    for record in &records {
        if record.section != 3 {
            if record.layer.kind != LayerKind::Folder {
                global = global.union(record.rect);
            }
            if let Some(mask) = &record.mask {
                global = global.union(mask.rect);
            }
        }
    }
    let real = records.iter().filter(|r| r.section != 3).count();
    if real > 64 {
        state.unsupported(
            "현재 레이어 한도를 넘었습니다. 통합 이미지로 열 수 있습니다.",
        );
    }
    if global.width() > 4096 || global.height() > 4096 {
        state.unsupported(
            "캔버스 밖 내용을 모두 보존할 크기 한도를 넘었습니다.",
        );
    }
    let units: u64 = records
        .iter()
        .filter(|r| r.section != 3)
        .map(|r| {
            4 * u64::from(r.layer.kind != LayerKind::Folder)
                + u64::from(r.mask.is_some())
        })
        .sum();
    let bytes = (global.width() as u64)
        .saturating_mul(global.height() as u64)
        .saturating_mul(units);
    if bytes > MAX_DECODED_BYTES {
        state.unsupported("레이어 픽셀 메모리 한도를 넘었습니다. 통합 이미지로 열 수 있습니다.");
    }
    if !state.editable || real == 0 {
        return Ok((None, [0, 0], alpha, count > 0));
    }
    let area = global.width() * global.height();
    for record in &mut records {
        check()?;
        if record.section != 3 {
            if record.layer.kind != LayerKind::Folder {
                record.layer.pixels = Arc::new(vec![0; area * 4]);
                if !record.rect.empty() {
                    let opaque = vec![255; record.rect.width()];
                    for y in 0..record.rect.height() {
                        put_row(
                            Arc::make_mut(&mut record.layer.pixels)
                                .as_mut_slice(),
                            global,
                            record.rect,
                            y,
                            (3, 4),
                            &opaque,
                            false,
                        );
                    }
                }
            }
            if let Some(mask) = &record.mask {
                let background = if mask.flags & 4 != 0 {
                    255 - mask.background
                } else {
                    mask.background
                };
                record.layer.mask = Some(LayerMask {
                    enabled: mask.flags & 2 == 0,
                    coverage: MaskCoverage::Dense(Arc::new(vec![
                        background;
                        area
                    ])),
                });
            }
        }
        for (id, length) in record.channels.clone() {
            check()?;
            let rect = if id == -2 {
                record
                    .mask
                    .as_ref()
                    .context("PSD mask channel has no mask bounds")?
                    .rect
            } else {
                record.rect
            };
            let is_pixel = record.section != 3
                && record.layer.kind != LayerKind::Folder
                && matches!(id, -1..=2);
            let is_mask = record.section != 3 && id == -2;
            if !is_pixel && !is_mask {
                r.skip(length.into())?;
                continue;
            }
            *inflated =
                inflated.saturating_add((rect.width() * rect.height()) as u64);
            ensure!(
                *inflated <= MAX_INFLATED_BYTES,
                "PSD decompression budget exceeded"
            );
            if is_mask {
                let mask = record.mask.as_ref().unwrap();
                let MaskCoverage::Dense(pixels) =
                    &mut record.layer.mask.as_mut().unwrap().coverage
                else {
                    unreachable!()
                };
                channel(r, length.into(), rect, check, |_, y, row| {
                    put_row(
                        Arc::make_mut(pixels).as_mut_slice(),
                        global,
                        rect,
                        y,
                        (0, 1),
                        row,
                        mask.flags & 4 != 0,
                    )
                })?;
            } else {
                let c = if id == -1 { 3 } else { id as usize };
                channel(r, length.into(), rect, check, |_, y, row| {
                    put_row(
                        Arc::make_mut(&mut record.layer.pixels).as_mut_slice(),
                        global,
                        rect,
                        y,
                        (c, 4),
                        row,
                        false,
                    )
                })?;
            }
        }
    }
    let mut layers = Vec::with_capacity(real);
    let mut stack = Vec::new();
    let mut labels = Vec::new();
    for mut record in records.into_iter().rev() {
        match record.section {
            3 => {
                ensure!(stack.pop().is_some(), "Unbalanced PSD group boundary");
                continue;
            }
            1 | 2 => {
                record.layer.parent = stack.last().copied();
                stack.push(record.layer.id);
            }
            _ => {
                record.layer.parent = stack.last().copied();
            }
        }
        if let Some(color) = record.label {
            labels.push((record.layer.id, color));
        }
        layers.push(record.layer);
    }
    ensure!(stack.is_empty(), "Unclosed PSD layer group");
    layers.reverse();
    let mut doc =
        document(global.width() as u32, global.height() as u32, layers)?;
    labels.sort_by_key(|(id, _)| id.0);
    doc.layer_colors = labels;
    Ok((
        Some(doc),
        [(-global.left) as u32, (-global.top) as u32],
        alpha,
        count > 0,
    ))
}
/// Decode a seekable, bounded PSD. The caller owns cancellation and import choice.
pub fn read(
    source: &mut (impl Read + Seek),
    cancelled: impl Fn() -> bool,
) -> Result<Imported> {
    decode(source, cancelled, None)
}

/// Decode only the stored compatibility image into a single RGBA layer.
/// No layer reconstruction, saved selections or fallback rendering. Charge the
/// larger of RGBA bytes and all inflated channel bytes before allocation, even
/// if the pixel stream later fails. Each image is limited to 64 MiB.
pub fn read_composite(
    source: &mut (impl Read + Seek),
    remaining: &mut u64,
    cancelled: impl Fn() -> bool,
) -> Result<Document> {
    decode(source, cancelled, Some(remaining))?
        .merged
        .context("PSD에 저장된 통합 이미지가 없습니다.")
}

fn decode(
    source: &mut (impl Read + Seek),
    cancelled: impl Fn() -> bool,
    budget: Option<&mut u64>,
) -> Result<Imported> {
    let composite_only = budget.is_some();
    let length = source.seek(SeekFrom::End(0))?;
    ensure!(length <= MAX_FILE_BYTES, "PSD exceeds the 512 MiB input limit");
    source.seek(SeekFrom::Start(0))?;
    let mut r =
        Input { inner: std::io::BufReader::new(source), pos: 0, end: length };
    let check = || {
        ensure!(!cancelled(), "PSD import cancelled");
        Ok(())
    };
    check()?;
    ensure!(r.bytes::<4>()? == *b"8BPS", "Not a PSD file");
    ensure!(r.u16()? == 1, "PSB files are not supported");
    ensure!(r.bytes::<6>()? == [0; 6], "Invalid PSD reserved header");
    let channels = usize::from(r.u16()?);
    ensure!((3..=56).contains(&channels), "Unsupported PSD channel count");
    let height = r.u32()?;
    let width = r.u32()?;
    ensure!(
        (1..=4096).contains(&width) && (1..=4096).contains(&height),
        "PSD canvas dimensions must be 1–4096 pixels"
    );
    ensure!(r.u16()? == 8, "Only 8-bit PSD is supported");
    ensure!(r.u16()? == 3, "Only RGB PSD is supported");
    let mut state = State {
        warnings: Vec::new(),
        editable: true,
        check_cache: false,
        merged_valid: true,
    };
    r.section32(|_| Ok(()))?;
    let mut channel_meta = channels::Metadata::default();
    r.section32(|r| {
        let mut count = 0;
        while r.pos < r.end {
            check()?;
            ensure!(count < 4096, "Too many PSD image resources");
            count += 1;
            ensure!(r.bytes::<4>()? == *b"8BIM", "Invalid PSD resource signature");
            let id = r.u16()?;
            let name = u64::from(r.u8()?);
            r.skip(name)?;
            r.skip((name + 1) % 2)?;
            let size = r.u32()?;
            r.section(size.into(), |r| {
                if id == 1039 {
                    state.warn("ICC 색상 변환은 지원하지 않으며 RGB 값을 그대로 가져옵니다.");
                }
                if id == 1057 {
                    r.u32()?;
                    state.merged_valid = r.u8()? != 0;
                }
                channel_meta.resource(id, r, &mut state)?;
                Ok(())
            })?;
            r.skip(u64::from(size % 2))?;
        }
        Ok(())
    })?;
    let mut layered = None;
    let mut origin = [0, 0];
    let mut alpha = false;
    let mut has_layer_records = false;
    let mut inflated = 0;
    let mut merged_transparency = false;
    r.section32(|r| {
        if r.pos == r.end {
            return Ok(());
        }
        r.section32(|r| {
            if r.pos != r.end {
                (layered, origin, alpha, has_layer_records) = read_layers(
                    r,
                    &mut state,
                    width,
                    height,
                    &check,
                    &mut inflated,
                    composite_only,
                )?;
            }
            Ok(())
        })?;
        if r.end - r.pos >= 4 {
            r.section32(|r| {
                if r.pos != r.end {
                    state.warn("전역 마스크 표시 정보는 원본 PSD에 남습니다.");
                }
                Ok(())
            })?;
        }
        let mut count = 0;
        while r.end - r.pos >= 12 {
            check()?;
            ensure!(count < 256, "Too many PSD global tags");
            count += 1;
            let sig = r.bytes::<4>()?;
            ensure!(
                sig == *b"8BIM" || sig == *b"8B64",
                "Invalid PSD global tag"
            );
            let key = r.bytes::<4>()?;
            let size = r.u32()?;
            r.section(size.into(), |r| {
                if key == *b"Mtrn" {
                    merged_transparency = true;
                }
                if key == *b"Layr"
                    && layered.is_none()
                    && state.editable
                    && !(composite_only && has_layer_records)
                {
                    (layered, origin, alpha, has_layer_records) = read_layers(
                        r,
                        &mut state,
                        width,
                        height,
                        &check,
                        &mut inflated,
                        composite_only,
                    )?;
                }
                Ok(())
            })?;
            r.skip(u64::from(size % 2))?;
        }
        Ok(())
    })?;
    let mut saved = Vec::new();
    let mut retained = channels::retained_base(
        layered.as_ref(),
        u64::from(width) * u64::from(height),
    );
    let mut merged = if state.merged_valid && r.end - r.pos >= 2 {
        let count = width as usize * height as usize;
        inflated = inflated.saturating_add(count as u64 * channels as u64);
        ensure!(
            inflated <= MAX_INFLATED_BYTES,
            "PSD decompression budget exceeded"
        );
        let transparent = channel_meta.transparency(
            channels,
            alpha || merged_transparency,
            has_layer_records,
        )?;
        if let Some(remaining) = budget {
            let charge = count as u64 * channels.max(4) as u64;
            ensure!(
                charge <= 64 * 1024 * 1024,
                "PSD 통합 이미지와 채널은 압축 해제 후 최대 64 MiB입니다."
            );
            *remaining = remaining
                .checked_sub(charge)
                .context("PSD 통합 이미지의 전체 픽셀 한도를 넘었습니다.")?;
        } else {
            saved = channels::prepare(
                &channel_meta,
                channels,
                transparent,
                count,
                retained,
                &mut state,
            );
            retained += count as u64 * saved.len() as u64;
        }
        let mut pixels = vec![0; count * 4];
        for p in pixels.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
        let compression = r.u16()?;
        let payload = r.end - r.pos;
        let used = rows(
            (&mut r.inner).take(payload),
            compression,
            width as usize,
            height as usize,
            channels,
            &check,
            |c, y, row| {
                if c < 3 || Some(c) == transparent {
                    let component = if c < 3 { c } else { 3 };
                    for (x, value) in row.iter().enumerate() {
                        pixels[(y * width as usize + x) * 4 + component] =
                            *value;
                    }
                }
                channels::row(&mut saved, c, y, width as usize, row);
            },
        )?;
        ensure!(
            used == payload || used + 1 == payload,
            "Invalid PSD merged data length"
        );
        if transparent.is_some() {
            for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                if i % 65536 == 0 {
                    check()?;
                }
                let a = i32::from(p[3]);
                for c in &mut p[..3] {
                    *c = if a == 0 {
                        0
                    } else {
                        ((i32::from(*c) * 255 - 255 * (255 - a) + a / 2) / a)
                            .clamp(0, 255) as u8
                    };
                }
            }
        }
        let mut l = layer(0);
        l.name = "통합 이미지".into();
        l.pixels = Arc::new(pixels);
        Some(document(width, height, vec![l])?)
    } else {
        None
    };
    if composite_only {
        ensure!(
            merged.is_some(),
            "PSD에 저장된 통합 이미지가 없습니다. 호환성을 켜고 다시 저장하거나 PNG를 선택하세요."
        );
    }
    let mut appearance_matches = None;
    if let (Some(doc), Some(merged)) = (&layered, &merged) {
        check()?;
        let expected = &merged.layers[0].pixels;
        let mut differs = false;
        for y in (0..height).step_by(32) {
            check()?;
            let end = (y + 32).min(height);
            let actual = doc.composite_region(PixelRect {
                x0: origin[0],
                y0: origin[1] + y,
                x1: origin[0] + width,
                y1: origin[1] + end,
            });
            let expected =
                &expected[(y * width * 4) as usize..(end * width * 4) as usize];
            differs = actual
                .as_chunks::<4>()
                .0
                .iter()
                .zip(expected.as_chunks::<4>().0.iter())
                .any(|(a, b)| {
                    a[3].abs_diff(b[3]) > 1
                        || (0..3).any(|c| {
                            (i32::from(a[c]) * i32::from(a[3])
                                - i32::from(b[c]) * i32::from(b[3]))
                            .abs()
                                > 510
                        })
                });
            if differs {
                break;
            }
        }
        appearance_matches = Some(!differs);
        if differs {
            state.warn("레이어 합성과 PSD 통합 이미지가 다릅니다. 저장된 원본 모양은 통합 이미지로 열 수 있습니다.");
            if state.check_cache {
                layered = None;
            }
        }
    } else if state.check_cache {
        state.unsupported(
            "추가 편집 정보의 픽셀 합성을 확인할 통합 이미지가 없습니다.",
        );
        layered = None;
    }
    ensure!(
        layered.is_some() || merged.is_some(),
        "PSD has no supported layer data or compatible merged image"
    );
    check()?;
    if let Some(doc) = &mut merged {
        channels::attach(
            doc,
            &saved,
            [width, height],
            [0, 0],
            &mut retained,
            &mut state,
            &check,
        )?;
    }
    if let Some(doc) = &mut layered {
        channels::attach(
            doc,
            &saved,
            [width, height],
            origin,
            &mut retained,
            &mut state,
            &check,
        )?;
    }
    if let Some(doc) = &layered
        && (doc.width != width || doc.height != height)
    {
        state.warn("캔버스 밖 픽셀을 보존하려면 전체 영역으로 가져오세요. 원래 캔버스 크기도 함께 표시합니다.");
    }
    Ok(Imported {
        layered,
        merged,
        original_size: [width, height],
        origin,
        warnings: state.warnings,
        appearance_matches,
    })
}

#[cfg(test)]
mod tests;
