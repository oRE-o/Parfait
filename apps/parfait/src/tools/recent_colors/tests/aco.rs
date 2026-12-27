use super::super::exchange::Format;
use super::*;
use crate::file_dialog::{
    Kind,
    tests::{calls, mock},
};
use egui::Id;
use std::fs;

fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

#[test]
fn aco_reads_legacy_named_and_paired_sections_once_at_nearest_rgb8() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("여름.ACO");
    let v1 = [1, 1, 0, 128, 129, 65535, 42];
    let v2 = [2, 1, 0, 128, 129, 65535, 0, 0, 4, 0xBC14, 0xD83C, 0xDF0A, 0];
    for bytes in [words(&v1), words(&v2), [words(&v1), words(&v2)].concat()] {
        fs::write(&path, bytes).unwrap();
        let mut lib = ColorSets::default();
        assert_eq!(lib.import_palette(&path).unwrap(), (1, 1));
        assert_eq!(lib.name(), "여름");
        assert_eq!(lib.pins().inks(), [[0, 1, 255]]);
    }
}

#[test]
fn aco_rejects_truncation_unsupported_spaces_and_invalid_second_sections() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.aco");
    let mut lib = ColorSets::default();
    lib.pins_mut().record(BLUE);
    let original = lib.clone();
    let v1 = words(&[1, 1, 0, 65535, 0, 0, 0]);
    let mut bad = vec![
        words(&[1, 1, 2, 0, 0, 0, 0]),
        words(&[2, 1, 0, 0, 0, 0, 0, 0, 2, 0xD800, 0]),
        words(&[2, 1, 0, 0, 0, 0, 0, 0, 1, 55]),
        words(&[2, 1, 0, 0, 0, 0, 0, 65535, 65535]),
        words(&[1, 65535]),
        words(&[3, 1, 0, 65535, 0, 0, 0]),
        [v1.clone(), words(&[2, 1, 0, 65534, 0, 0, 0, 0, 1, 0])].concat(),
        [v1.clone(), v1.clone()].concat(),
        [v1.clone(), vec![0]].concat(),
    ];
    bad.extend((0..v1.len()).map(|n| v1[..n].to_vec()));
    for bytes in bad {
        fs::write(&path, &bytes).unwrap();
        assert!(lib.import_palette(&path).is_err(), "{bytes:?}");
        assert!(lib == original);
    }
}

#[test]
fn aco_export_writes_matching_big_endian_sections_and_null_terminated_hex() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("news.aco");
    let mut lib = ColorSets::default();
    lib.pins_mut().record([255, 128, 1]);
    assert!(lib.export_palette(&path, Format::Gpl).is_err());
    lib.export_palette(&path, Format::Aco).unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        words(&[
            1, 1, 0, 65535, 0x8080, 257, 0, 2, 1, 0, 65535, 0x8080, 257, 0, 0,
            8, 35, 70, 70, 56, 48, 48, 49, 0
        ])
    );
    for i in 0..23 {
        lib.pins_mut().record([i, 255 - i, i * 10]);
    }
    lib.export_palette(&path, Format::Aco).unwrap();
    let mut copy = ColorSets::default();
    assert_eq!(copy.import_palette(&path).unwrap(), (24, 1));
    assert!(lib.pins() == copy.pins());
}

#[test]
fn aco_picker_switches_export_format_and_imports_without_changing_ink() {
    let (dir, mut app, ctx) = setup();
    let output = dir.path().join("colors.aco");
    app.tools.pinned_colors.pins_mut().record(RED);
    let original = app.brush.color;
    mock(&ctx, vec![Some(vec![output.clone()]), Some(vec![output.clone()])]);
    open_editor(&mut app, &ctx, Command::ColorSet);
    click_editor(&mut app, &ctx, Id::new("export_format"));
    editor_frame(&mut app, &ctx, vec![]);
    click_editor(&mut app, &ctx, Id::new(("format", "aco")));
    click_editor(&mut app, &ctx, Id::new(("set_action", "내보내기…")));
    assert!(output.exists());
    editor_frame(&mut app, &ctx, vec![]);
    click_editor(&mut app, &ctx, Id::new(("set_action", "가져오기…")));
    editor_frame(&mut app, &ctx, vec![]);
    assert_eq!(app.tools.pinned_colors.len(), 1);
    click_editor(&mut app, &ctx, Id::new(("action_button", "저장")));
    assert_eq!(calls(&ctx), [Kind::Save, Kind::File]);
    assert_eq!(app.tools.pinned_colors.name(), "colors");
    assert_eq!(app.tools.pinned_colors.pins().inks(), [RED]);
    assert_eq!(app.brush.color, original);
}
