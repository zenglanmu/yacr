//! Read-only CTB/STB inspection over acadrust's real `plot_style` codec.
//!
//! Fixtures are built with acadrust's own `PlotStyleTable::to_bytes`, so the
//! bytes are real CTB/STB files (60-byte header + zlib-compressed text body).

use super::*;
use crate::plot_style::{
    inspect_plot_style_table, PLOT_STYLE_FORMAT_MISMATCH, PLOT_STYLE_INVALID_FORMAT,
    PLOT_STYLE_UNSUPPORTED_FORMAT,
};
use acadrust::plot_style::{PlotStyleEntry, PlotStyleTable};

fn ctb_bytes() -> Vec<u8> {
    let mut table = PlotStyleTable::identity("fixture.ctb");
    table.description = "Colour fixture".into();
    table.scale_factor = 0.5;
    table.apply_factor = true;
    table.lineweights[1] = 0.035;
    let red = &mut table.aci_entries[1];
    red.name = "Color_1".into();
    red.localized_name = "Color_1".into();
    red.description = "Red pen".into();
    red.color = Some([255, 0, 0]);
    red.lineweight = 2;
    red.screening = 50;
    red.physical_pen_number = 1;
    red.virtual_pen_number = 2;
    let gray = &mut table.aci_entries[2];
    gray.name = "Color_2".into();
    gray.color = Some([200, 100, 50]);
    gray.color_policy = 3; // bit 2 = print greyscale
    gray.screening = 25;
    gray.lineweight = 0;
    table.to_bytes().expect("real CTB bytes")
}

fn stb_bytes() -> Vec<u8> {
    let mut table = PlotStyleTable::identity("fixture.stb");
    table.is_stb = true;
    table.description = "Named fixture".into();
    table
        .named_entries
        .insert("Normal".into(), PlotStyleEntry::default());
    let mut black = PlotStyleEntry::default();
    black.name = "Black".into();
    black.localized_name = "Black".into();
    black.description = "Black pen".into();
    black.color = Some([0, 0, 0]);
    black.color_policy = 5;
    black.lineweight = 8;
    table.named_entries.insert("Black".into(), black);
    table.to_bytes().expect("real STB bytes")
}

#[test]
fn a_real_ctb_reports_its_description_entries_and_resolved_values() {
    let bytes = ctb_bytes();
    let inspected = inspect_plot_style_table("/tmp/plot/fixture.ctb", &bytes).expect("inspect");
    assert_eq!(inspected.name, "fixture.ctb");
    assert!(!inspected.is_stb);
    assert_eq!(inspected.description, "Colour fixture");
    assert!((inspected.scale_factor - 0.5).abs() < 1e-6);
    assert!(inspected.apply_factor);
    assert_eq!(inspected.entries.len(), 255);
    assert!(inspected.load_warnings.is_empty());

    let red = &inspected.entries[0];
    assert_eq!(red.aci, Some(1));
    assert_eq!(red.name, "Color_1");
    assert_eq!(red.description, "Red pen");
    assert_eq!(red.color, Some([255, 0, 0]));
    assert_eq!(red.resolved_color, Some([255, 0, 0]));
    assert_eq!(red.lineweight, 2);
    // lineweight code 2 -> lineweights[1] = 0.035 mm, scaled by 0.5.
    let mm = red.lineweight_mm.expect("a resolved lineweight");
    assert!((mm - 0.0175).abs() < 1e-5, "{mm}");
    assert_eq!(red.screening, 50);
    assert!((red.screening_factor - 0.5).abs() < 1e-6);
    assert!(!red.grayscale);
    assert_eq!(red.physical_pen_number, 1);
    assert_eq!(red.virtual_pen_number, 2);

    let gray = &inspected.entries[1];
    assert_eq!(gray.aci, Some(2));
    assert!(gray.grayscale, "color_policy bit 2 is the greyscale policy");
    assert_eq!(
        gray.lineweight_mm, None,
        "code 0 uses the object lineweight"
    );
    let resolved = gray.resolved_color.expect("greyscale resolution");
    assert_eq!(resolved[0], resolved[1]);
    assert_eq!(resolved[0], resolved[2]);
    assert_eq!(resolved[0], 124, "0.299*200 + 0.587*100 + 0.114*50 rounded");

    // Unnamed/default rows keep the model's own `Color_<aci>` fallback.
    let untouched = &inspected.entries[254];
    assert_eq!(untouched.aci, Some(255));
    assert_eq!(untouched.name, "Color_255");
}

