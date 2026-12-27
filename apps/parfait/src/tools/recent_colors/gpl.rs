//! Local GIMP Palette exchange. Preserve ordered sRGB triples, including
//! repeated swatches, without relaxing the per-set uniqueness invariant.
use super::{
    ColorSets, Ink, LIMIT, hex_text,
    sets::{MAX_SETS, NAME_LEN},
};
use anyhow::{Result, bail, ensure};
use std::{fs::File, io::Read, path::Path};

const MAX_BYTES: u64 = 128 * 1024;

fn byte(field: &str) -> Option<u8> {
    if !field.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    field.parse().ok()
}

fn parse<'a>(
    text: &'a str,
    fallback: &'a str,
) -> Result<(&'a str, Vec<Vec<Ink>>)> {
    let mut lines =
        text.trim_start_matches('\u{feff}').lines().enumerate().peekable();
    ensure!(
        lines.next() == Some((0, "GIMP Palette")),
        "GIMP Palette 파일이 아닙니다."
    );
    let mut name = fallback;
    if let Some(title) = lines.peek().and_then(|(_, s)| s.strip_prefix("Name:"))
    {
        if !title.trim().is_empty() {
            name = title.trim();
        }
        lines.next();
        if let Some(cols) =
            lines.peek().and_then(|(_, s)| s.strip_prefix("Columns:"))
        {
            ensure!(
                byte(cols.trim()).is_some(),
                "견본 열 수는 0~255여야 합니다."
            );
            lines.next();
        }
    }
    ensure!(
        !name.chars().any(char::is_control),
        "견본 이름에 제어 문자가 있습니다."
    );
    let mut pages = Vec::<Vec<Ink>>::new();
    for (index, line) in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_ascii_whitespace();
        let mut rgb = [0; 3];
        for channel in &mut rgb {
            let Some(value) = fields.next().and_then(byte) else {
                bail!(
                    "{}행의 RGB 값이 잘못되었습니다. 0~255 범위를 확인하세요.",
                    index + 1
                );
            };
            *channel = value;
        }
        if pages.last().is_none_or(|p| p.len() == LIMIT || p.contains(&rgb)) {
            ensure!(
                pages.len() < MAX_SETS,
                "24색 또는 중복색에서 나누면 16세트를 초과합니다."
            );
            pages.push(Vec::new());
        }
        pages.last_mut().unwrap().push(rgb);
    }
    ensure!(!pages.is_empty(), "가져올 RGB 견본이 없습니다.");
    Ok((name, pages))
}

impl ColorSets {
    pub(super) fn import_gpl(&mut self, path: &Path) -> Result<(usize, usize)> {
        let meta = path.metadata()?;
        ensure!(meta.is_file(), "일반 파일을 선택하세요.");
        ensure!(
            meta.len() <= MAX_BYTES,
            "128 KiB 이하의 견본 파일을 선택하세요."
        );
        let mut bytes = Vec::new();
        File::open(path)?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= MAX_BYTES, "견본 파일이 너무 큽니다.");
        let text = std::str::from_utf8(&bytes).map_err(|_| {
            anyhow::anyhow!("UTF-8로 저장된 견본을 선택하세요.")
        })?;
        let fallback =
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("가져온 견본");
        let (title, pages) = parse(text, fallback)?;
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

    pub(super) fn export_gpl(&self, path: &Path) -> Result<()> {
        use std::fmt::Write;
        ensure!(!self.pins().0.is_empty(), "내보낼 견본이 없습니다.");
        let exact = path.extension().is_some();
        let dest = if exact {
            ensure!(
                path.extension().is_some_and(|s| s.eq_ignore_ascii_case("gpl")),
                "확장자를 .gpl로 지정하세요."
            );
            path.to_owned()
        } else {
            path.with_extension("gpl")
        };
        let mut text =
            format!("GIMP Palette\nName: {}\nColumns: 0\n#\n", self.name());
        for &ink in &self.pins().0 {
            let [r, g, b] = ink;
            writeln!(text, "{r:3} {g:3} {b:3}\t{}", hex_text(ink))?;
        }
        crate::file_exports::write_small_export(&dest, text.as_bytes(), exact)
    }
}
