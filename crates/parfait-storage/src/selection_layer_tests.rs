use super::*;
use bincode::Options;
use parfait_core::{LayerKind, MaskCoverage, SelectionMode};
use std::{
    io::{Cursor, Read},
    sync::Arc,
};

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
    for layered in [false, true] {
        let mut bytes = Vec::new();
        psd::write(
            &doc,
            &mut bytes,
            psd::Options { layered, include_drafts: true },
            || false,
        )
        .unwrap();
        let imported = psd::read(&mut Cursor::new(bytes), || false).unwrap();
        let output = imported.layered.or(imported.merged).unwrap();
        assert_eq!(output.composite(), expected);
        assert!(
            !output
                .layers
                .iter()
                .any(|l| l.kind == LayerKind::Selection
                    || l.name == "Stored area")
        );
    }
}
