//! DXF round-trip of a dimension's resolved text-format snapshot (`.ymodel`
//! minor 123): tolerance/limit, alternate-unit and angular values are
//! display-driving, so the exported `DIMSTYLE` record carries the entity's
//! baked snapshot and a re-import reproduces the same measurement text.

use super::*;
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};
use cad_db::{DimStyle as DbDimStyle, DrawingDatabase, DrawingDatabaseBuilder};
use cad_domain::{
    DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, DimensionStyleValues,
    DimensionTextFormat, Point3,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

/// A single 10-unit aligned dimension under the named style snapshot.
fn dimension_entity(style_name: &str, values: DimensionStyleValues) -> DbEntity {
    let definition = DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: p(0.0, 0.0, 0.0),
            second: p(10.0, 0.0, 0.0),
            dimension_line: p(5.0, -5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, style_name.to_string(), values, None)
            .expect("synthesized dimension");
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbDimension".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Dimension(Box::new(dimension)),
        draw_order: 0,
    }
}

fn db_with_dimension(style: DbDimStyle, dimension: DbEntity) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder.insert_dim_style(style).unwrap();
    builder.insert_entity(dimension).unwrap();
    builder.finish().unwrap()
}

fn dimension_text(db: &DrawingDatabase) -> String {
    db.entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Dimension(dimension) => {
                dimension
                    .display()
                    .iter()
                    .rev()
                    .find_map(|child| match child {
                        SemanticGeometry::Text { text, .. } => Some(text.clone()),
                        _ => None,
                    })
            }
            _ => None,
        })
        .expect("the imported dimension's measurement text")
}

fn dimension_text_format(db: &DrawingDatabase) -> DimensionTextFormat {
    db.entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Dimension(dimension) => Some(dimension.style().text_format.clone()),
            _ => None,
        })
        .expect("the imported dimension's style snapshot")
}

#[test]
fn a_single_line_tolerance_height_scope_round_trips_through_dxf() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "TolHeight".into();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.tolerance_generate = true;
    style.tolerance_upper = 0.05;
    style.tolerance_lower = 0.05;
    style.tolerance_decimals = 4;
    style.tolerance_zero_suppression = 0;
    style.text_fraction_scale = 0.5;
    let values = style.resolved("Standard".into(), StyleId(0), None);
    let entity = dimension_entity("TolHeight", values.clone());
    let expected = "10.0000 {\\H0.5x;±0.0500}";
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => {
            let drawn = dimension
                .display()
                .iter()
                .rev()
                .find_map(|child| match child {
                    SemanticGeometry::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .expect("measurement text");
            assert_eq!(
                drawn, expected,
                "the synthesized text carries the height scope"
            );
        }
        other => panic!("expected a dimension, got {other:?}"),
    }

    let database = db_with_dimension(style, entity);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("TolHeight")
        .expect("the referenced style record is written from the snapshot");
    assert!(record.dimtol);
    assert!(approx(record.dimtp, 0.05));
    assert!(approx(record.dimtm, 0.05));
    assert_eq!(record.dimtdec, 4);
    assert_eq!(record.dimtzin, 0);
    assert!(approx(record.dimtfac, 0.5));

    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), expected);
    let text_format = dimension_text_format(&reimported);
    assert!(text_format.tolerance_generate);
    assert!(!text_format.tolerance_limits);
    assert!(approx(text_format.tolerance_upper, 0.05));
    assert!(approx(text_format.tolerance_lower, 0.05));
    assert_eq!(text_format.tolerance_decimals, 4);
    assert!(approx(text_format.text_fraction_scale, 0.5));
}

