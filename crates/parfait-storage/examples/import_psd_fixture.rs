//! Local interoperability probe; output directory must be new. No external service.
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};
fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    anyhow::ensure!(
        args.len() == 2,
        "Usage: import_psd_fixture INPUT.psd NEW_OUTPUT_DIRECTORY"
    );
    let source = PathBuf::from(&args[0]);
    let output = PathBuf::from(&args[1]);
    anyhow::ensure!(!output.exists(), "Output directory must be new");
    let imported =
        parfait_storage::psd::read(&mut File::open(&source)?, || false)?;
    fs::create_dir(&output)?;
    println!(
        "original {:?}; origin {:?}; warnings {:?}",
        imported.original_size, imported.origin, imported.warnings
    );
    for (name, document) in
        [("layered", imported.layered), ("merged", imported.merged)]
    {
        if let Some(mut doc) = document {
            doc.name = source
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .chars()
                .take(128)
                .collect();
            println!(
                "{name}: {}×{} layers={:?}",
                doc.width,
                doc.height,
                doc.layers
                    .iter()
                    .map(|l| (&l.name, l.parent, l.kind))
                    .collect::<Vec<_>>()
            );
            fs::write(output.join(format!("{name}.rgba")), doc.composite())?;
            let mut names = String::new();
            let mut regions = BufWriter::new(File::create(
                output.join(format!("{name}.selections")),
            )?);
            let mut row = vec![0; doc.width as usize];
            for layer in
                doc.layers.iter().rev().filter(|l| l.kind.is_selection())
            {
                names.push_str(&layer.name);
                names.push('\n');
                let coverage = &layer.mask.as_ref().unwrap().coverage;
                for y in 0..doc.height as usize {
                    for (x, value) in row.iter_mut().enumerate() {
                        *value = coverage.value(y * doc.width as usize + x);
                    }
                    regions.write_all(&row)?;
                }
            }
            regions.flush()?;
            fs::write(
                output.join(format!("{name}.selection-names.txt")),
                names,
            )?;
            parfait_storage::Store::open(
                &output.join(format!("{name}.parfait")),
            )?
            .save(&doc)?;
        }
    }
    Ok(())
}
