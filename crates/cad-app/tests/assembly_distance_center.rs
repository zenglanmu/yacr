//! Distance mates between two spherical B-rep face centres: each sphere
//! contributes its placement-mapped centre, so `MATE DISTANCE <value>`
//! translates the second component only, along the current centre-to-centre
//! line, until the centre distance is the value (coincident centres separate
//! along `+X` deterministically). There is no second side for a point-point
//! distance, so `MATEFLIP` refuses the row without writing. A settled pair is
//! a no-op and a saved row re-solves to the same distance on reopen.
//! Axis/centre and edge/centre (and every other mixed) pairs stay refused
//! under `assembly.mate.distance_reference`.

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
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);

const FACE: &str = "brep:face:0/0";
const EDGE: &str = "mesh:edge-vertices:0:1";

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit(v: Point3) -> Point3 {
    let len = length(v);
    p(v.x / len, v.y / len, v.z / len)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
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

/// One solid body whose face 0 is a sphere centred at `center` with `radius`.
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
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is a cylinder along `axis` (radius 3); its
/// mesh vertices also provide the `mesh:edge-vertices:0:1` edge reference.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let faces = vec![BrepFace {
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
    }];
    let vertices = vec![
        o,
        p(o.x + ax.x * 10.0, o.y + ax.y * 10.0, o.z + ax.z * 10.0),
        p(o.x + u.x * 5.0, o.y + u.y * 5.0, o.z + u.z * 5.0),
    ];
    body(id, faces, vertices)
}

/// Two sphere bodies (ids 100 and 101) at the requested centres and radii.
fn sphere_pair_database(
    first_center: [f64; 3],
    first_radius: f64,
    second_center: [f64; 3],
    second_radius: f64,
) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(sphere_body(100, first_center, first_radius))
        .expect("sphere A");
    builder
        .insert_entity(sphere_body(101, second_center, second_radius))
        .expect("sphere B");
    builder.finish().expect("database")
}

/// Sphere A (id 100) and cylinder C (id 102): the axis/centre and
/// edge/centre refusals leave both bodies untouched.
fn refusal_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(sphere_body(100, [0.0, 0.0, 0.0], 3.0))
        .expect("sphere A");
    builder
        .insert_entity(cylinder_body(102, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder C");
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

fn mate(
    controller: &mut HostController,
    kind: MateKind,
    value: Option<f64>,
) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec { kind, value }),
    )
}

fn distance(controller: &mut HostController, value: f64) -> Result<CommandOutcome, CadError> {
    mate(controller, MateKind::Distance, Some(value))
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

fn centre_distance(controller: &HostController, first: u128, second: u128) -> f64 {
    let (first_center, _) = sphere_face(controller, first);
    let (second_center, _) = sphere_face(controller, second);
    length(sub(second_center, first_center))
}

#[test]
fn two_sphere_centres_become_the_requested_distance_and_refuse_mateflip_and_undo() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 8.0],
        2.0,
    ));
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    approx_point(
        sphere_face(&controller, 100).0,
        p(0.0, 0.0, 0.0),
        "initial A",
    );
    approx_point(
        sphere_face(&controller, 101).0,
        p(0.0, 0.0, 8.0),
        "initial B",
    );
    approx(
        centre_distance(&controller, 100, 101),
        8.0,
        "initial centre distance",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );

    // The second centre moves along the centre line (-Z) from z = 8 to z = 5;
    // the first sphere stays put and only translation is applied.
    approx_point(
        sphere_face(&controller, 101).0,
        p(0.0, 0.0, 5.0),
        "B centre moves to z = 5",
    );
    approx(
        centre_distance(&controller, 100, 101),
        5.0,
        "centre distance = 5",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a centre distance only translates the second component",
    );
    assert_same_matrix(
        &second_before.0,
        &body_placement(&controller, 101).0,
        "the orientation is unchanged",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, 0.0, -3.0),
        "the second placement moves by (0, 0, -3)",
    );
    approx(second_after.2, second_before.2, "the scale is unchanged");
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "a settled centre/centre distance is a no-op"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // A point-point distance has no other side: MATEFLIP refuses the row
    // without toggling its flag or writing.
    let before_flip = body_placement(&controller, 101);
    let error = mateflip(&mut controller).expect_err("two centres have no other side");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last distance mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(
        undo_depth(&controller),
        depth_before + 1,
        "refused flip writes nothing"
    );
    assert_same_placement(
        &before_flip,
        &body_placement(&controller, 101),
        "the second component is unchanged by the refused flip",
    );
    approx(
        centre_distance(&controller, 100, 101),
        5.0,
        "the centre distance is still 5",
    );

    // Undo restores the geometry; the session mate row is not part of the undo
    // record (matching MATE/DELMATE).
    undo(&mut controller).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before);
    approx_point(
        sphere_face(&controller, 101).0,
        p(0.0, 0.0, 8.0),
        "undo restores B to z = 8",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "undo restores the placement",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn a_centre_distance_along_an_arbitrary_direction_keeps_the_line() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        1.0,
        [6.0, 0.0, 8.0],
        2.0,
    ));
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    approx(centre_distance(&controller, 100, 101), 10.0, "initial 10");

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));

    // The separation direction (0.6, 0, 0.8) is kept; B stops at 4 from A.
    approx_point(
        sphere_face(&controller, 101).0,
        p(2.4, 0.0, 3.2),
        "B moves along the centre line to distance 4",
    );
    approx(
        centre_distance(&controller, 100, 101),
        4.0,
        "centre distance = 4",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "only translation, no rotation",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-3.6, 0.0, -4.8),
        "the second placement moves by (-3.6, 0, -4.8)",
    );
    approx(second_after.2, second_before.2, "the scale is unchanged");
    let settled = distance(&mut controller, 4.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "the settled pair writes nothing"
    );
}

