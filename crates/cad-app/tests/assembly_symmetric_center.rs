//! Symmetric mates between two spherical B-rep face centres across a planar
//! symmetry face: the second sphere's centre is translated onto the mirror of
//! the first centre (`reflect(a) = a - n * (2 * dot(a - p, n))`), so only the
//! second component translates and never rotates. A settled pair (the second
//! centre already at the mirror) writes nothing, repeated solves and snapshot
//! reopen re-solve as no-ops, `MATEFLIP` refuses the row
//! (`mateflip.unsupported_kind: symmetric`) without writing, and mixed
//! centre/linear/face pairs, a non-face symmetry reference, a symmetry plane
//! owned by the moved second component, wrong reference counts, a scalar and
//! viewer mode are refused by name without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
    Transform3,
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);

/// `brep:face:0/0` is face 0 of every sphere body (its centre), of every plane
/// body (the planar face) and of the cylinder body (its axis).
const CENTER: &str = "brep:face:0/0";
const PLANE: &str = "brep:face:0/0";
const CYL: &str = "brep:face:0/0";
/// Canonical persisted key of a mesh body's first triangle edge (0 -> 1).
const EDGE: &str = "mesh:edge-vertices:0:1";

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

fn approx(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{label}: got {actual}, wanted {expected}"
    );
}

fn approx_point(actual: Point3, expected: Point3, label: &str) {
    approx(actual.x, expected.x, label);
    approx(actual.y, expected.y, label);
    approx(actual.z, expected.z, label);
}

fn planar_face(id: u32, origin: Point3, normal: Point3, u_dir: Point3) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: Vec::new(),
        tolerance: None,
        domain: None,
    }
}

fn body(id: u128, faces: Vec<BrepFace>, vertices: Vec<Point3>) -> DbEntity {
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

/// One solid body whose face 0 is a sphere centred at `center` and face 1 is
/// a plane through that centre (so the symmetry-plane-owner refusal can name
/// a face of the moved second component).
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let c = p(center[0], center[1], center[2]);
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Sphere {
                center: c,
                radius,
                u_dir: p(1.0, 0.0, 0.0),
                pole: p(0.0, 0.0, 1.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, c, p(0.0, 0.0, 1.0), p(1.0, 0.0, 0.0)),
    ];
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is the plane through `origin` with unit normal.
fn plane_body(id: u128, origin: [f64; 3], normal: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let n = unit(p(normal[0], normal[1], normal[2]));
    let helper = if n.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(n, helper));
    let vertices = vec![o, add(o, u), add(o, n)];
    body(id, vec![planar_face(0, o, n, u)], vertices)
}

/// One solid body whose face 0 is a cylinder along `axis` (a linear `Axis`
/// reference) and face 1 is a plane.
fn axis_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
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
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    body(
        id,
        faces,
        vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))],
    )
}

/// One solid body (one planar face) whose display mesh is a single triangle;
/// the `0:1` edge runs from `start` to `end`.
fn edge_body(id: u128, start: Point3, end: Point3, side: Point3) -> DbEntity {
    let u = unit(sub(end, start));
    let normal = unit(cross(u, side));
    let third = add(start, side);
    body(
        id,
        vec![planar_face(0, start, normal, u)],
        vec![start, end, third],
    )
}

/// Fixture bodies:
/// - 100: sphere A centred at `first_center` (radius 3, face 1 plane)
/// - 101: sphere B centred at `second_center` (radius 2, face 1 plane)
/// - 102: symmetry plane z = 0 (normal +Z)
/// - 103: cylinder axis X through (0, 0, 6) (a linear `Axis` reference)
/// - 104: oblique symmetry plane x + z = 0 (normal (1, 0, 1)/sqrt 2)
/// - 105: plane face z = 10 (normal +Z)
/// - 200: mesh edge 0:1 along +X from (0, 0, 6) to (10, 0, 6)
fn database(first_center: [f64; 3], second_center: [f64; 3]) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    let bodies = vec![
        sphere_body(100, first_center, 3.0),
        sphere_body(101, second_center, 2.0),
        plane_body(102, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        axis_body(103, [0.0, 0.0, 6.0], [1.0, 0.0, 0.0]),
        plane_body(104, [0.0, 0.0, 0.0], [1.0, 0.0, 1.0]),
        plane_body(105, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0]),
        edge_body(200, p(0.0, 0.0, 6.0), p(10.0, 0.0, 6.0), p(0.0, 1.0, 0.0)),
    ];
    for entity in bodies {
        builder.insert_entity(entity).expect("body");
    }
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

