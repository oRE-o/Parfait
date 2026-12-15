use super::*;
use parfait_core::{MaskCoverage, SelectionEdit, SelectionShape};

fn fixture(w: u32, h: u32, complex: bool) -> Document {
    let mut doc = Document::new(w, h);
    while doc.layers.len() < 8 {
        doc.add_layer();
    }
    doc.layers[0].visible = false;
    for (layer, content) in doc.layers.iter_mut().enumerate().skip(1) {
        content.pixels = Arc::new(
            (0..w * h)
                .flat_map(|i| {
                    [
                        (i % w * 17 + layer as u32 * 31) as u8,
                        (i / w * 13) as u8,
                        (i % w + i / w * 3) as u8,
                        if (i % w / 16 + i / w / 24 + layer as u32)
                            .is_multiple_of(3)
                        {
                            0
                        } else {
                            140
                        },
                    ]
                })
                .collect(),
        );
        content.opacity = 0.6;
    }
    doc.layers[3].blend_mode = parfait_core::BlendMode::Multiply;
    doc.layers[4].clipped = true;
    doc.layers[7].visible = false;
    doc.create_layer_mask(4, 173);
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
        (0..w * h)
            .map(|i| {
                if (w / 4..w * 3 / 4).contains(&(i % w))
                    && (h / 4..h * 3 / 4).contains(&(i / w))
                {
                    255
                } else {
                    0
                }
            })
            .collect(),
    ))));
    if complex {
        doc.group_layers_in_folder(6, "Group".into()).unwrap();
        doc.create_content_layer(
            parfait_core::LayerContent::Vector(parfait_core::VectorContent {
                matrix: parfait_core::Affine::translation(5., 7.),
                paths: vec![parfait_core::VectorPath {
                    points: Arc::new(vec![
                        [0., 0.],
                        [w as f32 * 0.7, h as f32 * 0.8],
                    ]),
                    color: [20, 100, 200, 210],
                    width: 7.,
                    closed: false,
                    fill: false,
                }],
            }),
            "Vector".into(),
        )
        .unwrap();
        doc.create_content_layer(
            parfait_core::LayerContent::Text(parfait_core::TextContent {
                text: "Parfait · 선택".into(),
                font: Arc::new(
                    include_bytes!(
                        "../../../../assets/pretendard/Pretendard-Regular.otf"
                    )
                    .to_vec(),
                ),
                size: 18.,
                color: [30, 20, 60, 230],
                matrix: parfait_core::Affine::translation(8., 12.),
            }),
            "Text".into(),
        )
        .unwrap();
    }
    assert!(doc.validate());
    doc
}

// Independent reference retained from the 0075b92 UI preparation path.
fn legacy_prepare(doc: &Document, mut rgba: Vec<u8>) -> egui::ColorImage {
    let w = doc.width as usize;
    for (i, p) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let bg = if (i % w / 16 + i / w / 16).is_multiple_of(2) {
            235.
        } else {
            218.
        };
        let alpha = f32::from(p[3]) / 255.;
        for c in &mut p[..3] {
            *c = (f32::from(*c) * alpha + bg * (1. - alpha)).round() as u8;
        }
        p[3] = 255;
        let amount = f32::from(doc.selection_value(i)) / 255. * 0.38;
        for (c, color) in p[..3].iter_mut().zip([85., 145., 245.]) {
            *c = (f32::from(*c) * (1. - amount) + color * amount).round() as u8;
        }
    }
    egui::ColorImage::from_rgba_unmultiplied(
        [doc.width as usize, doc.height as usize],
        &rgba,
    )
}

fn operations() -> [SelectionEdit; 3] {
    [
        SelectionEdit::Expand { radius: 5, shape: SelectionShape::Round },
        SelectionEdit::Shrink {
            radius: 3,
            shape: SelectionShape::Square,
            preserve_edges: false,
        },
        SelectionEdit::Feather { radius: 8 },
    ]
}

