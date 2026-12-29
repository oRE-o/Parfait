use super::ToolKind::{Picker, PickerLayer};
use super::*;
use egui::{Event, Id, Modifiers, PointerButton, Pos2, Rect};
use std::sync::Arc;

#[test]
fn coverage_weights_partial_color_and_clips_at_canvas_edges() {
    let mut doc = Document::new(3, 3);
    let mut pixels = [0, 255, 0, 0].repeat(9);
    pixels[..8].copy_from_slice(&[255, 0, 0, 255, 0, 0, 255, 128]);
    pixels[32..].copy_from_slice(&[0, 255, 0, 255]);
    doc.layers[1].pixels = Arc::new(pixels);
    let corner = Vec2::splat(0.75);
    let sample = |doc: &Document, p, kind, size| {
        super::sample(doc, p, kind, size, Reference::default())
    };
    let raw = |mode| sample(&doc, corner, PickerLayer, mode);
    assert_eq!(raw(SampleSize::Point), Some([255, 0, 0]));
    assert_eq!(raw(SampleSize::Three), Some([170, 0, 85]));
    for mode in [SampleSize::Five, SampleSize::Eleven, SampleSize::ThirtyOne] {
        assert_eq!(raw(mode), Some([102, 102, 51]));
    }
    assert_eq!(
        sample(&doc, Vec2::splat(1.), PickerLayer, SampleSize::Point),
        None
    );
    assert_eq!(
        sample(&doc, Vec2::splat(1.), Picker, SampleSize::Point),
        Some([255; 3])
    );
    doc.layers[0].visible = false;
    assert_eq!(
        sample(&doc, corner, Picker, SampleSize::Three),
        Some([170, 0, 85])
    );
    for p in [Vec2::splat(-0.1), Vec2::splat(f32::NAN), Vec2::splat(3.)] {
        assert_eq!(sample(&doc, p, Picker, SampleSize::ThirtyOne), None);
    }
}

fn click(point: Pos2, pressed: bool, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::PointerMoved(point),
        Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        },
    ]
}

#[test]
fn sample_size_controls_wrap_and_restore_each_subtool_and_old_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    app.options.font_size = 24.;
    app.apply_font_options(&ctx).unwrap();
    let frame = |app: &mut Parfait, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(410., 520.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                ui.set_width(156.);
                app.brush_properties_ui(ui, 510.);
                assert!(ui.min_rect().width() <= 158., "{:?}", ui.min_rect());
            },
        );
        output.textures_delta.clear();
    };
    for (kind, mode) in
        [(Picker, SampleSize::Five), (PickerLayer, SampleSize::ThirtyOne)]
    {
        let index = app.tools.sampler_index(kind).unwrap();
        app.choose_subtool(app.tools.subtools[index].id);
        frame(&mut app, vec![]);
        let rect = ctx
            .data(|d| d.get_temp::<Rect>(Id::new(("sample_size", mode))))
            .unwrap();
        for pressed in [true, false] {
            frame(&mut app, click(rect.center(), pressed, Modifiers::NONE));
        }
        assert_eq!(app.tools.subtools[index].sample_size, mode);
        if kind == Picker {
            let tap = |app: &mut Parfait, label: &'static str| {
                let rect = ctx
                    .data(|d| {
                        d.get_temp::<Rect>(Id::new(("pick_reference", label)))
                    })
                    .unwrap();
                for pressed in [true, false] {
                    frame(app, click(rect.center(), pressed, Modifiers::NONE));
                }
            };
            tap(&mut app, "최상단");
            tap(&mut app, "용지");
            assert!(
                app.tools.subtools[index].sampler.top
                    && app.tools.subtools[index].sampler.paper
            );
            app.tools.subtools[index].hide_sample_ring = true;
            tap(&mut app, "초기화");
            assert!(!app.tools.subtools[index].hide_sample_ring);
            assert_eq!(app.tools.subtools[index].sampler, Reference::default());
            assert_eq!(
                app.tools.subtools[index].sample_size,
                SampleSize::Point
            );
            for pressed in [true, false] {
                frame(&mut app, click(rect.center(), pressed, Modifiers::NONE));
            }
            tap(&mut app, "밑그림");
        }
    }
    app.persist_preferences(true);
    drop(app);
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!app.preferences_read_failed);
    assert!(
        app.tools.subtools[app.tools.sampler_index(Picker).unwrap()]
            .sampler
            .drafts
    );
    for (kind, mode) in
        [(Picker, SampleSize::Five), (PickerLayer, SampleSize::ThirtyOne)]
    {
        let index = app.tools.sampler_index(kind).unwrap();
        assert_eq!(app.tools.subtools[index].sample_size, mode);
    }
    app.persist_preferences(true);
    let mut profile: serde_json::Value =
        serde_json::from_str(&app.saved_preferences_json()).unwrap();
    profile["version"] = 50.into();
    for tool in profile["tools"]["subtools"].as_array_mut().unwrap() {
        tool.as_object_mut().unwrap().remove("sample_size");
        tool.as_object_mut().unwrap().remove("sampler");
    }
    drop(app);
    parfait_storage::save_preferences(
        &dir.path().join("preferences.sqlite"),
        &profile.to_string(),
    )
    .unwrap();
    let old = Parfait::open_legacy(dir.path().into()).unwrap();
    assert!(!old.preferences_read_failed);
    assert_eq!(old.active_tool(), Some(PickerLayer));
    assert!(
        old.tools.subtools.iter().all(|t| t.sample_size == SampleSize::Point)
    );
}

