//! Face and edge mates: sub-element references are persisted with the mate and
//! re-applied on open; whole-body or mixed references are refused.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandPayload, PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, Completeness, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}
fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
fn unit(v: Point3) -> Point3 {
    let len = v.x.hypot(v.y).hypot(v.z);
    p(v.x / len, v.y / len, v.z / len)
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = unit(sub(cycle[1], origin));
    let normal = unit(cross(sub(cycle[1], origin), sub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}

fn box_body(id: u128, origin: [f64; 3], size: f64) -> DbEntity {
    let o = origin;
    let corners = [
        p(o[0], o[1], o[2]),
        p(o[0] + size, o[1], o[2]),
        p(o[0] + size, o[1] + size, o[2]),
        p(o[0], o[1] + size, o[2]),
        p(o[0], o[1], o[2] + size),
        p(o[0] + size, o[1], o[2] + size),
        p(o[0] + size, o[1] + size, o[2] + size),
        p(o[0], o[1] + size, o[2] + size),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(face, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(face as u32, &points)
        })
        .collect();
    let mut triangles = Vec::new();
    for [a, b, c, d] in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ] {
        triangles.push([a, b, c]);
        triangles.push([a, c, d]);
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(BrepData {
                shells: vec![BrepShell { id: 0, faces }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            })),
            display: BodyDisplay {
                mesh: Mesh {
                    vertices: corners.to_vec(),
                    triangles,
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: id as i64,
    }
}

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
        .insert_entity(box_body(100, [0.0, 0.0, 0.0], 10.0))
        .expect("A");
    builder
        .insert_entity(box_body(101, [20.0, 0.0, 20.0], 10.0))
        .expect("B");
    builder.finish().expect("database")
}

fn selection(refs: &[(u128, &str)]) -> SelectionSet {
    SelectionSet::from_refs(refs.iter().map(|(entity, key)| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*entity),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: (*key).to_string(),
            topology_revision: Revision(0),
        }),
    }))
}

fn mate(controller: &mut HostController) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Coincident,
                    value: None,
                }),
            },
        )
        .expect("face mate");
}

fn body_min_z(controller: &HostController, id: u128) -> f64 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    body.display
        .mesh
        .vertices
        .iter()
        .map(|point| point.z)
        .fold(f64::INFINITY, f64::min)
}

fn body_min_y(controller: &HostController, id: u128) -> f64 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    body.display
        .mesh
        .vertices
        .iter()
        .map(|point| point.y)
        .fold(f64::INFINITY, f64::min)
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

#[test]
fn a_face_coincident_mate_moves_the_component_and_survives_reopen() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[(100, "brep:face:0/1"), (101, "brep:face:0/0")]);
    mate(&mut controller);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(
        controller.session.assembly_mates[0].sub_elements,
        vec![
            Some("brep:face:0/1".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );
    assert!(
        (body_min_z(&controller, 101) - 10.0).abs() < 1e-9,
        "B rests on A"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/1", "brep:face:0/0"])
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("faces".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!((body_min_z(&reopened, 101) - 10.0).abs() < 1e-9);
}

#[test]
fn an_edge_coincident_mate_aligns_the_edge_midpoints() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 10.0), p(10.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(20.0, 0.0, 20.0), p(30.0, 0.0, 20.0));
    controller.session.selection = selection(&[(100, a_edge.as_str()), (101, b_edge.as_str())]);
    mate(&mut controller);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        controller.session.assembly_mates[0]
            .sub_elements
            .iter()
            .all(|key| key
                .as_deref()
                .is_some_and(|key| key.starts_with("mesh:edge-vertices:"))),
        "{:?}",
        controller.session.assembly_mates[0].sub_elements
    );
    // Both edges already run +X, so the mate only translates B's midpoint onto
    // A's: (25,0,20) -> (5,0,10).
    assert!((body_min_z(&controller, 101) - 10.0).abs() < 1e-9);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("edges".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!((body_min_z(&reopened, 101) - 10.0).abs() < 1e-9);
}

#[test]
fn a_lock_mate_on_a_face_is_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[(100, "brep:face:0/1"), (101, "brep:face:0/0")]);
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Lock,
                    value: None,
                }),
            },
        )
        .expect_err("a face lock must be refused");
    let text = format!("{error}");
    assert!(text.contains("assembly.mate.lock_reference"), "{text}");
    assert!(controller.session.assembly_mates.is_empty());
}

#[test]
fn whole_body_and_mixed_references_are_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let body_only = SelectionSet::from_refs([
        SelectionRef {
            document,
            entity: EntityId(100),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document,
            entity: EntityId(101),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            }),
        },
    ]);
    controller.session.selection = body_only;
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Coincident,
                    value: None,
                }),
            },
        )
        .expect_err("mixed references");
    let text = format!("{error}");
    assert!(
        text.contains("assembly.mate.sub_element") || text.contains("assembly.mate.reference_mix"),
        "{text}"
    );
}

#[test]
fn a_face_coincident_mate_flip_reverses_the_normal_relation_and_survives_reopen() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[(100, "brep:face:0/1"), (101, "brep:face:0/0")]);
    mate(&mut controller);
    assert!(
        (body_min_z(&controller, 101) - 10.0).abs() < 1e-9,
        "B rests on A"
    );
    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(
        (body_min_z(&controller, 101)).abs() < 1e-9,
        "the flipped face mate points B's bottom normal the same way as A's top: {}",
        body_min_z(&controller, 101)
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("flipped-face".into()),
        )
        .expect("install");
    assert!(reopened.session.assembly_mates[0].flipped);
    assert!((body_min_z(&reopened, 101)).abs() < 1e-9);
}

#[test]
fn an_edge_coincident_mate_flip_reverses_the_edge_direction() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 10.0), p(10.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(20.0, 0.0, 20.0), p(30.0, 0.0, 20.0));
    controller.session.selection = selection(&[(100, a_edge.as_str()), (101, b_edge.as_str())]);
    mate(&mut controller);
    assert!(
        (body_min_y(&controller, 101)).abs() < 1e-9,
        "the unflipped edge mate keeps B's y range 0..10"
    );
    execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(
        (body_min_y(&controller, 101) + 10.0).abs() < 1e-9,
        "the flipped edge mate turns the edge around: min y {}",
        body_min_y(&controller, 101)
    );
}

#[test]
fn a_lock_rotation_mate_on_faces_is_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[(100, "brep:face:0/1"), (101, "brep:face:0/0")]);
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::LockRotation,
            value: None,
        }),
    )
    .expect_err("a face lock-rotation must be refused");
    let text = format!("{error}");
    assert!(
        text.contains("assembly.mate.lockrotation_origin_only"),
        "{text}"
    );
    assert!(controller.session.assembly_mates.is_empty());
}
