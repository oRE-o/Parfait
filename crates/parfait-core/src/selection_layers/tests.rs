use super::*;
use crate::{Brush, BrushTip, CanvasEdit, History, PixelRect, Point, Stroke};

#[test]
fn selection_layers_preserve_composites_clipping_picking_and_history() {
    for folder in [false, true] {
        for blend in crate::BlendMode::ALL {
            let mut doc = Document::new(12, 8);
            doc.layers[1].pixels = Arc::new(
                (0..96)
                    .flat_map(|i| {
                        [i as u8 * 2, 80, 170, if i % 3 == 0 { 0 } else { 170 }]
                    })
                    .collect(),
            );
            doc.layers[1].blend_mode = blend;
            if folder {
                let id = doc.create_layer_folder("Group".into()).unwrap();
                doc.layers[1].parent = Some(id);
                let f = doc.layer_index(id).unwrap();
                doc.layers[f].blend_mode = BlendMode::Through;
                doc.layers[f].opacity = 0.7;
                doc.active = 1;
            }
            doc.add_layer();
            let clip = doc.active;
            doc.layers[clip].pixels = Arc::new([30, 210, 80, 130].repeat(96));
            doc.layers[clip].clipped = true;
            let art = doc.composite();
            let pick = doc.layer_at(1, 1).map(|i| doc.layers[i].id);
            doc.selection = Some(MaskCoverage::Dense(Arc::new(
                (0..96).map(|i| (i * 37) as u8).collect(),
            )));
            doc.active = 1; // Insert between the base and its clipped follower.
            let before = doc.clone();
            let mut history = History::default();
            history.begin(&doc, "Save selection layer");
            let id = doc.save_selection_layer("Saved".into()).unwrap();
            history.commit(&doc);
            assert!(doc.validate());
            assert_eq!(doc.composite(), art, "{blend:?} folder={folder}");
            assert_eq!(doc.composite_for_export(), art);
            assert_eq!(doc.layer_at(1, 1).map(|i| doc.layers[i].id), pick);
            let region = PixelRect { x0: 2, y0: 1, x1: 9, y1: 6 };
            assert_eq!(
                doc.composite_region(region),
                before.composite_region(region)
            );
            assert!(doc.layers[doc.active].pixels.is_empty());
            let stored = doc.selection_layer_coverage(doc.active).unwrap();
            if let (MaskCoverage::Dense(a), Some(MaskCoverage::Dense(b))) =
                (stored, &before.selection)
            {
                assert!(Arc::ptr_eq(a, b));
            } else {
                panic!("expected dense shared coverage");
            }
            history.undo(&mut doc);
            assert!(doc.same_edit_state(&before));
            history.redo(&mut doc);
            assert!(doc.layer_index(id).is_some());
            doc.deselect_pixels();
            assert!(
                doc.load_selection_layer(doc.active, SelectionMode::Replace)
            );
            assert_eq!(doc.selection, before.selection);
            assert!(doc.layer_index(id).is_some());
        }
    }
}

#[test]
fn stored_coverage_supports_brush_erase_fill_and_canvas_geometry_without_artwork_edits()
 {
    let mut doc = Document::new(8, 6);
    doc.selection = Some(MaskCoverage::Uniform(0));
    doc.save_selection_layer("Mask".into()).unwrap();
    let art = doc.composite();
    let index = doc.active;
    let point = Point { x: 2.5, y: 2.5, pressure: 1. };
    let brush = Brush {
        size: 3.,
        pressure: false,
        opacity: 0.5,
        tip: BrushTip::Soft,
        ..Default::default()
    };
    let mut stroke =
        Stroke::begin_mask(&mut doc, brush.clone(), point).unwrap();
    stroke.extend(&mut doc, Point { x: 5.5, ..point });
    stroke.finish(&mut doc);
    let painted = doc.selection_layer_coverage(index).unwrap().clone();
    assert!((0..48).any(|i| painted.value(i) > 0));
    assert!((0..48).any(|i| painted.value(i) > 0 && painted.value(i) < 255));
    assert_eq!(doc.selection, Some(MaskCoverage::Uniform(0)));
    assert_eq!(doc.composite(), art);
    Stroke::begin_mask(&mut doc, Brush { erase: true, ..brush }, point)
        .unwrap()
        .finish(&mut doc);
    assert!(
        doc.selection_layer_coverage(index).unwrap().value(2 * 8 + 2)
            < painted.value(2 * 8 + 2)
    );
    let before = doc.clone();
    assert!(!doc.fill_selection_layer_cancellable(
        &MaskCoverage::Uniform(255),
        1.,
        false,
        || true
    ));
    assert_eq!(doc, before);
    assert!(doc.fill_selection_layer_cancellable(
        &MaskCoverage::Uniform(255),
        0.5,
        false,
        || false
    ));
    assert_eq!(doc.composite(), art);
    assert!(!doc.remove_layer_mask(index));
    assert!(!doc.set_layer_mask_enabled(index, false));
    assert!(!doc.apply_layer_mask(index));
    let coverage = doc.selection_layer_coverage(index).unwrap().clone();
    assert!(doc.edit_canvas(CanvasEdit::RotateRight));
    let actual = doc.selection_layer_coverage(index).unwrap();
    for y in 0..8 {
        for x in 0..6 {
            assert_eq!(
                actual.value(y * 6 + x),
                coverage.value((5 - x) * 8 + y)
            );
        }
    }
    assert!(doc.validate());
    assert!(doc.clear_selection_layer(index));
    assert_eq!(
        doc.selection_layer_coverage(index),
        Some(&MaskCoverage::Uniform(0))
    );
}

#[test]
fn selection_layer_limits_validate_without_materializing_uniform_canvas_buffers()
 {
    let mut doc = Document::new_with_paper(1, 1);
    doc.layers.truncate(1);
    doc.active = 0;
    doc.width = 4096;
    doc.height = 4096;
    doc.selection = Some(MaskCoverage::Uniform(255));
    assert!(doc.validate());
    for i in 0..31 {
        assert!(doc.save_selection_layer(format!("Saved {i}")).is_some());
    }
    assert_eq!(doc.logical_pixel_bytes(), 512 * 1024 * 1024);
    let before = doc.clone();
    assert!(doc.save_selection_layer("Over".into()).is_none());
    assert_eq!(doc, before);
    doc.layers[1].mask = None;
    assert!(!doc.validate());
}
