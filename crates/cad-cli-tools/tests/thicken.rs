//! `THICKEN` through the public host controller: a planar square sheet becomes a
//! closed six-face solid, and one undo restores the sheet.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, ExtendedCommandId};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3,
    Precision, Revision, SelectionRef, SemanticGeometry, SpaceId,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let edge = |a: Point3, b: Point3| p(b.x - a.x, b.y - a.y, b.z - a.z);
    let cross = |a: Point3, b: Point3| {
        p(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
        )
    };
    let unit = |v: Point3| {
        let length = v.x.hypot(v.y).hypot(v.z);
        p(v.x / length, v.y / length, v.z / length)
    };
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal: unit(cross(edge(origin, cycle[1]), edge(origin, cycle[2]))),
            u_dir: unit(edge(origin, cycle[1])),
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    }
}

fn square_sheet(id: u128) -> DbEntity {
    let cycle = [
        p(0.0, 0.0, 0.0),
        p(10.0, 0.0, 0.0),
        p(10.0, 10.0, 0.0),
        p(0.0, 10.0, 0.0),
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSurface".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Sheet,
            exact: BodyExact::Exact(Box::new(BrepData {
                shells: vec![BrepShell {
                    id: 0,
                    faces: vec![plane_face(0, &cycle)],
                }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            })),
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: 1,
    }
}

#[test]
fn thicken_replaces_a_sheet_with_a_solid_and_undo_restores_it() {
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
    builder.insert_entity(square_sheet(10)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let run = |controller: &mut HostController, id: CommandId, payload: CommandPayload| {
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport: controller.viewport_id,
                payload,
            },
        )
    };
    let outcome = run(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Thicken),
        CommandPayload::Thicken(2.0),
    )
    .expect("THICKEN");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing.entity(EntityId(10)).is_none());
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(brep.shells[0].faces.len(), 6);
    run(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let drawing = controller.drawing().expect("drawing");
    assert!(drawing.entity(EntityId(10)).is_some());
    assert!(drawing
        .entities()
        .all(|entity| entity.object.type_key != "AcDb3dSolid"));
}
