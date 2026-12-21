//! DesignCenter content index over the temporary DXF/DWG import.
//!
//! Fixtures are synthetic documents written by acadrust's own DXF/DWG writers,
//! so the bytes are real drawings rather than plaintext approximations. They pin
//! the projected definitions (blocks, layers, linetypes, text styles, dimension
//! styles), the honest `null` for absent style attributes, the row cap and the
//! stable refusals.

use super::*;
use crate::design_center::{
    inspect_design_center_content, DESIGN_CENTER_INVALID_DRAWING, DESIGN_CENTER_UNSUPPORTED_FORMAT,
};

/// A synthetic drawing carrying every definition category the index projects:
///
/// * user block `TITLE` with two member lines;
/// * linetype `DASHED` (0.5 dash, 0.75 cycle);
/// * layer `WALLS` (off, ACI 1 red, `DASHED`);
/// * text style `NOTES` (`txt.shx`) and `BOLD` (true-type `arial.ttf`);
/// * dimension style `Arch` (text height 4, arrow 3, scale 2, text style `NOTES`).
fn content_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();

    // A dash + gap pair: the projected cycle is the sum of |element| lengths
    // (0.5 + 0.25 = 0.75), matching the source pattern length.
    let mut dashed = acadrust::tables::LineType::new("DASHED");
    dashed.add_element(acadrust::tables::LineTypeElement::dash(0.5));
    dashed.add_element(acadrust::tables::LineTypeElement::space(0.25));
    dashed.pattern_length = 0.75;
    doc.line_types.add_or_replace(dashed);

    let mut walls = acadrust::tables::Layer::new("WALLS");
    walls.flags.off = true;
    walls.color = acadrust::Color::Index(1);
    walls.line_type = "DASHED".to_string();
    doc.layers.add_or_replace(walls);

    let mut notes = acadrust::tables::TextStyle::new("NOTES");
    notes.handle = doc.allocate_handle();
    let notes_handle = notes.handle;
    notes.font_file = "txt.shx".to_string();
    doc.text_styles.add_or_replace(notes);

    let mut bold = acadrust::tables::TextStyle::new("BOLD");
    bold.handle = doc.allocate_handle();
    bold.font_file = String::new();
    bold.true_type_font = "arial.ttf".to_string();
    doc.text_styles.add_or_replace(bold);

    let mut dim = acadrust::tables::DimStyle::standard();
    dim.name = "Arch".to_string();
    dim.dimtxt = 4.0;
    dim.dimasz = 3.0;
    dim.dimscale = 2.0;
    dim.dimtxsty = "NOTES".to_string();
    // DXF names the dimension text style by handle (group 340), so the fixture
    // keeps the handle in sync with the NOTES style it references.
    dim.dimtxsty_handle = notes_handle;
    doc.dim_styles.add_or_replace(dim);

    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TITLE");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    for index in 0..2 {
        let mut line = acadrust::entities::Line::new();
        line.start = acadrust::types::Vector3::new(index as f64, 0.0, 0.0);
        line.end = acadrust::types::Vector3::new(index as f64, 1.0, 0.0);
        line.common.owner_handle = block_handle;
        doc.add_entity(EntityType::Line(line))
            .expect("add block member");
    }
    doc
}

fn dxf_bytes() -> Vec<u8> {
    acadrust::DxfWriter::new(&content_document())
        .write_to_vec()
        .expect("write synthetic DXF")
}

fn dwg_bytes() -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(&content_document()).expect("write synthetic DWG")
}

