//! Synthetic, redistributable PSD interoperability fixture. No user artwork.
use parfait_core::{BlendMode, Document, LayerKind, LayerMask, MaskCoverage};
use parfait_storage::psd::{self, Options};
use std::{fs::File, io::Write, path::PathBuf, sync::Arc};
fn main() -> anyhow::Result<()> {
    let directory =
        PathBuf::from(std::env::args_os().nth(1).ok_or_else(|| {
            anyhow::anyhow!("Usage: export_psd_fixture OUTPUT_DIRECTORY")
        })?);
    std::fs::create_dir_all(&directory)?;
    let mut doc = Document::new(7, 5);
    doc.layers[0].pixels = Arc::new(vec![0; 7 * 5 * 4]);
    doc.layers[1].name = "붓 🖌".into();
    doc.layers[1].pixels = Arc::new(
        (0..35)
            .flat_map(|i| {
                [40 + i as u8 * 3, 80, 160, if i % 3 == 0 { 128 } else { 255 }]
            })
            .collect(),
    );
    doc.layers[1].mask = Some(LayerMask {
        enabled: true,
        coverage: MaskCoverage::Dense(Arc::new(
            (0..35).map(|i| if i % 5 == 0 { 0 } else { 255 }).collect(),
        )),
    });
    let index = doc.active;
    doc.add_layer();
    doc.layers[doc.active].name = "밑그림 숨김".into();
    doc.layers[doc.active].draft = true;
    doc.layers[doc.active].pixels = Arc::new([255, 0, 0, 255].repeat(35));
    doc.active = index;
    doc.group_layers_in_folder(1 << index, "그룹".into())
        .ok_or_else(|| anyhow::anyhow!("Could not group fixture layers"))?;
    for layer in &mut doc.layers {
        if layer.kind == LayerKind::Folder {
            layer.blend_mode = BlendMode::Through;
        }
    }
    anyhow::ensure!(doc.validate(), "Invalid QA fixture");
    for (name, options) in [
        ("layered.psd", Options::default()),
        ("flattened.psd", Options { layered: false, include_drafts: false }),
    ] {
        let mut file = File::create(directory.join(name))?;
        psd::write(&doc, &mut file, options, || false)?;
        file.flush()?;
    }
    std::fs::write(
        directory.join("expected.rgba"),
        doc.composite_for_export(),
    )?;
    let saved: Vec<_> = (0..35).map(|i| i * 7).collect();
    doc.set_selection(Some(MaskCoverage::Dense(Arc::new(saved.clone()))));
    doc.save_selection_layer("영역 🖌".into()).unwrap();
    doc.layers[doc.active].visible = false;
    doc.set_selection(Some(MaskCoverage::Uniform(77)));
    doc.save_selection_layer("Whole region".into()).unwrap();
    for (name, layered) in
        [("selection-layered.psd", true), ("selection-flat.psd", false)]
    {
        let mut file = File::create(directory.join(name))?;
        psd::write(
            &doc,
            &mut file,
            Options { layered, include_drafts: false },
            || false,
        )?;
        file.flush()?;
    }
    let mut expected = vec![77; 35];
    expected.extend(saved);
    std::fs::write(directory.join("expected.selections"), expected)?;
    println!(
        "Created 7×5 layered and flat fixtures in {}",
        directory.display()
    );
    Ok(())
}