fn controller_with(first_center: [f64; 3], second_center: [f64; 3]) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, database(first_center, second_center));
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

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
}

fn undo(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::Undo, CommandPayload::None)
}

fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

/// The world centre and placement-scaled radius of face 0's sphere.
fn sphere_face(controller: &HostController, id: u128) -> (Point3, f64) {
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
        .find(|face| face.id == 0)
        .expect("sphere face");
    let BrepSurface::Sphere { center, radius, .. } = &face.surface else {
        panic!("face 0 is not a sphere");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*center),
        radius.abs() * placement.scale.abs(),
    )
}

/// The world anchor and unit normal of a planar face.
fn plane_face(controller: &HostController, id: u128, face_id: u32) -> (Point3, Point3) {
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

/// The exact B-rep placement matrix, translation and scale of a body.
fn body_placement(controller: &HostController, id: u128) -> BodyPlacement {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("not an exact body");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (placement.matrix, placement.translation, placement.scale)
}

fn assert_same_matrix(before: &[[f64; 3]; 3], after: &[[f64; 3]; 3], label: &str) {
    for row in 0..3 {
        for column in 0..3 {
            approx(before[row][column], after[row][column], label);
        }
    }
}

fn assert_same_placement(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    assert_same_matrix(&before.0, &after.0, label);
    approx_point(before.1, after.1, label);
    approx(before.2, after.2, label);
}

/// The mirror of `point` across the plane through `plane_anchor` with unit
/// `plane_normal`: `point - plane_normal * (2 * dot(point - plane_anchor, plane_normal))`.
fn mirror_point(point: Point3, plane_anchor: Point3, plane_normal: Point3) -> Point3 {
    let signed = dot(sub(point, plane_anchor), plane_normal);
    sub(point, scale(plane_normal, 2.0 * signed))
}

fn centre_distance(controller: &HostController, first: u128, second: u128) -> f64 {
    let (first_center, _) = sphere_face(controller, first);
    let (second_center, _) = sphere_face(controller, second);
    length(sub(second_center, first_center))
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
fn center_center_plane_mirrors_the_second_center_and_is_idempotent() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    let first_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 102);
    let second_before = body_placement(&controller, 101);
    approx_point(
        sphere_face(&controller, 100).0,
        p(0.0, 0.0, 6.0),
        "initial A",
    );
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "initial B",
    );
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Symmetric);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(CENTER.to_string()),
            Some(CENTER.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = plane_face(&controller, 102, 0);
    let expected = mirror_point(sphere_face(&controller, 100).0, plane_anchor, plane_normal);
    approx_point(expected, p(0.0, 0.0, -6.0), "the mirror of A's centre");
    approx_point(
        sphere_face(&controller, 101).0,
        expected,
        "B's centre lands on the mirror of A's centre",
    );
    approx(
        centre_distance(&controller, 100, 101),
        12.0,
        "the mirrored centres are 12 apart",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere component stays put",
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 102),
        "the symmetry plane component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a centre mirror only translates the second component",
    );
    approx(second_after.2, second_before.2, "the scale is unchanged");
    approx_point(
        sub(second_after.1, second_before.1),
        p(-3.0, 0.0, -16.0),
        "the second placement moves by (-3, 0, -16)",
    );
    approx(
        sphere_face(&controller, 101).1,
        2.0,
        "the second sphere radius is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = symmetric(&mut controller).expect("settled symmetric");
    assert!(
        settled.objects.is_empty(),
        "a settled centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // `MATEFLIP` refuses a symmetric row without writing.
    let before_flip = body_placement(&controller, 101);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_same_placement(
        &before_flip,
        &body_placement(&controller, 101),
        "a refused flip writes nothing",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Undo restores the geometry; the session mate row is not part of the undo
    // record (matching MATE/DELMATE).
    undo(&mut controller).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before);
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "undo restores B to (3, 0, 10)",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "undo restores the second placement",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn oblique_symmetry_plane_mirrors_spherical_centres() {
    let mut controller = controller_with([5.0, 0.0, 6.0], [0.0, 0.0, 0.0]);
    let first_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 104);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (104, Some(PLANE))],
    );
    symmetric(&mut controller).expect("oblique symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);

    let (plane_anchor, plane_normal) = plane_face(&controller, 104, 0);
    let expected = mirror_point(sphere_face(&controller, 100).0, plane_anchor, plane_normal);
    // The mirror of (5, 0, 6) across x + z = 0 is (-6, 0, -5).
    approx_point(
        expected,
        p(-6.0, 0.0, -5.0),
        "the mirror of (5, 0, 6) across x + z = 0",
    );
    approx_point(
        sphere_face(&controller, 101).0,
        expected,
        "B's centre lands on the oblique mirror of A's centre",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere component stays put",
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 104),
        "the oblique symmetry plane component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "the oblique mirror only translates the second component",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-6.0, 0.0, -5.0),
        "the second placement moves by (-6, 0, -5)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let again = symmetric(&mut controller).expect("settled oblique symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled oblique centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);
}