#[test]
fn a_tolerance_and_alternate_snapshot_round_trips_through_dxf() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "TolAlt".into();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.text_fraction_scale = 0.5;
    style.tolerance_generate = true;
    style.tolerance_upper = 0.05;
    style.tolerance_lower = 0.02;
    style.tolerance_decimals = 4;
    style.tolerance_zero_suppression = 0;
    style.display_alternate_units = true;
    style.alt_unit_format = 2;
    style.alt_multiplier = 25.4;
    style.alt_decimals = 4;
    style.alt_zero_suppression = 0;
    style.alt_round = 0.0;
    style.alt_post = " mm".into();
    style.alt_tolerance_decimals = 4;
    style.alt_tolerance_zero_suppression = 0;
    let values = style.resolved("Standard".into(), StyleId(0), None);
    let expected = "10.0000 {\\H0.5x;+0.0500}\n{\\H0.5x;-0.0200}\n\
                    [254.0000 mm {\\H0.5x;+1.2700 mm}]\n[{\\H0.5x;-0.5080 mm}]";
    let entity = dimension_entity("TolAlt", values.clone());
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => {
            let drawn = dimension
                .display()
                .iter()
                .rev()
                .find_map(|child| match child {
                    SemanticGeometry::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .expect("measurement text");
            assert_eq!(drawn, expected);
        }
        other => panic!("expected a dimension, got {other:?}"),
    }

    let database = db_with_dimension(style, entity);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("TolAlt")
        .expect("the referenced style record is written from the snapshot");
    assert!(record.dimtol);
    assert!(!record.dimlim);
    assert!(approx(record.dimtp, 0.05));
    assert!(approx(record.dimtm, 0.02));
    assert_eq!(record.dimtdec, 4);
    assert_eq!(record.dimtzin, 0);
    assert!(approx(record.dimtfac, 0.5));
    assert!(record.dimalt);
    assert_eq!(record.dimaltu, 2);
    assert_eq!(record.dimaltd, 4);
    assert!(approx(record.dimaltf, 25.4));
    assert_eq!(record.dimapost, " mm");
    assert_eq!(record.dimaltz, 0);
    assert_eq!(record.dimalttd, 4);
    assert_eq!(record.dimalttz, 0);

    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), expected);
    let text_format = dimension_text_format(&reimported);
    assert!(text_format.tolerance_generate);
    assert!(!text_format.tolerance_limits);
    assert!(approx(text_format.tolerance_upper, 0.05));
    assert!(approx(text_format.tolerance_lower, 0.02));
    assert_eq!(text_format.tolerance_decimals, 4);
    assert_eq!(text_format.tolerance_zero_suppression, 0);
    assert!(text_format.display_alternate_units);
    assert_eq!(text_format.alt_unit_format, 2);
    assert_eq!(text_format.alt_decimals, 4);
    assert!(approx(text_format.alt_multiplier, 25.4));
    assert_eq!(text_format.alt_post, " mm");
    assert_eq!(text_format.alt_zero_suppression, 0);
    assert_eq!(text_format.alt_tolerance_decimals, 4);
    assert_eq!(text_format.alt_tolerance_zero_suppression, 0);
    assert!(approx(text_format.text_fraction_scale, 0.5));
}

#[test]
fn a_default_dimension_keeps_the_old_text_and_does_not_stamp_the_new_tier() {
    let style = DbDimStyle::standard_metric(DimStyleId(1));
    let values = style.resolved("Standard".into(), StyleId(0), None);
    assert_eq!(
        values.text_format,
        DimensionTextFormat::default(),
        "the pinned Standard resolves to the default text format"
    );
    let mut named = style.clone();
    named.name = "DefaultFmt".into();
    let entity = dimension_entity("DefaultFmt", values);
    let database = db_with_dimension(named, entity);

    // The synthesized text is the unchanged old default: DIMTOL/DIMALT are off,
    // DIMZIN 8 strips the trailing zeros and DIMDEC 2 leaves "10".
    let drawn =
        database
            .entities()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => dimension
                    .display()
                    .iter()
                    .rev()
                    .find_map(|child| match child {
                        SemanticGeometry::Text { text, .. } => Some(text.clone()),
                        _ => None,
                    }),
                _ => None,
            })
            .expect("measurement text");
    assert_eq!(drawn, "10");

    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("DefaultFmt")
        .expect("DefaultFmt record");
    assert!(!record.dimtol);
    assert!(!record.dimlim);
    assert!(!record.dimalt);
    assert!(!record.dimtp.is_nan());
    assert!(approx(record.dimtp, 0.0));
    assert!(approx(record.dimtm, 0.0));
    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), "10");
    assert_eq!(
        dimension_text_format(&reimported),
        DimensionTextFormat::default()
    );
}

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn dimension_entity_with_length(
    style_name: &str,
    values: DimensionStyleValues,
    length: f64,
) -> DbEntity {
    let definition = DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: p(0.0, 0.0, 0.0),
            second: p(length, 0.0, 0.0),
            dimension_line: p(length / 2.0, -5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, style_name.to_string(), values, None)
            .expect("synthesized dimension");
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbDimension".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Dimension(Box::new(dimension)),
        draw_order: 0,
    }
}

