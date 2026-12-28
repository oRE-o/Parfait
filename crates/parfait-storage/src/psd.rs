//! Independently authored RGB/8-bit PSD reader/writer based on Adobe's public format.
//! No document mutation, full-file buffer, Photoshop engine or network dependency.
mod reader;
use anyhow::{Result, ensure};
use parfait_core::{BlendMode, Document, Layer, LayerKind};
pub use reader::{Imported, MAX_DECODED_BYTES, read, read_composite};
use std::io::Write;

pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_SELECTION_CHANNELS: usize = 52; // RGB + merged transparency + selections <= 56.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub layered: bool,
    pub include_drafts: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self { layered: true, include_drafts: false }
    }
}

#[derive(Clone, Copy)]
struct Record {
    layer: usize,
    section: u32,
}
impl Record {
    fn has_pixels(self, doc: &Document) -> bool {
        self.section == 0 && doc.layers[self.layer].kind != LayerKind::Folder
    }
    fn has_mask(self, doc: &Document) -> bool {
        self.section != 3 && doc.layers[self.layer].mask.is_some()
    }
}

fn blend_key(mode: BlendMode) -> &'static [u8; 4] {
    match mode {
        BlendMode::Normal => b"norm",
        BlendMode::Multiply => b"mul ",
        BlendMode::Screen => b"scrn",
        BlendMode::Overlay => b"over",
        BlendMode::Darken => b"dark",
        BlendMode::Lighten => b"lite",
        BlendMode::ColorDodge => b"div ",
        BlendMode::ColorBurn => b"idiv",
        BlendMode::HardLight => b"hLit",
        BlendMode::SoftLight => b"sLit",
        BlendMode::Difference => b"diff",
        BlendMode::Exclusion => b"smud",
        BlendMode::Add => b"lddg",
        BlendMode::Subtract => b"fsub",
        BlendMode::Through => b"pass",
    }
}
fn u16be(w: &mut impl Write, value: u16) -> Result<()> {
    Ok(w.write_all(&value.to_be_bytes())?)
}
fn u32be(w: &mut impl Write, value: u32) -> Result<()> {
    Ok(w.write_all(&value.to_be_bytes())?)
}
fn tagged(w: &mut Vec<u8>, key: &[u8; 4], data: &[u8]) -> Result<()> {
    w.write_all(b"8BIM")?;
    w.write_all(key)?;
    u32be(w, u32::try_from(data.len())?)?;
    w.write_all(data)?;
    if !data.len().is_multiple_of(2) {
        w.push(0);
    }
    Ok(())
}

fn records(
    doc: &Document,
    parent: Option<parfait_core::LayerId>,
    out: &mut Vec<Record>,
) {
    // Construct a UI-order tree, then reverse the complete sequence for the
    // bottom-up PSD stack. Each folder needs a lower bounding-section marker.
    for (index, layer) in
        doc.layers.iter().enumerate().rev().filter(|(_, l)| l.parent == parent)
    {
        if layer.kind.is_selection() {
            continue;
        }
        if layer.kind == LayerKind::Folder {
            out.push(Record { layer: index, section: 1 });
            records(doc, Some(layer.id), out);
            out.push(Record { layer: index, section: 3 });
        } else {
            out.push(Record { layer: index, section: 0 });
        }
    }
}
fn extra(doc: &Document, record: Record) -> Result<Vec<u8>> {
    let layer = &doc.layers[record.layer];
    let mut data = Vec::new();
    if record.has_mask(doc) {
        u32be(&mut data, 20)?;
        for value in [0, 0, doc.height, doc.width] {
            u32be(&mut data, value)?;
        }
        data.extend([
            255,
            if layer.mask.as_ref().unwrap().enabled { 0 } else { 2 },
            0,
            0,
        ]);
    } else {
        u32be(&mut data, 0)?;
    }
    u32be(&mut data, 0)?; // No custom blend ranges.
    let name = if record.section == 3 { "</Layer group>" } else { &layer.name };
    let fallback: Vec<_> = name
        .chars()
        .take(255)
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
        .collect();
    data.push(fallback.len() as u8);
    data.extend(&fallback);
    while !data.len().is_multiple_of(4) {
        data.push(0);
    }
    let utf16: Vec<_> = name.encode_utf16().collect();
    let mut unicode = Vec::new();
    u32be(&mut unicode, u32::try_from(utf16.len())?)?;
    for unit in utf16 {
        u16be(&mut unicode, unit)?;
    }
    tagged(&mut data, b"luni", &unicode)?;
    if record.section != 0 {
        let mut divider = record.section.to_be_bytes().to_vec();
        divider.extend(b"8BIM");
        divider.extend(if record.section == 3 {
            b"norm"
        } else {
            blend_key(layer.blend_mode)
        });
        tagged(&mut data, b"lsct", &divider)?;
    }
    if layer.locked && record.section != 3 {
        tagged(&mut data, b"lspf", &0x80000007u32.to_be_bytes())?;
    }
    Ok(data)
}