#[test]
fn centres_already_mirrored_write_nothing() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [0.0, 0.0, -6.0]);
    let before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(
        outcome.objects.is_empty(),
        "an already-mirrored centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before,
        &body_placement(&controller, 101),
        "B stays on the mirror of A",
    );

    // Repeating the same selection is still a no-op and de-duplicates.
    let again = symmetric(&mut controller).expect("repeat settled symmetric");
    assert!(again.objects.is_empty());
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before);
}

#[test]
fn symmetric_center_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second sphere off the mirrored point before saving.
    translate_body(&mut controller, 101, p(3.0, 4.0, 2.0));
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 4.0, -4.0),
        "B moved off the mirror before saving",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-center".into()),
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
    assert_eq!(
        mate.sub_elements,
        vec![
            Some(CENTER.to_string()),
            Some(CENTER.to_string()),
            Some(PLANE.to_string())
        ]
    );

    // The reopen re-solved the relation: the second centre is back on the
    // mirror of the first centre across z = 0.
    let (plane_anchor, plane_normal) = plane_face(&reopened, 102, 0);
    let expected = mirror_point(sphere_face(&reopened, 100).0, plane_anchor, plane_normal);
    approx_point(
        sphere_face(&reopened, 101).0,
        expected,
        "the reopen re-solved the centre relation",
    );
    approx_point(
        sphere_face(&reopened, 101).0,
        p(0.0, 0.0, -6.0),
        "B is back at the mirror of A",
    );

    // Re-solving the reopened pair is a no-op and keeps the row.
    select(
        &mut reopened,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let depth = undo_depth(&reopened);
    let again = symmetric(&mut reopened).expect("settled reopened symmetric");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn symmetric_center_refuses_mixed_and_non_face_references_without_writing() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    let depth_before = undo_depth(&controller);
    let placements: Vec<(u128, BodyPlacement)> = [100u128, 101, 102, 103, 104, 105, 200]
        .into_iter()
        .map(|id| (id, body_placement(&controller, id)))
        .collect();

    // Mixed centre/linear/face pairs, non-face third references, wrong
    // reference counts and whole components all refuse by name.
    let cases: &[&[(u128, Option<&str>)]] = &[
        &[(100, Some(CENTER)), (103, Some(CYL)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (200, Some(EDGE)), (102, Some(PLANE))],
        &[(103, Some(CYL)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (105, Some(PLANE)), (102, Some(PLANE))],
        &[(105, Some(PLANE)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (200, Some(EDGE))],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (103, Some(CYL))],
        &[(100, Some(CENTER)), (101, Some(CENTER))],
        &[
            (100, Some(CENTER)),
            (101, Some(CENTER)),
            (102, Some(PLANE)),
            (104, Some(PLANE)),
        ],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, None)],
    ];
    for refs in cases {
        let error = refuse_symmetric(&mut controller, refs);
        assert_symmetric_reference(error, refs);
    }

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (100, Some(CENTER)),
        (101, Some(CENTER)),
        (101, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &plane_on_second);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference") && message.contains("moved second component")),
        "{error}"
    );

    // Nothing was recorded or moved by any refusal.
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    for (id, before) in placements {
        assert_same_placement(
            &before,
            &body_placement(&controller, id),
            &format!("body {id} was not moved by a refused symmetric mate"),
        );
    }
}

#[test]
fn symmetric_center_refuses_a_scalar_and_viewer_mode() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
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
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "a refused scalar writes nothing",
    );

    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = symmetric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "viewer mode writes nothing",
    );
}
