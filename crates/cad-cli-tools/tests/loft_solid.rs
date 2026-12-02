//! `LOFT` through the public host controller: three parallel squares become a
//! closed ten-face solid and undo removes it.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn square(id: u128, half: f64, z: f64) -> DbEntity {
    let points = vec![
        p(-half, -half, z),
        p(half, -half, z),
        p(half, half, z),
        p(-half, half, z),
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            bulges: vec![0.0; 4],
            points,
            closed: true,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

#[test]
fn loft_joins_three_squares_and_undo_restores_the_drawing() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(square(10, 5.0, 0.0)).unwrap();
    builder.insert_entity(square(20, 4.0, 5.0)).unwrap();
    builder.insert_entity(square(30, 3.0, 10.0)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection =
        SelectionSet::from_refs([10u128, 20, 30].map(|id| SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: None,
        }));
    let refs = controller.session.selection.refs().to_vec();
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Loft),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("LOFT");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 10);
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Undo,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("undo");
    assert!(controller
        .drawing()
        .expect("drawing")
        .entities()
        .all(|entity| entity.object.type_key != "AcDb3dSolid"));
}

fn circle(id: u128, z: f64, radius: f64) -> DbEntity {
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
            center: p(0.0, 0.0, z),
            normal: p(0.0, 0.0, 1.0),
            radius,
        },
        draw_order: id as i64,
    }
}

#[test]
fn loft_samples_two_circles_and_labels_the_approximation() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(circle(10, 0.0, 5.0)).unwrap();
    builder.insert_entity(circle(20, 5.0, 3.0)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection = SelectionSet::from_refs([10u128, 20].map(|id| SelectionRef {
        document,
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
    let refs = controller.session.selection.refs().to_vec();
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Loft),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("LOFT");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_section"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 50);
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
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
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn arc(id: u128, center: Point3, radius: f64, start: f64, sweep: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
            center,
            normal: p(0.0, 0.0, 1.0),
            radius,
            start,
            sweep,
        },
        draw_order: id as i64,
    }
}

fn stadium(id: u128, z: f64) -> Vec<DbEntity> {
    vec![
        line(id, p(-2.0, -1.0, z), p(2.0, -1.0, z)),
        arc(
            id + 1,
            p(2.0, 0.0, z),
            1.0,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
        line(id + 2, p(2.0, 1.0, z), p(-2.0, 1.0, z)),
        arc(
            id + 3,
            p(-2.0, 0.0, z),
            1.0,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
    ]
}

#[test]
fn loft_samples_a_closed_arc_chain_into_a_labelled_approximation() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in stadium(10, 0.0).into_iter().chain(stadium(20, 5.0)) {
        builder.insert_entity(entity).unwrap();
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection =
        SelectionSet::from_refs([10u128, 11, 12, 13, 20, 21, 22, 23].map(|id| SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: None,
        }));
    let refs = controller.session.selection.refs().to_vec();
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Loft),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("LOFT stadium");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_section"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 36);
}

fn polyline(id: u128, points: Vec<Point3>) -> DbEntity {
    let n = points.len();
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            bulges: vec![0.0; n],
            points,
            closed: true,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

#[test]
fn a_non_planar_side_quad_is_split_into_two_triangles() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(square(10, 5.0, 0.0)).unwrap();
    builder
        .insert_entity(polyline(
            20,
            vec![
                p(-5.0, 0.0, 5.0),
                p(0.0, -5.0, 5.0),
                p(5.0, 0.0, 5.0),
                p(0.0, 5.0, 5.0),
            ],
        ))
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection = SelectionSet::from_refs([10u128, 20].map(|id| SelectionRef {
        document,
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
    let refs = controller.session.selection.refs().to_vec();
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Loft),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("LOFT rotated square");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_side"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 10);
}

fn tilted_square(id: u128) -> DbEntity {
    let points = vec![
        p(-5.0, -5.0, 5.0),
        p(5.0, -5.0, 5.0),
        p(5.0, 5.0, 6.0),
        p(-5.0, 5.0, 6.0),
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            bulges: vec![0.0; 4],
            points,
            closed: true,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

#[test]
fn loft_joins_skewed_planes_and_labels_the_skew() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(square(10, 5.0, 0.0)).unwrap();
    builder.insert_entity(tilted_square(20)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection = SelectionSet::from_refs([10u128, 20].map(|id| SelectionRef {
        document,
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
    let refs = controller.session.selection.refs().to_vec();
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::Loft),
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::ProfileRefs(refs),
            },
        )
        .expect("skewed LOFT");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.skewed_sections"));
    let drawing = controller.drawing().expect("drawing");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.exact_brep().expect("exact").shells[0].faces.len(), 6);
}
