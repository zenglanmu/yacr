//! Imported `tables/constraints.json` rows are installed into the session, and
//! an invalid/conflicting graph is reported and skipped rather than applied.

use super::*;
use crate::{Command, CommandId, CommandPayload};

use cad_connector_acadrust::ImportedDrawing;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::constraint::{ConstraintKind, ConstraintRow};
use cad_domain::{
    DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TaskStamp,
};

fn entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
        },
        draw_order: id as i64,
    }
}

fn point_entity(id: u128, x: f64, y: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 { x, y, z: 0.0 }),
        draw_order: id as i64,
    }
}

fn line_entity(id: u128, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn imported_drawing(entities: Vec<DbEntity>, rows: Vec<ConstraintRow>) -> ImportedDrawing {
    let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in entities {
        builder.insert_entity(entity).expect("entity");
    }
    let database = builder.finish().expect("database");
    ImportedDrawing {
        database,
        units: cad_domain::UnitContext::drawing_units(),
        report: cad_connector_acadrust::ImportReport {
            identity: cad_domain::DocumentIdentity::Temporary(3),
            capabilities: Vec::new(),
            completeness: cad_domain::Completeness::Complete,
            diagnostics: Vec::new(),
            connector: None,
            parse_ms: None,
            object_xdata: Vec::new(),
        },
        constraint_rows: rows,
        vendor_records: Vec::new(),
    }
}

fn imported(rows: Vec<ConstraintRow>) -> ImportedDrawing {
    imported_drawing(vec![entity(1)], rows)
}

fn stamp() -> TaskStamp {
    TaskStamp::new(DocumentId(1), 0)
}

#[test]
fn imported_radial_rows_are_installed_into_the_session() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let opened = controller
        .publish_imported(
            imported(vec![ConstraintRow {
                kind: ConstraintKind::Radius,
                entities: vec![1],
                value: Some(5.0),
                fixed: Vec::new(),
            }]),
            &stamp(),
        )
        .expect("publish");
    assert_eq!(opened.entities, 1);
    assert_eq!(controller.session.constraint_relations.len(), 1);
    assert_eq!(
        controller.session.constraint_relations[0].kind,
        crate::SketchConstraint::Radius
    );
    assert_eq!(controller.session.constraint_relations[0].value, Some(5.0));
    let geometry = controller
        .drawing()
        .expect("drawing")
        .entity(EntityId(1))
        .expect("circle")
        .geometry
        .clone();
    let SemanticGeometry::Circle { radius, .. } = geometry else {
        panic!("circle");
    };
    assert!(
        (radius - 5.0).abs() < 1e-9,
        "the imported drive is applied: {radius}"
    );
}

#[test]
fn imported_fix_rows_install_with_their_fixed_targets() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let opened = controller
        .publish_imported(
            imported(vec![ConstraintRow {
                kind: ConstraintKind::Fix,
                entities: vec![1],
                value: None,
                fixed: vec![0.0, 0.0, 2.0],
            }]),
            &stamp(),
        )
        .expect("publish");
    assert_eq!(opened.entities, 1);
    assert_eq!(controller.session.constraint_relations.len(), 1);
    let relation = &controller.session.constraint_relations[0];
    assert_eq!(relation.kind, crate::SketchConstraint::Fix);
    assert_eq!(relation.entities, vec![EntityId(1)]);
    assert_eq!(relation.fixed, vec![0.0, 0.0, 2.0]);
    assert_eq!(relation.value, None);
    let geometry = controller
        .drawing()
        .expect("drawing")
        .entity(EntityId(1))
        .expect("circle")
        .geometry
        .clone();
    let SemanticGeometry::Circle { center, radius, .. } = geometry else {
        panic!("circle");
    };
    assert!(
        (center.x).abs() < 1e-9 && (center.y).abs() < 1e-9,
        "{center:?}"
    );
    assert!(
        (radius - 2.0).abs() < 1e-9,
        "the fixed radius stays 2: {radius}"
    );
}

#[test]
fn imported_pierce_rows_solve_the_point_onto_the_line() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let opened = controller
        .publish_imported(
            imported_drawing(
                vec![
                    point_entity(11, 5.0, 3.0),
                    line_entity(12, (0.0, 0.0), (10.0, 0.0)),
                ],
                vec![ConstraintRow {
                    kind: ConstraintKind::Pierce,
                    entities: vec![11, 12],
                    value: None,
                    fixed: Vec::new(),
                }],
            ),
            &stamp(),
        )
        .expect("publish");
    assert_eq!(opened.entities, 2);
    assert_eq!(controller.session.constraint_relations.len(), 1);
    let relation = &controller.session.constraint_relations[0];
    assert_eq!(relation.kind, crate::SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![EntityId(11), EntityId(12)]);
    assert_eq!(relation.value, None);
    let drawing = controller.drawing().expect("drawing");
    let point = match &drawing.entity(EntityId(11)).expect("point").geometry {
        SemanticGeometry::Point(position) => *position,
        other => panic!("not a POINT: {other:?}"),
    };
    let (start, end) = match &drawing.entity(EntityId(12)).expect("line").geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("not a LINE: {other:?}"),
    };
    let ux = end.x - start.x;
    let uy = end.y - start.y;
    let distance = (ux * (point.y - start.y) - uy * (point.x - start.x)) / ux.hypot(uy);
    assert!(
        distance.abs() < 1e-6,
        "the point is on the line: {distance}"
    );
    assert!(
        (point.y - 3.0).abs() > 1e-3,
        "the stamped geometry really moved onto the line: {point:?}"
    );
}

#[test]
fn a_conflicting_imported_graph_is_reported_and_skipped() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .publish_imported(
            imported(vec![
                ConstraintRow {
                    kind: ConstraintKind::Radius,
                    entities: vec![1],
                    value: Some(2.0),
                    fixed: Vec::new(),
                },
                ConstraintRow {
                    kind: ConstraintKind::Radius,
                    entities: vec![1],
                    value: Some(3.0),
                    fixed: Vec::new(),
                },
            ]),
            &stamp(),
        )
        .expect("the geometry still publishes");
    assert!(controller.session.constraint_relations.is_empty());
    assert!(
        controller
            .last_import_report
            .as_ref()
            .expect("report")
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.constraint.conflict"),
        "{:?}",
        controller.last_import_report.as_ref().unwrap().diagnostics
    );
}

#[test]
fn dxf_export_writes_source_constraints() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::CreateLine,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::Points(vec![
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3 {
                        x: 10.0,
                        y: 0.0,
                        z: 0.0,
                    },
                ]),
            },
        )
        .expect("line");
    let id = EntityId(outcome.objects[0].0);
    controller
        .session
        .constraint_relations
        .push(crate::ConstraintRelation {
            kind: crate::SketchConstraint::Horizontal,
            entities: vec![id],
            value: None,
            fixed: Vec::new(),
        });
    let (bytes, report) = controller.export_dxf().expect("export");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("ACHORIZONTALCONSTRAINT"),
        "constraint group not written"
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.not_implemented"),
        "{:?}",
        report.notes
    );
}
