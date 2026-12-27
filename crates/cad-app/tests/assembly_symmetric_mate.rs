//! Symmetric mates: two planar B-rep faces mirrored across a third planar
//! B-rep face.
//!
//! The second (moved) face lands on the mirror of the first face across the
//! symmetry plane (anchor and normal mirrored); re-solving is a no-op and
//! de-duplicates, the symmetry plane may live on the first component or on a
//! third body, sliding the first face in its own plane carries the mirrored
//! face with it, rotating the moved face about its mirrored normal is not
//! constrained, the row survives snapshot reopen and re-solves, and the
//! command refuses two references, whole components/bodies, mixed face/linear
//! (cylindrical axis or mesh edge) references, a symmetry plane owned by the
//! moved second component, a scalar, `MATEFLIP` and viewer mode. (Two linear
//! references against a symmetry plane are covered by
//! `assembly_symmetric_linear.rs`; two spherical centres against a symmetry
//! plane are covered by `assembly_symmetric_center.rs`.)

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, CadError, Completeness, DatabaseId, EntityId,
    InstancePath, LayerId, Mesh, ObjectId, Point3, Precision, Revision, SelectionRef,
    SemanticGeometry, SpaceId, SubElementId, Transform3,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn add(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn scale(v: Point3, factor: f64) -> Point3 {
    p(v.x * factor, v.y * factor, v.z * factor)
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit(v: Point3) -> Point3 {
    let len = length(v);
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

/// A solid box with six planar faces (0:-Z, 1:+Z, 2:-Y, 3:+X, 4:+Y, 5:-X).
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

/// A solid body whose face 0 is a cylinder along `axis` (radius 3) and face 1
/// is a plane; its display mesh is one triangle so mesh-edge keys exist.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Cylinder {
                origin: o,
                axis: ax,
                ref_dir: u,
                radius: 3.0,
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        BrepFace {
            id: 1,
            surface: BrepSurface::Plane {
                origin: o,
                normal: u,
                u_dir: unit(cross(ax, u)),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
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
                    vertices,
                    triangles: vec![[0, 1, 2]],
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

/// Box A: face 0 is z = 10 (normal -Z); Box B: face 0 is z = 0 (normal -Z);
/// Box C: face 1 is the symmetry plane z = 0 (normal +Z); Cylinder D: face 0
/// is a cylindrical axis.
fn symmetric_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(box_body(100, [0.0, 0.0, 10.0], 10.0))
        .expect("first box A");
    builder
        .insert_entity(box_body(101, [2.0, 3.0, 0.0], 10.0))
        .expect("moved box B");
    builder
        .insert_entity(box_body(102, [-4.0, -5.0, -10.0], 10.0))
        .expect("symmetry box C");
    builder
        .insert_entity(cylinder_body(103, [30.0, 0.0, 0.0], [0.0, 1.0, 1.0]))
        .expect("cylinder D");
    builder.finish().expect("database")
}

fn member(id: u128, block: BlockId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Block(block),
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(2.0, 0.0, 0.0),
        },
        draw_order: id as i64,
    }
}

fn insert(id: u128, block: BlockId, at: [f64; 2]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block,
            transform: Transform3::translation(p(at[0], at[1], 0.0)),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

/// Three whole INSERT components: A, B and C.
fn component_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member_id) in [
        (BlockId(10), "COMP_A", 20u128),
        (BlockId(11), "COMP_B", 21u128),
        (BlockId(12), "COMP_C", 22u128),
    ] {
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![EntityId(member_id)],
                dynamic_visibility: None,
            })
            .expect("block");
        builder
            .set_block_metadata(block, name, Point3::default())
            .expect("metadata");
        builder
            .insert_entity(member(member_id, block))
            .expect("member");
    }
    builder
        .insert_entity(insert(30, BlockId(10), [0.0, 0.0]))
        .expect("insert A");
    builder
        .insert_entity(insert(31, BlockId(11), [5.0, 2.0]))
        .expect("insert B");
    builder
        .insert_entity(insert(32, BlockId(12), [9.0, 4.0]))
        .expect("insert C");
    builder.finish().expect("database")
}

fn install(controller: &mut HostController, drawing: DrawingDatabase) {
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(drawing);
}

fn controller_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, drawing);
    controller
}

fn select(controller: &mut HostController, refs: &[(u128, Option<&str>)]) {
    let document = controller.document_id;
    controller.session.selection =
        SelectionSet::from_refs(refs.iter().map(|(entity, key)| SelectionRef {
            document,
            entity: EntityId(*entity),
            instance: InstancePath::default(),
            sub_element: key.map(|key| SubElementId {
                source_key: key.to_string(),
                topology_revision: Revision(0),
            }),
        }));
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> Result<CommandOutcome, CadError> {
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

fn symmetric(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Symmetric,
            value: None,
        }),
    )
}

