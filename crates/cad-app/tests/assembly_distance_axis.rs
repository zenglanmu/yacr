//! Distance mates between cylindrical/conical B-rep face axes: the second
//! component is translated along the common perpendicular of the two unit axes
//! (for parallel axes, along their perpendicular separation) so the shortest
//! axis-to-axis distance is the value on the side the second axis is on. The
//! axes keep their directions (no rotation). `MATEFLIP` moves the second
//! component to the other side once and keeps the row's toggled flag; the
//! steady-state solver keeps the stored side on reopen and on later solves. A
//! zero distance has no side and refuses `MATEFLIP`; parallel axes that share a
//! line have no unique separation direction and are refused without writing.
//! Face/axis, axis/sphere-centre and sphere/sphere combinations stay refused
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
type Axis = (Point3, Point3);

/// Face 0 of the cylinder/cone bodies is the axis surface; face 1 is a plane.
const CYL: &str = "brep:face:0/0";
const PLANE: &str = "brep:face:0/1";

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

fn radial_frame(origin: [f64; 3], axis: [f64; 3]) -> (Point3, Point3, Point3) {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    (o, ax, unit(cross(ax, helper)))
}

/// One solid body whose face 0 is a cylinder along `axis` and face 1 is a
/// plane.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let (o, ax, u) = radial_frame(origin, axis);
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

/// One solid body whose face 0 is a cone along `axis` and face 1 is a plane.
fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let (o, ax, u) = radial_frame(origin, axis);
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Cone {
                origin: o,
                axis: ax,
                ref_dir: u,
                radius: 3.0,
                sin_half_angle: 0.6,
                cos_half_angle: 0.8,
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
    body(
        id,
        faces,
        vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)],
    )
}

