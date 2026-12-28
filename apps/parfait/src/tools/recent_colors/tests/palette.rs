use super::super::exchange::Format;
use super::*;
use std::fs;

#[test]
fn act_pal_and_hex_round_trip_same_order_with_exact_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let mut original = ColorSets::default();
    for rgb in [BLUE, RED] {
        original.pins_mut().record(rgb);
    }
    for format in [Format::Act, Format::Hex, Format::Pal] {
        let stem = dir.path().join("견본");
        original.export_palette(&stem, format).unwrap();
        let path = stem.with_extension(format.extension());
        let data = fs::read(&path).unwrap();
        match format {
            Format::Act => {
                assert_eq!(data.len(), 772);
                assert_eq!(&data[..6], &[208, 50, 50, 36, 104, 220]);
                assert_eq!(&data[768..], &[0, 2, 255, 255]);
            }
            Format::Hex => assert_eq!(data, b"D03232\n2468DC\n"),
            Format::Pal => assert_eq!(
                data,
                b"JASC-PAL\r\n0100\r\n2\r\n208 50 50\r\n36 104 220\r\n"
            ),
            _ => unreachable!(),
        }
        let mut copy = ColorSets::default();
        assert_eq!(copy.import_palette(&path).unwrap(), (2, 1));
        assert!(copy.pins() == original.pins());
        assert!(original.export_palette(&stem, format).is_err());
        assert_eq!(fs::read(path).unwrap(), data);
    }
}

#[test]
fn act_count_and_alpha_index_are_checked_before_creating_any_sets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bright.ACT");
    let mut data = (0..=255u8).flat_map(|x| [x, 100, 150]).collect::<Vec<_>>();
    fs::write(&path, &data).unwrap();
    let mut lib = ColorSets::default();
    assert_eq!(lib.import_palette(&path).unwrap(), (256, 11));
    assert_eq!(lib.pins().inks()[0], [0, 100, 150]);
    lib.select(11);
    assert_eq!(lib.pins().inks().last(), Some(&[255, 100, 150]));
    data.extend([0, 2, 0, 0]);
    fs::write(&path, &data).unwrap();
    assert_eq!(lib.import_palette(&path).unwrap(), (2, 1));
    assert_eq!(lib.pins().inks(), [[0, 100, 150], [1, 100, 150]]);
    let old = lib.clone();
    for tail in [[0, 0, 0, 0], [1, 1, 255, 255], [0, 2, 0, 2]] {
        data[768..].copy_from_slice(&tail);
        fs::write(&path, &data).unwrap();
        assert!(lib.import_palette(&path).is_err());
        assert!(lib == old);
    }
    for len in [0, 256, 767, 769, 771] {
        fs::write(&path, &data[..len]).unwrap();
        assert!(lib.import_palette(&path).is_err());
        assert!(lib == old);
    }
}

#[test]
fn text_palettes_reject_bad_counts_non_rgb_rows_and_mislabeled_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut lib = ColorSets::default();
    let path = dir.path().join("snow.HEX");
    fs::write(&path, "\u{feff}#0080fF\n\n  000000 \n0080FF\n").unwrap();
    assert_eq!(lib.import_palette(&path).unwrap(), (3, 2));
    assert_eq!(lib.pins().inks(), [[0, 128, 255], [0, 0, 0]]);
    let old = lib.clone();
    for (ext, text) in [
        ("hex", ""),
        ("hex", "#ABC\n"),
        ("hex", "112233\n#ABCDEF50"),
        ("hex", "FFedq0"),
        ("hex", "FF0000 000000"),
        ("pal", "RIFF"),
        ("pal", "JASC-PAL\n0200\n1\n0 0 0"),
        ("pal", "JASC-PAL\n0100\n2\n1 2 3"),
        ("pal", "JASC-PAL\n0100\n1\n0 0 0\n0 0 0"),
        ("pal", "JASC-PAL\n0100\n1\n0 0 256"),
        ("pal", "JASC-PAL\n0100\n1\n1 2 3 4"),
        ("txt", "GIMP Palette\n1 2 3"),
    ] {
        let path = path.with_extension(ext);
        fs::write(&path, text).unwrap();
        assert!(lib.import_palette(&path).is_err(), "{text}");
        assert!(lib == old);
    }
}

