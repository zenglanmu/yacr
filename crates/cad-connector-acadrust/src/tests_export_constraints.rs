//! Constraint export → import equality (DXF and DWG), plus named drops.
//!
//! The database is built directly and the rows are the same shape the importer
//! produces; both formats go through the real acadrust writer and reader.

use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{
    DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

use super::export::{
    export_with_constraints, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use super::*;

fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

fn line(id: u128, start: [f64; 2], end: [f64; 2]) -> DbEntity {
    entity(
        id,
        SemanticGeometry::Line {
            start: point(start),
            end: point(end),
        },
    )
}

fn point(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

fn entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match geometry {
                SemanticGeometry::Line { .. } => "AcDbLine",
                SemanticGeometry::Circle { .. } => "AcDbCircle",
                SemanticGeometry::Arc { .. } => "AcDbArc",
                SemanticGeometry::Ellipse { .. } => "AcDbEllipse",
                _ => "AcDbEntity",
            }
            .into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}

fn database() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(line(1, [0.0, 0.0], [9.0, 0.0]))
        .expect("line 1");
    builder
        .insert_entity(line(2, [9.0, 0.0], [9.0, 6.0]))
        .expect("line 2");
    builder
        .insert_entity(line(3, [0.0, 6.0], [9.0, 6.0]))
        .expect("line 3");
    builder
        .insert_entity(circle(4, [2.5, 3.0], 2.0))
        .expect("circle 4");
    builder
        .insert_entity(circle(5, [20.0, 0.0], 3.0))
        .expect("circle 5");
    builder
        .insert_entity(entity(
            6,
            SemanticGeometry::Point(Point3 {
                x: 2.0,
                y: 3.0,
                z: 0.0,
            }),
        ))
        .expect("point 6");
    builder
        .insert_entity(entity(
            7,
            SemanticGeometry::Point(Point3 {
                x: 2.0,
                y: 8.0,
                z: 0.0,
            }),
        ))
        .expect("point 7");
    builder
        .insert_entity(entity(
            8,
            SemanticGeometry::Ellipse {
                center: point([0.0, 0.0]),
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                major_axis: Point3 {
                    x: 4.0,
                    y: 0.0,
                    z: 0.0,
                },
                ratio: 0.5,
                start: 0.0,
                sweep: std::f64::consts::TAU,
            },
        ))
        .expect("ellipse 8");
    builder
        .insert_entity(arc(9, [12.0, 6.0], 4.0))
        .expect("arc 9");
    builder
        .insert_entity(arc(10, [30.0, 6.0], 4.0))
        .expect("arc 10");
    builder.finish().expect("database")
}

fn circle(id: u128, center: [f64; 2], radius: f64) -> DbEntity {
    entity(
        id,
        SemanticGeometry::Circle {
            center: point(center),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
    )
}

fn arc(id: u128, center: [f64; 2], radius: f64) -> DbEntity {
    entity(
        id,
        SemanticGeometry::Arc {
            center: point(center),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
    )
}

fn rows() -> Vec<ConstraintRow> {
    vec![
        ConstraintRow {
            kind: ConstraintKind::Length,
            entities: vec![1],
            value: Some(9.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Angular,
            entities: vec![1, 2],
            value: Some(90.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Radius,
            entities: vec![4],
            value: Some(2.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Diameter,
            entities: vec![5],
            value: Some(6.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Horizontal,
            entities: vec![1],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Vertical,
            entities: vec![2],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Parallel,
            entities: vec![1, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Perpendicular,
            entities: vec![1, 2],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Equal,
            entities: vec![1, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Coincident,
            entities: vec![1, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::HorizontalDistance,
            entities: vec![1],
            value: Some(9.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::VerticalDistance,
            entities: vec![1],
            value: Some(4.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateX,
            entities: vec![1],
            value: Some(-2.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateY,
            entities: vec![1],
            value: Some(3.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateXEnd,
            entities: vec![1],
            value: Some(9.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateYEnd,
            entities: vec![1],
            value: Some(5.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateXPoint,
            entities: vec![6],
            value: Some(7.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::CoordinateYPoint,
            entities: vec![6],
            value: Some(-4.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Concentric,
            entities: vec![4, 5],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Distance,
            entities: vec![6, 7],
            value: Some(5.0),
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Tangent,
            entities: vec![1, 4],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Midpoint,
            entities: vec![6, 1],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![6, 7, 1],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![1],
            value: None,
            fixed: vec![0.0, 0.0, 9.0, 0.0],
        },
        ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![6],
            value: None,
            fixed: vec![2.0, 3.0],
        },
        ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![4],
            value: None,
            fixed: vec![2.5, 3.0, 2.0],
        },
        ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![6, 1],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![7, 4],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![6, 8],
            value: None,
            fixed: Vec::new(),
        },
    ]
}

fn canonical(mut rows: Vec<ConstraintRow>) -> Vec<String> {
    rows.sort_by_key(|row| {
        (
            row.kind.token().to_string(),
            row.entities.clone(),
            row.value.map(|value| (value * 1e6).round() as i64),
            row.fixed
                .iter()
                .map(|value| (value * 1e6).round() as i64)
                .collect::<Vec<_>>(),
        )
    });
    rows.into_iter()
        .map(|row| {
            format!(
                "{}:{:?}:{:?}:{:?}",
                row.kind.token(),
                row.entities,
                row.value.map(|value| (value * 1e6).round() / 1e6),
                row.fixed
                    .iter()
                    .map(|value| (value * 1e6).round() / 1e6)
                    .collect::<Vec<_>>()
            )
        })
        .collect()
}

fn export(format: ExportFormat) -> Vec<u8> {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let (bytes, report) = export_with_constraints(&request, &rows()).expect("constraint export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.exported"),
        "{:?}",
        report.notes
    );
    bytes
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the exported bytes import")
}

#[test]
fn constraint_rows_round_trip_through_dxf_export() {
    let imported = import(export(ExportFormat::DxfText));
    assert_eq!(
        canonical(imported.constraint_rows),
        canonical(rows()),
        "{:?}",
        imported.report.diagnostics
    );
}

#[test]
fn constraint_rows_round_trip_through_dwg_export() {
    let imported = import(export(ExportFormat::Dwg));
    assert_eq!(
        canonical(imported.constraint_rows),
        canonical(rows()),
        "{:?}",
        imported.report.diagnostics
    );
}

#[test]
fn pierce_on_an_ellipse_round_trips_as_a_point_curve_constraint() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Pierce,
        entities: vec![6, 8],
        value: None,
        fixed: Vec::new(),
    }];
    let (bytes, report) =
        export_with_constraints(&request, &supplied).expect("pierce-on-ellipse export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.exported"),
        "{:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    let imported = import(bytes);
    assert_eq!(canonical(imported.constraint_rows), canonical(supplied));
}

#[test]
fn symmetric_lines_round_trip_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![1, 2, 3],
        value: None,
        fixed: Vec::new(),
    }];
    let expected = canonical(supplied.clone());
    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let request = ExportRequest {
            database: &database,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: None,
            acis_version: AcisVersion::V7_0,
            dxf_target: DxfTarget::R2018,
        };
        let (bytes, report) =
            export_with_constraints(&request, &supplied).expect("symmetric lines export");
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.exported"),
            "{:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.geometry_mismatch"),
            "{:?}",
            report.notes
        );
        let imported = import(bytes);
        assert_eq!(
            canonical(imported.constraint_rows),
            expected,
            "{format:?}: {:?}",
            imported.report.diagnostics
        );
    }
}

#[test]
fn a_symmetric_with_two_lines_and_a_point_is_dropped_by_name() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![1, 2, 6],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("symmetric export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn symmetric_radials_round_trip_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![4, 5, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![4, 9, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![9, 10, 3],
            value: None,
            fixed: Vec::new(),
        },
    ];
    let expected = canonical(supplied.clone());
    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let request = ExportRequest {
            database: &database,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: None,
            acis_version: AcisVersion::V7_0,
            dxf_target: DxfTarget::R2018,
        };
        let (bytes, report) =
            export_with_constraints(&request, &supplied).expect("symmetric radials export");
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.exported"),
            "{:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.geometry_mismatch"),
            "{:?}",
            report.notes
        );
        let imported = import(bytes);
        assert_eq!(
            canonical(imported.constraint_rows),
            expected,
            "{format:?}: {:?}",
            imported.report.diagnostics
        );
    }
}