#[test]
fn coincident_centres_separate_along_plus_x_and_zero_distance_is_a_no_op() {
    // Coincident centres have no direction yet: the deterministic +X offset
    // separates the second centre to the requested distance.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        1.0,
        [0.0, 0.0, 0.0],
        1.0,
    ));
    let second_before = body_placement(&controller, 101);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 0.0),
        "B separates along +X to x = 3",
    );
    approx_point(
        sphere_face(&controller, 100).0,
        p(0.0, 0.0, 0.0),
        "A stays at the origin",
    );
    approx(
        centre_distance(&controller, 100, 101),
        3.0,
        "centre distance = 3",
    );
    assert_same_matrix(
        &second_before.0,
        &body_placement(&controller, 101).0,
        "only translation, no rotation",
    );
    approx_point(
        sub(body_placement(&controller, 101).1, second_before.1),
        p(3.0, 0.0, 0.0),
        "the second placement moves by (3, 0, 0)",
    );
    let settled = distance(&mut controller, 3.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "the settled pair writes nothing"
    );

    // A zero distance between coincident centres is already satisfied: the
    // row is recorded but the identity delta writes no geometry or undo step.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        1.0,
        [0.0, 0.0, 0.0],
        1.0,
    ));
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an identity delta writes no object"
    );
    assert_eq!(undo_depth(&controller), depth_before, "no undo record");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "A is unchanged",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "B is unchanged",
    );
    let error = mateflip(&mut controller).expect_err("zero distance has no other side");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last distance mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
}

#[test]
fn a_centre_distance_survives_reopen_and_is_a_no_op() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 8.0],
        2.0,
    ));
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    let saved_a = sphere_face(&controller, 100).0;
    let saved_b = sphere_face(&controller, 101).0;
    approx_point(saved_b, p(0.0, 0.0, 5.0), "B at z = 5");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    // An unflipped row omits `flipped` (the table writes it only when true).
    let saved_flipped = rows[0]
        .get("flipped")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    assert!(!saved_flipped);
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance center".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(!reopened.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&reopened, 100).0,
        saved_a,
        "reopen keeps the first centre",
    );
    approx_point(
        sphere_face(&reopened, 101).0,
        saved_b,
        "reopen solves on the saved side",
    );
    approx(centre_distance(&reopened, 100, 101), 5.0, "reopened at 5");

    // The reopened row resolves to two spherical centres again and re-solves
    // as a no-op at the saved distance.
    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "a settled reopened centre distance is a no-op"
    );
    assert_eq!(undo_depth(&reopened), depth);
    approx(centre_distance(&reopened, 100, 101), 5.0, "still 5");
}

#[test]
fn distance_refuses_axis_center_edge_center_and_bad_values_without_writing() {
    let mut controller = controller_with(refusal_database());
    let bodies = [100u128, 102];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    #[allow(clippy::type_complexity)]
    let cases: [(&[(u128, Option<&str>)], &str); 4] = [
        (&[(100, Some(FACE)), (102, Some(FACE))], "sphere then axis"),
        (&[(102, Some(FACE)), (100, Some(FACE))], "axis then sphere"),
        (&[(100, Some(FACE)), (102, Some(EDGE))], "sphere then edge"),
        (&[(102, Some(EDGE)), (100, Some(FACE))], "edge then sphere"),
    ];
    for (refs, label) in cases {
        select(&mut controller, refs);
        let error = distance(&mut controller, 5.0).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.distance_reference")
                        && message.contains("two spherical centre references")
            ),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused distance writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }

    // Two valid spherical centres with a bad value still use the existing
    // invalid-value refusal and write nothing.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 8.0],
        2.0,
    ));
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    for (value, label) in [
        (None, "missing value"),
        (Some(-5.0), "negative value"),
        (Some(f64::NAN), "NaN value"),
        (Some(f64::INFINITY), "infinite value"),
    ] {
        let error = mate(&mut controller, MateKind::Distance, value).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth_before, "{label}");
        assert_same_placement(
            &before_a,
            &body_placement(&controller, 100),
            &format!("{label}: body 100 untouched"),
        );
        assert_same_placement(
            &before_b,
            &body_placement(&controller, 101),
            &format!("{label}: body 101 untouched"),
        );
    }
}
