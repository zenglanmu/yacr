//! Angle mates between cylindrical/conical B-rep face axes: rotate the second
//! component about its axis anchor to the requested angle from the first axis,
//! keeping the side the second axis is currently on (or mirroring to the other
//! side once after `MATEFLIP`). Sphere-centre or mixed face/axis references are
//! refused under `assembly.mate.concentric_reference` without writing.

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

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn add(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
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

fn plane_face(id: u32, origin: Point3, axis: Point3, u: Point3) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal: u,
            u_dir: unit(cross(axis, u)),
        },
        reversed: false,
        loops: Vec::new(),
        tolerance: None,
        domain: None,
    }
}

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
        plane_face(1, o, ax, u),
    ];
    body(
        id,
        faces,
        vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))],
    )
}

fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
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
        plane_face(1, o, ax, u),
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
        BrepFace {
            id: 1,
            surface: BrepSurface::Plane {
                origin: c,
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
    ];
    body(
        id,
        faces,
        vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)],
    )
}

/// A rotation about X followed by a translation, used to give a body a
/// non-identity placement and a slanted local Z axis before any mate.
fn placement_x(angle: f64, translation: Point3) -> Transform3 {
    let (sin, cos) = angle.sin_cos();
    let mut matrix = Transform3::identity().matrix;
    matrix[1][1] = cos;
    matrix[1][2] = -sin;
    matrix[2][1] = sin;
    matrix[2][2] = cos;
    matrix[0][3] = translation.x;
    matrix[1][3] = translation.y;
    matrix[2][3] = translation.z;
    Transform3 { matrix }
}

fn placed(entity: DbEntity, transform: &Transform3) -> DbEntity {
    let mut moved = entity;
    moved.geometry =
        cad_db::transform_geometry(&moved.geometry, transform).expect("body placement");
    moved
}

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
        placed(
            cylinder_body(101, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            &placement_x(0.6, p(10.0, 5.0, 7.0)),
        ),
        placed(
            cone_body(102, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            &placement_x(-0.5, p(3.0, 8.0, 2.0)),
        ),
        sphere_body(103, [12.0, 3.0, 5.0], 2.0),
        placed(
            cone_body(104, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            &placement_x(0.8, p(-4.0, 6.0, 9.0)),
        ),
        sphere_body(105, [-6.0, -2.0, 4.0], 1.5),
        placed(
            cylinder_body(106, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            &placement_x(std::f64::consts::FRAC_PI_3, p(6.0, -3.0, 2.0)),
        ),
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

fn angle_mate_with_value(
    controller: &mut HostController,
    value: Option<f64>,
) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Angle,
            value,
        }),
    )
}

fn angle_mate(controller: &mut HostController, degrees: f64) -> Result<CommandOutcome, CadError> {
    angle_mate_with_value(controller, Some(degrees))
}

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
}

