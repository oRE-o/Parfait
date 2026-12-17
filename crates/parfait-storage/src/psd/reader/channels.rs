//! Saved RGB/8 alpha channels, separate from composite transparency.
use super::*;

// The caller reserves 512 MiB, including previews and compositor scratch.
const MAX_RETAINED_BYTES: u64 = 384 * 1024 * 1024;
#[derive(Default)]
pub(super) struct Metadata {
    pascal: Vec<String>,
    unicode: Vec<String>,
    ids: Vec<u32>,
}
impl Metadata {
    pub(super) fn resource<R: Read + Seek>(
        &mut self,
        id: u16,
        r: &mut Input<R>,
        state: &mut State,
    ) -> Result<()> {
        match id {
            1006 | 1045 => {
                let mut names = Vec::new();
                while r.pos < r.end {
                    ensure!(names.len() < 56, "Too many PSD alpha names");
                    let name = if id == 1006 {
                        let mut bytes = vec![0; usize::from(r.u8()?)];
                        r.read(&mut bytes)?;
                        encoding_rs::MACINTOSH.decode(&bytes).0.into_owned()
                    } else {
                        let n = r.u32()?;
                        ensure!(n <= 4096, "PSD alpha name is too long");
                        let units = (0..n)
                            .map(|_| r.u16())
                            .collect::<Result<Vec<_>>>()?;
                        String::from_utf16(&units)
                            .context("Invalid UTF-16 PSD alpha name")?
                    };
                    let name = name.trim_end_matches('\0');
                    let clean: String = name
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(128)
                        .collect();
                    if clean != name {
                        state.warn("선택 채널 이름의 제어 문자와 128자를 넘는 부분을 정리했습니다.");
                    }
                    names.push(clean);
                }
                if id == 1006 {
                    self.pascal = names;
                } else {
                    self.unicode = names;
                }
            }
            1053 => {
                let n = r.end - r.pos;
                ensure!(
                    n.is_multiple_of(4) && n / 4 <= 56,
                    "Invalid PSD alpha identifiers"
                );
                self.ids =
                    (0..n / 4).map(|_| r.u32()).collect::<Result<_>>()?;
                ensure!(
                    self.ids.iter().filter(|&&id| id == 0).count() <= 1,
                    "Ambiguous PSD transparency identifiers"
                );
            }
            1007 | 1077 => {
                if id == 1077 && r.u32()? != 1 {
                    state.warn(
                        "선택 채널의 새 표시 설정은 원본 PSD에 남습니다.",
                    );
                    return Ok(());
                }
                let size = if id == 1007 { 14 } else { 13 };
                ensure!(
                    (r.end - r.pos).is_multiple_of(size)
                        && (r.end - r.pos) / size <= 56,
                    "Invalid PSD alpha display information"
                );
                while r.pos < r.end {
                    r.skip(12)?;
                    let mode = r.u8()?;
                    if mode == 2 {
                        state.warn("별색 채널의 이름과 원시 영역은 저장 선택으로 보관합니다. 별색 잉크와 표시색은 지원하지 않습니다.");
                    } else if mode != 0 {
                        state.warn("선택 채널의 표시 방식은 원본 PSD에 남으며 영역 값은 그대로 보관합니다.");
                    }
                    if id == 1007 {
                        r.skip(1)?;
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }
    pub(super) fn transparency(
        &self,
        channels: usize,
        declared: bool,
        records: bool,
    ) -> Result<Option<usize>> {
        ensure!(
            self.ids.len() <= channels - 3,
            "Too many PSD alpha identifiers"
        );
        if declared {
            ensure!(channels > 3, "Missing PSD merged transparency channel");
            return Ok(Some(3));
        }
        if let Some(i) = self.ids.iter().position(|&id| id == 0) {
            return Ok(Some(channels - self.ids.len() + i));
        }
        // Old merged-only RGBA files often omit all channel metadata. Named
        // alphas/positive identifiers instead describe stored regions.
        Ok((!records
            && channels == 4
            && self.ids.is_empty()
            && self.pascal.is_empty()
            && self.unicode.is_empty())
        .then_some(3))
    }
    fn name(
        &self,
        channel: usize,
        position: usize,
        saved: usize,
        channels: usize,
        state: &mut State,
    ) -> String {
        let names =
            if self.unicode.is_empty() { &self.pascal } else { &self.unicode };
        let index = if names.len() == saved {
            Some(position)
        } else if names.len() == channels - 3 {
            Some(channel - 3)
        } else {
            None
        };
        if !names.is_empty() && index.is_none() {
            state.warn("선택 채널 이름 수가 영역 수와 달라 일부 이름을 기본 이름으로 가져옵니다.");
        }
        index
            .and_then(|i| names.get(i))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("알파 채널 {}", position + 1))
    }
}
pub(super) struct Saved {
    channel: usize,
    name: String,
    values: Arc<Vec<u8>>,
}
pub(super) fn retained_base(layered: Option<&Document>, pixels: u64) -> u64 {
    layered.map_or(0, Document::logical_pixel_bytes).saturating_add(pixels * 4)
}
pub(super) fn prepare(
    meta: &Metadata,
    channels: usize,
    transparent: Option<usize>,
    pixels: usize,
    base: u64,
    state: &mut State,
) -> Vec<Saved> {
    let count = channels - 3 - usize::from(transparent.is_some());
    if base.saturating_add(pixels as u64 * count as u64) > MAX_RETAINED_BYTES {
        if count != 0 {
            state.warn("메모리 한도로 추가 선택 채널을 가져오지 않았습니다. 영역은 원본 PSD에 남습니다.");
        }
        return Vec::new();
    }
    (3..channels)
        .filter(|c| Some(*c) != transparent)
        .enumerate()
        .map(|(i, c)| Saved {
            channel: c,
            name: meta.name(c, i, count, channels, state),
            values: Arc::new(vec![0; pixels]),
        })
        .collect()
}
pub(super) fn row(
    saved: &mut [Saved],
    channel: usize,
    y: usize,
    width: usize,
    row: &[u8],
) {
    if let Some(s) = saved.iter_mut().find(|s| s.channel == channel) {
        // No Arc clones exist before decoding completes.
        Arc::get_mut(&mut s.values).unwrap()[y * width..(y + 1) * width]
            .copy_from_slice(row);
    }
}
pub(super) fn attach(
    doc: &mut Document,
    saved: &[Saved],
    size: [u32; 2],
    origin: [u32; 2],
    retained: &mut u64,
    state: &mut State,
    check: &impl Fn() -> Result<()>,
) -> Result<()> {
    if saved.is_empty() {
        return Ok(());
    }
    if doc.layers.len() + saved.len() > 64
        || !doc.can_allocate_layers(saved.len())
    {
        state.warn("레이어 수 한도로 이 열기 방식에는 저장 선택을 추가하지 않았습니다. 다른 열기 방식과 원본 PSD를 확인해 주세요.");
        return Ok(());
    }
    let expanded = [doc.width, doc.height] != size;
    let extra = if expanded {
        u64::from(doc.width) * u64::from(doc.height) * saved.len() as u64
    } else {
        0
    };
    if retained.saturating_add(extra) > MAX_RETAINED_BYTES {
        state.warn("캔버스 밖 영역을 포함하는 저장 선택은 메모리 한도로 복원하지 않았습니다. 원본 크기의 통합 이미지로 열면 선택 영역을 보관할 수 있습니다.");
        return Ok(());
    }
    ensure!(
        origin[0] + size[0] <= doc.width && origin[1] + size[1] <= doc.height,
        "PSD alpha origin exceeds the drawing"
    );
    for s in saved.iter().rev() {
        check()?;
        let coverage = if expanded {
            let mut values = vec![0; doc.width as usize * doc.height as usize];
            for y in 0..size[1] as usize {
                check()?;
                let dst = (y + origin[1] as usize) * doc.width as usize
                    + origin[0] as usize;
                values[dst..dst + size[0] as usize].copy_from_slice(
                    &s.values[y * size[0] as usize..(y + 1) * size[0] as usize],
                );
            }
            MaskCoverage::Dense(Arc::new(values))
        } else {
            MaskCoverage::Dense(s.values.clone())
        };
        let mut l = layer(0);
        l.id =
            doc.allocate_layer_id().context("PSD alpha layer ID overflow")?;
        l.name.clone_from(&s.name);
        l.kind = LayerKind::Selection;
        l.visible = false;
        l.mask = Some(LayerMask { enabled: true, coverage });
        doc.layers.push(l);
    }
    *retained += extra;
    ensure!(doc.validate(), "Invalid drawing after restoring PSD alphas");
    Ok(())
}