/// The world anchor and unit normal of a planar box face.
fn box_plane(controller: &HostController, id: u128, face_id: u32) -> (Point3, Point3) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("not an exact body");
    };
    let face = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .find(|face| face.id == face_id)
        .expect("planar face");
    let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
        panic!("face {face_id} is not a plane");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let normal = if face.reversed {
        p(-normal.x, -normal.y, -normal.z)
    } else {
        *normal
    };
    (
        placement.apply(*origin),
        unit(placement.apply_direction(normal)),
    )
}

/// The mirror of `anchor` (with `normal`) across the world plane through
/// `plane_anchor` with unit `plane_normal`.
fn mirror(
    anchor: Point3,
    normal: Point3,
    plane_anchor: Point3,
    plane_normal: Point3,
) -> (Point3, Point3) {
    let signed = dot(sub(anchor, plane_anchor), plane_normal);
    let mirrored_anchor = sub(anchor, scale(plane_normal, 2.0 * signed));
    let mirrored = dot(normal, plane_normal);
    let mirrored_normal = unit(sub(normal, scale(plane_normal, 2.0 * mirrored)));
    (mirrored_anchor, mirrored_normal)
}

fn translate_body(controller: &mut HostController, id: u128, offset: Point3) {
    let document = controller.document_id;
    let state = controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let mut candidate = state.drawing.as_ref().clone();
    let entity = candidate.entity(EntityId(id)).expect("body").clone();
    let mut after = entity.clone();
    after.geometry = cad_db::transform_geometry(&entity.geometry, &Transform3::translation(offset))
        .expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test move", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

/// Rotate a body about the world Z axis through `(pivot_x, pivot_y)`.
fn rotate_body_about_z(
    controller: &mut HostController,
    id: u128,
    pivot_x: f64,
    pivot_y: f64,
    angle: f64,
) {
    let document = controller.document_id;
    let state = controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let mut candidate = state.drawing.as_ref().clone();
    let entity = candidate.entity(EntityId(id)).expect("body").clone();
    let (sin, cos) = angle.sin_cos();
    let mut m = Transform3::identity().matrix;
    m[0][0] = cos;
    m[0][1] = -sin;
    m[1][0] = sin;
    m[1][1] = cos;
    m[0][3] = pivot_x - (cos * pivot_x - sin * pivot_y);
    m[1][3] = pivot_y - (sin * pivot_x + cos * pivot_y);
    let rotation = Transform3 { matrix: m };
    let mut after = entity.clone();
    after.geometry = cad_db::transform_geometry(&entity.geometry, &rotation).expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test rotate", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

fn symmetric_refs() -> [(u128, Option<&'static str>); 3] {
    [
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ]
}

fn symmetric_controller(refs: &[(u128, Option<&str>)]) -> HostController {
    let mut controller = controller_with(symmetric_database());
    select(&mut controller, refs);
    controller
}

fn refuse_symmetric(controller: &mut HostController, refs: &[(u128, Option<&str>)]) -> CadError {
    select(controller, refs);
    symmetric(controller).expect_err("symmetric should refuse")
}

fn assert_symmetric_reference(error: CadError, refs: &[(u128, Option<&str>)]) {
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference")),
        "{refs:?}: {error}"
    );
}

#[test]
fn a_symmetric_mate_mirrors_the_second_face_and_is_idempotent() {
    let mut controller = symmetric_controller(&symmetric_refs());
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Symmetric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        mate.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/1".to_string())
        ]
    );

    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(0.0, 0.0, -10.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    assert!(
        (expected_normal.z - 1.0).abs() < 1e-9,
        "{expected_normal:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "the second anchor mirrors: {second_anchor:?} vs {expected_anchor:?}"
    );
    assert!(
        length(sub(second_normal, expected_normal)) < 1e-9,
        "the second normal mirrors: {second_normal:?} vs {expected_normal:?}"
    );

    // Re-solving the settled pair is a no-op and de-duplicates.
    let again = symmetric(&mut controller).expect("repeat symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled symmetric mate writes nothing"
    );
}

#[test]
fn a_symmetric_mate_keeps_in_plane_motion_and_rotation_about_the_normal_free() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");

    // Sliding the first face in its own plane carries the mirrored second face
    // with it: the mate leaves the pair free to slide in the plane.
    translate_body(&mut controller, 100, p(5.0, -2.0, 0.0));
    let slid = symmetric(&mut controller).expect("slide the pair");
    assert!(
        !slid.objects.is_empty(),
        "the mirrored face follows the first face's in-plane slide"
    );
    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(5.0, -2.0, -10.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "{second_anchor:?} vs {expected_anchor:?}"
    );
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);

    // Rotating the moved face about its own normal leaves the mirrored plane
    // and normal untouched, so the solver does not rotate it back.
    rotate_body_about_z(
        &mut controller,
        101,
        second_anchor.x,
        second_anchor.y,
        std::f64::consts::FRAC_PI_2,
    );
    let rotated = symmetric(&mut controller).expect("rotate about the normal");
    assert!(
        rotated.objects.is_empty(),
        "rotation about the mirrored normal is not constrained"
    );
    let (after_anchor, after_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(after_anchor, second_anchor)) < 1e-9,
        "{after_anchor:?}"
    );
    assert!(
        length(sub(after_normal, second_normal)) < 1e-9,
        "{after_normal:?}"
    );
}