#[test]
fn swatch_drop_preserves_pending_sets_retries_after_error_and_cancel_leaves_ink()
 {
    let (dir, mut app, ctx) = setup();
    let path = dir.path().join("Jade.hex");
    let bad = dir.path().join("bad.pal");
    let other = dir.path().join("Gold.pal");
    fs::write(&path, "#0080FF\nff8800").unwrap();
    fs::write(&bad, "RIFF").unwrap();
    fs::write(&other, "JASC-PAL\n0100\n1\n208 175 12\n").unwrap();
    let old = app.tools.pinned_colors.clone();
    let ink = app.brush.color;
    let art = app.documents.active_session.document.clone();
    app.preview_swatch_drop(&ctx, &path);
    for _ in 0..3 {
        editor_frame(&mut app, &ctx, vec![]);
    }
    assert!(app.settings.swatches.is_some());
    press(&mut app, &ctx, egui::Key::Escape);
    assert!(app.settings.swatches.is_none() && app.tools.pinned_colors == old);
    app.preview_swatch_drop(&ctx, &path);
    app.preview_swatch_drop(&ctx, &bad);
    app.preview_swatch_drop(&ctx, &other);
    for _ in 0..3 {
        editor_frame(&mut app, &ctx, vec![]);
    }
    assert!(app.tools.pinned_colors == old);
    click_editor(&mut app, &ctx, egui::Id::new(("action_button", "저장")));
    assert_eq!(app.tools.pinned_colors.len(), 3);
    assert_eq!(app.tools.pinned_colors.pins().inks(), [GOLD]);
    assert_eq!(app.brush.color, ink);
    assert_eq!(app.documents.active_session.document, art);
    drop(app);
    let mut reopened = Parfait::open_legacy(dir.path().into()).unwrap();
    reopened.tools.pinned_colors.select(1);
    assert_eq!(
        reopened.tools.pinned_colors.pins().inks(),
        [[0, 128, 255], [255, 136, 0]]
    );
}

#[test]
fn undo_only_last_file_after_bad_retry_restores_first_ink_and_pending_sets() {
    let (dir, mut app, ctx) = setup();
    let path = dir.path().join("Jade.hex");
    fs::write(&path, "0080FF").unwrap();
    app.preview_swatch_drop(&ctx, &path);
    fs::write(&path, "FFFF00\nFFFF00").unwrap();
    app.preview_swatch_drop(&ctx, &path);
    fs::write(&path, "broken").unwrap();
    app.preview_swatch_drop(&ctx, &path);
    for _ in 0..4 {
        editor_frame(&mut app, &ctx, vec![]);
    }
    let undo = egui::Id::new((
        "set_action",
        "마지막 색상표 가져오기 취소 · Undo import",
    ));
    click_editor(&mut app, &ctx, undo);
    click_editor(&mut app, &ctx, egui::Id::new(("action_button", "색상 사용")));
    assert_eq!(app.tools.pinned_colors.len(), 2);
    assert_eq!(app.tools.pinned_colors.pins().inks(), [[0, 128, 255]]);
    assert_eq!(app.brush.color, [0, 128, 255]);
}

#[test]
fn editing_imported_set_retires_undo_without_losing_changes() {
    let (dir, mut app, ctx) = setup();
    let path = dir.path().join("Jade.hex");
    fs::write(&path, "0080FF\nFF8800").unwrap();
    app.preview_swatch_drop(&ctx, &path);
    for _ in 0..4 {
        editor_frame(&mut app, &ctx, vec![]);
    }
    let undo = egui::Id::new((
        "set_action",
        "마지막 색상표 가져오기 취소 · Undo import",
    ));
    assert!(ctx.data(|d| d.get_temp::<(Rect, bool)>(undo)).is_some());
    click_editor(&mut app, &ctx, egui::Id::new(("pin_action", "견본 삭제")));
    ctx.data_mut(|d| d.remove::<(Rect, bool)>(undo));
    editor_frame(&mut app, &ctx, vec![]);
    assert!(ctx.data(|d| d.get_temp::<(Rect, bool)>(undo)).is_none());
    click_editor(&mut app, &ctx, egui::Id::new(("action_button", "저장")));
    assert_eq!(app.tools.pinned_colors.pins().inks(), [[255, 136, 0]]);
}