#[test]
fn a_symmetric_with_a_circle_point_and_line_is_dropped_by_name() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![4, 6, 3],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("symmetric export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn a_pierce_between_two_point_entities_is_dropped_by_name() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Pierce,
        entities: vec![6, 7],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("pierce export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn a_constraint_naming_a_missing_entity_is_named_and_skipped() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let (_, report) = export_with_constraints(
        &request,
        &[ConstraintRow {
            kind: ConstraintKind::Horizontal,
            entities: vec![99],
            value: None,
            fixed: Vec::new(),
        }],
    )
    .expect("export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.entity_missing"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn a_tangent_side_is_not_a_dxf_field_and_imports_without_a_side() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 4],
        value: Some(1.0),
        fixed: Vec::new(),
    }];
    let (bytes, report) =
        export_with_constraints(&request, &supplied).expect("tangent constraint export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.exported"),
        "{:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    let imported = import(bytes);
    let rows = canonical(imported.constraint_rows);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("tangent:"), "{rows:?}");
    assert!(
        rows[0].contains(":None:"),
        "the tangent side is not a DXF field: {rows:?}"
    );
}

#[test]
fn tangent_on_an_ellipse_round_trips_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 8],
        value: None,
        fixed: Vec::new(),
    }];
    let expected = canonical(supplied.clone());
    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let request = ExportRequest {
            database: &database,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: None,
            acis_version: AcisVersion::V7_0,
            dxf_target: DxfTarget::R2018,
        };
        let (bytes, report) =
            export_with_constraints(&request, &supplied).expect("tangent ellipse export");
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.exported"),
            "{:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.geometry_mismatch"),
            "{:?}",
            report.notes
        );
        let imported = import(bytes);
        let rows = canonical(imported.constraint_rows);
        assert_eq!(rows, expected, "{:?}", imported.report.diagnostics);
    }
}