#[test]
fn a_real_dxf_projects_its_blocks_layers_linetypes_and_styles_read_only() {
    let inspected = inspect_design_center_content("plan.dxf", &dxf_bytes(), 200).expect("inspect");
    assert_eq!(inspected.format, "dxf");
    assert!(!inspected.truncated);

    let block = inspected
        .blocks
        .iter()
        .find(|row| row.name == "TITLE")
        .expect("the TITLE block is projected");
    assert_eq!(block.member_count, 2);

    let walls = inspected
        .layers
        .iter()
        .find(|row| row.name == "WALLS")
        .expect("the WALLS layer is projected");
    assert!(!walls.visible, "off + not frozen is invisible");
    assert!(walls.off);
    assert!(!walls.frozen);
    assert_eq!(walls.color_aci, Some(1));
    assert_eq!(
        walls.color_rgb,
        {
            let (r, g, b) = acadrust::Color::Index(1).rgb().expect("ACI 1 resolves");
            [r, g, b]
        },
        "the resolved colour comes from the source, not a guessed constant"
    );
    assert_eq!(walls.linetype, "DASHED");

    let dashed = inspected
        .linetypes
        .iter()
        .find(|row| row.name == "DASHED")
        .expect("the DASHED linetype is projected");
    assert_eq!(dashed.pattern, vec![0.5, -0.25]);
    assert!((dashed.cycle - 0.75).abs() < 1e-9);
    assert!(!dashed.complex);

    let notes = inspected
        .text_styles
        .iter()
        .find(|row| row.name == "NOTES")
        .expect("the NOTES text style is projected");
    assert_eq!(notes.fonts, vec!["txt.shx".to_string()]);
    // The importer stores no text-style attribute row, so the attribute fields
    // are honestly `null` instead of fabricated defaults.
    assert_eq!(notes.height, None);
    assert_eq!(notes.width_factor, None);
    assert_eq!(notes.annotative, None);
    let bold = inspected
        .text_styles
        .iter()
        .find(|row| row.name == "BOLD")
        .expect("the BOLD text style is projected");
    assert_eq!(bold.fonts, vec!["arial.ttf".to_string()]);

    let arch = inspected
        .dim_styles
        .iter()
        .find(|row| row.name == "Arch")
        .expect("the Arch dim style is projected");
    assert!((arch.text_height - 4.0).abs() < 1e-9);
    assert!((arch.arrow_size - 3.0).abs() < 1e-9);
    assert!((arch.scale - 2.0).abs() < 1e-9);
    assert_eq!(arch.text_style, "NOTES");

    assert_eq!(inspected.counts.blocks, inspected.blocks.len());
    assert_eq!(inspected.counts.layers, inspected.layers.len());
    assert_eq!(inspected.counts.linetypes, inspected.linetypes.len());
    assert_eq!(inspected.counts.text_styles, inspected.text_styles.len());
    assert_eq!(inspected.counts.dim_styles, inspected.dim_styles.len());
}

#[test]
fn a_real_dwg_projects_the_same_kind_of_index() {
    let inspected = inspect_design_center_content("plan.dwg", &dwg_bytes(), 200).expect("inspect");
    assert_eq!(inspected.format, "dwg");
    assert!(inspected
        .blocks
        .iter()
        .any(|row| row.name == "TITLE" && row.member_count == 2));
    assert!(inspected.layers.iter().any(|row| row.name == "WALLS"));
    assert!(inspected.dim_styles.iter().any(|row| row.name == "Arch"));
}

#[test]
fn the_row_cap_cuts_each_list_but_keeps_the_real_totals_and_truncation_flag() {
    let full = inspect_design_center_content("plan.dxf", &dxf_bytes(), 200).expect("inspect");
    assert!(full.layers.len() >= 2, "the fixture carries several layers");
    let capped = inspect_design_center_content("plan.dxf", &dxf_bytes(), 1).expect("inspect");
    assert!(capped.truncated);
    assert_eq!(capped.layers.len(), 1);
    assert_eq!(capped.layers[0].name, "0", "rows stay sorted by name");
    assert_eq!(capped.counts.layers, full.layers.len());
    assert_eq!(capped.counts.text_styles, full.text_styles.len());
    assert_eq!(capped.counts.blocks, full.blocks.len());
    // A cap wider than every list does not report truncation.
    let open = inspect_design_center_content("plan.dxf", &dxf_bytes(), 1_000).expect("inspect");
    assert!(!open.truncated);
}

#[test]
fn wrong_names_and_non_drawing_bytes_refuse_with_stable_codes() {
    let error = inspect_design_center_content("notes.txt", b"0\nSECTION\n", 200)
        .expect_err("not a drawing name");
    assert!(
        error.starts_with(DESIGN_CENTER_UNSUPPORTED_FORMAT),
        "{error}"
    );
    assert!(error.contains("notes.txt"), "{error}");

    let error = inspect_design_center_content("empty.dxf", &[], 200).expect_err("empty");
    assert!(error.starts_with(DESIGN_CENTER_INVALID_DRAWING), "{error}");

    let error = inspect_design_center_content("junk.dwg", b"not a drawing at all", 200)
        .expect_err("junk bytes");
    assert!(
        error.starts_with(DESIGN_CENTER_UNSUPPORTED_FORMAT),
        "{error}"
    );

    // A valid stream that is truncated/corrupt is an invalid drawing, never an
    // empty successful index.
    let mut cut = dxf_bytes();
    cut.truncate(cut.len() / 2);
    let error = inspect_design_center_content("cut.dxf", &cut, 200).expect_err("truncated DXF");
    assert!(error.starts_with(DESIGN_CENTER_INVALID_DRAWING), "{error}");
}