#[test]
fn selection_image_reuses_artwork_with_exact_legacy_pixels_and_atomic_cancellation()
 {
    for complex in [false, true] {
        let doc = fixture(57, 71, complex);
        let original = doc.clone();
        let base = Base::build(&doc, || false).unwrap();
        assert_eq!(base.pixels.capacity(), 57 * 71 * 4);
        for operation in operations() {
            let mut work = doc.clone();
            assert!(work.edit_selection_cancellable(operation, || false));
            let expected = legacy_prepare(&work, work.composite());
            assert_eq!(
                base.image(&work, || false).unwrap(),
                expected,
                "{operation:?} {complex}"
            );
            assert_eq!(work.layers, original.layers);
        }
        let calls = std::cell::Cell::new(0);
        assert!(
            Base::build(&doc, || {
                calls.set(calls.get() + 1);
                calls.get() > 2
            })
            .is_none()
        );
        calls.set(0);
        assert!(
            base.image(&doc, || {
                calls.set(calls.get() + 1);
                calls.get() > 2
            })
            .is_none()
        );
        assert!(base.image(&Document::new(2, 2), || false).is_none());
        assert!(doc.same_edit_state(&original));
    }
}

#[test]
#[ignore]
fn selection_preview_release_workload() {
    use std::{hint::black_box, time::Instant};
    if cfg!(debug_assertions) {
        panic!("run this workload with --release");
    }
    for (w, h, complex) in
        [(512, 384, false), (1024, 768, false), (1024, 768, true)]
    {
        let doc = fixture(w, h, complex);
        let base = Base::build(&doc, || false).unwrap();
        let mut before = Vec::new();
        let mut cold = Vec::new();
        let mut warm = Vec::new();
        let mut ui = Vec::new();
        let mut digest = 0_u64;
        for sample in 0..9 {
            for operation in operations() {
                let mut images = Vec::new();
                // Alternating order limits the benefit of always running last.
                let order = if sample % 2 == 0 { [0, 1, 2] } else { [2, 1, 0] };
                for mode in order {
                    let mut work = doc.clone();
                    let mut cold_base = None;
                    let started = Instant::now();
                    work.edit_selection_cancellable(operation, || false);
                    let image = match mode {
                        0 => legacy_prepare(&work, work.composite()),
                        1 => {
                            cold_base = Base::build(&work, || false);
                            cold_base
                                .as_ref()
                                .unwrap()
                                .image(&work, || false)
                                .unwrap()
                        }
                        _ => base.image(&work, || false).unwrap(),
                    };
                    let elapsed = started.elapsed().as_secs_f64() * 1000.;
                    black_box(&cold_base);
                    match mode {
                        0 => before.push(elapsed),
                        1 => cold.push(elapsed),
                        _ => warm.push(elapsed),
                    }
                    black_box(&image);
                    images.push(image);
                }
                assert_eq!(images[0], images[1]);
                assert_eq!(images[0], images[2]);
                digest = images[0]
                    .pixels
                    .iter()
                    .flat_map(|p| p.to_array())
                    .fold(digest, |hash, b| {
                        hash.wrapping_mul(1099511628211) ^ u64::from(b)
                    });
                let mut work = doc.clone();
                work.edit_selection_cancellable(operation, || false);
                let raw = work.composite();
                let started = Instant::now();
                black_box(legacy_prepare(&work, raw));
                ui.push(started.elapsed().as_secs_f64() * 1000.);
            }
        }
        let stats = |mut times: Vec<f64>| {
            times.sort_by(f64::total_cmp);
            [times[13], times[25], times[26]]
        };
        println!(
            "selection_preview width={w} height={h} complex={complex} samples=27 before_ms={:?} cold_ms={:?} warm_ms={:?} former_ui_prepare_ms={:?} base_bytes={} rgba_digest={digest:016x}",
            stats(before),
            stats(cold),
            stats(warm),
            stats(ui),
            base.pixels.capacity()
        );
    }
}