/// Additional named alpha planes only. Composite transparency is always retained.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionChannels {
    #[default]
    Preserve,
    Omit,
}

fn selections(doc: &Document, channels: SelectionChannels) -> Vec<&Layer> {
    if channels == SelectionChannels::Omit {
        return Vec::new();
    }
    // Match the palette's top-to-bottom order, including hidden saved regions.
    doc.layers.iter().rev().filter(|layer| layer.kind.is_selection()).collect()
}

fn selection_resources(layers: &[&Layer]) -> Result<Vec<u8>> {
    let mut resources = Vec::new();
    if layers.is_empty() {
        return Ok(resources);
    }
    ensure!(
        layers.len() <= MAX_SELECTION_CHANNELS,
        "PSD에 보존할 수 있는 선택 알파 채널은 최대 52개입니다."
    );
    let mut pascal = Vec::new();
    let mut unicode = Vec::new();
    let mut identifiers = Vec::new();
    for (index, layer) in layers.iter().enumerate() {
        let fallback: Vec<_> = layer
            .name
            .chars()
            .take(255)
            .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
            .collect();
        pascal.push(fallback.len() as u8);
        pascal.extend(fallback);
        let units: Vec<_> = layer.name.encode_utf16().collect();
        u32be(&mut unicode, u32::try_from(units.len())?)?;
        for unit in units {
            u16be(&mut unicode, unit)?;
        }
        // Positive IDs describe saved channels, not composite transparency.
        u32be(&mut identifiers, (index + 1) as u32)?;
    }
    for (id, data) in [(1006, pascal), (1045, unicode), (1053, identifiers)] {
        resources.extend(b"8BIM");
        u16be(&mut resources, id)?;
        resources.extend([0, 0]); // Empty, even-padded resource name.
        u32be(&mut resources, u32::try_from(data.len())?)?;
        resources.extend(&data);
        if !data.len().is_multiple_of(2) {
            resources.push(0);
        }
    }
    Ok(resources)
}

/// Validate and bound uncompressed size before creating an output file.
pub fn estimated_bytes(doc: &Document, options: Options) -> Result<u64> {
    estimated_bytes_with_channels(doc, options, SelectionChannels::Preserve)
}

pub fn estimated_bytes_with_channels(
    doc: &Document,
    options: Options,
    channels: SelectionChannels,
) -> Result<u64> {
    ensure!(doc.validate(), "Cannot export an invalid document");
    if let Some(projected) = doc.persistable_projection() {
        return estimated_bytes_with_channels(&projected, options, channels);
    }
    let selections = selections(doc, channels);
    let saved_bytes = selection_resources(&selections)?.len() as u64
        + u64::from(doc.width)
            * u64::from(doc.height)
            * selections.len() as u64;
    if !options.layered || doc.layers.iter().all(|l| l.kind.is_selection()) {
        let size = u64::from(doc.width) * u64::from(doc.height) * 8
            + 1024
            + saved_bytes;
        ensure!(
            size <= MAX_FILE_BYTES,
            "PSD output exceeds the 512 MiB export limit"
        );
        return Ok(size);
    }
    let mut layers = Vec::new();
    if options.layered {
        records(doc, None, &mut layers);
    }
    let pixels = u64::from(doc.width) * u64::from(doc.height);
    let mut size = 26 + 4 + 4 + 4 + 2 + pixels * 4;
    if !layers.is_empty() {
        size += 4 + 2 + 4;
        for record in layers {
            let mask = u64::from(record.has_mask(doc));
            size += 16
                + 2
                + (4 + mask) * 6
                + 12
                + 4
                + extra(doc, record)?.len() as u64;
            size += 8
                + u64::from(record.has_pixels(doc)) * pixels * 4
                + mask * (pixels + 2);
        }
        // Layer-info padding, if needed. All channel rows are stored tightly.
        if !size.is_multiple_of(2) {
            size += 1;
        }
    }
    // Extra image planes follow the layer block; their odd byte count must
    // not influence that block's even padding.
    let size = size + saved_bytes;
    ensure!(
        size <= MAX_FILE_BYTES,
        "PSD output exceeds the 512 MiB export limit"
    );
    Ok(size)
}

