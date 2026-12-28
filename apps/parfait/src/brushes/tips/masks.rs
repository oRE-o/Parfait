//! Prepare coverage on the import worker. Only the chosen mask reaches storage.
use super::{Arc, BrushTip, Item, Result, egui, ensure};
use image::GenericImageView;
use parfait_storage::abr::Sample;

const ALPHA: usize = 0;
const DARK: usize = 1;
const LIGHT: usize = 2;
const LABELS: [(&str, &str); 3] = [
    ("알파", "투명도만 사용 · Alpha only"),
    ("어두운 부분", "흰 배경의 어두운 선 · Dark ink on white"),
    ("밝은 부분", "명암 반전 · Light ink on black"),
];

pub(super) struct Masks {
    pub(super) active: usize,
    // The current mask lives in BrushTip. Empty alternatives are disabled.
    pub(super) other: [Option<Arc<Vec<u8>>>; 3],
}

pub(super) fn prepare(
    img: &image::DynamicImage,
    check: &impl Fn() -> Result<()>,
) -> Result<(Sample, Masks)> {
    let (width, height) = img.dimensions();
    from_pixels(width, height, |x, y| img.get_pixel(x, y).0, check)
}

pub(super) fn from_pixels(
    width: u32,
    height: u32,
    pixel: impl Fn(u32, u32) -> [u8; 4],
    check: &impl Fn() -> Result<()>,
) -> Result<(Sample, Masks)> {
    ensure!(width > 0 && height > 0, "이미지 크기가 올바르지 않습니다.");
    let longest = width.max(height);
    let side = longest.min(256);
    let scale = |n: u32| ((n * side + longest / 2) / longest).max(1);
    let (w, h) = (scale(width), scale(height));
    let mut channels: [Vec<u8>; 3] =
        std::array::from_fn(|_| vec![0; (side * side) as usize]);
    let mut transparent = false;
    // Compute ink *before* averaging, so hidden RGB cannot tint the edges.
    // Accumulate directly into the destination grid without a full RGBA copy.
    for y in 0..h {
        check()?;
        let top = y * height / h;
        let bottom = (y + 1) * height / h;
        for x in 0..w {
            let left = x * width / w;
            let right = (x + 1) * width / w;
            let count = u64::from((bottom - top) * (right - left));
            let (mut alpha, mut ink) = (0u64, 0u64);
            for sy in top..bottom {
                for sx in left..right {
                    let [r, g, b, a] = pixel(sx, sy).map(u64::from);
                    transparent |= a < 255;
                    alpha += a;
                    ink += (255 - (r + g + b) / 3) * a;
                }
            }
            let dst =
                ((y + (side - h) / 2) * side + x + (side - w) / 2) as usize;
            let a = ((alpha + count / 2) / count) as u8;
            let dark = ((ink + count * 255 / 2) / (count * 255)) as u8;
            channels[ALPHA][dst] = a;
            channels[DARK][dst] = dark;
            channels[LIGHT][dst] = a - dark;
        }
    }
    let nonempty = |v: &Vec<u8>| v.iter().any(|&a| a != 0);
    ensure!(
        nonempty(&channels[ALPHA]),
        "색을 칠할 부분이 없는 빈 브러시 끝입니다."
    );
    let active = if transparent {
        ALPHA
    } else if nonempty(&channels[DARK]) {
        DARK
    } else {
        LIGHT
    };
    let sample = Sample {
        index: 1,
        width: width as usize,
        height: height as usize,
        side: side as usize,
        mask: std::mem::take(&mut channels[active]),
    };
    Ok((
        sample,
        Masks {
            active,
            other: channels.map(|v| nonempty(&v).then(|| Arc::new(v))),
        },
    ))
}

impl Item {
    pub(super) fn mask_picker(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
    ) -> bool {
        let Some(masks) = &mut self.masks else { return false };
        let mut next = masks.active;
        let _button = egui::ComboBox::from_id_salt("tip-mask")
            .width(width)
            .truncate()
            .selected_text(LABELS[next].0)
            .show_ui(ui, |ui| {
                for (index, (name, hint)) in LABELS.into_iter().enumerate() {
                    let valid =
                        index == masks.active || masks.other[index].is_some();
                    let option = ui
                        .add_enabled(
                            valid,
                            egui::Button::selectable(
                                index == masks.active,
                                name,
                            ),
                        )
                        .on_hover_text(hint)
                        .on_disabled_hover_text("칠할 부분 없음 · Empty mask");
                    #[cfg(test)]
                    ui.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("tip-channel", name)),
                            option.rect,
                        )
                    });
                    if option.clicked() {
                        next = index;
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text("브러시 모양으로 쓸 부분 · Brush tip mask");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("tip-mask", &self.preset.name)),
                _button.rect,
            )
        });
        if let Some(new) = masks.other[next].take()
            && let BrushTip::Image { mask, .. } = &mut self.preset.brush.tip
        {
            masks.other[masks.active] = Some(std::mem::replace(mask, new));
            masks.active = next;
            self.texture = None;
            self.stroke = None;
            ui.ctx().request_repaint();
            return true;
        }
        false
    }
}

#[test]
fn image_mask_thumbnail_ignores_hidden_rgb_and_keeps_empty_margins() {
    let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(
        512,
        2,
        |x, _| {
            image::Rgba(if x % 2 == 0 {
                [255, 255, 255, 255]
            } else {
                [0, 0, 0, 0]
            })
        },
    ));
    let (sample, masks) = prepare(&image, &|| Ok(())).unwrap();
    assert_eq!(masks.active, ALPHA);
    assert!(masks.other[DARK].is_none());
    assert_eq!(masks.other[LIGHT].as_deref(), Some(&sample.mask));
    assert_eq!(sample.side, 256);
    assert_eq!(sample.mask.iter().filter(|&&a| a != 0).count(), 256);
    assert_eq!(sample.mask[127 * 256], 128);
    assert!(prepare(&image, &|| anyhow::bail!("cancel")).is_err());
}