#[test]
fn a_symmetric_mate_accepts_the_symmetry_plane_on_the_first_component() {
    let mut controller = symmetric_controller(&[
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (100, Some("brep:face:0/1")),
    ]);
    symmetric(&mut controller).expect("symmetric mate");
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(
        mate.components,
        vec![EntityId(100), EntityId(101), EntityId(100)]
    );

    // The symmetry plane is A face 1 (z = 20, normal +Z); F1 is A face 0
    // (z = 10, normal -Z), so the mirror is z = 30 with normal +Z.
    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 100, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(0.0, 0.0, 30.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(length(sub(second_anchor, expected_anchor)) < 1e-9);
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);

    // The three-component row (with the plane owner equal to the first
    // component) passes the persisted-table validation and reopens.
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 100]));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-first".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn a_symmetric_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second body off the mirrored position before saving.
    translate_body(&mut controller, 101, p(3.0, 4.0, 2.0));
    let moved = box_plane(&controller, 101, 0).0;
    assert!(length(sub(moved, p(3.0, 4.0, -8.0))) < 1e-9, "{moved:?}");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0", "brep:face:0/1"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Symmetric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );

    let (first_anchor, first_normal) = box_plane(&reopened, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&reopened, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    let (second_anchor, second_normal) = box_plane(&reopened, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "the reopen re-solved the symmetric relation: {second_anchor:?}"
    );
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);
}

#[test]
fn mateflip_refuses_a_symmetric_mate_by_token() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");
    let before = box_plane(&controller, 101, 0);
    let error =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    let after = box_plane(&controller, 101, 0);
    assert!(length(sub(before.0, after.0)) < 1e-9);
    assert!(length(sub(before.1, after.1)) < 1e-9);
}

#[test]
fn symmetric_refuses_other_reference_shapes_by_name() {
    let mut controller = controller_with(symmetric_database());

    // Two face references are not enough.
    let two = [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))];
    let error = refuse_symmetric(&mut controller, &two);
    assert_symmetric_reference(error, &two);
    assert!(controller.session.assembly_mates.is_empty());

    // A whole body among the references.
    let whole_body = [
        (100, None),
        (101, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &whole_body);
    assert_symmetric_reference(error, &whole_body);

    // A cylindrical face contributes an axis, never a planar face.
    let axis = [
        (100, Some("brep:face:0/0")),
        (103, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &axis);
    assert_symmetric_reference(error, &axis);

    // A mesh edge is not a planar face.
    let edge_key = cad_domain::mesh_edge_key(p(2.0, 3.0, 0.0), p(12.0, 3.0, 0.0));
    let edge = [
        (100, Some("brep:face:0/0")),
        (101, Some(edge_key.as_str())),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &edge);
    assert_symmetric_reference(error, &edge);

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (101, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &plane_on_second);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference") && message.contains("moved second component")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Whole INSERT components: two, and three (the count matches but the
    // references are not faces).
    let mut components = controller_with(component_database());
    let two_components = [(30, None), (31, None)];
    let error = refuse_symmetric(&mut components, &two_components);
    assert_symmetric_reference(error, &two_components);
    let three_components = [(30, None), (31, None), (32, None)];
    let error = refuse_symmetric(&mut components, &three_components);
    assert_symmetric_reference(error, &three_components);
    assert!(components.session.assembly_mates.is_empty());

    // A mix of faces and a whole component.
    let mixed = [
        (100, Some("brep:face:0/0")),
        (101, None),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &mixed);
    assert_symmetric_reference(error, &mixed);
    assert!(controller.session.assembly_mates.is_empty());
}

#[test]
fn symmetric_refuses_a_scalar_and_viewer_mode() {
    let mut controller = symmetric_controller(&symmetric_refs());
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Symmetric,
            value: Some(5.0),
        }),
    )
    .expect_err("a scalar");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.value")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = symmetric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
