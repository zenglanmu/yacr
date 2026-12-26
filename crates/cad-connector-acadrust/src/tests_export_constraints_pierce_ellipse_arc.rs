//! PIERCE on a POINT and a partial ELLIPSE must stay a real ELLIPSE (with its
//! stored `start`/`sweep` parameters) through DXF and DWG export → import.
//! The constraint group carries an `ACCONSTRAINEDELLIPSE` geometry node and
//! the rebuilt row names the imported POINT and the imported ELLIPSE entity;
//! the ellipse entity keeps its partial sweep so the application solves on the
//! ellipse arc segment (`.ymodel` minor 97).

use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId,
};

use super::export::{
    export_with_constraints, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest,
    ExportSpace,
};
use super::*;

fn ellipse_request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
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

/// POINT 6 at (2, 3) and a quarter ELLIPSE 8 centered (0, 0), a = 5, b = 3,
/// start 0, sweep pi/2.
fn database() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(entity(
            6,
            "AcDbPoint",
            SemanticGeometry::Point(p3(2.0, 3.0, 0.0)),
        ))
        .expect("point 6");
    builder
        .insert_entity(entity(
            8,
            "AcDbEllipse",
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(5.0, 0.0, 0.0),
                ratio: 0.6,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
        ))
        .expect("ellipse 8");
    builder.finish().expect("database")
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

#[test]
fn pierce_on_a_partial_ellipse_round_trips_partial_sweep_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Pierce,
        entities: vec![6, 8],
        value: None,
        fixed: Vec::new(),
    }];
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

        // The DXF text names the real ELLIPSE geometry node and keeps the
        // partial-ellipse start/end parameters (DWG is binary, so the
        // round-trip below covers it).
        if format == ExportFormat::DxfText {
            let text = String::from_utf8_lossy(&bytes);
            assert!(
                text.contains("ACCONSTRAINEDELLIPSE"),
                "the PIERCE constraint group must carry an ACCONSTRAINEDELLIPSE node"
            );
        }

        let imported = AcadrustImporter::default()
            .import(&ellipse_request(bytes), &|| false)
            .expect("the exported bytes import");
        assert_eq!(
            imported.constraint_rows.len(),
            1,
            "{:?}",
            imported.report.diagnostics
        );
        let row = &imported.constraint_rows[0];
        assert_eq!(row.kind, ConstraintKind::Pierce);
        assert_eq!(row.value, None);
        assert!(row.fixed.is_empty());
        assert_eq!(
            row.entities.len(),
            2,
            "one POINT and one ELLIPSE, normalized point-first"
        );
        let point_entity = imported
            .database
            .entity(EntityId(row.entities[0]))
            .expect("the row's first entity is the imported POINT");
        assert!(
            matches!(&point_entity.geometry, SemanticGeometry::Point(_)),
            "expected a POINT row, got {:?}",
            point_entity.geometry
        );
        let ellipse_entity = imported
            .database
            .entity(EntityId(row.entities[1]))
            .expect("the row's second entity is the imported ELLIPSE");
        match &ellipse_entity.geometry {
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                close(center.x, 0.0);
                close(center.y, 0.0);
                close(normal.z, 1.0);
                close(major_axis.x, 5.0);
                close(major_axis.y, 0.0);
                close(*ratio, 0.6);
                close(*start, 0.0);
                close(*sweep, std::f64::consts::FRAC_PI_2);
            }
            other => panic!("expected the imported curve to be an ELLIPSE, got {other:?}"),
        }
    }
}
