//! Symmetric mates between two linear references (mesh edges and/or
//! cylindrical face axes) across a planar symmetry face: the second line is
//! rotated to the nearer mirrored direction and translated perpendicular onto
//! the mirrored first line, free along the line. Every edge/axis combination
//! and an oblique plane are covered; settled re-solves and snapshot reopen are
//! no-ops at the fixed point; `MATEFLIP` and mixed, non-face, spherical-centre,
//! whole-component, wrong-count and moved-owner references refuse under
//! `assembly.mate.symmetric_reference` without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
    Transform3,
};

type Line = (Point3, Point3);

/// `brep:face:0/0` is face 0 of every axis body (a cylinder axis), of every
/// plane body (the planar face) and of the sphere body (its centre).
const CYL: &str = "brep:face:0/0";
const PLANE: &str = "brep:face:0/0";
const CENTER: &str = "brep:face:0/0";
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

/// One solid body whose face 0 is a cylinder along `axis` and face 1 is a
/// plane. The cylinder axis resolves to a linear `Axis` reference.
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
/// the `0:1` edge runs from `start` to `end`, so its supporting line has
/// midpoint `(start+end)/2` and unit direction `unit(end-start)`.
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

/// One solid body whose face 0 is a sphere centred at `center` (resolves to a
/// directionless `Center` reference, never linear or planar).
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let c = p(center[0], center[1], center[2]);
    let faces = vec![BrepFace {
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
    }];
    body(
        id,
        faces,
        vec![c, add(c, p(radius, 0.0, 0.0)), add(c, p(0.0, radius, 0.0))],
    )
}

