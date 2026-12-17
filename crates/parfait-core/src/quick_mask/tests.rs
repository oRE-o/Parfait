use super::*;
use crate::{Brush, BufferCensus, CanvasEdit, History, Point, Stroke};

#[test]
fn quick_mask_paint_clip_erase_apply_cancel_and_history_preserve_art() {
    let mut blank = Document::new(8, 6);
    assert!(blank.begin_quick_mask());
    Stroke::begin_mask(
        &mut blank,
        Brush { size: 3., pressure: false, ..Default::default() },
        Point { x: 2.5, y: 2.5, pressure: 1. },
    )
    .unwrap()
    .finish(&mut blank);
    assert!(
        blank.selection_layer_coverage(blank.active).unwrap().value(18) > 0
    );
    assert!(blank.finish_quick_mask(true));
    assert!(blank.selection.as_ref().unwrap().value(18) > 0);
    let mut doc = Document::new(8, 6);
    doc.selection = Some(MaskCoverage::Dense(Arc::new(
        (0..48).map(|i| if i % 8 < 4 { 128 } else { 0 }).collect(),
    )));
    let original = doc.clone();
    let art = doc.composite();
    let mut history = History::default();
    history.begin(&doc, "Quick mask");
    assert!(doc.begin_quick_mask());
    assert!(history.commit(&doc));
    assert!(doc.selection.is_none());
    let index = doc.active;
    let id = doc.layers[index].id;
    assert!(doc.validate());
    assert_eq!(doc.layers[index].parent, None);
    assert_eq!(doc.logical_pixel_bytes(), original.logical_pixel_bytes() + 48);
    let mut census = BufferCensus::default();
    census.add_document(&original);
    let bytes = census.bytes();
    census.add_document(&doc);
    assert_eq!(bytes, census.bytes(), "entry shares original coverage");
    doc.selection = Some(MaskCoverage::Dense(Arc::new(
        (0..48).map(|i| if i % 8 < 2 { 255 } else { 0 }).collect(),
    )));
    history.begin(&doc, "Paint quick mask");
    assert!(doc.fill_selection_layer_cancellable(
        &MaskCoverage::Uniform(255),
        1.,
        false,
        || false
    ));
    let coverage = doc.selection_layer_coverage(index).unwrap();
    assert_eq!(coverage.value(0), 255);
    assert_eq!(coverage.value(2), 128);
    assert_eq!(coverage.value(7), 0);
    let point = Point { x: 0.5, y: 2.5, pressure: 1. };
    let brush =
        Brush { size: 3., pressure: false, erase: true, ..Default::default() };
    Stroke::begin_mask(&mut doc, brush, point).unwrap().finish(&mut doc);
    assert!(doc.selection_layer_coverage(index).unwrap().value(16) < 255);
    assert!(history.commit(&doc));
    let edited = doc.clone();
    let projected = doc.persistable_projection().unwrap();
    assert_eq!(projected.art_digest_v1(), doc.art_digest_v1());
    assert_eq!(projected.revision, doc.revision);
    assert!(projected.quick_mask.is_none());
    assert!(projected.layer_index(id).is_none());
    assert_eq!(projected.composite(), art);
    history.begin(&doc, "Apply quick mask");
    assert!(doc.finish_quick_mask(true));
    assert!(history.commit(&doc));
    assert_eq!(doc.selection.as_ref(), edited.selection_layer_coverage(index));
    assert_eq!(doc.layers[doc.active].id, original.layers[original.active].id);
    assert!(history.undo(&mut doc));
    assert!(doc.same_edit_state(&edited));
    assert!(doc.is_quick_mask_layer(doc.active));
    assert!(history.redo(&mut doc));
    assert!(doc.quick_mask.is_none());
    assert!(history.undo(&mut doc));
    assert!(doc.finish_quick_mask(false));
    assert_eq!(doc.selection, original.selection);
    assert_eq!(doc.composite(), art);
    assert!(doc.validate());
}

#[test]
fn quick_mask_root_locked_source_deletion_and_id_reuse_are_safe() {
    let mut doc = Document::new(8, 6);
    let folder = doc.create_layer_folder("Locked".into()).unwrap();
    doc.layers[1].parent = Some(folder);
    let folder_index = doc.layer_index(folder).unwrap();
    doc.layers[folder_index].locked = true;
    doc.active = 1;
    let source = doc.layers[doc.active].id;
    assert!(doc.begin_quick_mask());
    assert!(doc.layer_ancestors_allow_edit(doc.active));
    assert!(doc.canvas_edit_reason(CanvasEdit::RotateRight).is_some());
    let id = doc.layers[doc.active].id;
    assert!(doc.delete_layer_subtrees(1 << doc.active));
    assert!(doc.quick_mask.is_none());
    assert_eq!(doc.layers[doc.active].id, source);
    assert!(doc.selection.is_none());
    assert!(doc.validate());
    doc.layers[folder_index].locked = false;
    doc.add_layer();
    assert_ne!(doc.layers[doc.active].id, id);
    assert!(!doc.is_quick_mask_layer(doc.active));
}

#[test]
fn quick_mask_uniform_budget_rejection_is_atomic_and_counts_retained_original()
{
    let mut doc = Document::new_with_paper(1, 1);
    doc.layers.truncate(1);
    doc.active = 0;
    doc.width = 4096;
    doc.height = 4096;
    doc.selection = Some(MaskCoverage::Uniform(255));
    for i in 0..31 {
        assert!(doc.save_selection_layer(format!("Saved {i}")).is_some());
    }
    assert_eq!(doc.logical_pixel_bytes(), 512 * 1024 * 1024);
    let before = doc.clone();
    assert!(!doc.begin_quick_mask());
    assert_eq!(doc, before);
    let mut census = BufferCensus::default();
    census.add_document(&doc);
    assert_eq!(census.bytes(), 0);
}
