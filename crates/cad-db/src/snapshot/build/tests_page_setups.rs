//! The named page-setup library header block (`document.json` →
//! `variables.page_setups`): round trip, opt-in default and strict decoding.
//!
//! Split into its own `#[path]` module so `snapshot/build.rs` stays inside the
//! code-size gate; the fixture is local because these contracts are about the
//! header codec, not the wider table fixture.

use super::*;
use crate::tables::{PlotMargins, PlotPaperUnits, PlotRotation, PlotType};
use cad_domain::DatabaseId;
use serde_json::Value;

/// One A3 landscape setup with margins and a `1:2` scale.
fn a3_setup() -> crate::NamedPageSetup {
    crate::NamedPageSetup {
        name: "Plot A3".into(),
        paper_size_name: "ISO A3 (420.00 x 297.00 MM)".into(),
        paper_width: 420.0,
        paper_height: 297.0,
        margins: PlotMargins {
            left: 5.0,
            bottom: 5.0,
            right: 5.0,
            top: 5.0,
        },
        rotation: PlotRotation::Degrees90,
        scale_numerator: 1.0,
        scale_denominator: 2.0,
        plot_type: PlotType::Extents,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: Some("DWG To PDF.pc3".into()),
        plot_style_sheet: Some("monochrome.ctb".into()),
    }
}

/// One A4 setup that differs from the documented defaults only by its name.
fn plain_setup() -> crate::NamedPageSetup {
    crate::NamedPageSetup {
        name: "Plain".into(),
        paper_size_name: "ISO A4 (210.00 x 297.00 MM)".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
    }
}

fn fixture_with_page_setups() -> (DrawingDatabase, crate::DocumentPageSetups) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(11));
    let block = crate::DocumentPageSetups::new(vec![a3_setup(), plain_setup()]).unwrap();
    b.set_page_setups(block.clone()).unwrap();
    (b.finish().unwrap(), block)
}

fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(7),
    )
    .expect("snapshot")
}

#[test]
fn named_page_setups_round_trip_through_the_header_block() {
    let (db, block) = fixture_with_page_setups();
    let snapshot = snapshot_of(&db);
    let rows = snapshot.header.variables["page_setups"]
        .as_array()
        .expect("page_setups block written");
    assert_eq!(rows.len(), 2);

    // The full row carries every non-default field.
    assert_eq!(rows[0]["name"], Value::from("Plot A3"));
    assert_eq!(rows[0]["paper"], Value::from("ISO A3 (420.00 x 297.00 MM)"));
    assert_eq!(rows[0]["width"], Value::from(420.0));
    assert_eq!(rows[0]["height"], Value::from(297.0));
    assert_eq!(rows[0]["rotation"], Value::from(90));
    assert_eq!(rows[0]["scale"], serde_json::json!([1.0, 2.0]));
    assert_eq!(rows[0]["plot_type"], Value::from("extents"));
    assert_eq!(rows[0]["margins"]["left"], Value::from(5.0));
    assert_eq!(rows[0]["device_name"], Value::from("DWG To PDF.pc3"));
    assert_eq!(rows[0]["plot_style_sheet"], Value::from("monochrome.ctb"));

    // A row that chose nothing beyond the name omits every optional key, so the
    // block stays compact and an old archive is never rewritten for defaults.
    assert_eq!(rows[1]["name"], Value::from("Plain"));
    for absent in [
        "margins",
        "scale",
        "plot_type",
        "paper_units",
        "device_name",
        "plot_style_sheet",
    ] {
        assert!(
            rows[1].get(absent).is_none(),
            "`Plain` writes no {absent}: {}",
            rows[1]
        );
    }

    // The hydrated database carries the block back verbatim.
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert_eq!(loaded.page_setups(), &block);
    assert_eq!(loaded.page_setups().len(), 2);
    assert_eq!(
        loaded
            .page_setups()
            .resolve("plot a3")
            .map(|row| row.name.as_str()),
        Some("Plot A3"),
        "resolution is exact first, then a unique case-insensitive match"
    );
}