/// Fixture bodies:
/// - 100: cylinder axis X through (0, 0, 6) (the fixed first axis)
/// - 101: cylinder axis X through (3, 0, 10) (translation-only second axis)
/// - 103: cylinder axis Y through (3, 0, 10) (second axis needing a rotation)
/// - 102: symmetry plane z = 0 (normal +Z)
/// - 104: oblique symmetry plane x + z = 0 (normal (1, 0, 1)/sqrt 2)
/// - 105: plane face z = 10 (normal +Z) for the face/face/plane regression
/// - 106: plane face z = -2 (normal +Z) for the moved face
/// - 200: mesh edge 0:1 along +X through (0, 0, 6), anchor (5, 0, 6)
/// - 201: mesh edge 0:1 along -Y through (3, 0, 10), anchor (3, 5, 10)
///   (the second edge needs a rotation onto the mirrored +X line)
/// - 202: mesh edge 0:1 along +X through (0, 0, 10), anchor (3, 0, 10)
/// - 203: sphere centre at the origin (a `Center` reference)
fn database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    let bodies = vec![
        axis_body(100, [0.0, 0.0, 6.0], [1.0, 0.0, 0.0]),
        axis_body(101, [3.0, 0.0, 10.0], [1.0, 0.0, 0.0]),
        axis_body(103, [3.0, 0.0, 10.0], [0.0, 1.0, 0.0]),
        plane_body(102, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        plane_body(104, [0.0, 0.0, 0.0], [1.0, 0.0, 1.0]),
        plane_body(105, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0]),
        plane_body(106, [0.0, 0.0, -2.0], [0.0, 0.0, 1.0]),
        edge_body(200, p(0.0, 0.0, 6.0), p(10.0, 0.0, 6.0), p(0.0, 1.0, 0.0)),
        edge_body(201, p(3.0, 10.0, 10.0), p(3.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(202, p(0.0, 0.0, 10.0), p(6.0, 0.0, 10.0), p(0.0, 1.0, 0.0)),
        sphere_body(203, [0.0, 0.0, 0.0], 3.0),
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

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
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

/// The world anchor and unit direction of face 0's cylinder axis.
fn body_axis(controller: &HostController, id: u128) -> Line {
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
        .expect("face 0");
    let BrepSurface::Cylinder { origin, axis, .. } = &face.surface else {
        panic!("face 0 is not a cylinder");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
    )
}

/// The world anchor (edge midpoint) and unit direction of the body's `0:1`
/// mesh edge, read from the current display mesh vertices.
fn body_edge(controller: &HostController, id: u128) -> Line {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let mesh = &body.display.mesh;
    let (start, end) = (mesh.vertices[0], mesh.vertices[1]);
    let anchor = Point3 {
        x: (start.x + end.x) * 0.5,
        y: (start.y + end.y) * 0.5,
        z: (start.z + end.z) * 0.5,
    };
    (anchor, unit(sub(end, start)))
}

/// The world anchor and unit normal of face 0's plane.
fn body_plane(controller: &HostController, id: u128) -> Line {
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
        .expect("face 0");
    let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
        panic!("face 0 is not a plane");
    };
    let normal = if face.reversed {
        p(-normal.x, -normal.y, -normal.z)
    } else {
        *normal
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(normal)),
    )
}

/// The world line of a body: its axis, its mesh edge or its plane face.
fn body_line(controller: &HostController, id: u128) -> Line {
    match id {
        100 | 101 | 103 => body_axis(controller, id),
        200..=202 => body_edge(controller, id),
        _ => body_plane(controller, id),
    }
}

fn assert_line_same(actual: Line, expected: Line, label: &str) {
    approx_point(actual.0, expected.0, label);
    approx(dot(actual.1, expected.1), 1.0, label);
}

/// The mirror of `line` (anchor and unit direction) across the plane through
/// `plane_anchor` with unit `plane_normal`.
fn mirror_line(line: Line, plane_anchor: Point3, plane_normal: Point3) -> Line {
    let signed_point = dot(sub(line.0, plane_anchor), plane_normal);
    let anchor = sub(line.0, scale(plane_normal, 2.0 * signed_point));
    let signed_direction = dot(line.1, plane_normal);
    let direction = unit(sub(line.1, scale(plane_normal, 2.0 * signed_direction)));
    (anchor, direction)
}

/// Two unit lines are collinear when their directions cross to zero and the
/// vector between their anchors has no perpendicular component.
fn assert_collinear(actual: Line, expected: Line, label: &str) {
    approx(
        length(cross(actual.1, expected.1)),
        0.0,
        &format!("{label}: directions"),
    );
    approx(
        dot(actual.1, expected.1).abs(),
        1.0,
        &format!("{label}: unit directions"),
    );
    approx(
        length(cross(sub(actual.0, expected.0), expected.1)),
        0.0,
        &format!("{label}: anchors share the line"),
    );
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
fn axis_axis_symmetric_mirrors_the_second_axis_and_is_idempotent() {
    let mut controller = controller_with(database());
    let first_before = body_axis(&controller, 100);
    let plane_before = body_plane(&controller, 102);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CYL)), (101, Some(CYL)), (102, Some(PLANE))],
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
            Some(CYL.to_string()),
            Some(CYL.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved = body_axis(&controller, 101);
    assert_collinear(moved, expected, "the second axis mirrors across z = 0");
    // The initial direction +X is already parallel to the mirror of +X, so the
    // second axis only translates: z = -6 and it is still parallel to +X.
    approx_point(
        moved.0,
        p(3.0, 0.0, -6.0),
        "the second axis anchor lands on the mirrored line",
    );
    approx(dot(moved.1, p(1.0, 0.0, 0.0)), 1.0, "direction stays +X");
    assert_line_same(
        first_before,
        body_axis(&controller, 100),
        "the first axis component stays put",
    );
    assert_line_same(
        plane_before,
        body_plane(&controller, 102),
        "the symmetry plane component stays put",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // A second cycle with a tilted second axis (Y) must rotate as well as
    // translate it onto the same mirrored line.
    let first_settled = body_axis(&controller, 101);
    select(
        &mut controller,
        &[(100, Some(CYL)), (103, Some(CYL)), (102, Some(PLANE))],
    );
    let rotated_outcome = symmetric(&mut controller).expect("rotating symmetric mate");
    assert_eq!(
        rotated_outcome.objects.len(),
        1,
        "only the second body moves"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    let rotated = body_axis(&controller, 103);
    assert_collinear(rotated, expected, "the tilted second axis mirrors too");
    approx_point(rotated.0, p(3.0, 0.0, -6.0), "rotated anchor lands on it");
    approx(
        dot(rotated.1, p(1.0, 0.0, 0.0)),
        1.0,
        "the Y direction rotates onto the mirrored +X",
    );
    assert_eq!(
        undo_depth(&controller),
        depth_before + 2,
        "the second solve is one more undo step"
    );
    assert_line_same(
        first_settled,
        body_axis(&controller, 101),
        "the first symmetric pair stays put",
    );

    // Re-solving settled pairs writes nothing and de-duplicates.
    let depth_settled = undo_depth(&controller);
    let again = symmetric(&mut controller).expect("repeat symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled symmetric mate writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(undo_depth(&controller), depth_settled);

    // `MATEFLIP` refuses a symmetric row without writing.
    let before_flip = body_axis(&controller, 103);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert!(!controller.session.assembly_mates[1].flipped);
    assert_line_same(
        before_flip,
        body_axis(&controller, 103),
        "a refused flip writes nothing",
    );
    assert_eq!(undo_depth(&controller), depth_settled);
}

#[test]
fn edge_edge_symmetric_rotates_and_translates_the_second_edge() {
    let mut controller = controller_with(database());
    let first_before = body_edge(&controller, 200);
    let plane_before = body_plane(&controller, 102);
    let depth_before = undo_depth(&controller);
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 5.0, 10.0),
        "the initial second edge anchor",
    );

    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("edge symmetric mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Symmetric);
    assert_eq!(row.value, None);
    assert_eq!(
        row.components,
        vec![EntityId(200), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected = mirror_line(body_edge(&controller, 200), plane_anchor, plane_normal);
    let moved = body_edge(&controller, 201);
    assert_collinear(moved, expected, "the second edge mirrors across z = 0");
    approx_point(
        moved.0,
        p(3.0, 0.0, -6.0),
        "the rotated and translated anchor lands on the mirrored line",
    );
    approx(
        dot(moved.1, p(1.0, 0.0, 0.0)),
        1.0,
        "the -Y edge direction rotates onto the mirrored +X",
    );
    assert_line_same(
        first_before,
        body_edge(&controller, 200),
        "the first edge component keeps its placement",
    );
    assert_line_same(
        plane_before,
        body_plane(&controller, 102),
        "the symmetry plane component keeps its placement",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let again = symmetric(&mut controller).expect("repeat edge symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled edge mate writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let before_flip = body_edge(&controller, 201);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_line_same(
        before_flip,
        body_edge(&controller, 201),
        "a refused flip leaves the edge where the mate put it",
    );
}

#[test]
fn edge_axis_and_axis_edge_symmetric_pairs_both_work() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);

    // Edge first, axis second.
    select(
        &mut controller,
        &[(200, Some(EDGE)), (101, Some(CYL)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("edge/axis symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(
        row.components,
        vec![EntityId(200), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(CYL.to_string()),
            Some(PLANE.to_string())
        ]
    );
    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected_edge_first = mirror_line(body_edge(&controller, 200), plane_anchor, plane_normal);
    assert_collinear(
        body_axis(&controller, 101),
        expected_edge_first,
        "the second axis mirrors the first edge's line",
    );
    approx(
        dot(body_axis(&controller, 101).1, expected_edge_first.1),
        1.0,
        "the axis direction stays +X",
    );

    // Axis first, edge second (the tilted edge needs a rotation).
    let axis_settled = body_axis(&controller, 101);
    select(
        &mut controller,
        &[(100, Some(CYL)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("axis/edge symmetric");
    assert_eq!(outcome.objects.len(), 1, "only the second edge body moves");
    assert_eq!(controller.session.assembly_mates.len(), 2);
    let row = &controller.session.assembly_mates[1];
    assert_eq!(
        row.components,
        vec![EntityId(100), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(CYL.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );
    let expected_axis_first = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved_edge = body_edge(&controller, 201);
    assert_collinear(
        moved_edge,
        expected_axis_first,
        "the second edge mirrors the first axis's line",
    );
    approx_point(
        moved_edge.0,
        p(3.0, 0.0, -6.0),
        "the rotated edge anchor lands on the mirrored axis line",
    );
    assert_line_same(
        axis_settled,
        body_axis(&controller, 101),
        "the first symmetric pair stays put when the second mate solves",
    );
    assert_eq!(
        undo_depth(&controller),
        depth_before + 2,
        "each applied mate is one undo step"
    );

    let depth_settled = undo_depth(&controller);
    let again = symmetric(&mut controller).expect("repeat mixed symmetric");
    assert!(
        again.objects.is_empty(),
        "settled mixed pairs write nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(undo_depth(&controller), depth_settled);
}

#[test]
fn oblique_symmetry_plane_mirrors_linear_references() {
    // Axis/axis across x + z = 0: the first axis (X through (0,0,6)) mirrors
    // to the Z direction through (-6, 0, 0).
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some(CYL)), (101, Some(CYL)), (104, Some(PLANE))],
    );
    symmetric(&mut controller).expect("oblique axis symmetric");
    let (plane_anchor, plane_normal) = body_plane(&controller, 104);
    let expected = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved = body_axis(&controller, 101);
    assert_collinear(moved, expected, "the axis mirrors across x + z = 0");
    approx(
        dot(moved.1, p(0.0, 0.0, -1.0)).abs(),
        1.0,
        "the X direction mirrors to the Z direction",
    );

    // Edge/edge across the same oblique plane: the first edge anchor (5, 0, 6)
    // is 11/sqrt2 from x + z = 0, so reflecting twice along the normal
    // (1, 0, 1)/sqrt2 subtracts 11 from x and z: the anchor becomes (-6, 0, -5).
    let mut edges = controller_with(database());
    select(
        &mut edges,
        &[(200, Some(EDGE)), (202, Some(EDGE)), (104, Some(PLANE))],
    );
    symmetric(&mut edges).expect("oblique edge symmetric");
    let (plane_anchor, plane_normal) = body_plane(&edges, 104);
    let expected = mirror_line(body_edge(&edges, 200), plane_anchor, plane_normal);
    let moved = body_edge(&edges, 202);
    assert_collinear(moved, expected, "the edge mirrors across x + z = 0");
    approx_point(
        expected.0,
        p(-6.0, 0.0, -5.0),
        "the mirror anchor of (5, 0, 6)",
    );
    approx_point(expected.1, p(0.0, 0.0, -1.0), "the mirror direction of +X");
    // Re-solving the settled oblique pair writes nothing and keeps the edge.
    assert_eq!(edges.session.assembly_mates.len(), 1);
    let before = body_edge(&edges, 202);
    let again = symmetric(&mut edges).expect("repeat oblique edge symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled oblique pair writes nothing"
    );
    assert_line_same(
        before,
        body_edge(&edges, 202),
        "a settled oblique pair keeps the second edge",
    );
}

#[test]
fn symmetric_linear_refuses_mixed_and_non_face_references_without_writing() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);
    let placements: Vec<(u128, Line)> = [100u128, 101, 102, 104, 105, 106, 200, 201, 202]
        .into_iter()
        .map(|id| (id, body_line(&controller, id)))
        .collect();

    // Mixed face/linear pairs, a non-face third reference, spherical centres,
    // wrong reference counts and whole components all refuse by name.
    let cases: &[&[(u128, Option<&str>)]] = &[
        &[(105, Some(PLANE)), (202, Some(EDGE)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (106, Some(PLANE)), (102, Some(PLANE))],
        &[(100, Some(CYL)), (106, Some(PLANE)), (102, Some(PLANE))],
        &[(100, Some(CYL)), (101, Some(CYL)), (200, Some(EDGE))],
        &[(200, Some(EDGE)), (201, Some(EDGE)), (100, Some(CYL))],
        &[(100, Some(CYL)), (101, Some(CYL)), (203, Some(CENTER))],
        &[(203, Some(CENTER)), (200, Some(EDGE)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (203, Some(CENTER)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (201, Some(EDGE))],
        &[
            (100, Some(CYL)),
            (101, Some(CYL)),
            (102, Some(PLANE)),
            (104, Some(PLANE)),
        ],
        &[(200, Some(EDGE)), (102, None), (100, Some(CYL))],
        &[(105, None), (106, None), (102, None)],
    ];
    for refs in cases {
        let error = refuse_symmetric(&mut controller, refs);
        assert_symmetric_reference(error, refs);
    }

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (200, Some(EDGE)),
        (101, Some(CYL)),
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
        assert_line_same(
            before,
            body_line(&controller, id),
            &format!("body {id} was not moved by a refused symmetric mate"),
        );
    }
}

#[test]
fn symmetric_linear_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second edge body off the mirrored line before saving.
    translate_body(&mut controller, 201, p(3.0, 4.0, 2.0));
    let moved_anchor = body_edge(&controller, 201).0;
    assert!(
        length(sub(moved_anchor, p(6.0, 4.0, -4.0))) < 1e-9,
        "{moved_anchor:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([200, 201, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!([
            "mesh:edge-vertices:0:1",
            "mesh:edge-vertices:0:1",
            "brep:face:0/0"
        ])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-linear".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Symmetric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.components,
        vec![EntityId(200), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        mate.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );

    // The reopen re-solved the relation: the second edge is back on the mirror
    // of the first edge across z = 0.
    let (plane_anchor, plane_normal) = body_plane(&reopened, 102);
    let expected = mirror_line(body_edge(&reopened, 200), plane_anchor, plane_normal);
    assert_collinear(
        body_edge(&reopened, 201),
        expected,
        "the reopen re-solved the symmetric linear relation",
    );
    approx_point(
        body_edge(&reopened, 201).0,
        p(6.0, 0.0, -6.0),
        "the re-solved second edge is on the mirrored line",
    );

    // Re-solving the reopened pair is a no-op and keeps the row.
    select(
        &mut reopened,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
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
