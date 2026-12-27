//! GIMP Palette version 2 and legacy unnamed files.
use super::{Ink, exchange::Pages, hex_text};
use anyhow::{Result, bail, ensure};

fn byte(field: &str) -> Option<u8> {
    if !field.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    field.parse().ok()
}

pub(super) fn parse<'a>(
    text: &'a str,
    fallback: &'a str,
) -> Result<(&'a str, Pages)> {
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
    let mut pages = Pages::default();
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
        pages.push(rgb)?;
    }
    Ok((name, pages))
}

pub(super) fn encode(name: &str, colors: &[Ink]) -> Result<Vec<u8>> {
    use std::fmt::Write;
    let mut text = format!("GIMP Palette\nName: {}\nColumns: 0\n#\n", name);
    for &ink in colors {
        let [r, g, b] = ink;
        writeln!(text, "{r:3} {g:3} {b:3}\t{}", hex_text(ink))?;
    }
    Ok(text.into_bytes())
}