fn mateflip_index(controller: &mut HostController, index: u32) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::MateFlip,
        CommandPayload::MateFlip(index),
    )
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
fn body_axis(controller: &HostController, id: u128) -> (Point3, Point3) {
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

fn body_placement(controller: &HostController, id: u128) -> ([[f64; 3]; 3], Point3, f64) {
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

fn assert_same_placement(
    before: &([[f64; 3]; 3], Point3, f64),
    after: &([[f64; 3]; 3], Point3, f64),
    label: &str,
) {
    for row in 0..3 {
        for column in 0..3 {
            assert!(
                (before.0[row][column] - after.0[row][column]).abs() < 1e-9,
                "{label}: the rotation changed at [{row}][{column}]: {:?} -> {:?}",
                before.0,
                after.0
            );
        }
    }
    assert!(
        (before.1.x - after.1.x).abs() < 1e-9
            && (before.1.y - after.1.y).abs() < 1e-9
            && (before.1.z - after.1.z).abs() < 1e-9,
        "{label}: the translation changed {:?} -> {:?}",
        before.1,
        after.1
    );
    assert!(
        (before.2 - after.2).abs() < 1e-9,
        "{label}: the scale changed {} -> {}",
        before.2,
        after.2
    );
}

fn assert_same_translation(
    before: &([[f64; 3]; 3], Point3, f64),
    after: &([[f64; 3]; 3], Point3, f64),
    label: &str,
) {
    assert!(
        (before.1.x - after.1.x).abs() < 1e-9
            && (before.1.y - after.1.y).abs() < 1e-9
            && (before.1.z - after.1.z).abs() < 1e-9,
        "{label}: the translation changed {:?} -> {:?}",
        before.1,
        after.1
    );
    assert!(
        (before.2 - after.2).abs() < 1e-9,
        "{label}: the scale changed {} -> {}",
        before.2,
        after.2
    );
}

/// The unsigned angle between two unit directions.
fn unsigned_angle(a: Point3, b: Point3) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}

#[test]
fn a_cylinder_axis_angle_mate_rotates_only_to_the_requested_angle_and_is_idempotent() {
    let mut controller = controller_with(database());
    let a_before = body_placement(&controller, 100);
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let b_before = body_placement(&controller, 101);
    let (b_anchor_before, b_axis_before) = body_axis(&controller, 101);
    let initial = unsigned_angle(b_axis_before, a_axis);
    assert!(
        (initial - 0.6).abs() < 1e-6,
        "the initial axis angle is 0.6 radians: {initial}"
    );
    // The 30-degree target lies in the plane spanned by the two axes and keeps
    // the side the second axis is currently on.
    let projection = dot(b_axis_before, a_axis);
    let in_plane = unit(sub(b_axis_before, scale(a_axis, projection)));
    let requested = 30.0_f64.to_radians();
    let expected = add(
        scale(a_axis, requested.cos()),
        scale(in_plane, requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate_row = &controller.session.assembly_mates[0];
    assert_eq!(mate_row.kind, MateKind::Angle);
    assert_eq!(mate_row.value, Some(30.0));
    assert!(!mate_row.flipped);
    assert_eq!(
        mate_row.sub_elements,
        vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())]
    );

    let (a_anchor_after, a_axis_after) = body_axis(&controller, 100);
    assert!(length(sub(a_anchor_after, a_anchor)) < 1e-9);
    assert!(length(sub(a_axis_after, a_axis)) < 1e-9);
    assert_same_placement(
        &a_before,
        &body_placement(&controller, 100),
        "the first body is unchanged",
    );
    let (b_anchor_after, b_axis_after) = body_axis(&controller, 101);
    assert!(
        length(sub(b_anchor_after, b_anchor_before)) < 1e-9,
        "the angle axis mate only rotates: the second anchor translates nowhere"
    );
    assert_same_translation(
        &b_before,
        &body_placement(&controller, 101),
        "the angle axis mate only rotates: the second placement translation stays",
    );
    let after = unsigned_angle(b_axis_after, a_axis);
    assert!(
        (after - requested).abs() < 1e-6,
        "the axes are at the requested angle: {after}"
    );
    assert!(
        (dot(b_axis_after, expected) - 1.0).abs() < 1e-6,
        "the target is the in-plane direction on the current side: {b_axis_after:?} vs {expected:?}"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    // Re-solving the same pair is a no-op and does not duplicate the row.
    let settled = angle_mate(&mut controller, 30.0).expect("settled angle axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth + 1);
    let (_, b_axis_settled) = body_axis(&controller, 101);
    assert!(
        (dot(b_axis_settled, expected) - 1.0).abs() < 1e-6,
        "the settled axis stays at the target: {b_axis_settled:?}"
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_same_placement(
        &b_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate placement",
    );
    let (b_anchor_undo, b_axis_undo) = body_axis(&controller, 101);
    assert!(length(sub(b_anchor_undo, b_anchor_before)) < 1e-9);
    assert!((dot(b_axis_undo, b_axis_before) - 1.0).abs() < 1e-9);
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row survives undo"
    );
}

#[test]
fn a_slanted_axis_angle_mate_rotates_to_the_requested_angle_on_its_current_side() {
    let mut controller = controller_with(database());
    let (_, first_axis) = body_axis(&controller, 100);
    let (second_anchor_before, second_before) = body_axis(&controller, 106);
    let initial = unsigned_angle(second_before, first_axis);
    assert!(
        (initial - std::f64::consts::FRAC_PI_3).abs() < 1e-6,
        "the initial axis angle is 60 degrees: {initial}"
    );
    let projection = dot(second_before, first_axis);
    let in_plane = unit(sub(second_before, scale(first_axis, projection)));
    let requested = 30.0_f64.to_radians();
    let expected = add(
        scale(first_axis, requested.cos()),
        scale(in_plane, requested.sin()),
    );
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (106, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let (second_anchor_after, second_after) = body_axis(&controller, 106);
    let after = unsigned_angle(second_after, first_axis);
    assert!(
        (after - requested).abs() < 1e-6,
        "the slanted axis lands at 30 degrees: {after}"
    );
    assert!(
        (dot(second_after, expected) - 1.0).abs() < 1e-6,
        "the slanted axis rotates to the target on its current side: {second_after:?} vs {expected:?}"
    );
    assert!(
        length(sub(second_anchor_after, second_anchor_before)) < 1e-9,
        "the slanted angle axis mate only rotates about the anchor"
    );
}

#[test]
fn cylinder_and_cone_axes_take_a_forty_five_degree_angle_in_either_order_and_two_cones_too() {
    let requested = 45.0_f64.to_radians();
    for (first, second, label) in [
        (100u128, 102u128, "cylinder then cone"),
        (102, 100, "cone then cylinder"),
        (102, 104, "cone then cone"),
        (104, 102, "cone then cone reversed"),
    ] {
        let mut controller = controller_with(database());
        let first_placement = body_placement(&controller, first);
        let (first_anchor, first_axis) = body_axis(&controller, first);
        let (second_anchor_before, second_axis_before) = body_axis(&controller, second);
        let initial = unsigned_angle(second_axis_before, first_axis);
        assert!(
            (initial - requested).abs() > 1e-3,
            "{label}: the initial axes are not already at 45 degrees: {initial}"
        );
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        let outcome =
            angle_mate(&mut controller, 45.0).unwrap_or_else(|error| panic!("{label}: {error}"));
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"), "{label}");
        let (second_anchor_after, second_axis_after) = body_axis(&controller, second);
        let after = unsigned_angle(second_axis_after, first_axis);
        assert!(
            (after - requested).abs() < 1e-6,
            "{label}: the axes are at 45 degrees: {after}"
        );
        assert!(
            length(sub(second_anchor_after, second_anchor_before)) < 1e-9,
            "{label}: only rotation, the second anchor stays put"
        );
        assert!(
            length(sub(body_axis(&controller, first).0, first_anchor)) < 1e-9,
            "{label}: the first anchor is unchanged"
        );
        assert_same_placement(&first_placement, &body_placement(&controller, first), label);
        assert_eq!(controller.session.assembly_mates[0].kind, MateKind::Angle);
        assert_eq!(
            controller.session.assembly_mates[0].value,
            Some(45.0),
            "{label}"
        );
    }
}

#[test]
fn mateflip_mirrors_an_axis_angle_pair_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let z = p(0.0, 0.0, 1.0);
    let requested = 30.0_f64.to_radians();
    let (anchor0, dir0) = body_axis(&controller, 101);
    assert!(
        (unsigned_angle(dir0, z) - requested).abs() < 1e-6,
        "the initial solve lands at 30 degrees: {dir0:?}"
    );
    let depth = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor1, dir1) = body_axis(&controller, 101);
    assert!(
        (unsigned_angle(dir1, z) - requested).abs() < 1e-6,
        "the flipped axis keeps the same unsigned angle: {dir1:?}"
    );
    assert!(
        length(sub(add(dir1, dir0), scale(z, 2.0 * requested.cos()))) < 1e-6,
        "the flip mirrors the axis across the first axis at the same angle: {dir1:?} vs {dir0:?}"
    );
    assert!(
        dir0.y * dir1.y < 0.0,
        "the flipped axis is on the other side of the first axis: {dir1:?}"
    );
    assert!(
        length(sub(anchor1, anchor0)) < 1e-9,
        "the flip rotates about the second anchor"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth + 1);
    let message = applied_message(&outcome);
    assert!(message.contains("angle"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");

    let outcome = mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    let (_, dir2) = body_axis(&controller, 101);
    assert!(
        length(sub(dir2, dir0)) < 1e-9,
        "the second flip returns to the first side: {dir2:?} vs {dir0:?}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 1 of 1"), "{message}");
    assert!(message.contains("flipped=false"), "{message}");

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    let (_, dir_again) = body_axis(&controller, 101);
    assert!(
        length(sub(dir_again, dir1)) < 1e-9,
        "flipping again mirrors back to the other side: {dir_again:?} vs {dir1:?}"
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (anchor_undo, dir_undo) = body_axis(&controller, 101);
    assert!(
        length(sub(dir_undo, dir0)) < 1e-9,
        "undo restores the pre-flip geometry: {dir_undo:?} vs {dir0:?}"
    );
    assert!(length(sub(anchor_undo, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
}

#[test]
fn a_flipped_axis_angle_mate_survives_reopen_and_keeps_its_angle_and_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let z = p(0.0, 0.0, 1.0);
    let requested = 30.0_f64.to_radians();
    let (_, unflipped) = body_axis(&controller, 101);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_axis(&controller, 101);
    assert!(
        length(sub(
            add(dir_before, unflipped),
            scale(z, 2.0 * requested.cos())
        )) < 1e-6,
        "the stored side is the mirrored one: {dir_before:?} vs {unflipped:?}"
    );
    assert!(controller.session.assembly_mates[0].flipped);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(30.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("axis-angle".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(
        reopened.session.assembly_mates[0].value,
        Some(30.0),
        "reopen keeps the angle value"
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_axis(&reopened, 101);
    assert!(
        length(sub(dir_reopened, dir_before)) < 1e-9,
        "reopen keeps the flipped axis direction: {dir_reopened:?} vs {dir_before:?}"
    );
    assert!(
        (unsigned_angle(dir_reopened, z) - requested).abs() < 1e-6,
        "reopen keeps the axes at 30 degrees: {dir_reopened:?}"
    );
    assert!(
        length(sub(anchor_reopened, anchor_before)) < 1e-9,
        "reopen keeps the moved anchor"
    );

    // The reopened steady state is already satisfied and writes nothing.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let depth = undo_depth(&reopened);
    let settled = angle_mate(&mut reopened, 30.0).expect("settled angle axis mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
}

#[test]
fn angle_axis_refuses_invalid_values_and_mixed_references_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104, 105, 106];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    for value in [None, Some(-1.0), Some(180.5), Some(f64::NAN)] {
        let error = angle_mate_with_value(&mut controller, value).expect_err("invalid angle value");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{value:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{value:?}");
        assert_eq!(undo_depth(&controller), depth, "{value:?}");
    }

    let cases: [[(u128, Option<&str>); 2]; 5] = [
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = angle_mate(&mut controller, 30.0).expect_err("invalid angle reference");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
        assert_eq!(undo_depth(&controller), depth, "{refs:?}");
    }
    for (index, id) in bodies.iter().enumerate() {
        assert_same_placement(
            &placements_before[index],
            &body_placement(&controller, *id),
            &format!("body {id} is untouched"),
        );
    }
}

#[test]
fn mateflip_refuses_degenerate_axis_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(database());
        select(
            &mut controller,
            &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        );
        angle_mate(&mut controller, degrees)
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = body_axis(&controller, 101);
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no other side");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains(
                        "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                    )
            ),
            "{degrees}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        let (anchor_after, after) = body_axis(&controller, 101);
        assert!(
            length(sub(after, before)) < 1e-9,
            "the geometry is unchanged"
        );
        assert!(
            length(sub(anchor_after, anchor_before)) < 1e-9,
            "the anchor is unchanged"
        );
    }
}