#[test]
fn canvas_picker_and_temporary_alt_sample_keep_secondary_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let ctx = egui::Context::default();
    let mut doc = Document::new(9, 9);
    let mut pixels = [0, 0, 255, 255].repeat(81);
    pixels[160..164].copy_from_slice(&[255, 0, 0, 255]);
    doc.layers[1].pixels = Arc::new(pixels);
    app.documents.active_session.document = doc.clone();
    let state = app.documents.active_session.history.state_id();
    let frame = |app: &mut Parfait, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::splat(400.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
            },
        );
        out.textures_delta.clear();
    };
    frame(&mut app, vec![]);
    let center = ctx
        .data(|d| d.get_temp::<Rect>(Id::new("canvas_rect")))
        .unwrap()
        .center();
    let tap = |app: &mut Parfait, mods| {
        for pressed in [true, false] {
            frame(app, click(center, pressed, mods));
        }
    };
    app.tools.color_slot = 2;
    app.tools.front_color = 1;
    let first = app.tools.primary;
    let index = app.tools.sampler_index(PickerLayer).unwrap();
    app.choose_subtool(app.tools.subtools[index].id);
    tap(&mut app, Modifiers::NONE);
    assert_eq!(app.tools.color_slot, 1);
    assert_eq!(app.tools.secondary, [255, 0, 0]);
    let index = app.tools.sampler_index(Picker).unwrap();
    app.tools.subtools[index].sample_size = SampleSize::Three;
    app.choose_subtool(app.tools.subtools[index].id);
    tap(&mut app, Modifiers::NONE);
    assert_eq!(app.tools.secondary, [28, 0, 227]);
    app.select_brush_group(crate::brushes::BrushGroup::Ink);
    app.brush.color = [24; 3];
    tap(&mut app, Modifiers::ALT);
    assert_eq!(app.brush.color, [28, 0, 227]);
    assert_eq!(app.tools.primary, first);
    assert_eq!(app.tools.color_slot, 1);
    assert_eq!(app.navigation_tool, 0);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    assert!(app.tools.recent_colors.inks().is_empty());
}

#[test]
fn reference_filters_keep_clips_masks_and_folders_and_leave_original_untouched()
{
    let mut doc = Document::new_with_paper(4, 4);
    let blue = [0, 0, 255];
    let red = [255, 0, 0];
    doc.layers[1].pixels = Arc::new([0, 0, 255, 255].repeat(16));
    doc.create_solid_layer(red, false, "밑그림".into()).unwrap();
    doc.layers[2].draft = true;
    doc.layers[2].opacity = 0.5;
    doc.layers[2].clipped = true;
    let at = |doc: &Document, r| {
        sample(doc, Vec2::splat(1.), Picker, SampleSize::Point, r)
    };
    let top = Reference { top: true, ..Default::default() };
    let before = doc.clone();
    assert_eq!(at(&doc, top), Some(red));
    assert_ne!(at(&doc, Reference::default()), Some(red));
    for top in [false, true] {
        assert_eq!(
            at(&doc, Reference { drafts: true, top, ..Default::default() }),
            Some(blue)
        );
    }
    assert_eq!(doc, before);
    doc.layers[1].locked = true;
    for top in [false, true] {
        let r = Reference { top, locked: true, ..Default::default() };
        assert_eq!(at(&doc, r), Some([255; 3]));
        assert_eq!(at(&doc, Reference { paper: true, ..r }), None);
    }
    doc.layers[1].locked = false;
    doc.layers[2].mask.as_mut().unwrap().coverage =
        parfait_core::MaskCoverage::Uniform(0);
    assert_eq!(at(&doc, top), Some(blue));
    doc.group_layers_in_folder(6, "묶음".into()).unwrap();
    doc.layers[3].locked = true;
    assert_eq!(at(&doc, Reference { locked: true, ..top }), Some([255; 3]));
    assert_eq!(at(&doc, top), Some(blue));
    doc.layers[3].visible = false;
    assert_eq!(at(&doc, top), Some([255; 3]));
}