/// Fixture bodies:
/// - 100: cylinder axis Z through the origin
/// - 101: cylinder axis Z through (8, 0, 0) (parallel, separation 8 along +X)
/// - 102: cylinder axis X through (0, 4, 0) (skew to 100, distance 4 along +Y)
/// - 103: cone axis Z through (8, 0, 0)
/// - 104: cone axis Z through the origin
/// - 105: cone axis X through (0, 4, 0)
/// - 106: cylinder axis Z through the origin (coincident with 100)
/// - 107: cylinder axis Z through (0, 0, 6) (same line as 100)
/// - 109/110: two spheres (centres)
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
        cylinder_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        cylinder_body(101, [8.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        cylinder_body(102, [0.0, 4.0, 0.0], [1.0, 0.0, 0.0]),
        cone_body(103, [8.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        cone_body(104, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        cone_body(105, [0.0, 4.0, 0.0], [1.0, 0.0, 0.0]),
        cylinder_body(106, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        cylinder_body(107, [0.0, 0.0, 6.0], [0.0, 0.0, 1.0]),
        sphere_body(109, [12.0, 3.0, 5.0], 2.0),
        sphere_body(110, [-6.0, -2.0, 4.0], 1.5),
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

fn applied_message(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "mateflip.applied")
        .map(|diagnostic| diagnostic.message.as_str())
        .expect("mateflip.applied")
}

/// The world anchor and unit direction of face 0's cylinder or cone axis.
fn body_axis(controller: &HostController, id: u128) -> Axis {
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
    let (anchor, direction) = match &face.surface {
        BrepSurface::Cylinder { origin, axis, .. } | BrepSurface::Cone { origin, axis, .. } => {
            (*origin, *axis)
        }
        _ => panic!("face 0 is not a cylinder or a cone"),
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(anchor),
        unit(placement.apply_direction(direction)),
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

/// The shortest distance between two lines (parallel or skew), from the unit
/// world axis anchors/directions.
fn line_distance(first: Axis, second: Axis) -> f64 {
    let offset = sub(second.0, first.0);
    let n = cross(first.1, second.1);
    let len = length(n);
    if len > 1e-12 {
        dot(offset, unit(n)).abs()
    } else {
        let along = dot(offset, first.1);
        length(sub(offset, scale(first.1, along)))
    }
}

fn assert_axis_distance(
    controller: &HostController,
    first: u128,
    second: u128,
    wanted: f64,
    label: &str,
) {
    let d = line_distance(body_axis(controller, first), body_axis(controller, second));
    approx(d, wanted, label);
}

#[test]
fn parallel_cylinder_axes_distance_moves_only_the_second_along_the_separation() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let (first_anchor, first_axis) = body_axis(&controller, 100);
    let (second_anchor_before, second_axis) = body_axis(&controller, 101);
    assert!(length(cross(first_axis, second_axis)) < 1e-12);
    approx(second_anchor_before.x, 8.0, "initial separation");

    select(&mut controller, &[(100, Some(CYL)), (101, Some(CYL))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(CYL.to_string()), Some(CYL.to_string())]
    );

    let (second_anchor, _) = body_axis(&controller, 101);
    approx_point(second_anchor, p(5.0, 0.0, 0.0), "second anchor at x=5");
    assert_axis_distance(&controller, 100, 101, 5.0, "parallel axes at 5");
    let (first_anchor_after, first_axis_after) = body_axis(&controller, 100);
    approx_point(first_anchor_after, first_anchor, "first anchor");
    approx_point(first_axis_after, first_axis, "first axis");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a distance mate only translates the second axis",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-3.0, 0.0, 0.0),
        "the placement moves by (-3, 0, 0)",
    );
    approx_point(
        body_axis(&controller, 101).1,
        second_axis,
        "the second axis direction is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "a settled axis distance is a no-op"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // MATEFLIP moves to the other side of the first axis: from x=+5 to x=-5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 101).0,
        p(-5.0, 0.0, 0.0),
        "the flipped side is x=-5",
    );
    assert_axis_distance(&controller, 100, 101, 5.0, "flipped parallel axes at 5");

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(
        settled.objects.is_empty(),
        "a settled flipped distance is a no-op"
    );
    approx(
        body_axis(&controller, 101).0.x,
        -5.0,
        "the steady solve keeps x=-5",
    );

    // The next flip returns to the original side.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        body_axis(&controller, 101).0.x,
        5.0,
        "the second flip returns to x=5",
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_axis(&controller, 101).0.x, -5.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        body_axis(&controller, 101).0.x,
        5.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component is unchanged through the flips",
    );
}

#[test]
fn skew_cylinder_axes_distance_moves_along_the_common_perpendicular_only() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 102);
    let depth_before = undo_depth(&controller);
    let (first_anchor, first_axis) = body_axis(&controller, 100);
    let (second_anchor_before, second_axis) = body_axis(&controller, 102);
    let n = unit(cross(first_axis, second_axis));
    approx_point(n, p(0.0, 1.0, 0.0), "the common perpendicular is +Y");
    approx(
        dot(sub(second_anchor_before, first_anchor), n),
        4.0,
        "initial signed offset",
    );
    assert!(
        length(cross(first_axis, second_axis)) > 1e-6,
        "axes are skew"
    );

    select(&mut controller, &[(100, Some(CYL)), (102, Some(CYL))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(controller.session.assembly_mates[0].value, Some(2.0));

    let (second_anchor, second_axis_after) = body_axis(&controller, 102);
    approx(
        dot(sub(second_anchor, first_anchor), n),
        2.0,
        "the signed distance along +Y is 2",
    );
    approx_point(
        second_anchor,
        p(0.0, 2.0, 0.0),
        "only the Y coordinate of the second anchor changes",
    );
    approx_point(
        second_axis_after,
        second_axis,
        "the second axis keeps its direction",
    );
    // Shortest distance via |(a2-a1)·(d1×d2)| / |d1×d2|.
    let cross_len = length(cross(first_axis, second_axis_after));
    let shortest = dot(
        sub(second_anchor, first_anchor),
        cross(first_axis, second_axis_after),
    )
    .abs()
        / cross_len;
    assert!(cross_len > 1e-6, "the axes stay skew");
    approx(shortest, 2.0, "the shortest axis distance is 2");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 102);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a skew axis distance only translates",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -2.0, 0.0),
        "the placement moves by (0, -2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // MATEFLIP moves the second axis to y=-2 (signed -2 along the same +Y).
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_axis) = body_axis(&controller, 102);
    approx(
        dot(sub(flipped_anchor, first_anchor), n),
        -2.0,
        "the flipped side is -2 along +Y",
    );
    let flipped_shortest = dot(
        sub(flipped_anchor, first_anchor),
        cross(first_axis, flipped_axis),
    )
    .abs()
        / length(cross(first_axis, flipped_axis));
    approx(
        flipped_shortest,
        2.0,
        "the flipped shortest distance is still 2",
    );

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 2.0).expect("settled flipped distance");
    assert!(settled.objects.is_empty());
    approx(
        body_axis(&controller, 102).0.y,
        -2.0,
        "the steady solve keeps y=-2",
    );
    assert!(controller.session.assembly_mates[0].flipped);

    // Flipping back returns to y=2 and undo restores the pre-flip geometry.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        body_axis(&controller, 102).0.y,
        2.0,
        "second flip back to y=2",
    );
    mateflip(&mut controller).expect("third MATEFLIP");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    approx(
        body_axis(&controller, 102).0.y,
        2.0,
        "undo restores the pre-flip side",
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
}

#[test]
fn cylinder_and_cone_axis_pairs_support_distance_in_either_order() {
    for (first, second, label) in [
        (100u128, 103u128, "cylinder then cone"),
        (104, 101, "cone then cylinder"),
        (104, 103, "cone then cone"),
    ] {
        let mut controller = controller_with(database());
        let first_placement = body_placement(&controller, first);
        let (first_anchor, first_axis) = body_axis(&controller, first);
        let (_, second_axis) = body_axis(&controller, second);
        let depth = undo_depth(&controller);
        select(&mut controller, &[(first, Some(CYL)), (second, Some(CYL))]);
        distance(&mut controller, 5.0).unwrap_or_else(|error| panic!("{label}: {error}"));
        let (second_anchor, second_axis_after) = body_axis(&controller, second);
        approx_point(
            second_anchor,
            p(5.0, 0.0, 0.0),
            &format!("{label}: the second anchor moves to x=5"),
        );
        approx_point(
            second_axis_after,
            second_axis,
            &format!("{label}: the second axis direction is unchanged"),
        );
        assert_axis_distance(&controller, first, second, 5.0, label);
        let (first_anchor_after, first_axis_after) = body_axis(&controller, first);
        approx_point(first_anchor_after, first_anchor, label);
        approx_point(first_axis_after, first_axis, label);
        assert_same_placement(&first_placement, &body_placement(&controller, first), label);
        assert_eq!(undo_depth(&controller), depth + 1, "{label}: one undo step");
        assert_eq!(
            controller.session.assembly_mates[0].kind,
            MateKind::Distance
        );
        assert_eq!(controller.session.assembly_mates[0].value, Some(5.0));
    }
}

#[test]
fn cone_axes_skew_distance_moves_along_the_common_perpendicular() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 104);
    select(&mut controller, &[(104, Some(CYL)), (105, Some(CYL))]);
    distance(&mut controller, 2.0).expect("cone/cone skew distance");
    let (first_anchor, first_axis) = body_axis(&controller, 104);
    let (second_anchor, second_axis) = body_axis(&controller, 105);
    let n = unit(cross(first_axis, second_axis));
    approx(
        dot(sub(second_anchor, first_anchor), n),
        2.0,
        "the cone axes are 2 apart along the common perpendicular",
    );
    approx_point(second_anchor, p(0.0, 2.0, 0.0), "cone anchor at y=2");
    assert!(
        length(cross(first_axis, second_axis)) > 1e-6,
        "axes stay skew"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 104),
        "the first cone stays put",
    );
}