fn angular_dimension_entity(style_name: &str, values: DimensionStyleValues) -> DbEntity {
    let definition = DimensionDefinition {
        kind: DimensionKind::Angular3Pt,
        points: DimensionPoints::Angular3Pt {
            vertex: p(0.0, 0.0, 0.0),
            first: p(10.0, 0.0, 0.0),
            second: p(0.0, 10.0, 0.0),
            arc_point: p(5.0, 5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    let dimension =
        DimensionGeometry::synthesized(definition, style_name.to_string(), values, None)
            .expect("synthesized angular dimension");
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbDimension".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Dimension(Box::new(dimension)),
        draw_order: 0,
    }
}

fn drawn_text(entity: &DbEntity) -> String {
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => dimension
            .display()
            .iter()
            .rev()
            .find_map(|child| match child {
                SemanticGeometry::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .expect("measurement text"),
        other => panic!("expected a dimension, got {other:?}"),
    }
}

#[test]
fn a_bottom_justified_tolerance_stack_round_trips_through_dxf() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "TolBottom".into();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.tolerance_generate = true;
    style.tolerance_upper = 0.05;
    style.tolerance_lower = 0.02;
    style.tolerance_decimals = 4;
    style.tolerance_zero_suppression = 0;
    // DIMTOLJ 0 (bottom): the lower deviation shares the nominal's row.
    style.tolerance_vertical = 0;
    let values = style.resolved("Standard".into(), StyleId(0), None);
    assert_eq!(values.text_format.tolerance_vertical, 0);
    let entity = dimension_entity("TolBottom", values);
    let expected = "+0.0500\n10.0000 -0.0200";
    assert_eq!(drawn_text(&entity), expected);

    let database = db_with_dimension(style, entity);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("TolBottom")
        .expect("the referenced style record is written from the snapshot");
    assert!(record.dimtol);
    assert_eq!(record.dimtolj, 0, "DIMTOLJ comes from the entity snapshot");

    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), expected);
    assert_eq!(dimension_text_format(&reimported).tolerance_vertical, 0);
}

#[test]
fn an_architectural_fraction_and_unit_format_round_trips_through_dxf() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "ArchFrac".into();
    style.decimals = 1; // 2^1 = 2: half-inch fractions
    style.zero_suppression = 0;
    style.linear_unit_format = 4; // architectural
    style.fraction_format = 1; // diagonal stacked fraction
    let values = style.resolved("Standard".into(), StyleId(0), None);
    assert_eq!(values.text_format.fraction_format, 1);
    // 10.5 inches = 0'-10 1/2"; zero feet are suppressed by DIMZIN 0 and the
    // diagonal stack uses the MTEXT `\S<num>/<den>;` code.
    let expected = "10 \\S1/2;\"";
    let entity = dimension_entity_with_length("ArchFrac", values, 10.5);
    assert_eq!(drawn_text(&entity), expected);

    let database = db_with_dimension(style, entity);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("ArchFrac")
        .expect("the referenced style record is written from the snapshot");
    assert_eq!(
        record.dimlunit, 4,
        "DIMLUNIT comes from the entity snapshot"
    );
    assert_eq!(record.dimfrac, 1, "DIMFRAC comes from the entity snapshot");
    assert_eq!(record.dimzin, 0);

    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), expected);
    let text_format = dimension_text_format(&reimported);
    assert_eq!(text_format.fraction_format, 1);
    let dimension = reimported
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Dimension(dimension) => Some(dimension.as_ref()),
            _ => None,
        })
        .expect("the reimported dimension");
    assert_eq!(dimension.style().linear_unit_format, 4);
    assert_eq!(dimension.style().zero_suppression, 0);
}

#[test]
fn an_angular_tolerance_snapshot_round_trips_through_dxf() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "AngTol".into();
    style.decimals = 2;
    style.zero_suppression = 0;
    style.angular_unit_format = 0;
    style.angular_decimals = 0;
    style.angular_zero_suppression = 0;
    style.tolerance_generate = true;
    style.tolerance_upper = 0.05;
    style.tolerance_lower = 0.05;
    style.tolerance_decimals = 2;
    style.tolerance_zero_suppression = 0;
    let values = style.resolved("Standard".into(), StyleId(0), None);
    let entity = angular_dimension_entity("AngTol", values);
    let expected = "90° ±0.05°";
    assert_eq!(drawn_text(&entity), expected);

    let database = db_with_dimension(style, entity);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("AngTol")
        .expect("the referenced style record is written from the snapshot");
    assert!(record.dimtol);
    assert!(approx(record.dimtp, 0.05));
    assert!(approx(record.dimtm, 0.05));
    assert_eq!(record.dimtdec, 2);
    assert_eq!(record.dimtzin, 0);
    assert_eq!(record.dimaunit, 0);
    assert_eq!(record.dimadec, 0);

    let reimported = import_bytes(&bytes);
    assert_eq!(dimension_text(&reimported), expected);
    let text_format = dimension_text_format(&reimported);
    assert!(text_format.tolerance_generate);
    assert_eq!(text_format.angular_unit_format, 0);
    assert!(approx(text_format.tolerance_upper, 0.05));
}