/// Stream an RGB/8-bit PSD, retaining folders, rasterized content, masks and flags.
/// The merged compatibility image uses Parfait's own export compositor.
pub fn write(
    doc: &Document,
    w: &mut impl Write,
    options: Options,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    write_with_channels(doc, w, options, SelectionChannels::Preserve, cancelled)
}

pub fn write_with_channels(
    doc: &Document,
    w: &mut impl Write,
    options: Options,
    channels: SelectionChannels,
    cancelled: impl Fn() -> bool,
) -> Result<()> {
    let projection = doc.persistable_projection();
    let doc = projection.as_ref().unwrap_or(doc);
    estimated_bytes_with_channels(doc, options, channels)?;
    write_with_selections(
        doc,
        w,
        options,
        &selections(doc, channels),
        &cancelled,
    )
}

fn write_with_selections(
    doc: &Document,
    w: &mut impl Write,
    options: Options,
    selections: &[&Layer],
    cancelled: &impl Fn() -> bool,
) -> Result<()> {
    let check = || -> Result<()> {
        ensure!(!cancelled(), "Export cancelled");
        Ok(())
    };
    check()?;
    if !options.layered || doc.layers.iter().all(|l| l.kind.is_selection()) {
        let merged = if options.include_drafts {
            doc.composite()
        } else {
            doc.composite_for_export()
        };
        check()?;
        let mut flat = doc.clone();
        flat.layers.truncate(1);
        flat.active = 0;
        flat.selection = None;
        flat.contents.clear();
        flat.layer_colors.clear();
        let layer = &mut flat.layers[0];
        layer.name = "Merged image".into();
        layer.kind = LayerKind::Raster;
        layer.parent = None;
        layer.opacity = 1.;
        layer.blend_mode = BlendMode::Normal;
        layer.visible = true;
        layer.mask = None;
        layer.locked = false;
        layer.alpha_locked = false;
        layer.clipped = false;
        layer.draft = false;
        layer.reference = false;
        layer.pixels = std::sync::Arc::new(merged);
        // A single layer and negative count preserve merged transparency;
        // four channels alone would be read as an extra alpha channel.
        return write_with_selections(
            &flat,
            w,
            Options { layered: true, include_drafts: true },
            selections,
            cancelled,
        );
    }
    w.write_all(b"8BPS")?;
    u16be(w, 1)?;
    w.write_all(&[0; 6])?;
    u16be(w, (4 + selections.len()) as u16)?;
    u32be(w, doc.height)?;
    u32be(w, doc.width)?;
    u16be(w, 8)?;
    u16be(w, 3)?;
    u32be(w, 0)?;
    let resources = selection_resources(selections)?;
    u32be(w, resources.len() as u32)?;
    w.write_all(&resources)?; // No ICC profile is invented.
    let count = doc.width * doc.height;
    let mut layers = Vec::new();
    if options.layered {
        records(doc, None, &mut layers);
    }
    layers.reverse();
    if layers.is_empty() {
        u32be(w, 0)?;
    } else {
        let mut info = Vec::new();
        info.write_all(&(-(layers.len() as i16)).to_be_bytes())?;
        let mut image_bytes = 0u64;
        for record in &layers {
            check()?;
            let layer = &doc.layers[record.layer];
            let pixels = record.has_pixels(doc);
            for value in [
                0,
                0,
                if pixels { doc.height } else { 0 },
                if pixels { doc.width } else { 0 },
            ] {
                u32be(&mut info, value)?;
            }
            let mask = record.has_mask(doc);
            u16be(&mut info, if mask { 5 } else { 4 })?;
            for channel in
                [-1i16, 0, 1, 2].into_iter().chain(mask.then_some(-2))
            {
                info.write_all(&channel.to_be_bytes())?;
                let bytes = 2 + if channel == -2 || pixels { count } else { 0 };
                u32be(&mut info, bytes)?;
                image_bytes += u64::from(bytes);
            }
            info.write_all(b"8BIM")?;
            info.write_all(if record.section == 3 {
                b"norm"
            } else {
                blend_key(layer.blend_mode)
            })?;
            let hidden = !layer.visible
                || (!options.include_drafts && layer.draft)
                || record.section == 3;
            info.extend([
                if record.section == 3 {
                    255
                } else {
                    (layer.opacity * 255.).round() as u8
                },
                u8::from(layer.clipped && record.section != 3),
                u8::from(layer.alpha_locked) | if hidden { 2 } else { 0 },
                0,
            ]);
            let extra = extra(doc, *record)?;
            u32be(&mut info, u32::try_from(extra.len())?)?;
            info.extend(extra);
        }
        let length = info.len() as u64 + image_bytes;
        let pad = length % 2;
        u32be(w, u32::try_from(4 + length + pad + 4)?)?;
        u32be(w, u32::try_from(length + pad)?)?;
        w.write_all(&info)?;
        let mut row = vec![0; doc.width as usize];
        for record in &layers {
            let layer = &doc.layers[record.layer];
            for channel in [3usize, 0, 1, 2] {
                u16be(w, 0)?;
                if record.has_pixels(doc) {
                    for y in 0..doc.height as usize {
                        check()?;
                        for (x, value) in row.iter_mut().enumerate() {
                            *value = layer
                                .source_pixel(y * doc.width as usize + x)
                                [channel];
                        }
                        w.write_all(&row)?;
                    }
                }
            }
            if record.has_mask(doc) {
                u16be(w, 0)?;
                let mask = layer.mask.as_ref().unwrap();
                for y in 0..doc.height as usize {
                    check()?;
                    for (x, value) in row.iter_mut().enumerate() {
                        *value =
                            mask.coverage.value(y * doc.width as usize + x);
                    }
                    w.write_all(&row)?;
                }
            }
        }
        if pad != 0 {
            w.write_all(&[0])?;
        }
        u32be(w, 0)?; // No global layer mask.
    }
    check()?;
    let merged = if options.include_drafts {
        doc.composite()
    } else {
        doc.composite_for_export()
    };
    check()?;
    u16be(w, 0)?;
    let mut row = vec![0; doc.width as usize];
    for channel in 0..4 {
        for y in 0..doc.height as usize {
            check()?;
            for (x, value) in row.iter_mut().enumerate() {
                let pixel = &merged[(y * doc.width as usize + x) * 4..][..4];
                // The PSD merged preview stores RGB over white; the fourth
                // plane carries transparency. Individual layer RGB is straight.
                *value = if channel == 3 {
                    pixel[3]
                } else {
                    ((u32::from(pixel[channel]) * u32::from(pixel[3])
                        + 255 * (255 - u32::from(pixel[3]))
                        + 127)
                        / 255) as u8
                };
            }
            w.write_all(&row)?;
        }
    }
    for layer in selections {
        let coverage = &layer.mask.as_ref().unwrap().coverage;
        for y in 0..doc.height as usize {
            check()?;
            for (x, value) in row.iter_mut().enumerate() {
                *value = coverage.value(y * doc.width as usize + x);
            }
            w.write_all(&row)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use parfait_core::MaskCoverage;
    use std::{cell::Cell, io::Cursor, rc::Rc, sync::Arc};

    #[test]
    fn saved_alpha_channels_preserve_hidden_regions_transparency_size_and_cancel()
     {
        let mut doc = Document::new(3, 2);
        doc.layers[0].pixels = Arc::new(vec![0; 24]);
        doc.layers[1].pixels = Arc::new([30, 100, 180, 128].repeat(6));
        let coverage = vec![0, 16, 64, 128, 200, 255];
        doc.set_selection(Some(MaskCoverage::Dense(Arc::new(
            coverage.clone(),
        ))));
        doc.save_selection_layer("영역 🖌".into()).unwrap();
        doc.layers[doc.active].visible = false;
        doc.set_selection(Some(MaskCoverage::Uniform(77)));
        doc.save_selection_layer("Whole region".into()).unwrap();
        let before = doc.clone();
        for layered in [true, false] {
            let options = Options { layered, include_drafts: false };
            let mut data = Vec::new();
            write(&doc, &mut data, options, || false).unwrap();
            assert_eq!(u16::from_be_bytes(data[12..14].try_into().unwrap()), 6);
            assert!(
                data.len() as u64 <= estimated_bytes(&doc, options).unwrap()
            );
            assert_eq!(&data[data.len() - 12..data.len() - 6], &[77; 6]);
            assert_eq!(&data[data.len() - 6..], coverage);
            assert_eq!(&data[data.len() - 18..data.len() - 12], &[128; 6]);
            let imported = read(&mut Cursor::new(&data), || false).unwrap();
            for restored in
                [&imported.layered, &imported.merged].into_iter().flatten()
            {
                let selections: Vec<_> = restored
                    .layers
                    .iter()
                    .rev()
                    .filter(|l| l.kind == LayerKind::Selection)
                    .collect();
                assert_eq!(selections.len(), 2);
                for (layer, name, values) in [
                    (selections[0], "Whole region", vec![77; 6]),
                    (selections[1], "영역 🖌", coverage.clone()),
                ] {
                    assert_eq!(layer.name, name);
                    assert!(!layer.visible && layer.parent.is_none());
                    let mask = &layer.mask.as_ref().unwrap().coverage;
                    assert_eq!(
                        (0..6).map(|i| mask.value(i)).collect::<Vec<_>>(),
                        values
                    );
                }
                assert_eq!(
                    restored.layers[restored.active].kind,
                    LayerKind::Raster
                );
                assert!(restored.selection.is_none() && restored.validate());
            }
            assert!(
                imported.merged.unwrap().layers[0]
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 128)
            );
            // Cancellation must remain possible while streaming saved regions.
            struct Sink {
                bytes: Vec<u8>,
                position: Rc<Cell<usize>>,
            }
            impl Write for Sink {
                fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                    self.bytes.extend(bytes);
                    self.position.set(self.bytes.len());
                    Ok(bytes.len())
                }
                fn flush(&mut self) -> std::io::Result<()> {
                    Ok(())
                }
            }
            let position = Rc::new(Cell::new(0));
            let mut sink =
                Sink { bytes: Vec::new(), position: position.clone() };
            let stop = data.len() - 3;
            assert!(
                write(&doc, &mut sink, options, || position.get() >= stop)
                    .is_err()
            );
            assert_eq!(sink.bytes, data[..stop]);
        }
        assert!(doc.same_edit_state(&before));
    }

    #[test]
    fn alpha_channel_limit_is_checked_before_output_and_selection_only_is_transparent()
     {
        // An odd mask payload and one odd saved plane need independent padding.
        let mut odd = Document::new(3, 1);
        odd.layers[1].mask = Some(parfait_core::LayerMask {
            enabled: true,
            coverage: MaskCoverage::Uniform(128),
        });
        odd.set_selection(Some(MaskCoverage::Uniform(77)));
        odd.save_selection_layer("odd region".into()).unwrap();
        let mut output = Vec::new();
        write(&odd, &mut output, Options::default(), || false).unwrap();
        assert!(
            output.len() as u64
                <= estimated_bytes(&odd, Options::default()).unwrap()
        );
        let mut doc = Document::new(1, 1);
        doc.set_selection(Some(MaskCoverage::Uniform(203)));
        doc.save_selection_layer("only region".into()).unwrap();
        let selection = doc.layers[doc.active].clone();
        doc.layers = vec![selection];
        doc.active = 0;
        doc.contents.clear();
        doc.layer_colors.clear();
        assert!(doc.validate());
        for layered in [true, false] {
            let options = Options { layered, include_drafts: false };
            let mut data = Vec::new();
            write(&doc, &mut data, options, || false).unwrap();
            assert!(
                data.len() as u64 <= estimated_bytes(&doc, options).unwrap()
            );
            assert_eq!(&data[data.len() - 5..], &[255, 255, 255, 0, 203]);
            let mut without = Vec::new();
            write_with_channels(
                &doc,
                &mut without,
                options,
                SelectionChannels::Omit,
                || false,
            )
            .unwrap();
            assert!(
                without.len() as u64
                    <= estimated_bytes_with_channels(
                        &doc,
                        options,
                        SelectionChannels::Omit
                    )
                    .unwrap()
            );
            assert_eq!(
                u16::from_be_bytes(without[12..14].try_into().unwrap()),
                4
            );
            assert_eq!(&without[without.len() - 4..], &[255, 255, 255, 0]);
            assert_eq!(
                read(&mut Cursor::new(data), || false)
                    .unwrap()
                    .merged
                    .unwrap()
                    .layers[0]
                    .pixels[3],
                0
            );
        }
        let mut doc = Document::new(1, 1);
        doc.set_selection(Some(MaskCoverage::Uniform(127)));
        for i in 0..52 {
            doc.save_selection_layer(format!("region {i}")).unwrap();
        }
        let mut data = Vec::new();
        write(&doc, &mut data, Options::default(), || false).unwrap();
        assert_eq!(u16::from_be_bytes(data[12..14].try_into().unwrap()), 56);
        doc.save_selection_layer("one too many".into()).unwrap();
        data.clear();
        assert!(write(&doc, &mut data, Options::default(), || false).is_err());
        assert!(data.is_empty());
        write_with_channels(
            &doc,
            &mut data,
            Options::default(),
            SelectionChannels::Omit,
            || false,
        )
        .unwrap();
        assert_eq!(u16::from_be_bytes(data[12..14].try_into().unwrap()), 4);
        assert_eq!(selections(&doc, SelectionChannels::Preserve).len(), 53);
    }

    #[test]
    fn psd_size_channels_and_partial_alpha_match_merged_export_without_mutation()
     {
        let mut doc = Document::new(7, 3);
        doc.layers[0].pixels = std::sync::Arc::new(vec![0; 84]);
        doc.layers[1].pixels =
            std::sync::Arc::new([30, 100, 180, 128].repeat(21));
        doc.layers[1].name = "한글 🖌".into();
        doc.layers[1].mask = Some(parfait_core::LayerMask {
            enabled: false,
            coverage: parfait_core::MaskCoverage::Uniform(127),
        });
        let before = doc.clone();
        for layered in [true, false] {
            let options = Options { layered, include_drafts: false };
            let mut data = Vec::new();
            write(&doc, &mut data, options, || false).unwrap();
            assert_eq!(&data[..6], b"8BPS\0\x01");
            assert!(
                data.len() as u64 <= estimated_bytes(&doc, options).unwrap()
            );
            let merged = &data[data.len() - 84..];
            assert_eq!(&merged[63..], &[128; 21]);
            for (channel, color) in [30u32, 100, 180].into_iter().enumerate() {
                let expected = ((color * 128 + 255 * 127 + 127) / 255) as u8;
                assert_eq!(
                    &merged[channel * 21..(channel + 1) * 21],
                    &[expected; 21]
                );
            }
        }
        assert!(doc.same_edit_state(&before));
    }
    #[test]
    fn psd_rejects_invalid_documents_and_cancellation_before_writing() {
        let mut doc = Document::new(2, 2);
        let mut data = Vec::new();
        assert!(write(&doc, &mut data, Options::default(), || true).is_err());
        assert!(data.is_empty());
        doc.width = 0;
        assert!(write(&doc, &mut data, Options::default(), || false).is_err());
        assert!(data.is_empty());
    }
}