#[test]
fn zero_axis_distance_coincides_or_intersects_and_refuses_mateflip() {
    // Parallel axes at separation 8 -> 0: the second axis coincides with the
    // first.
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(CYL))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, _) = body_axis(&controller, 100);
    let (second_anchor, _) = body_axis(&controller, 101);
    approx_point(second_anchor, first_anchor, "the parallel axes coincide");
    assert_axis_distance(&controller, 100, 101, 0.0, "coincident axes");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component is unchanged",
    );
    let depth_before = undo_depth(&controller);
    let second_after = body_placement(&controller, 101);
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
    assert_same_placement(
        &second_after,
        &body_placement(&controller, 101),
        "the second component is unchanged by the refused flip",
    );

    // Skew axes at distance 4 -> 0: the axes intersect.
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (102, Some(CYL))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, first_axis) = body_axis(&controller, 100);
    let (second_anchor, second_axis) = body_axis(&controller, 102);
    assert_axis_distance(&controller, 100, 102, 0.0, "intersecting axes");
    let n = unit(cross(first_axis, second_axis));
    approx(
        dot(sub(second_anchor, first_anchor), n),
        0.0,
        "the second anchor lies on the first axis at the common perpendicular",
    );
}

#[test]
fn distance_refuses_face_axis_axis_center_center_center_and_degenerate_axes_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 106, 107, 109, 110];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    #[allow(clippy::type_complexity)]
    let cases: [(&[(u128, Option<&str>)], &str); 8] = [
        (&[(100, Some(PLANE)), (101, Some(CYL))], "plane then axis"),
        (&[(101, Some(CYL)), (100, Some(PLANE))], "axis then plane"),
        (&[(100, Some(CYL)), (109, Some(CYL))], "axis then sphere"),
        (&[(109, Some(CYL)), (100, Some(CYL))], "sphere then axis"),
        (&[(109, Some(CYL)), (110, Some(CYL))], "sphere then sphere"),
        (
            &[(100, Some(CYL)), (106, Some(CYL))],
            "coincident parallel axes",
        ),
        (
            &[(100, Some(CYL)), (107, Some(CYL))],
            "collinear parallel axes",
        ),
        (
            &[(106, Some(CYL)), (100, Some(CYL))],
            "coincident parallel axes reversed",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, refs);
        let error = distance(&mut controller, 5.0).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.distance_reference")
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
}

