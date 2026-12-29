//! Only the visible draft choice changes the sampled artwork. Matte changes
//! repaint behind a small RGBA texture without rebuilding any document pixels.
use super::*;
use crate::image_preview::{preview_ui, thumbnail};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    revision: u64,
    drafts: bool,
}

struct Sampling {
    key: Key,
    stop: Arc<AtomicBool>,
    worker: JoinHandle<Option<egui::ColorImage>>,
}
impl Drop for Preview {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.stop.store(true, Ordering::Release);
        }
    }
}

#[derive(Default)]
pub(super) struct Preview {
    job: Option<Sampling>,
    ready: Option<(Key, Option<egui::TextureHandle>)>,
}

fn sample(
    mut doc: Document,
    drafts: bool,
    stop: &AtomicBool,
) -> Option<egui::ColorImage> {
    if !drafts {
        for layer in &mut doc.layers {
            if layer.draft {
                layer.visible = false;
            }
        }
    }
    thumbnail(&doc, false, stop).ok()
}

impl Preview {
    pub(super) fn pending(&self) -> bool {
        self.job.is_some()
    }
    fn update(&mut self, ctx: &egui::Context, doc: &Document, key: Key) {
        if let Some(job) = &self.job {
            if job.key != key {
                job.stop.store(true, Ordering::Release);
            }
            if !job.worker.is_finished() {
                ctx.request_repaint_after(Duration::from_millis(25));
                return;
            }
            let job = self.job.take().unwrap();
            if job.key == key && !job.stop.load(Ordering::Acquire) {
                let texture = job.worker.join().ok().flatten().map(|image| {
                    ctx.load_texture(
                        "export_preview",
                        image,
                        egui::TextureOptions::LINEAR,
                    )
                });
                self.ready = Some((key, texture));
                return;
            }
        }
        if self.ready.as_ref().is_some_and(|(old, _)| *old == key) {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let snapshot = doc.clone();
        let worker = std::thread::Builder::new()
            .name("export-preview".into())
            .spawn(move || sample(snapshot, key.drafts, &cancel));
        match worker {
            Ok(worker) => {
                self.job = Some(Sampling { key, stop, worker });
                ctx.request_repaint_after(Duration::from_millis(20));
            }
            Err(_) => self.ready = Some((key, None)),
        }
    }
}

impl ExportDialog {
    pub(super) fn preview_ui(
        &mut self,
        ui: &mut egui::Ui,
        document: &Document,
        height: f32,
    ) {
        let key = Key {
            revision: document.revision,
            drafts: self.options.include_drafts
                && document.layers.iter().any(|l| l.draft && l.visible),
        };
        self.preview.update(ui.ctx(), document, key);
        let matte = match self.format {
            Format::Flat(flat) if !flat.alpha => Some(flat.background),
            Format::Jpeg(jpeg) => Some(jpeg.background),
            _ => None,
        };
        let (area, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        response.on_hover_text(
            "밑그림과 배경색을 반영한 축소 보기 · 압축 전 이미지",
        );
        ui.painter().rect_filled(
            area,
            ui.visuals().menu_corner_radius,
            ui.visuals().extreme_bg_color,
        );
        if let Some((_, tex)) =
            self.preview.ready.as_ref().filter(|(old, _)| *old == key)
        {
            if let Some(texture) = tex {
                let size =
                    egui::vec2(document.width as f32, document.height as f32);
                let scale = ((area.width() - 16.) / size.x)
                    .min((area.height() - 16.) / size.y)
                    .max(0.);
                let rect =
                    egui::Rect::from_center_size(area.center(), size * scale);
                preview_ui(ui, texture, None, matte, rect);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("export_sample"),
                        (rect, texture.id(), matte),
                    )
                });
            } else {
                ui.painter().text(
                    area.center(),
                    egui::Align2::CENTER_CENTER,
                    "미리보기 없음",
                    egui::FontId::proportional(13.),
                    ui.visuals().weak_text_color(),
                );
            }
        } else {
            egui::Spinner::new().paint_at(
                ui,
                egui::Rect::from_center_size(
                    area.center(),
                    egui::Vec2::splat(24.),
                ),
            );
        }
        let detail = match self.format {
            Format::Jpeg(_) => "RGB · 배경 합성 · 압축 전 미리보기",
            _ if matte.is_some() => "RGB · 배경 합성",
            _ => "RGBA · 투명도 유지",
        };
        ui.strong(format!("{} × {} px", document.width, document.height));
        let size =
            egui::TextStyle::Body.resolve(ui.style()).size.clamp(11., 16.);
        ui.label(egui::RichText::new(detail).size(size).weak());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_fixture_separates_draft_from_art_and_matte() {
        let doc = crate::diagnostics::export_sample();
        assert!(doc.validate());
        let stop = AtomicBool::new(false);
        let image = sample(doc.clone(), false, &stop).unwrap();
        let with_guide = sample(doc.clone(), true, &stop).unwrap();
        let center = (image.size[0] / 2, image.size[1] / 2);
        assert_eq!(image[(0, 0)].a(), 0);
        assert_eq!(image[center].a(), 255);
        assert_ne!(image[center], with_guide[center]);
    }