#[test]
fn a_real_stb_reports_named_entries_with_normal_first() {
    let bytes = stb_bytes();
    let inspected = inspect_plot_style_table("fixture.stb", &bytes).expect("inspect");
    assert_eq!(inspected.name, "fixture.stb");
    assert!(inspected.is_stb);
    assert_eq!(inspected.description, "Named fixture");
    let names: Vec<&str> = inspected
        .entries
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, ["Normal", "Black"]);

    let normal = &inspected.entries[0];
    assert_eq!(normal.aci, None);
    assert_eq!(normal.lineweight, 0);
    assert_eq!(normal.lineweight_mm, None);
    assert_eq!(normal.color, None);

    let black = &inspected.entries[1];
    assert_eq!(black.aci, None);
    assert_eq!(black.description, "Black pen");
    assert_eq!(black.color, Some([0, 0, 0]));
    assert_eq!(black.resolved_color, Some([0, 0, 0]));
    assert!(!black.grayscale);
    // lineweight code 8 -> lineweights[7] (0.20 mm in the standard table).
    assert_eq!(black.lineweight_mm, Some(0.20));
}

#[test]
fn a_path_that_is_not_a_ctb_or_stb_is_refused_by_name() {
    let bytes = ctb_bytes();
    let error = inspect_plot_style_table("/tmp/notes.txt", &bytes).expect_err("wrong extension");
    assert!(error.starts_with(PLOT_STYLE_UNSUPPORTED_FORMAT), "{error}");
    let error = inspect_plot_style_table("   ", &bytes).expect_err("empty path");
    assert!(error.starts_with(PLOT_STYLE_UNSUPPORTED_FORMAT), "{error}");
}

#[test]
fn a_header_that_names_the_other_table_type_is_refused() {
    let ctb = ctb_bytes();
    let error = inspect_plot_style_table("wrong.stb", &ctb).expect_err("CTB bytes named STB");
    assert!(error.starts_with(PLOT_STYLE_FORMAT_MISMATCH), "{error}");
    assert!(error.contains("CTBVER1"), "{error}");

    let stb = stb_bytes();
    let error = inspect_plot_style_table("wrong.ctb", &stb).expect_err("STB bytes named CTB");
    assert!(error.starts_with(PLOT_STYLE_FORMAT_MISMATCH), "{error}");
    assert!(error.contains("STBVER1"), "{error}");
}

#[test]
fn corrupt_and_truncated_files_are_refused_as_invalid_format() {
    let error = inspect_plot_style_table("broken.ctb", b"this is not a plot style table")
        .expect_err("plain text is not a CTB");
    assert!(error.starts_with(PLOT_STYLE_INVALID_FORMAT), "{error}");

    let mut ctb = ctb_bytes();
    ctb.truncate(70);
    let error = inspect_plot_style_table("cut.ctb", &ctb).expect_err("truncated CTB");
    assert!(error.starts_with(PLOT_STYLE_INVALID_FORMAT), "{error}");

    let error = inspect_plot_style_table("empty.stb", b"").expect_err("empty file");
    assert!(error.starts_with(PLOT_STYLE_INVALID_FORMAT), "{error}");
}

#[test]
fn tolerated_defects_load_with_the_librarys_own_warnings() {
    let mut bytes = ctb_bytes();
    bytes[48] ^= 0xFF; // corrupt the stored checksum byte
    let inspected = inspect_plot_style_table("damaged.ctb", &bytes).expect("still loads");
    assert!(
        inspected
            .load_warnings
            .iter()
            .any(|note| note.contains("checksum")),
        "{:?}",
        inspected.load_warnings
    );
    assert_eq!(inspected.entries[0].name, "Color_1");
}
