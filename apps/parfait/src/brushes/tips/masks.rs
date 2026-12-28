//! Prepare coverage on the import worker. Only the chosen mask reaches storage.
use super::{Arc, BrushTip, Item, Result, egui, ensure};
use image::GenericImageView;
use parfait_storage::abr::Sample;

const ALPHA: usize = 0;
const DARK: usize = 1;
const LIGHT: usize = 2;
pub(super) const LABELS: [(&str, &str); 3] = [
    ("알파", "투명도만 사용 · Alpha only"),
    ("어두운 부분", "흰 배경의 어두운 선 · Dark ink on white"),
    ("밝은 부분", "명암 반전 · Light ink on black"),
];

pub(super) struct Masks {
    pub(super) active: usize,
    initial: usize,
    // Built only for the open picker. Indices stay fixed as active swaps.
    previews: [Option<egui::TextureHandle>; 3],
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
    cell(width, height, pixel, check)?.ok_or_else(|| {
        anyhow::anyhow!("색을 칠할 부분이 없는 빈 브러시 끝입니다.")
    })
}

pub(super) fn cell(
    width: u32,
    height: u32,
    pixel: impl Fn(u32, u32) -> [u8; 4],
    check: &impl Fn() -> Result<()>,
) -> Result<Option<(Sample, Masks)>> {
    ensure!(width > 0 && height > 0, "이미지 크기가 올바르지 않습니다.");
    let longest = width.max(height);
    let side = longest.min(256);
    let scale = |n: u32| ((n * side + longest / 2) / longest).max(1);
    let (w, h) = (scale(width), scale(height));
    let mut channels: [Vec<u8>; 3] =
        std::array::from_fn(|_| vec![0; (side * side) as usize]);
    let mut transparent = false;
    // A sparse sheet can contain real marks even if every thumbnail pixel
    // rounds to zero. Keep one location per channel for this case only.
    let mut faint_alpha = None;
    let mut faint_dark = None;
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
            if a == 0 && alpha != 0 {
                faint_alpha.get_or_insert(dst);
            }
            if dark == 0 && ink != 0 {
                faint_dark.get_or_insert(dst);
            }
            channels[ALPHA][dst] = a;
            channels[DARK][dst] = dark;
            channels[LIGHT][dst] = a - dark;
        }
    }
    let nonempty = |v: &Vec<u8>| v.iter().any(|&a| a != 0);
    if !nonempty(&channels[ALPHA]) {
        let Some(dst) = faint_dark.or(faint_alpha) else { return Ok(None) };
        channels[ALPHA][dst] = 1;
        channels[LIGHT][dst] = 1;
    }
    if !nonempty(&channels[DARK])
        && let Some(dst) = faint_dark
        && channels[ALPHA][dst] > 0
    {
        channels[DARK][dst] = 1;
        channels[LIGHT][dst] -= 1;
    }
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
    Ok(Some((
        sample,
        Masks {
            active,
            initial: active,
            previews: Default::default(),
            other: channels.map(|v| nonempty(&v).then(|| Arc::new(v))),
        },
    )))
}

