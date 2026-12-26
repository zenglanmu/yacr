//! Concentric mates on spherical B-rep faces: a sphere contributes only its
//! centre (a point, no direction), so sphere–sphere puts the second centre on
//! the first and sphere–cylinder / sphere–cone puts the sphere centre on the
//! other face's axis (either selection order), without adding any rotation.
//! Each combination keeps its remaining freedom (sphere rotation; axial slide
//! along an axis), is one transaction / one undo record, survives reopen, and
//! is refused by `MATEFLIP` (a centre has no flipped solution) without writing.
//! Spheres mixed with planes, edges, tori or whole components are refused by
//! name under `assembly.mate.concentric_reference`; a parallel mate uses
//! `assembly.mate.parallel_reference`. Torus faces are still not a sub-element.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement,
    BrepShell, BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId,
    SubElementId, Transform3,
};

type BodyPlacement = (u128, ([[f64; 3]; 3], Point3, f64));
type FlippedCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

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

/// Distance from `point` to the line through `anchor` along the unit `axis`.
fn line_distance(point: Point3, anchor: Point3, axis: Point3) -> f64 {
    let delta = sub(point, anchor);
    let along = dot(delta, axis);
    length(sub(delta, scale(axis, along)))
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

/// One solid body whose face 0 is a sphere centred at `center`, face 1 is a
/// plane and face 2 is a torus (so mixed and unsupported selections can be
/// refused). Its display mesh is one triangle so mesh-edge keys exist too.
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
        BrepFace {
            id: 2,
            surface: BrepSurface::Torus {
                center: c,
                normal: p(0.0, 0.0, 1.0),
                major_radius: 4.0,
                minor_radius: 1.0,
                u_dir: p(1.0, 0.0, 0.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
    ];
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is a cone along `axis` (radius 3 at `origin`,
/// half-angle with sin 0.6 / cos 0.8) and face 1 is a plane.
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
    body(id, faces, vertices)
}

/// One solid body whose face 0 is a cylinder along `axis` (radius 3) and face
/// 1 is a plane.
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
    body(id, faces, vertices)
}

/// A rotation about Z followed by a translation, used to give one sphere body a
/// non-identity rotation and placement before any mate.
fn placement(rotation_z: f64, translation: Point3) -> Transform3 {
    let (sin, cos) = rotation_z.sin_cos();
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = cos;
    matrix[0][1] = -sin;
    matrix[1][0] = sin;
    matrix[1][1] = cos;
    matrix[0][3] = translation.x;
    matrix[1][3] = translation.y;
    matrix[2][3] = translation.z;
    Transform3 { matrix }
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
    builder
        .insert_entity(sphere_body(100, [0.0, 0.0, 0.0], 2.0))
        .expect("sphere A");
    let mut sphere_b = sphere_body(101, [0.0, 0.0, 0.0], 3.0);
    sphere_b.geometry =
        cad_db::transform_geometry(&sphere_b.geometry, &placement(0.6, p(10.0, 5.0, 7.0)))
            .expect("sphere B placement");
    builder.insert_entity(sphere_b).expect("sphere B");
    builder
        .insert_entity(cylinder_body(102, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder C");
    builder
        .insert_entity(cone_body(103, [5.0, 6.0, 7.0], [0.0, 0.0, 1.0]))
        .expect("cone D");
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
    ] {
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![EntityId(member_id)],
                dynamic_visibility: None,
            })
            .expect("block");
        builder
            .set_block_metadata(block, name, p(0.0, 0.0, 0.0))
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

fn blank_with(drawing: DrawingDatabase) -> HostController {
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

fn mate(controller: &mut HostController, kind: MateKind) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec { kind, value: None }),
    )
}

fn concentric(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    mate(controller, MateKind::Concentric)
}

fn concentric_controller_with(first: u128, second: u128) -> HostController {
    let mut controller = blank_with(database());
    select(
        &mut controller,
        &[
            (first, Some("brep:face:0/0")),
            (second, Some("brep:face:0/0")),
        ],
    );
    controller
}

/// The world centre of face 0's sphere.
fn sphere_center(controller: &HostController, id: u128) -> Point3 {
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
    let BrepSurface::Sphere { center, .. } = &face.surface else {
        panic!("face 0 is not a sphere");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    placement.apply(*center)
}

/// The world anchor and unit axis of face 0 (a cylinder or a cone).
fn axis_face(controller: &HostController, id: u128) -> (Point3, Point3) {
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
        .expect("axis face");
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

fn assert_same_matrix(before: &[[f64; 3]; 3], after: &[[f64; 3]; 3], label: &str) {
    for row in 0..3 {
        for column in 0..3 {
            assert!(
                (before[row][column] - after[row][column]).abs() < 1e-9,
                "{label}: the rotation changed at [{row}][{column}]: {before:?} -> {after:?}"
            );
        }
    }
}

fn assert_same_placement(
    before: &([[f64; 3]; 3], Point3, f64),
    after: &([[f64; 3]; 3], Point3, f64),
    label: &str,
) {
    assert_same_matrix(&before.0, &after.0, label);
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

fn transform_body(controller: &mut HostController, id: u128, transform: &Transform3) {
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
    after.geometry = cad_db::transform_geometry(&entity.geometry, transform).expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test move", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

fn translate_body(controller: &mut HostController, id: u128, offset: Point3) {
    transform_body(controller, id, &Transform3::translation(offset));
}

/// Solve one sphere–axis (cylinder or cone) pair in the given selection order
/// and assert the sphere centre lands on the axis without any rotation, the
/// axial slide is kept, and a settled re-solve writes nothing.
fn assert_sphere_axis_pair(first: u128, second: u128, second_is_sphere: bool, label: &str) {
    let mut controller = concentric_controller_with(first, second);
    let sphere = if second_is_sphere { second } else { first };
    let axis_body = if second_is_sphere { first } else { second };
    let placements_before: Vec<BodyPlacement> = [first, second]
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let sphere_before = sphere_center(&controller, sphere);
    let (axis_anchor_before, axis_direction_before) = axis_face(&controller, axis_body);

    concentric(&mut controller).unwrap_or_else(|error| panic!("{label}: {error}"));

    let sphere_after = sphere_center(&controller, sphere);
    let (axis_anchor_after, axis_direction_after) = axis_face(&controller, axis_body);
    assert!(
        line_distance(sphere_after, axis_anchor_after, axis_direction_after) < 1e-9,
        "{label}: the sphere centre lies on the axis: {sphere_after:?}"
    );
    assert!(
        dot(axis_direction_after, axis_direction_before) > 1.0 - 1e-9,
        "{label}: the axis direction is unchanged: {axis_direction_after:?}"
    );
    for (id, before) in &placements_before {
        let after = body_placement(&controller, *id);
        assert_same_matrix(
            &before.0,
            &after.0,
            &format!("{label}: body {id} keeps its rotation"),
        );
    }
    if second_is_sphere {
        // The second component is the sphere: it moves to the closest point on
        // the fixed axis, keeping its axial coordinate relative to the axis
        // origin.
        assert!(
            dot(sub(sphere_after, sphere_before), axis_direction_before).abs() < 1e-9,
            "{label}: the sphere centre moves perpendicular to the axis"
        );
        assert!(
            (dot(sub(sphere_after, axis_anchor_before), axis_direction_before)
                - dot(
                    sub(sphere_before, axis_anchor_before),
                    axis_direction_before
                ))
            .abs()
                < 1e-9,
            "{label}: the sphere keeps its axial slide"
        );
    } else {
        // The second component is the axis: it moves so the fixed sphere centre
        // lies on it, keeping its axial coordinate relative to the sphere.
        assert!(
            dot(
                sub(axis_anchor_after, axis_anchor_before),
                axis_direction_before
            )
            .abs()
                < 1e-9,
            "{label}: the axis origin moves perpendicular to the axis"
        );
        assert!(
            (dot(sub(axis_anchor_after, sphere_before), axis_direction_before)
                - dot(
                    sub(axis_anchor_before, sphere_before),
                    axis_direction_before
                ))
            .abs()
                < 1e-9,
            "{label}: the axis keeps its axial slide relative to the sphere centre"
        );
    }
    let again = concentric(&mut controller).expect("repeat concentric");
    assert_eq!(controller.session.assembly_mates.len(), 1, "{label}");
    assert!(
        again.objects.is_empty(),
        "{label}: a settled concentric sphere/axis mate writes nothing"
    );
}

#[test]
fn two_sphere_faces_are_concentric_without_rotation() {
    let mut controller = concentric_controller_with(100, 101);
    let a_before = body_placement(&controller, 100);
    let b_before = body_placement(&controller, 101);
    assert!(
        length(sub(sphere_center(&controller, 101), p(10.0, 5.0, 7.0))) < 1e-9,
        "the fixture sphere B is placed at (10, 5, 7)"
    );

    let outcome = concentric(&mut controller).expect("concentric mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let relation = &controller.session.assembly_mates[0];
    assert_eq!(relation.kind, MateKind::Concentric);
    assert_eq!(relation.value, None);
    assert!(!relation.flipped);
    assert_eq!(
        relation.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let a_center = sphere_center(&controller, 100);
    let b_center = sphere_center(&controller, 101);
    assert!(
        length(sub(b_center, a_center)) < 1e-9,
        "the second sphere centre lands on the first: {b_center:?}"
    );
    let a_after = body_placement(&controller, 100);
    let b_after = body_placement(&controller, 101);
    assert_same_placement(&a_before, &a_after, "the first sphere stays put");
    assert_same_matrix(
        &b_before.0,
        &b_after.0,
        "the second sphere keeps its rotation",
    );
    assert!(
        b_after.1.x.abs() < 1e-9 && b_after.1.y.abs() < 1e-9 && b_after.1.z.abs() < 1e-9,
        "the placement translation moves to the first centre: {:?}",
        b_after.1
    );

    // Solving the same pair again is a no-op and dedupes.
    let again = concentric(&mut controller).expect("repeat concentric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled concentric sphere mate writes nothing"
    );
}

#[test]
fn a_sphere_concentric_mate_is_one_undo_record() {
    let mut controller = concentric_controller_with(100, 101);
    let document = controller.document_id;
    let a_center = sphere_center(&controller, 100);
    let b_center_before = sphere_center(&controller, 101);
    let b_placement_before = body_placement(&controller, 101);
    let before_undo = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let outcome = concentric(&mut controller).expect("concentric mate");
    assert!(!outcome.objects.is_empty(), "the second sphere is moved");
    assert_eq!(
        controller
            .application
            .history
            .get(&document)
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        before_undo + 1,
        "one mate is one transaction / one undo entry"
    );
    assert!(length(sub(sphere_center(&controller, 101), a_center)) < 1e-9);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let b_center_after = sphere_center(&controller, 101);
    assert!(
        length(sub(b_center_after, b_center_before)) < 1e-9,
        "undo restores the pre-mate sphere centre: {b_center_after:?}"
    );
    let b_placement_after = body_placement(&controller, 101);
    assert_same_placement(
        &b_placement_before,
        &b_placement_after,
        "undo restores the pre-mate placement",
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn a_sphere_and_a_cylinder_are_concentric_in_either_order_without_rotation() {
    assert_sphere_axis_pair(100, 102, false, "sphere then cylinder");
    assert_sphere_axis_pair(102, 100, true, "cylinder then sphere");
}

#[test]
fn a_sphere_and_a_cone_are_concentric_in_either_order_without_rotation() {
    assert_sphere_axis_pair(100, 103, false, "sphere then cone");
    assert_sphere_axis_pair(103, 100, true, "cone then sphere");
}

#[test]
fn a_sphere_concentric_mate_survives_reopen_and_resolves_again() {
    let mut controller = concentric_controller_with(100, 101);
    concentric(&mut controller).expect("concentric mate");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "concentric");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(
        rows[0].get("flipped").is_none(),
        "a fresh row is not flipped"
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("sphere-concentric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Concentric
    );
    let a_center = sphere_center(&reopened, 100);
    let reopened_center = sphere_center(&reopened, 101);
    assert!(
        length(sub(reopened_center, a_center)) < 1e-9,
        "the reopened spheres are still concentric: {reopened_center:?}"
    );

    // Moving the second sphere off the centre and re-solving pulls it back:
    // the reopened sphere face key resolves to a centre again.
    translate_body(&mut reopened, 101, p(4.0, -3.0, 2.0));
    assert!(length(sub(sphere_center(&reopened, 101), a_center)) > 1.0);
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    concentric(&mut reopened).expect("re-solve concentric");
    assert!(
        length(sub(sphere_center(&reopened, 101), a_center)) < 1e-9,
        "the re-solve pulls the second sphere centre back: {:?}",
        sphere_center(&reopened, 101)
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn concentric_refuses_sphere_plane_edge_torus_and_whole_reference_combinations() {
    let mut controller = blank_with(database());
    let bodies = [100u128, 101, 102, 103];
    let placements = |controller: &HostController| -> Vec<([[f64; 3]; 3], Point3, f64)> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0));
    let cases: [FlippedCase<'_>; 5] = [
        (
            [(100, Some("brep:face:0/0")), (100, Some("brep:face:0/1"))],
            "sphere and plane",
        ),
        (
            [(100, Some("brep:face:0/0")), (100, Some(edge.as_str()))],
            "sphere and edge",
        ),
        (
            [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
            "plane and plane",
        ),
        (
            [(100, Some("brep:face:0/0")), (100, Some("brep:face:0/2"))],
            "sphere and torus",
        ),
        ([(100, None), (101, None)], "whole bodies"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = concentric(&mut controller).expect_err(label);
        let expected = if label == "sphere and torus" {
            "assembly.mate.unsupported_reference"
        } else {
            "assembly.mate.concentric_reference"
        };
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(expected)),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }

    // Whole component INSERTs: no sub-element references.
    let mut components = blank_with(component_database());
    select(&mut components, &[(30, None), (31, None)]);
    let error = concentric(&mut components).expect_err("whole components");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());
}

#[test]
fn sphere_faces_are_refused_by_other_mate_kinds_by_name() {
    let mut controller = blank_with(database());
    let before = body_placement(&controller, 101);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    for kind in [MateKind::Coincident, MateKind::Perpendicular] {
        let error = mate(&mut controller, kind).expect_err("a sphere face with an axis-less mate");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{kind:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{kind:?}");
    }
    let error = mate(&mut controller, MateKind::Parallel).expect_err("sphere parallel");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.parallel_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // A sphere/edge tangent pair (no second face reference) is refused.
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (100, Some("mesh:edge-vertices:0:1"))],
    );
    let error = mate(&mut controller, MateKind::Tangent).expect_err("sphere tangent");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Nor for a symmetric mate's planar faces.
    select(
        &mut controller,
        &[
            (100, Some("brep:face:0/0")),
            (100, Some("brep:face:0/1")),
            (101, Some("brep:face:0/1")),
        ],
    );
    let error = mate(&mut controller, MateKind::Symmetric).expect_err("sphere symmetric");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let after = body_placement(&controller, 101);
    assert_same_placement(&before, &after, "a refused sphere mate writes nothing");
}

#[test]
fn mateflip_refuses_a_concentric_mate_that_names_a_sphere_without_writing() {
    let cases = [
        (100u128, 101u128, "sphere-sphere"),
        (100, 102, "sphere-cylinder"),
        (102, 100, "cylinder-sphere"),
        (100, 103, "sphere-cone"),
        (103, 100, "cone-sphere"),
    ];
    for (first, second, label) in cases {
        let mut controller = concentric_controller_with(first, second);
        concentric(&mut controller).unwrap_or_else(|error| panic!("{label}: {error}"));
        let document = controller.document_id;
        let before: Vec<BodyPlacement> = [first, second]
            .iter()
            .map(|id| (*id, body_placement(&controller, *id)))
            .collect();
        let before_undo = controller
            .application
            .history
            .get(&document)
            .map(|history| history.undo_depth())
            .unwrap_or(0);
        assert!(!controller.session.assembly_mates[0].flipped, "{label}");

        let error = execute(&mut controller, CommandId::MateFlip, CommandPayload::None)
            .expect_err("a spherical concentric mate has no flipped solution");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("mateflip.unsupported_reference")
                        && message.contains("the last concentric mate has no flipped solution")
            ),
            "{label}: {error}"
        );
        assert!(
            !controller.session.assembly_mates[0].flipped,
            "{label}: the flag stays false"
        );
        assert_eq!(controller.session.assembly_mates.len(), 1, "{label}");
        for (id, placement_before) in &before {
            let placement_after = body_placement(&controller, *id);
            assert_same_placement(
                placement_before,
                &placement_after,
                &format!("{label}: a refused flip leaves body {id} unchanged"),
            );
        }
        assert_eq!(
            controller
                .application
                .history
                .get(&document)
                .map(|history| history.undo_depth())
                .unwrap_or(0),
            before_undo,
            "{label}: a refused flip writes no undo record"
        );
    }
}
