use super::super::exchange::Format;
use super::*;
use crate::file_dialog::{
    Kind,
    tests::{calls, mock},
};
use egui::Id;
use std::fs;

#[test]
fn gpl_splits_full_and_repeated_colors_without_merging_or_reordering() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("original.gpl");
    let mut lib = ColorSets::default();
    lib.rename("Café").unwrap();
    lib.pins_mut().record(RED);
    let mut file = String::from(
        "\u{feff}GIMP Palette\r\nName: Cafe\u{301}\r\nColumns: 8\r\n# utf-8\r\n\r\n",
    );
    for i in 0..25 {
        file.push_str(&format!("{i:3}\t 14 243\t-sky 물빛 {i}\r\n"));
    }
    file.push_str("24 14 243 last\n255 255 0");
    fs::write(&path, &file).unwrap();
    assert_eq!(lib.import_palette(&path).unwrap(), (27, 3));
    assert_eq!(lib.index(), 1);
    assert_eq!(
        lib.labels().collect::<Vec<_>>(),
        [("Café", 1), ("Café 2", 24), ("Café 3", 1), ("Café 4", 2)]
    );
    assert!(lib.valid());
    let mut colors = vec![];
    for i in 1..lib.len() {
        lib.select(i);
        colors.extend_from_slice(lib.pins().inks());
        let out = dir.path().join(format!("{i}.GPL"));
        lib.export_palette(&out, Format::Gpl).unwrap();
        let mut other = ColorSets::default();
        other.import_palette(&out).unwrap();
        assert_eq!(other.name(), lib.name());
        assert_eq!(other.pins().inks(), lib.pins().inks());
    }
    assert_eq!(
        colors,
        (0..25)
            .map(|i| [i, 14, 243])
            .chain([[24, 14, 243], [255, 255, 0]])
            .collect::<Vec<_>>()
    );
    lib.select(0);
    assert_eq!(lib.pins().inks(), [RED]);
    assert_eq!(fs::read_to_string(&path).unwrap(), file);
}

#[test]
fn gpl_malformed_large_or_overflowing_input_leaves_library_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.gpl");
    let mut lib = ColorSets::default();
    lib.pins_mut().record(GOLD);
    for _ in 1..15 {
        lib.add(true);
    }
    let old = lib.clone();
    for body in [
        "",
        "Name: x\nColumns: 256\n1 2 3",
        "Name: a\tb\n0 0 0",
        "1 2 3\n4 5",
        "-1 2 3",
        "1 2 256",
        "0 0 0\n0 0 0",
        "Name: x\nSpace: CMYK\n0 0 0 50",
    ] {
        fs::write(&path, format!("GIMP Palette\n{body}")).unwrap();
        assert!(lib.import_palette(&path).is_err(), "{body:?}");
        assert!(old == lib);
    }
    for body in [b"GIMP Palette\n1 2 3 \xff".as_slice(), b"1 2 3"] {
        fs::write(&path, body).unwrap();
        assert!(lib.import_palette(&path).is_err());
        assert!(old == lib);
    }
    fs::write(
        &path,
        format!("GIMP Palette\n1 2 3 #{}", "a".repeat(128 * 1024)),
    )
    .unwrap();
    assert!(lib.import_palette(&path).is_err());
    assert!(lib.import_palette(dir.path()).is_err());
    assert!(old == lib);
    fs::write(&path, "GIMP Palette\n#old\n11 22 33").unwrap();
    lib.import_palette(&path).unwrap();
    assert_eq!(lib.name(), "file");
    assert_eq!(lib.pins().inks(), [[11, 22, 33]]);
    let full = lib.clone();
    assert!(lib.import_palette(&path).is_err());
    assert!(full == lib);
}

#[test]
fn gpl_export_does_not_overwrite_an_unselected_destination() {
    let dir = tempfile::tempdir().unwrap();
    let stem = dir.path().join("swatches");
    let path = stem.with_extension("gpl");
    let mut lib = ColorSets::default();
    assert!(lib.export_palette(&stem, Format::Gpl).is_err());
    assert!(!path.exists());
    lib.pins_mut().record(RED);
    lib.export_palette(&stem, Format::Gpl).unwrap();
    let bytes = fs::read_to_string(&path).unwrap();
    assert_eq!(
        bytes,
        "GIMP Palette\nName: 기본\nColumns: 0\n#\n208  50  50\t#D03232\n"
    );
    lib.pins_mut().record(BLUE);
    assert!(lib.export_palette(&stem, Format::Gpl).is_err());
    assert!(
        lib.export_palette(&stem.with_extension("parfait"), Format::Gpl)
            .is_err()
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    assert!(!stem.exists());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    lib.export_palette(&path, Format::Gpl).unwrap();
    let mut imported = ColorSets::default();
    imported.import_palette(&path).unwrap();
    assert_eq!(imported.pins().inks(), [BLUE, RED]);
}

#[test]
fn gpl_dialog_import_is_a_draft_export_is_explicit_and_cancel_preserves_art() {
    let (dir, mut app, ctx) = setup();
    let doc = app.documents.active_session.document.clone();
    let state = app.documents.active_session.history.state_id();
    app.tools.pinned_colors.pins_mut().record(GOLD);
    app.tools.recent_colors.record(BLUE);
    app.brush.color = GOLD;
    app.tools.primary = GOLD;
    let original = app.tools.pinned_colors.clone();
    let input = dir.path().join("sky.gpl");
    let output = dir.path().join("new.gpl");
    fs::write(
        &input,
        "GIMP Palette\nName: 노을\nColumns: 3\n208 50 50\n36 104 220",
    )
    .unwrap();
    let pick = Some(vec![input.clone()]);
    mock(
        &ctx,
        vec![None, pick.clone(), None, Some(vec![output.clone()]), pick],
    );
    let click = |app: &mut Parfait, label: &str| {
        click_editor(app, &ctx, Id::new(("set_action", label)));
        editor_frame(app, &ctx, vec![]);
    };
    open_editor(&mut app, &ctx, Command::ColorSet);
    click(&mut app, "가져오기…");
    click(&mut app, "가져오기…");
    click(&mut app, "내보내기…");
    assert!(!output.exists());
    click(&mut app, "내보내기…");
    assert!(app.tools.pinned_colors == original);
    let mut copy = ColorSets::default();
    copy.import_palette(&output).unwrap();
    assert_eq!(copy.name(), "노을");
    assert_eq!(copy.pins().inks(), [RED, BLUE]);
    press(&mut app, &ctx, egui::Key::Escape);
    assert!(!app.dialog_open());
    assert!(app.tools.pinned_colors == original);
    assert!(output.exists());
    open_editor(&mut app, &ctx, Command::ColorHistory);
    click(&mut app, "가져오기…");
    click_editor(&mut app, &ctx, Id::new(("action_button", "저장")));
    assert_eq!(
        calls(&ctx),
        [Kind::File, Kind::File, Kind::Save, Kind::Save, Kind::File]
    );
    assert_eq!(app.tools.pinned_colors.name(), "노을");
    assert_eq!(app.tools.pinned_colors.len(), 2);
    assert_eq!(app.tools.pinned_colors.pins().inks(), [RED, BLUE]);
    assert_eq!(app.tools.recent_colors.inks(), [BLUE]);
    assert_eq!(app.brush.color, GOLD);
    assert_eq!(app.documents.active_session.document, doc);
    assert_eq!(app.documents.active_session.history.state_id(), state);
    drop(app);
    let app = Parfait::open_legacy(dir.path().into()).unwrap();
    assert_eq!(app.tools.pinned_colors.pins().inks(), [RED, BLUE]);
}