#[test]
fn a_document_without_page_setups_writes_no_block_and_decodes_empty() {
    let first = DrawingDatabaseBuilder::new(DatabaseId(11))
        .finish()
        .expect("database");
    let snapshot = snapshot_of(&first);
    assert!(
        !snapshot
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("page_setups"),
        "an empty library writes no page_setups block"
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert!(loaded.page_setups().is_empty());
    assert!(loaded.page_setups().is_default());
    assert_eq!(
        serde_json::to_string(&snapshot.header.variables).expect("variables"),
        serde_json::to_string(
            &snapshot_of(
                &DrawingDatabaseBuilder::new(DatabaseId(11))
                    .finish()
                    .expect("database"),
            )
            .header
            .variables,
        )
        .expect("variables"),
        "two saves of the same default document write the same header bytes"
    );
}

#[test]
fn page_setups_decode_strictly() {
    let (db, _) = fixture_with_page_setups();
    let snapshot = snapshot_of(&db);

    // An unknown key inside a row is refused, naming the key.
    let mut unknown = snapshot.clone();
    unknown.header.variables["page_setups"][0]["future_field"] = Value::from(1);
    let error = DrawingDatabase::from_snapshot(&unknown).expect_err("unknown key");
    assert!(error.detail.contains("future_field"), "{}", error.detail);

    // A duplicate name (case-insensitively) is refused.
    let mut duplicate = snapshot.clone();
    let mut second = duplicate.header.variables["page_setups"][0].clone();
    second["name"] = Value::from("plot a3");
    duplicate.header.variables["page_setups"]
        .as_array_mut()
        .expect("array")
        .push(second);
    let error = DrawingDatabase::from_snapshot(&duplicate).expect_err("duplicate name");
    assert!(error.detail.contains("name_duplicate"), "{}", error.detail);

    // An empty name is refused rather than dropped.
    let mut empty = snapshot.clone();
    empty.header.variables["page_setups"][0]["name"] = Value::from("   ");
    let error = DrawingDatabase::from_snapshot(&empty).expect_err("empty name");
    assert!(error.detail.contains("name_empty"), "{}", error.detail);

    // A non-positive dimension is refused.
    let mut zero_width = snapshot.clone();
    zero_width.header.variables["page_setups"][0]["width"] = Value::from(0.0);
    let error = DrawingDatabase::from_snapshot(&zero_width).expect_err("zero width");
    assert!(error.detail.contains("pagesetup.width"), "{}", error.detail);

    // A non-positive scale component is refused.
    let mut zero_scale = snapshot.clone();
    zero_scale.header.variables["page_setups"][0]["scale"] = serde_json::json!([1.0, 0.0]);
    let error = DrawingDatabase::from_snapshot(&zero_scale).expect_err("zero scale");
    assert!(
        error.detail.contains("pagesetup.scale_den"),
        "{}",
        error.detail
    );

    // A rotation outside the four quarter turns is refused.
    let mut rotation = snapshot.clone();
    rotation.header.variables["page_setups"][0]["rotation"] = Value::from(45);
    let error = DrawingDatabase::from_snapshot(&rotation).expect_err("rotation");
    assert!(error.detail.contains("quarter turns"), "{}", error.detail);

    // An unknown plot-area token is refused by name.
    let mut plot_type = snapshot.clone();
    plot_type.header.variables["page_setups"][0]["plot_type"] = Value::from("everything");
    let error = DrawingDatabase::from_snapshot(&plot_type).expect_err("plot type");
    assert!(
        error.detail.contains("not a plot-area token"),
        "{}",
        error.detail
    );

    // An unknown paper-unit token is refused by name.
    let mut units = snapshot.clone();
    units.header.variables["page_setups"][0]["paper_units"] = Value::from("furlongs");
    let error = DrawingDatabase::from_snapshot(&units).expect_err("paper units");
    assert!(
        error.detail.contains("not a paper-unit token"),
        "{}",
        error.detail
    );

    // A block that is not an array is refused, never coerced to empty.
    let mut shape = snapshot.clone();
    shape.header.variables["page_setups"] = Value::from("Plot A3");
    let error = DrawingDatabase::from_snapshot(&shape).expect_err("shape");
    assert!(error.detail.contains("page-setup rows"), "{}", error.detail);

    // An empty or untrimmed stored plot name is refused, never dropped.
    for (key, value, needle) in [
        ("device_name", Value::from("  "), "pagesetup.device_name"),
        (
            "plot_style_sheet",
            Value::from(" acad.ctb"),
            "pagesetup.plot_style_sheet",
        ),
        (
            "device_name",
            Value::from(7),
            "device_name: expected a string",
        ),
    ] {
        let mut bad = snapshot.clone();
        bad.header.variables["page_setups"][0][key] = value;
        let error = DrawingDatabase::from_snapshot(&bad)
            .expect_err("an invalid stored plot name is refused");
        assert!(error.detail.contains(needle), "{}", error.detail);
    }
}

#[test]
fn page_setups_refuse_an_over_cap_block_and_a_missing_paper_name() {
    let at_cap: Vec<crate::NamedPageSetup> = (0..=crate::PAGE_SETUP_CAP)
        .map(|index| crate::NamedPageSetup {
            name: format!("Setup {index}"),
            ..plain_setup()
        })
        .collect();
    let error = crate::DocumentPageSetups::new(at_cap).expect_err("over cap");
    assert!(error.to_string().contains("pagesetup.capacity"), "{error}");

    let mut unnamed = plain_setup();
    unnamed.paper_size_name = "  ".into();
    let error = crate::DocumentPageSetups::new(vec![unnamed]).expect_err("paper name");
    assert!(
        error.to_string().contains("pagesetup.paper_name"),
        "{error}"
    );

    // The library bound is the session store's own documented cap.
    assert_eq!(crate::PAGE_SETUP_CAP, 32);
}
