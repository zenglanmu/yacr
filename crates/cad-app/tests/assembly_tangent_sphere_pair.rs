//! Tangent mates between two spherical B-rep faces: each sphere contributes its
//! placement-mapped centre and scaled radius, so `MATE TANGENT` translates the
//! second component along the current centre-to-centre line until the centre
//! distance is `r1 + r2` (external tangency; the centres take `+X` when they
//! coincide), without rotating either component. `MATEFLIP` switches the row to
//! internal tangency `|r1 - r2|` (equal radii are refused without writing) and
//! back. The steady-state solver keeps the stored flag, so a saved internal row
//! survives reopen. Sphere–cylinder, sphere–cone and sphere–edge tangent pairs
//! are still refused by name without writing.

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
type TangentRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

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

/// One solid body whose face 0 is a cylinder along `axis` (radius 3).
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(p(
        ax.y * helper.z - ax.z * helper.y,
        ax.z * helper.x - ax.x * helper.z,
        ax.x * helper.y - ax.y * helper.x,
    ));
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

/// One solid body whose face 0 is a cone along `axis` (radius 3 at `origin`).
fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(p(
        ax.y * helper.z - ax.z * helper.y,
        ax.z * helper.x - ax.x * helper.z,
        ax.x * helper.y - ax.y * helper.x,
    ));
    let faces = vec![BrepFace {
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

/// Sphere A, cylinder C and cone E for the refused sphere pairs.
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
        .insert_entity(cylinder_body(103, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder C");
    builder
        .insert_entity(cone_body(104, [5.0, 6.0, 7.0], [0.0, 0.0, 1.0]))
        .expect("cone E");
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

fn tangent(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Tangent,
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
            assert!(
                (before[row][column] - after[row][column]).abs() < 1e-9,
                "{label}: the rotation changed at [{row}][{column}]: {before:?} -> {after:?}"
            );
        }
    }
}

fn assert_same_placement(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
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

fn centre_distance(controller: &HostController, first: u128, second: u128) -> f64 {
    let (first_center, _) = sphere_face(controller, first);
    let (second_center, _) = sphere_face(controller, second);
    length(sub(second_center, first_center))
}

#[test]
fn two_spheres_become_externally_tangent_along_the_centre_line() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        2.0,
    ));
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (first_center, first_radius) = sphere_face(&controller, 100);
    let (second_center, second_radius) = sphere_face(&controller, 101);
    assert!((first_radius - 3.0).abs() < 1e-9, "{first_radius}");
    assert!((second_radius - 2.0).abs() < 1e-9, "{second_radius}");
    assert!(
        first_center.x.abs() < 1e-9
            && (first_center.y).abs() < 1e-9
            && (first_center.z).abs() < 1e-9,
        "the first sphere stays put: {first_center:?}"
    );
    assert!(
        (second_center.x - 5.0).abs() < 1e-9
            && (second_center.y).abs() < 1e-9
            && (second_center.z).abs() < 1e-9,
        "external tangency puts the second centre at r1 + r2 on the +X line: {second_center:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere is untouched",
    );
    assert_same_matrix(
        &second_before.0,
        &body_placement(&controller, 101).0,
        "the second sphere keeps its rotation",
    );

    // A settled re-solve writes nothing and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled sphere/sphere tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Undo restores the pre-mate centre; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 101);
    assert!(
        (undone_center.x - 10.0).abs() < 1e-9
            && undone_center.y.abs() < 1e-9
            && undone_center.z.abs() < 1e-9,
        "undo restores the pre-mate second centre: {undone_center:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn mateflip_switches_two_spheres_between_external_and_internal_tangency() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    let first_before_flip = body_placement(&controller, 100);
    let second_before_flip = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("tangent")
                && diagnostic.message.contains("flipped=true")
        }),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let (flipped_center, _) = sphere_face(&controller, 101);
    assert!(
        (flipped_center.x - 1.0).abs() < 1e-9
            && flipped_center.y.abs() < 1e-9
            && flipped_center.z.abs() < 1e-9,
        "internal tangency puts the second centre at |r1 - r2| on the same line: {flipped_center:?}"
    );
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    assert_same_placement(
        &first_before_flip,
        &body_placement(&controller, 100),
        "the first sphere is untouched by the flip",
    );
    assert_same_matrix(
        &second_before_flip.0,
        &body_placement(&controller, 101).0,
        "the second sphere keeps its rotation through the flip",
    );

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(
        back.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=false")
        }),
        "{:?}",
        back.diagnostics
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);

    // A further flip moves back to internal tangency; undo restores the
    // external geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn equal_radius_spheres_refuse_the_internal_flip_without_writing() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        3.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    assert!((centre_distance(&controller, 100, 101) - 6.0).abs() < 1e-9);
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("equal radii have no internal tangency");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    assert!((centre_distance(&controller, 100, 101) - 6.0).abs() < 1e-9);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere is untouched by the refused flip",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "the second sphere is untouched by the refused flip",
    );
}

#[test]
fn coincident_spheres_use_the_deterministic_plus_x_direction() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_center, _) = sphere_face(&controller, 100);
    let (second_center, _) = sphere_face(&controller, 101);
    assert!(
        first_center.x.abs() < 1e-9 && first_center.y.abs() < 1e-9 && first_center.z.abs() < 1e-9,
        "the first sphere stays put: {first_center:?}"
    );
    assert!(
        (second_center.x - 5.0).abs() < 1e-9
            && second_center.y.abs() < 1e-9
            && second_center.z.abs() < 1e-9,
        "coincident centres fall back to +X and reach r1 + r2: {second_center:?}"
    );
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    // The settled direction is now +X, so re-solving is a no-op.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert!(again.objects.is_empty(), "the coincident solve settles");
}

#[test]
fn a_flipped_internal_sphere_tangent_survives_reopen() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    let (saved_first, saved_first_radius) = sphere_face(&controller, 100);
    let (saved_second, saved_second_radius) = sphere_face(&controller, 101);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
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
            Some("tangent sphere pair".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, reopened_first_radius) = sphere_face(&reopened, 100);
    let (reopened_second, reopened_second_radius) = sphere_face(&reopened, 101);
    assert!((reopened_first_radius - saved_first_radius).abs() < 1e-9);
    assert!((reopened_second_radius - saved_second_radius).abs() < 1e-9);
    assert!(
        length(sub(reopened_first, saved_first)) < 1e-9,
        "reopen leaves the first sphere in place"
    );
    assert!(
        length(sub(reopened_second, saved_second)) < 1e-9,
        "reopen leaves the second sphere in place"
    );
    assert!(
        (centre_distance(&reopened, 100, 101) - 1.0).abs() < 1e-9,
        "reopen solves on the saved internal side: {}",
        centre_distance(&reopened, 100, 101)
    );

    // The reopened row resolves to two sphere centres and re-solves as a no-op.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped sphere tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_pairs_without_a_second_sphere_without_writing() {
    let mut controller = controller_with(refusal_database());
    let bodies = [100u128, 103, 104];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge_key = "mesh:edge-vertices:0:1";
    let cases: [TangentRefsCase<'_>; 5] = [
        (
            [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
            "sphere-cylinder",
        ),
        (
            [(103, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
            "cylinder-sphere",
        ),
        (
            [(100, Some("brep:face:0/0")), (104, Some("brep:face:0/0"))],
            "sphere-cone",
        ),
        (
            [(104, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
            "cone-sphere",
        ),
        (
            [(100, Some("brep:face:0/0")), (100, Some(edge_key))],
            "sphere-edge",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused tangent writes no undo record"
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
