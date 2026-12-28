//! Import the public GIMP generated-brush fields as a static coverage mask.
//! https://developer.gimp.org/core/standards/vbr/
use super::{Item, Source, formats};
use anyhow::{Context, Result, bail, ensure};
use parfait_storage::abr::Sample;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Circle,
    Diamond,
    Square,
}

struct Parameters<'a> {
    name: &'a str,
    shape: Shape,
    spacing: f32,
    radius: f32,
    spikes: u8,
    hardness: f32,
    ratio: f32,
    angle: f32,
}

pub(super) const LIMIT: u64 = 4096;

fn parse(bytes: &[u8]) -> Result<Parameters<'_>> {
    ensure!(bytes.len() <= LIMIT as usize, "VBR은 최대 4 KiB입니다.");
    let text =
        std::str::from_utf8(bytes).context("VBR은 UTF-8 형식이어야 합니다.")?;
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    ensure!(lines.next() == Some("GIMP-VBR"), "GIMP VBR 서명이 없습니다.");
    let shaped = match lines.next() {
        Some("1.0") => false,
        Some("1.5") => true,
        _ => bail!("GIMP VBR 1.0과 1.5만 지원합니다."),
    };
    let name = lines.next().context("VBR 이름이 없습니다.")?;
    ensure!(
        !name.trim().is_empty()
            && name.len() <= 255
            && !name.chars().any(char::is_control),
        "VBR 이름은 UTF-8로 1~255바이트여야 합니다."
    );
    let shape = if shaped {
        match lines.next() {
            Some("circle") => Shape::Circle,
            Some("diamond") => Shape::Diamond,
            Some("square") => Shape::Square,
            _ => bail!("VBR은 원·마름모·사각형만 지원합니다."),
        }
    } else {
        Shape::Circle
    };
    let field = |raw: Option<&str>, label: &str, low: f32, high: f32| {
        raw.and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| (low..=high).contains(v))
            .with_context(|| {
                format!("VBR {label} 값을 확인하세요 ({low}~{high}).")
            })
    };
    let spacing = field(lines.next(), "간격", 0., 1000.)?;
    let radius = field(lines.next(), "반지름", 0.1, 4000.)?;
    let spikes = if shaped {
        lines
            .next()
            .and_then(|s| s.trim().parse::<u8>().ok())
            .filter(|v| (2..=20).contains(v))
            .context("VBR 꼭짓점 수는 2~20의 정수여야 합니다.")?
    } else {
        2
    };
    let hardness = field(lines.next(), "경도", 0., 1.)?;
    let ratio = field(lines.next(), "가로세로 비율", 1., 20.)?;
    let angle = field(lines.next(), "각도", -180., 180.)?;
    ensure!(
        lines.all(|s| s.trim().is_empty()),
        "VBR 뒤에 추가 데이터가 있습니다."
    );
    Ok(Parameters {
        name: name.trim(),
        shape,
        spacing,
        radius,
        spikes,
        hardness,
        ratio,
        angle,
    })
}

impl Parameters<'_> {
    // Fold into the nearest radial sector for a rosette. In that sector
    // use the Euclidean, Manhattan or Chebyshev distance to form the tip.
    fn distance(&self, x: f32, y: f32) -> f32 {
        let (u, v) = if self.spikes == 2 {
            (x.abs(), y.abs())
        } else {
            let period = TAU / f32::from(self.spikes);
            let phase = y.atan2(x) / period;
            let (sin, cos) = ((phase - phase.round()) * period).sin_cos();
            let r = x.hypot(y);
            (r * cos, r * sin.abs())
        };
        let v = v * self.ratio;
        match self.shape {
            Shape::Circle => u.hypot(v),
            Shape::Square => u.max(v),
            Shape::Diamond => u + v,
        }
    }

    fn render(
        &self,
        filename: &str,
        check: &impl Fn() -> Result<()>,
    ) -> Result<Item> {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        // Retain square corners when the stamp is rotated. Account for the
        // added transparent border in both brush size and stamp spacing.
        let extent = if self.shape != Shape::Square {
            1.
        } else if self.spikes == 2 {
            (cos.abs() + sin.abs() / self.ratio)
                .max(sin.abs() + cos.abs() / self.ratio)
                .max(1.)
        } else {
            1f32.hypot(1. / self.ratio)
        };
        let diameter = self.radius * 2.;
        let size = (diameter * extent).clamp(1., 512.);
        // An odd grid samples the center even on very narrow nibs.
        let side = (size.ceil() as usize).clamp(65, 255) | 1;
        let step = 2. * extent / side as f32;
        let feather = (1. - self.hardness).max(step);
        let mut mask = Vec::with_capacity(side * side);
        for row in 0..side {
            check()?;
            let y = (row as f32 + 0.5) * step - extent;
            for col in 0..side {
                let x = (col as f32 + 0.5) * step - extent;
                let d = self.distance(x * cos + y * sin, y * cos - x * sin);
                let alpha = ((1. - d + 0.5 * step) / feather).clamp(0., 1.);
                mask.push((alpha * 255.).round() as u8);
            }
        }
        let spacing = (self.spacing / (100. * extent)).clamp(0.01, 10.);
        let name =
            crate::ui_text::display_name(self.name).chars().take(32).collect();
        let sample = Sample { index: 1, width: side, height: side, side, mask };
        let mut item = formats::make_item(
            Source::Vbr,
            name,
            filename,
            sample,
            Some(spacing),
            None,
        );
        item.preset.brush.size = size;
        let shape = match self.shape {
            Shape::Circle => "원 · Circle",
            Shape::Square => "사각형 · Square",
            Shape::Diamond => "마름모 · Diamond",
        };
        item.source_info = Some(format!(
            "{shape} · 꼭짓점 {} · {}° · {}:1\n원본 반지름 {} px · 경도 {} · 간격 {}%\n적용 크기 {size:.1} px · 고정 마스크 근사",
            self.spikes, self.angle, self.ratio, self.radius, self.hardness, self.spacing,
        ).into());
        Ok(item)
    }
}