#[test]
fn a_tangent_ellipse_side_is_not_a_dxf_field_and_imports_without_a_side() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 8],
        value: Some(-1.0),
        fixed: Vec::new(),
    }];
    let (bytes, report) =
        export_with_constraints(&request, &supplied).expect("tangent ellipse side export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.exported"),
        "{:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    let imported = import(bytes);
    let rows = canonical(imported.constraint_rows);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("tangent:"), "{rows:?}");
    assert!(
        rows[0].contains(":None:"),
        "the tangent side is not a DXF field: {rows:?}"
    );
}

#[test]
fn a_tangent_with_an_ellipse_and_circle_is_dropped_by_name() {
    let database = database();
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![8, 4],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("tangent export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn midpoint_on_an_arc_round_trips_and_circle_is_dropped_by_name() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Midpoint,
        entities: vec![6, 9],
        value: None,
        fixed: Vec::new(),
    }];
    let expected = canonical(supplied.clone());
    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let request = ExportRequest {
            database: &database,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: None,
            acis_version: AcisVersion::V7_0,
            dxf_target: DxfTarget::R2018,
        };
        let (bytes, report) =
            export_with_constraints(&request, &supplied).expect("midpoint arc export");
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.exported"),
            "{:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.geometry_mismatch"),
            "{:?}",
            report.notes
        );
        let imported = import(bytes);
        assert_eq!(
            canonical(imported.constraint_rows),
            expected,
            "{:?}",
            imported.report.diagnostics
        );
    }

    // POINT + CIRCLE has no midpoint and is dropped by name.
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let circle_row = vec![ConstraintRow {
        kind: ConstraintKind::Midpoint,
        entities: vec![6, 4],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &circle_row).expect("circle midpoint export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}
