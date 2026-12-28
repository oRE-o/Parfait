use super::*;
use bincode::Options;
use parfait_core::{LayerKind, MaskCoverage, SelectionMode};
use std::{
    io::{Cursor, Read},
    sync::Arc,
};

#[test]
fn quick_mask_recovery_and_native_saves_preserve_current_region_without_temporary_layer()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quick-mask.parfait");
    let mut store = Store::open(&path).unwrap();
    let mut doc = Document::new(7, 5);
    doc.selection = Some(MaskCoverage::Uniform(128));
    doc.save_selection_layer("Persistent".into()).unwrap();
    doc.active = 1;
    assert!(doc.begin_quick_mask());
    assert!(doc.fill_selection_layer_cancellable(
        &MaskCoverage::Dense(Arc::new(
            (0..35).map(|i| (i * 7) as u8).collect()
        )),
        1.,
        false,
        || false
    ));
    let live = doc.clone();
    let expected = doc.persistable_projection().unwrap();
    let metadata = RecoveryMetadata {
        document_id: [17; 16],
        edit_state_id: [23; 16],
        logical_digest_version: 1,
        logical_digest: doc.art_digest_v1().unwrap().0,
        source_path: Some(
            NativePath::encode(&dir.path().join("source.parfait")).unwrap(),
        ),
        source_saved_state_id: Some([3; 16]),
        source_saved_digest: Some([7; 32]),
        source_head: None,
    };
    store.save_recovery(&doc, &metadata).unwrap();
    let recovered = store.load_recovery([17; 16]).unwrap().unwrap();
    assert_eq!(recovered.metadata, Some(metadata));
    assert_eq!(recovered.loaded.document, expected);
    assert_eq!(doc, live, "autosave must not end live editing");
    let payload: Vec<u8> = store
        .connection
        .query_row(
            "SELECT payload FROM snapshots ORDER BY revision DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(payload.as_slice())
        .read_to_end(&mut raw)
        .unwrap();
    assert_eq!(snapshot_size(&doc), Some(raw.len() as u64));
    assert_eq!(snapshot_size(&doc), snapshot_size(&expected));
    assert!(
        raw.starts_with(SNAPSHOT_V13),
        "existing saved selection format remains unchanged"
    );
    store.save(&doc).unwrap();
    drop(store);
    assert_eq!(
        Store::open_read_only(&path).unwrap().load().unwrap().unwrap().document,
        expected
    );
    let mut plain = Document::new(3, 2);
    assert!(plain.begin_quick_mask());
    assert!(plain.fill_selection_layer_cancellable(
        &MaskCoverage::Uniform(255),
        0.5,
        false,
        || false
    ));
    let plain_path = dir.path().join("no-saved-selections.parfait");
    Store::open(&plain_path).unwrap().save(&plain).unwrap();
    let loaded = Store::open_read_only(&plain_path)
        .unwrap()
        .load()
        .unwrap()
        .unwrap()
        .document;
    assert_eq!(loaded, plain.persistable_projection().unwrap());
    assert!(!loaded.has_selection_layers());
    assert_eq!(loaded.selection, Some(MaskCoverage::Uniform(128)));
}

#[test]
fn quick_mask_psd_export_does_not_create_a_saved_alpha_or_mutate_live_edit() {
    let mut doc = Document::new(7, 5);
    doc.selection = Some(MaskCoverage::Uniform(87));
    doc.save_selection_layer("Persistent".into()).unwrap();
    doc.active = 1;
    assert!(doc.begin_quick_mask());
    let before = doc.clone();
    for layered in [true, false] {
        let mut bytes = Vec::new();
        let options = psd::Options { layered, include_drafts: false };
        psd::write(&doc, &mut bytes, options, || false).unwrap();
        assert!(
            bytes.len() as u64 <= psd::estimated_bytes(&doc, options).unwrap()
        );
        let imported = psd::read(&mut Cursor::new(bytes), || false).unwrap();
        let document = imported.layered.unwrap();
        assert_eq!(
            document.layers.iter().filter(|l| l.kind.is_selection()).count(),
            1
        );
        assert!(document.layers.iter().any(|l| l.name == "Persistent"));
        assert!(!document.layers.iter().any(|l| l.name == "퀵 마스크"));
        assert_eq!(document.composite(), doc.composite());
        assert_eq!(doc, before);
    }
}