pub(super) fn read(
    data: &[u8],
    filename: &str,
    check: &impl Fn() -> Result<()>,
    budget: &mut usize,
) -> Result<Vec<Item>> {
    let params = parse(data)?;
    *budget =
        budget.checked_sub(1).context("한 번에 VBR은 최대 128개입니다.")?;
    Ok(vec![params.render(filename, check)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brushes::BrushTip;

    #[test]
    fn generated_tips_convert_size_spacing_rotation_and_edges() {
        let make = |source: &str| {
            let item = read(source.as_bytes(), "pen.vbr", &|| Ok(()), &mut 1)
                .unwrap()
                .pop()
                .unwrap();
            let b = item.preset.brush;
            assert!(b.validate());
            let BrushTip::Image { width, mask, .. } = b.tip else { panic!() };
            (b.size, b.spacing, width as usize, mask)
        };
        let basic = "GIMP-VBR\r\n1.0\r\nPen\r\n12.5\r\n24.5\r\n1\r\n3\r\n0\r\n";
        let (size, spacing, side, mask) = make(basic);
        assert_eq!((size, spacing), (49., 0.125));
        let mid = side / 2;
        let x = mid * side + mid + side / 4;
        let y = (mid + side / 4) * side + mid;
        assert_eq!((mask[x], mask[y]), (255, 0));
        let vertical = make(&basic.replace("\r\n0\r\n", "\r\n90\r\n")).3;
        assert_eq!((vertical[x], vertical[y]), (0, 255));
        let soft = make(&basic.replace("\r\n1\r\n", "\r\n0\r\n")).3;
        assert!((100..160).contains(&soft[x]));
        let square = "GIMP-VBR\n1.5\nTile\nsquare\n50\n20\n2\n1\n1\n45";
        let (size, spacing, _, rotated) = make(square);
        assert!((size - 40. * 2f32.sqrt()).abs() < 0.001);
        assert!((size * spacing - 20.).abs() < 0.001);
        assert_eq!(rotated[0], 0);
        assert_ne!(rotated[mid], 0);
        let (size, spacing, side, mask) =
            make("GIMP-VBR\n1.5\nThin\ncircle\n0\n4000\n2\n0\n20\n180");
        assert_eq!((size, spacing, side), (512., 0.01, 255));
        assert_eq!(mask[mask.len() / 2], 255);
    }

    #[test]
    fn invalid_or_unbounded_recipes_never_reach_the_library() {
        let valid = "GIMP-VBR\n1.5\nInk\ndiamond\n15\n10\n6\n0.7\n3\n30";
        let mut fields: Vec<_> = valid.lines().collect();
        for (i, bad) in [
            (0, "GIMP"),
            (1, "2.0"),
            (2, ""),
            (2, "bad\0"),
            (3, "star"),
            (4, "-5"),
            (4, "inf"),
            (5, "NaN"),
            (5, "4001"),
            (6, "21"),
            (6, "3.5"),
            (7, "1.1"),
            (8, "0.5"),
            (9, "181"),
            (9, "0\nextra"),
        ] {
            let old = std::mem::replace(&mut fields[i], bad);
            assert!(parse(fields.join("\n").as_bytes()).is_err(), "{i} {bad}");
            fields[i] = old;
        }
        assert!(parse(fields[..9].join("\n").as_bytes()).is_err());
        assert!(parse(&[255; 4]).is_err());
        assert!(parse(&[0; 4097]).is_err());
        assert!(read(valid.as_bytes(), "a", &|| Ok(()), &mut 0).is_err());
        let n = std::cell::Cell::new(0);
        let canceled = read(
            valid.as_bytes(),
            "a",
            &|| {
                n.set(n.get() + 1);
                ensure!(n.get() < 3, "cancel");
                Ok(())
            },
            &mut 1,
        );
        assert!(canceled.is_err());
        assert_eq!(n.get(), 3);
    }
}