#[test]
fn distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(CYL))]);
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
    }
    select(
        &mut controller,
        &[(100, Some(CYL)), (101, Some(CYL)), (102, Some(CYL))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three elements");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before_a,
        &body_placement(&controller, 100),
        "body 100 untouched",
    );
    assert_same_placement(
        &before_b,
        &body_placement(&controller, 101),
        "body 101 untouched",
    );
}

#[test]
fn a_flipped_axis_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (101, Some(CYL))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (first_anchor, _) = body_axis(&controller, 100);
    let (saved_anchor, saved_axis) = body_axis(&controller, 101);
    approx_point(
        saved_anchor,
        p(-5.0, 0.0, 0.0),
        "flipped onto the negative side",
    );
    approx_point(saved_axis, p(0.0, 0.0, 1.0), "the saved axis direction");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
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
            Some("distance axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, _) = body_axis(&reopened, 100);
    let (reopened_anchor, reopened_axis) = body_axis(&reopened, 101);
    approx_point(
        reopened_anchor,
        p(-5.0, 0.0, 0.0),
        "reopen solves on the saved flipped side",
    );
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(
        reopened_first,
        first_anchor,
        "reopen keeps the first anchor",
    );
    approx_point(reopened_axis, saved_axis, "reopen keeps the axis direction");
    assert_axis_distance(&reopened, 100, 101, 5.0, "reopened axes at 5");

    // The reopened row resolves to two axes again and re-solves as a no-op on
    // the saved side.
    select(&mut reopened, &[(100, Some(CYL)), (101, Some(CYL))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_axis(&reopened, 101).0.x,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