#[test]
fn omit_editable_text_without_changing_the_active_layer_sample() {
    use parfait_core::{Affine, LayerContent, TextContent};
    let mut doc = Document::new_with_paper(48, 48);
    doc.create_content_layer(
        LayerContent::Text(TextContent {
            text: "가".into(),
            font: Arc::new(
                include_bytes!(
                    "../../../assets/pretendard/Pretendard-Regular.otf"
                )
                .to_vec(),
            ),
            size: 24.,
            color: [10, 20, 30, 255],
            matrix: Affine::translation(5., 5.),
        }),
        "글자".into(),
    )
    .unwrap();
    let i = doc.layers[doc.active]
        .pixels
        .chunks_exact(4)
        .position(|v| v[3] == 255)
        .unwrap() as u32;
    let p = Vec2::new((i % doc.width) as f32, (i / doc.width) as f32);
    let r = Reference { text: true, ..Default::default() };
    assert_eq!(sample(&doc, p, Picker, SampleSize::Point, r), Some([255; 3]));
    assert_eq!(
        sample(&doc, p, PickerLayer, SampleSize::Point, r),
        Some([10, 20, 30])
    );
}

#[test]
fn ring_tracks_drag_on_flipped_rotated_canvas_and_commits_only_at_release() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Parfait::open_legacy(dir.path().into()).unwrap();
    let mut doc = Document::new(9, 9);
    doc.layers[0].visible = false;
    let mut pixels = vec![0; 9 * 9 * 4];
    pixels[0..4].copy_from_slice(&[255, 0, 0, 255]);
    pixels[160..164].copy_from_slice(&[0, 0, 255, 255]);
    doc.layers[1].pixels = Arc::new(pixels);
    app.documents.active_session.document = doc.clone();
    let ctx = egui::Context::default();
    let index = app.tools.sampler_index(Picker).unwrap();
    app.choose_subtool(app.tools.subtools[index].id);
    let original = [51, 120, 180];
    app.set_sampled_ink(original);
    type Ring = (Pos2, Option<[u8; 3]>, [u8; 3]);
    let ring = Id::new("picker_ring");
    let frame = |app: &mut Parfait, events| {
        ctx.data_mut(|d| d.remove::<Ring>(ring));
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::splat(400.),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| app.canvas(ui));
            },
        );
        out.textures_delta.clear();
        ctx.data(|d| d.get_temp::<Ring>(ring))
    };
    frame(&mut app, vec![]);
    let rect =
        ctx.data(|d| d.get_temp::<Rect>(Id::new("canvas_rect"))).unwrap();
    let view = &mut app.documents.active_session.view;
    view.flip_horizontal = true;
    view.rotate_to(std::f32::consts::FRAC_PI_2);
    let edge = view.screen(Vec2::splat(0.5), rect, Vec2::splat(9.));
    let middle = rect.center();
    let press = |p| click(p, true, Modifiers::NONE);
    let release = |p| click(p, false, Modifiers::NONE);
    let (center, candidate, before) = frame(&mut app, press(edge)).unwrap();
    assert!(
        rect.contains_rect(Rect::from_center_size(
            center,
            Vec2::new(92., 122.)
        ))
    );
    assert_eq!(candidate, Some([255, 0, 0]));
    assert_eq!(before, original);
    assert_eq!(app.brush.color, original);
    let (_, candidate, before) =
        frame(&mut app, vec![Event::PointerMoved(middle)]).unwrap();
    assert_eq!(candidate, Some([0, 0, 255]));
    assert_eq!(before, original);
    assert_eq!(app.brush.color, original);
    assert!(
        frame(
            &mut app,
            vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE
            }]
        )
        .is_none()
    );
    frame(&mut app, release(middle));
    assert_eq!(app.brush.color, original);
    frame(&mut app, press(middle));
    frame(&mut app, vec![Event::WindowFocused(false)]);
    frame(&mut app, release(edge));
    assert_eq!(app.brush.color, original);
    frame(&mut app, press(edge));
    frame(&mut app, release(edge.lerp(middle, 0.5)));
    assert_eq!(app.brush.color, original);
    frame(&mut app, press(edge));
    frame(&mut app, release(Pos2::new(-1., -1.)));
    assert_eq!(app.brush.color, original);
    app.tools.subtools[index].hide_sample_ring = true;
    assert!(frame(&mut app, press(edge)).is_none());
    frame(&mut app, release(middle));
    assert_eq!(app.brush.color, [0, 0, 255]);
    assert_eq!(app.documents.active_session.document, doc);
    assert!(!app.documents.active_session.view.canvas_gesture_active());
}