#[test]
fn selection_layer_v13_roundtrip_size_and_older_snapshot_fallback_are_exact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("selection.parfait");
    let mut store = Store::open(&path).unwrap();
    let mut doc = Document::new(7, 5);
    store.save(&doc).unwrap();
    let old = doc.clone();
    for coverage in [
        MaskCoverage::Uniform(128),
        MaskCoverage::Dense(Arc::new(
            (0..35).map(|i| (i * 31) as u8).collect(),
        )),
    ] {
        doc.set_selection(Some(coverage));
        doc.save_selection_layer("선택 café".into()).unwrap();
        assert_eq!(
            snapshot_size(&doc),
            Some(
                bincode::DefaultOptions::new()
                    .with_fixint_encoding()
                    .serialized_size(&doc)
                    .unwrap()
                    + SNAPSHOT_V13.len() as u64
            )
        );
        store.save(&doc).unwrap();
        let actual = store.load().unwrap().unwrap().document;
        assert_eq!(actual, doc);
        assert_eq!(actual.composite(), old.composite());
        let version: i64 = store
            .connection
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, 13);
        let payload: Vec<u8> = store
            .connection
            .query_row(
                "SELECT payload FROM snapshots ORDER BY revision DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let mut raw = Vec::new();
        flate2::read::ZlibDecoder::new(payload.as_slice())
            .read_to_end(&mut raw)
            .unwrap();
        assert!(raw.starts_with(SNAPSHOT_V13));
    }
    drop(store);
    let readonly = Store::open_read_only(&path).unwrap();
    let mut loaded = readonly.load().unwrap().unwrap().document;
    let coverage =
        loaded.selection_layer_coverage(loaded.active).unwrap().clone();
    loaded.deselect_pixels();
    loaded.load_selection_layer(loaded.active, SelectionMode::Replace);
    assert_eq!(loaded.selection, Some(coverage));
    drop(readonly);
    let store = Store::open(&path).unwrap();
    store.connection.execute("UPDATE snapshots SET payload=X'00' WHERE revision=(SELECT MAX(revision) FROM snapshots)",[]).unwrap();
    let recovered = store.load().unwrap().unwrap();
    assert!(recovered.fell_back);
    assert!(recovered.document.has_selection_layers());
    assert!(recovered.document.validate());
}

#[test]
fn selection_layers_never_leak_into_psd_artwork_or_clipping_chains() {
    let mut doc = Document::new(7, 5);
    doc.layers[1].pixels =
        Arc::new((0..35).flat_map(|i| [150, 30, 70, (i * 7) as u8]).collect());
    doc.add_layer();
    doc.layers[2].pixels = Arc::new([50, 160, 200, 170].repeat(35));
    doc.layers[2].clipped = true;
    let expected = doc.composite();
    doc.active = 1;
    doc.selection = Some(MaskCoverage::Dense(Arc::new(
        (0..35).map(|i| (i * 19) as u8).collect(),
    )));
    doc.save_selection_layer("Stored area".into()).unwrap();
    let source =
        doc.layers.iter().find(|l| l.kind == LayerKind::Selection).unwrap();
    for layered in [false, true] {
        for channels in
            [psd::SelectionChannels::Preserve, psd::SelectionChannels::Omit]
        {
            let mut bytes = Vec::new();
            let options = psd::Options { layered, include_drafts: true };
            if channels == psd::SelectionChannels::Preserve {
                psd::write(&doc, &mut bytes, options, || false).unwrap();
            } else {
                psd::write_with_channels(
                    &doc,
                    &mut bytes,
                    options,
                    channels,
                    || false,
                )
                .unwrap();
            }
            let imported =
                psd::read(&mut Cursor::new(bytes), || false).unwrap();
            assert!(imported.merged.is_some());
            for output in
                [imported.layered, imported.merged].into_iter().flatten()
            {
                assert_eq!(output.composite(), expected);
                let mut regions = output.layers.iter().filter(|l| {
                    l.kind == LayerKind::Selection || l.name == "Stored area"
                });
                if channels == psd::SelectionChannels::Preserve {
                    let region = regions.next().unwrap();
                    assert_eq!(region.kind, LayerKind::Selection);
                    assert!(!region.visible);
                    assert_eq!(region.name, "Stored area");
                    assert_eq!(
                        region.mask.as_ref().unwrap().coverage,
                        source.mask.as_ref().unwrap().coverage
                    );
                }
                assert!(regions.next().is_none());
            }
        }
    }
}
