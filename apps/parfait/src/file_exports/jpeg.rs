use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct JpegOptions {
    pub quality: u8,
    pub background: [u8; 3],
}
impl Default for JpegOptions {
    fn default() -> Self {
        Self { quality: 90, background: [255; 3] }
    }
}
impl JpegOptions {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (1..=100).contains(&self.quality),
            "JPEG 품질은 1~100이어야 합니다."
        );
        Ok(())
    }
    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        crate::widgets::numeric_slider(
            ui,
            &mut self.quality,
            1..=100,
            "품질",
            0,
            "",
        );
        ui.horizontal_wrapped(|ui| {
            for (value, label) in
                [(70, "작은 파일"), (90, "고화질"), (100, "최고 품질")]
            {
                let button = ui.selectable_label(
                    self.quality == value,
                    format!("{label}  {value}"),
                );
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("jpeg_quality", value)),
                        button.rect,
                    )
                });
                if button.clicked() {
                    self.quality = value;
                }
            }
        });
        ui.weak("품질을 높이면 압축 손실이 줄고 파일이 커집니다.");
        ui.separator();
        background_controls(ui, &mut self.background);
        ui.label("JPEG에는 투명도가 없어 선택한 배경색과 합성합니다.");
        ui.weak("손실 압축 · 보이는 레이어를 한 장으로 합칩니다.");
    }
}

pub(super) fn background_controls(ui: &mut egui::Ui, background: &mut [u8; 3]) {
    ui.horizontal_wrapped(|ui| {
        ui.label("투명 영역 배경");
        ui.color_edit_button_srgb(background);
        for (value, label) in [(255, "흰색"), (128, "회색"), (0, "검정")]
        {
            let button = ui.selectable_label(*background == [value; 3], label);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new(("matte", value)), button.rect)
            });
            if button.clicked() {
                *background = [value; 3];
            }
        }
    });
}

