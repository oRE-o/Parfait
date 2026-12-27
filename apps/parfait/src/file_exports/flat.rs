//! Flat raster formats share the same compositing and destination guards.
use super::*;
use image::ExtendedColorType::{Rgb8, Rgba8};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Codec {
    Bmp,
    Tiff,
    Targa,
    WebP,
}

impl Codec {
    pub(super) fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Bmp => &["bmp"],
            Self::Tiff => &["tif", "tiff"],
            Self::Targa => &["tga"],
            Self::WebP => &["webp"],
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Targa => "Targa",
            Self::WebP => "WebP",
        }
    }
    pub(super) fn validate_size(self, w: u32, h: u32) -> anyhow::Result<()> {
        let limit = match self {
            Self::WebP => 16384,
            Self::Targa => 65535,
            _ => return Ok(()),
        };
        anyhow::ensure!(
            w <= limit && h <= limit,
            "{}는 폭과 높이가 각각 {limit} px 이하여야 합니다.",
            self.label()
        );
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Flat {
    pub(super) codec: Codec,
    pub(super) alpha: bool,
    pub(super) background: [u8; 3],
}

impl Flat {
    pub(super) fn new(codec: Codec) -> Self {
        Self { codec, alpha: codec != Codec::Bmp, background: [255; 3] }
    }

    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.alpha, "투명도 유지");
        if !self.alpha {
            jpeg::background_controls(ui, &mut self.background);
        }
        let channels =
            if self.alpha { "RGBA 32비트" } else { "RGB 24비트" };
        let compression = match self.codec {
            Codec::Tiff | Codec::Bmp => "비압축",
            Codec::WebP => "무손실 압축",
            Codec::Targa => "RLE 압축",
        };
        ui.label(format!("{channels} · {compression}"));
        ui.weak("보이는 레이어를 한 장으로 합칩니다.");
        if self.alpha && self.codec == Codec::Bmp {
            ui.weak("일부 프로그램은 BMP의 투명도를 무시합니다. 호환성이 중요하면 투명도 유지를 끄거나 PNG를 사용하세요.");
        }
    }

    pub(super) fn encode(
        self,
        writer: &mut (impl Write + io::Seek),
        mut pixels: Vec<u8>,
        width: u32,
        height: u32,
        cancel: &AtomicBool,
    ) -> anyhow::Result<()> {
        self.codec.validate_size(width, height)?;
        let color = if self.alpha {
            Rgba8
        } else {
            jpeg::flatten(&mut pixels, self.background, cancel)?;
            Rgb8
        };
        match self.codec {
            Codec::Bmp => image::codecs::bmp::BmpEncoder::new(writer)
                .write_image(&pixels, width, height, color)?,
            Codec::Targa => image::codecs::tga::TgaEncoder::new(writer)
                .write_image(&pixels, width, height, color)?,
            Codec::WebP => {
                image::codecs::webp::WebPEncoder::new_lossless(writer)
                    .write_image(&pixels, width, height, color)?
            }
            Codec::Tiff => {
                // Explicitly tag straight alpha so readers do not premultiply it again.
                let mut encoder = tiff::encoder::TiffEncoder::new(writer)?;
                let mut frame = encoder
                    .new_image::<tiff::encoder::colortype::RGB8>(
                        width, height,
                    )?;
                if self.alpha {
                    frame.extra_samples(&[
                        tiff::tags::ExtraSamples::UnassociatedAlpha,
                    ])?;
                }
                frame.write_data(&pixels)?;
            }
        }
        Ok(())
    }
}

impl<W: io::Seek> io::Seek for CancelWriter<'_, W> {
    fn seek(&mut self, position: io::SeekFrom) -> io::Result<u64> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(io::Error::other("내보내기를 취소했습니다."));
        }
        self.inner.seek(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    #[test]
    fn flat_pixel_order_matte_straight_alpha_and_dimensions() {
        let sample = vec![
            255, 0, 0, 255, 15, 30, 40, 128, 0, 255, 255, 255, 0, 0, 0, 0, 86,
            20, 201, 18, 2, 10, 250, 255,
        ];
        let cancel = AtomicBool::new(false);
        for (codec, format) in [
            (Codec::Tiff, image::ImageFormat::Tiff),
            (Codec::Bmp, image::ImageFormat::Bmp),
            (Codec::Targa, image::ImageFormat::Tga),
            (Codec::WebP, image::ImageFormat::WebP),
        ] {
            for alpha in [true, false] {
                let mut data = Cursor::new(Vec::new());
                let options = Flat { codec, alpha, background: [23, 42, 71] };
                options
                    .encode(&mut data, sample.clone(), 3, 2, &cancel)
                    .unwrap();
                let image =
                    image::load_from_memory_with_format(data.get_ref(), format)
                        .unwrap();
                assert_eq!((image.width(), image.height()), (3, 2));
                if alpha {
                    assert_eq!(
                        image.into_rgba8().into_raw(),
                        sample,
                        "{format:?}"
                    );
                    if codec == Codec::Tiff {
                        data.set_position(0);
                        let mut reader =
                            tiff::decoder::Decoder::new(data).unwrap();
                        assert_eq!(
                            reader
                                .get_tag_u16_vec(tiff::tags::Tag::ExtraSamples)
                                .unwrap(),
                            vec![2]
                        );
                    }
                } else {
                    let mut expected = sample.clone();
                    jpeg::flatten(&mut expected, options.background, &cancel)
                        .unwrap();
                    assert_eq!(
                        image.into_rgb8().into_raw(),
                        expected,
                        "{format:?}"
                    );
                }
            }
        }
        assert!(Codec::WebP.validate_size(16385, 1).is_err());
        assert!(Codec::Targa.validate_size(1, 65536).is_err());
    }
    #[test]
    fn flat_filename_and_extension_guard() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        app.documents.active_session.document = Document::new(4, 2);
        app.execute_command(crate::shortcuts::Command::ExportTiff, &ctx);
        let dialog = app.exports.dialog.take().unwrap();
        assert_eq!(dialog.filename("그림.04.TIFF"), "그림.04.tif");
        assert_eq!(dialog.extensions(), &["tif", "tiff"]);
        assert!(
            app.queue_export(
                dir.path().join("art.png"),
                dialog.format,
                dialog.options,
                &ctx
            )
            .is_err()
        );
        assert!(app.exports.pending.is_none());
        app.queue_export(
            dir.path().join("art.TIFF"),
            dialog.format,
            dialog.options,
            &ctx,
        )
        .unwrap();
    }
}
