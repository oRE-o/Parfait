//! Local swatch exchange. Preserve ordered sRGB triples, including
//! repeated swatches, without relaxing the per-set uniqueness invariant.
use super::{
    ColorSets, Ink, LIMIT, aco, gpl, palette,
    sets::{MAX_SETS, NAME_LEN},
};
use anyhow::{Result, ensure};
use std::{fs::File, io::Read, path::Path};

const MAX_BYTES: u64 = 128 * 1024;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Format {
    #[default]
    Gpl,
    Aco,
    Act,
    Pal,
    Hex,
}

impl Format {
    pub(super) const ALL: [Self; 5] =
        [Self::Gpl, Self::Aco, Self::Act, Self::Pal, Self::Hex];
    pub(super) fn for_input(path: &Path) -> Option<Self> {
        let ext = path.extension()?;
        Self::ALL.into_iter().find(|f| ext.eq_ignore_ascii_case(f.extension()))
    }
    pub(super) fn extension(self) -> &'static str {
        match self {
            Self::Gpl => "gpl",
            Self::Aco => "aco",
            Self::Act => "act",
            Self::Pal => "pal",
            Self::Hex => "hex",
        }
    }
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Gpl => "GIMP Palette",
            Self::Aco => "Photoshop RGB",
            Self::Act => "Adobe Color Table",
            Self::Pal => "JASC-PAL 0100",
            Self::Hex => "HEX · RRGGBB",
        }
    }
}

#[derive(Default)]
pub(super) struct Pages(Vec<Vec<Ink>>);

impl Pages {
    pub(super) fn push(&mut self, rgb: Ink) -> Result<()> {
        let pages = &mut self.0;
        if pages.last().is_none_or(|p| p.len() == LIMIT || p.contains(&rgb)) {
            ensure!(
                pages.len() < MAX_SETS,
                "24색 또는 중복색에서 나누면 16세트를 초과합니다."
            );
            pages.push(Vec::new());
        }
        pages.last_mut().unwrap().push(rgb);
        Ok(())
    }
}

impl ColorSets {
    pub(super) fn import_palette(
        &mut self,
        path: &Path,
    ) -> Result<(usize, usize)> {
        let meta = path.metadata()?;
        ensure!(meta.is_file(), "일반 파일을 선택하세요.");
        ensure!(
            meta.len() <= MAX_BYTES,
            "128 KiB 이하의 견본 파일을 선택하세요."
        );
        let mut bytes = Vec::new();
        File::open(path)?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= MAX_BYTES, "견본 파일이 너무 큽니다.");
        let fallback =
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("가져온 견본");
        let text = || {
            std::str::from_utf8(&bytes).map_err(|_| {
                anyhow::anyhow!("UTF-8로 저장된 견본을 선택하세요.")
            })
        };
        let (title, Pages(pages)) = match Format::for_input(path) {
            Some(Format::Aco) => (fallback, aco::parse(&bytes)?),
            Some(Format::Act) => (fallback, palette::act(&bytes)?),
            Some(Format::Hex) => (fallback, palette::hex(text()?)?),
            Some(Format::Pal) => (fallback, palette::jasc(text()?)?),
            Some(Format::Gpl) => gpl::parse(text()?, fallback)?,
            None => anyhow::bail!("지원하지 않는 색상표 확장자입니다."),
        };
        ensure!(
            !title.chars().any(char::is_control),
            "견본 이름에 제어 문자가 있습니다."
        );
        ensure!(!pages.is_empty(), "가져올 RGB 견본이 없습니다.");
        let count = pages.len();
        let first = self.len();
        ensure!(
            first + count <= MAX_SETS,
            "새 세트 {count}개가 필요합니다. 남은 자리 {}개",
            MAX_SETS - first
        );
        let title = crate::ui_text::display_name(title.trim());
        let title = if title.is_empty() { "가져온 견본" } else { &title };
        let mut draft = self.clone();
        let mut total = 0;
        for colors in pages {
            let name = (1..=MAX_SETS + 1)
                .find_map(|i| {
                    let suffix =
                        if i == 1 { String::new() } else { format!(" {i}") };
                    let mut candidate: String =
                        title.chars().take(NAME_LEN - suffix.len()).collect();
                    candidate.push_str(&suffix);
                    draft.name_for(draft.len(), &candidate).ok()
                })
                .ok_or_else(|| {
                    anyhow::anyhow!("새 견본 이름을 만들 수 없습니다.")
                })?;
            draft.add(false);
            draft.rename(&name).map_err(anyhow::Error::msg)?;
            total += colors.len();
            draft.pins_mut().0 = colors;
        }
        draft.select(first);
        *self = draft;
        Ok((total, count))
    }

    pub(super) fn export_palette(
        &self,
        path: &Path,
        format: Format,
    ) -> Result<()> {
        let ext = format.extension();
        ensure!(!self.pins().0.is_empty(), "내보낼 견본이 없습니다.");
        let exact = path.extension().is_some();
        let dest = if exact {
            ensure!(
                path.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext)),
                "확장자를 .{ext}로 지정하세요."
            );
            path.to_owned()
        } else {
            path.with_extension(ext)
        };
        let bytes = match format {
            Format::Gpl => gpl::encode(self.name(), &self.pins().0)?,
            Format::Aco => aco::encode(&self.pins().0),
            Format::Act => palette::encode_act(&self.pins().0),
            Format::Pal => palette::encode_jasc(&self.pins().0)?,
            Format::Hex => palette::encode_hex(&self.pins().0)?,
        };
        crate::file_exports::write_small_export(&dest, &bytes, exact)
    }
}