// Compact straight RGBA over the matte in place: no second full RGB buffer.
pub(super) fn flatten(
    pixels: &mut Vec<u8>,
    background: [u8; 3],
    cancel: &AtomicBool,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        pixels.len().is_multiple_of(4),
        "잘못된 RGBA 이미지입니다."
    );
    let count = pixels.len() / 4;
    for i in 0..count {
        if i.is_multiple_of(4096) {
            anyhow::ensure!(
                !cancel.load(Ordering::Acquire),
                "내보내기를 취소했습니다."
            );
        }
        let source: [u8; 4] = pixels[i * 4..i * 4 + 4].try_into().unwrap();
        let alpha = u32::from(source[3]);
        for channel in 0..3 {
            pixels[i * 3 + channel] = ((u32::from(source[channel]) * alpha
                + u32::from(background[channel]) * (255 - alpha)
                + 127)
                / 255) as u8;
        }
    }
    pixels.truncate(count * 3);
    Ok(())
}
pub(super) fn write(
    document: &Document,
    writer: &mut impl Write,
    options: JpegOptions,
    include_drafts: bool,
    cancel: &AtomicBool,
) -> anyhow::Result<()> {
    options.validate()?;
    anyhow::ensure!(document.validate(), "잘못된 문서는 내보낼 수 없습니다.");
    anyhow::ensure!(
        !cancel.load(Ordering::Acquire),
        "내보내기를 취소했습니다."
    );
    let mut pixels = if include_drafts {
        document.composite()
    } else {
        document.composite_for_export()
    };
    flatten(&mut pixels, options.background, cancel)?;
    image::codecs::jpeg::JpegEncoder::new_with_quality(writer, options.quality)
        .encode(
            &pixels,
            document.width,
            document.height,
            image::ExtendedColorType::Rgb8,
        )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jpeg_alpha_matte_compaction_and_quality_preserve_source_pixels() {
        let stop = AtomicBool::new(false);
        for background in [[255; 3], [0; 3], [35, 80, 190]] {
            let original: Vec<u8> =
                (0..=255u8).flat_map(|a| [210, 20, 90, a]).collect();
            let mut pixels = original.clone();
            flatten(&mut pixels, background, &stop).unwrap();
            let expected: Vec<u8> = original
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| {
                    background.iter().enumerate().map(move |(c, b)| {
                        ((f64::from(p[c]) * f64::from(p[3])
                            + f64::from(*b) * (255. - f64::from(p[3])))
                            / 255.)
                            .round() as u8
                    })
                })
                .collect();
            assert_eq!(pixels, expected);
        }
        let mut doc = Document::new(64, 64);
        doc.layers[0].visible = false;
        doc.layers[1].pixels = Arc::new(
            (0..4096u32)
                .flat_map(|i| {
                    [
                        ((i * 37) % 256) as u8,
                        ((i * 71) % 256) as u8,
                        ((i * 13) % 256) as u8,
                        128,
                    ]
                })
                .collect(),
        );
        let before = doc.clone();
        let mut sizes = vec![];
        for quality in [10, 90] {
            let mut encoded = vec![];
            write(
                &doc,
                &mut encoded,
                JpegOptions { quality, background: [255; 3] },
                false,
                &stop,
            )
            .unwrap();
            let decoded = image::load_from_memory_with_format(
                &encoded,
                image::ImageFormat::Jpeg,
            )
            .unwrap()
            .to_rgb8();
            assert_eq!(decoded.dimensions(), (64, 64));
            sizes.push(encoded.len());
            assert!(doc.same_edit_state(&before));
            assert!(Arc::ptr_eq(
                &doc.layers[1].pixels,
                &before.layers[1].pixels
            ));
        }
        assert!(sizes[1] > sizes[0]);
        doc.layers[1].draft = true;
        let mut encoded = vec![];
        write(&doc, &mut encoded, JpegOptions::default(), false, &stop)
            .unwrap();
        assert!(
            image::load_from_memory(&encoded)
                .unwrap()
                .to_rgb8()
                .pixels()
                .all(|p| p.0 == [255; 3])
        );
        encoded.clear();
        write(&doc, &mut encoded, JpegOptions::default(), true, &stop).unwrap();
        assert!(
            image::load_from_memory(&encoded)
                .unwrap()
                .to_rgb8()
                .pixels()
                .any(|p| p.0 != [255; 3])
        );
        stop.store(true, Ordering::Release);
        encoded.clear();
        assert!(
            write(&doc, &mut encoded, JpegOptions::default(), true, &stop)
                .is_err()
        );
        assert!(encoded.is_empty());
        assert!(
            JpegOptions { quality: 0, background: [255; 3] }
                .validate()
                .is_err()
        );
    }
    #[test]
    fn jpeg_async_atomic_export_preserves_history_and_rejects_invalid_targets()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().to_owned()).unwrap();
        app.documents.active_session.document = Document::new(16, 16);
        app.documents.active_session.document.layers[0].visible = false;
        app.documents.active_session.document.layers[1].pixels =
            Arc::new([200, 30, 70, 128].repeat(256));
        app.edit(|doc| doc.layers[1].opacity = 0.5);
        app.undo();
        let state = app.documents.active_session.history.state_id();
        let before = app.documents.active_session.document.clone();
        let ctx = egui::Context::default();
        let format =
            Format::Jpeg(JpegOptions { quality: 90, background: [255; 3] });
        let path = dir.path().join("image.JPEG");
        std::fs::write(&path, b"old export").unwrap();
        app.queue_export(path.clone(), format, psd::Options::default(), &ctx)
            .unwrap();
        assert!(!app.dialog_open());
        assert!(
            app.queue_export(
                dir.path().join("second.jpg"),
                format,
                psd::Options::default(),
                &ctx
            )
            .is_err()
        );
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while app.exports.pending.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.poll_exports(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(app.error.is_none(), "{:?}", app.error);
        let decoded = image::open(&path).unwrap().to_rgb8();
        for actual in decoded.pixels() {
            for (a, b) in actual.0.into_iter().zip([227i16, 142, 162]) {
                assert!((i16::from(a) - b).abs() <= 3, "{actual:?}");
            }
        }
        assert_eq!(app.documents.active_session.history.state_id(), state);
        assert!(app.documents.active_session.history.can_redo());
        assert!(app.documents.active_session.document.same_edit_state(&before));
        assert!(app.documents.active_session.project.is_none());
        for target in ["wrong.png", "no-extension"] {
            assert!(
                app.queue_export(
                    dir.path().join(target),
                    format,
                    psd::Options::default(),
                    &ctx
                )
                .is_err()
            );
        }
        app.documents.active_session.project = Some(path.clone());
        let bytes = std::fs::read(&path).unwrap();
        assert!(
            app.queue_export(
                path.clone(),
                format,
                psd::Options::default(),
                &ctx
            )
            .is_err()
        );
        assert_eq!(std::fs::read(path).unwrap(), bytes);
        app.documents.retained_limit = 0;
        assert!(
            app.queue_export(
                dir.path().join("no-memory.jpg"),
                format,
                psd::Options::default(),
                &ctx
            )
            .is_err()
        );
        assert!(app.documents.active_session.history.can_redo());
        assert!(!dir.path().join("no-memory.jpg").exists());
    }
}