    #[test]
    fn sampled_drafts_match_export_and_cancel_without_changing_the_document() {
        let mut doc = Document::new(2, 1);
        doc.layers[0].visible = false;
        doc.layers[1].pixels = Arc::new(vec![21, 42, 63, 255, 0, 0, 0, 0]);
        doc.layers[1].draft = true;
        let stop = AtomicBool::new(false);
        let before = doc.clone();
        for drafts in [true, false] {
            let image = sample(doc.clone(), drafts, &stop).unwrap();
            let pixels = if drafts {
                doc.composite()
            } else {
                doc.composite_for_export()
            };
            assert_eq!(image.size, [240, 120]);
            for x in 0..2 {
                assert_eq!(
                    image[(x * 120, 0)].to_srgba_unmultiplied(),
                    pixels[x * 4..x * 4 + 4]
                );
            }
        }
        stop.store(true, Ordering::Release);
        assert!(sample(doc.clone(), true, &stop).is_none());
        assert_eq!(doc, before);
    }

    #[test]
    fn changing_jpeg_quality_and_matte_reuses_the_export_thumbnail() {
        use egui::{Event, Id, Rect};
        let dir = tempfile::tempdir().unwrap();
        let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        app.options.font_size = 24.;
        app.apply_font_options(&ctx).unwrap();
        app.documents.active_session.document = Document::new(150, 100);
        app.output_dialog(crate::shortcuts::Command::ExportJpeg);
        let screen =
            Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(840., 800.));
        let frame = |app: &mut Parfait, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.export_ui(ui.ctx()),
            );
            out.textures_delta.clear();
        };
        let sample_rect = || {
            ctx.data(|d| {
                d.get_temp::<(Rect, egui::TextureId, Option<[u8; 3]>)>(Id::new(
                    "export_sample",
                ))
            })
            .unwrap()
        };
        let click = |app: &mut Parfait, id| {
            let r = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap();
            assert!(screen.contains_rect(r));
            let pos = r.center();
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: egui::Modifiers::NONE,
                    }],
                );
            }
            frame(app, vec![]);
        };
        let deadline = std::time::Instant::now() + Duration::from_secs(4);
        for _ in 0..5 {
            frame(&mut app, vec![]);
        }
        while app.export_preview_pending() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
            frame(&mut app, vec![]);
        }
        let (rect, texture, matte) = sample_rect();
        assert_eq!(matte, Some([255; 3]));
        assert!((rect.aspect_ratio() - 1.5).abs() < 0.01);
        let modal =
            ctx.data(|d| d.get_temp::<Rect>(Id::new("output_modal"))).unwrap();
        assert!(screen.contains_rect(modal), "{modal:?}");
        click(&mut app, Id::new(("jpeg_quality", 70u8)));
        click(&mut app, Id::new(("matte", 128u8)));
        let dialog = app.exports.dialog.as_ref().unwrap();
        let Format::Jpeg(jpeg) = dialog.format else { panic!() };
        assert_eq!(jpeg.quality, 70);
        assert_eq!(jpeg.background, [128; 3]);
        assert_eq!(sample_rect().1, texture);
        assert_eq!(sample_rect().2, Some([128; 3]));
        assert!(!app.export_preview_pending());
        click(&mut app, Id::new(("action_button", "취소")));
        assert!(app.exports.dialog.is_none() && app.exports.pending.is_none());
    }
}