impl Item {
    pub(super) fn mask_picker(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
    ) -> bool {
        let Some(masks) = &mut self.masks else { return false };
        let BrushTip::Image { width: w, height: h, mask } =
            &self.preset.brush.tip
        else {
            return false;
        };
        let mut next = masks.active;
        let picker = egui::ComboBox::from_id_salt("tip-mask")
            .width(width)
            .truncate()
            .selected_text(LABELS[next].0)
            .show_ui(ui, |ui| {
                for (index, (name, hint)) in LABELS.into_iter().enumerate() {
                    let selected = index == masks.active;
                    let coverage = if selected {
                        Some(mask)
                    } else {
                        masks.other[index].as_ref()
                    };
                    let valid = coverage.is_some();
                    let texture =
                        masks.previews[index].get_or_insert_with(|| {
                            let image = if let Some(values) = coverage {
                                egui::ColorImage::new(
                                    [*w as usize, *h as usize],
                                    values
                                        .iter()
                                        .map(|&v| {
                                            egui::Color32::from_white_alpha(v)
                                        })
                                        .collect(),
                                )
                            } else {
                                egui::ColorImage::filled(
                                    [1, 1],
                                    egui::Color32::TRANSPARENT,
                                )
                            };
                            ui.ctx().load_texture(
                                "mask-choice",
                                image,
                                egui::TextureOptions::LINEAR,
                            )
                        });
                    let size = ui
                        .text_style_height(&egui::TextStyle::Button)
                        .clamp(26., 36.);
                    let thumb = egui::Image::new((
                        texture.id(),
                        egui::Vec2::splat(size),
                    ))
                    .bg_fill(ui.visuals().extreme_bg_color)
                    .tint(ui.visuals().text_color())
                    .corner_radius(2.);
                    let option = ui
                        .add_enabled(
                            valid,
                            egui::Button::selectable(selected, (thumb, name)),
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
            });
        if ui
            .data_mut(|d| {
                d.remove_temp::<bool>(egui::Id::new("preview-tip-masks"))
            })
            .unwrap_or_default()
        {
            // Force the first visible mask menu only for --screenshot-once.
            egui::Popup::open_id(ui.ctx(), picker.response.id.with("popup"));
            ui.ctx().request_repaint();
        }
        if picker.inner.is_none() {
            masks.previews = Default::default();
        }
        let _button = picker
            .response
            .on_hover_text("브러시 모양으로 쓸 부분 · Brush tip mask · F4");
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new(("tip-mask", &self.preset.name)),
                _button.rect,
            )
        });
        let changed = self.set_mask(Some(next));
        if changed {
            ui.ctx().request_repaint();
        }
        changed
    }

    pub(super) fn cycle_mask(&mut self) -> bool {
        let Some(masks) = &self.masks else { return false };
        let next = (1..LABELS.len())
            .map(|n| (masks.active + n) % LABELS.len())
            .find(|&i| masks.other[i].is_some());
        next.is_some_and(|index| self.set_mask(Some(index)))
    }

    pub(super) fn set_mask(&mut self, choice: Option<usize>) -> bool {
        let Some(masks) = &mut self.masks else { return false };
        let next = choice.unwrap_or(masks.initial);
        if let BrushTip::Image { mask, .. } = &mut self.preset.brush.tip
            && let Some(new) = masks.other[next].take()
        {
            masks.other[masks.active] = Some(std::mem::replace(mask, new));
            masks.active = next;
            self.texture = None;
            self.stroke = None;
            return true;
        }
        false
    }
}

/// Apply the same interpretation to matching images without selecting them.
/// The selected-only filter can narrow this to an explicit subset.
pub(super) fn batch_menu(
    ui: &mut egui::Ui,
    items: &mut [Item],
    indices: &[usize],
) -> bool {
    let images = indices.iter().filter(|&&i| items[i].masks.is_some()).count();
    let button = ui.add_enabled_ui(images > 0, |ui| {
        crate::widgets::icon_button(
            ui, crate::widgets::Icon::MaskOverlay, false,
            "결과의 이미지 마스크 일괄 변경 · Set masks for filtered images", true,
        )
    }).inner.on_disabled_hover_text("결과에 변경할 이미지가 없습니다.");
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::new(("tip-filter", "masks")), button.rect)
    });
    let mut changed = false;
    egui::Popup::menu(&button).show(|ui| {
        ui.strong(format!("결과 이미지 {images}개"));
        for (choice, name, hint) in LABELS
            .iter()
            .enumerate()
            .map(|(i, &(name, hint))| (Some(i), name, hint))
            .chain([(
                None,
                "자동",
                "각 이미지의 처음 값 복원 · Restore automatic masks",
            )])
        {
            let changes = indices
                .iter()
                .filter(|&&i| {
                    let Some(m) = &items[i].masks else { return false };
                    m.other[choice.unwrap_or(m.initial)].is_some()
                })
                .count();
            let option = ui
                .add_enabled(
                    changes > 0,
                    egui::Button::new(name)
                        .shortcut_text(format!("{changes}개 변경")),
                )
                .on_hover_text(hint)
                .on_disabled_hover_text(
                    "이미 적용했거나 칠할 부분이 없습니다.",
                );
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("tip-batch", name)), option.rect)
            });
            if option.clicked() {
                for &i in indices {
                    changed |= items[i].set_mask(choice);
                }
                ui.close();
            }
        }
        ui.separator();
        ui.weak("빈 마스크와 숨긴 항목은 유지");
    });
    changed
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

#[test]
fn sparse_sheet_preview_keeps_the_only_mark_without_reviving_hidden_rgb() {
    for (background, mark, channel) in [
        ([0, 0, 0, 0], [0, 0, 0, 1], ALPHA),
        ([255; 4], [254, 254, 254, 255], DARK),
    ] {
        let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(
            512,
            256,
            |x, y| {
                image::Rgba(if (x, y) == (510, 80) { mark } else { background })
            },
        ));
        let (sample, masks) = prepare(&image, &|| Ok(())).unwrap();
        assert_eq!(masks.active, channel);
        assert_eq!(sample.mask.iter().filter(|&&a| a != 0).count(), 1);
        assert_eq!(sample.mask[(64 + 40) * 256 + 255], 1);
    }
    assert!(cell(512, 1, |_, _| [255, 0, 0, 0], &|| Ok(())).unwrap().is_none());
}
