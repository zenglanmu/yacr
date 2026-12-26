//! Tangent mates between one cylindrical B-rep face and one planar B-rep face
//! in either selection order: the axis is made parallel to the plane at one
//! radius on the current side, sliding in the plane and along the axis stays
//! free, a re-solve is a no-op, the row survives reopen and re-solves,
//! `MATEFLIP` moves the cylinder to the opposite side of the plane (and back),
//! and the command refuses whole components/bodies, planar-planar, edge-edge,
//! face-edge, mixed references, scalars and viewer mode. A tangent mate
//! between two cylindrical faces is covered by `assembly_tangent_cylinder.rs`
//! and `assembly_tangent_flip.rs`.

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

/// One solid body whose face 0 is a cylinder along `axis` (radius 3) and face
/// 1 is a plane; its display mesh is one triangle so mesh-edge keys exist.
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

fn tangent_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0]))
        .expect("cylinder A");
    builder
        .insert_entity(box_body(101, [0.0, 0.0, 0.0], 10.0))
        .expect("box B");
    builder
        .insert_entity(cylinder_body(102, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0]))
        .expect("cylinder C");
    builder.finish().expect("database")
}

fn with_placement(mut entity: DbEntity, scale_factor: f64) -> DbEntity {
    if let SemanticGeometry::Body3d(body) = &mut entity.geometry {
        if let BodyExact::Exact(brep) = &mut body.exact {
            let mut placement = BrepPlacement::identity();
            placement.scale = scale_factor;
            brep.placement = Some(placement);
        }
    }
    entity
}

fn scaled_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(with_placement(
            cylinder_body(200, [10.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            2.0,
        ))
        .expect("scaled cylinder");
    builder
        .insert_entity(box_body(201, [0.0, 0.0, 0.0], 10.0))
        .expect("box");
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

fn tangent_controller(refs: &[(u128, Option<&str>)]) -> HostController {
    let mut controller = controller_with(tangent_database());
    select(&mut controller, refs);
    controller
}

fn refuse_tangent(controller: &mut HostController, refs: &[(u128, Option<&str>)]) -> CadError {
    select(controller, refs);
    tangent(controller).expect_err("tangent should refuse")
}

/// The world anchor, unit axis and world radius of face 0's cylinder.
fn cylinder_axis(controller: &HostController, id: u128) -> (Point3, Point3, f64) {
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
        .expect("cylinder face");
    let BrepSurface::Cylinder {
        origin,
        axis,
        radius,
        ..
    } = &face.surface
    else {
        panic!("face 0 is not a cylinder");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
        radius.abs() * placement.scale.abs(),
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

#[test]
fn a_tangent_mate_with_a_plane_first_aligns_the_cylinder_side_and_keeps_slides() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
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
            Some("brep:face:0/4".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    assert!((dot(plane_normal, p(0.0, 1.0, 0.0)) - 1.0).abs() < 1e-9);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 100);
    assert!(
        dot(axis_direction, plane_normal).abs() < 1e-9,
        "the axis is parallel to the plane: {axis_direction:?}"
    );
    assert!((radius - 3.0).abs() < 1e-9, "{radius}");
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!(
        (signed + radius).abs() < 1e-9,
        "distance = radius on the current side: {signed}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    assert!(
        (axis_anchor.x - 20.0).abs() < 1e-9
            && (axis_anchor.y - 7.0).abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "{axis_anchor:?}"
    );

    // Again is a no-op and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled tangent mate writes nothing"
    );

    // Sliding in the plane (+X) and along the axis (+Z) is preserved.
    translate_body(&mut controller, 100, p(5.0, 0.0, 2.0));
    let slid = tangent(&mut controller).expect("slide tangent");
    assert!(slid.objects.is_empty(), "the slide stays unsnapped");
    let (slid_anchor, slid_direction, _) = cylinder_axis(&controller, 100);
    assert!(
        (slid_anchor.x - 25.0).abs() < 1e-9
            && (slid_anchor.y - 7.0).abs() < 1e-9
            && (slid_anchor.z - 2.0).abs() < 1e-9,
        "{slid_anchor:?}"
    );
    assert!((slid_direction.z - 1.0).abs() < 1e-9, "{slid_direction:?}");
}

#[test]
fn a_tangent_mate_with_the_axis_first_aligns_the_plane_side_and_keeps_slides() {
    let mut controller =
        tangent_controller(&[(102, Some("brep:face:0/0")), (101, Some("brep:face:0/3"))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));

    // The first (cylinder) component is not moved.
    let (cylinder_anchor, cylinder_axis_dir, radius) = cylinder_axis(&controller, 102);
    assert!(
        (cylinder_anchor.x).abs() < 1e-9
            && (cylinder_anchor.y - 20.0).abs() < 1e-9
            && cylinder_anchor.z.abs() < 1e-9,
        "{cylinder_anchor:?}"
    );
    assert!(
        (cylinder_axis_dir.x - unit(p(1.0, 1.0, 0.0)).x).abs() < 1e-9
            && (cylinder_axis_dir.y - unit(p(1.0, 1.0, 0.0)).y).abs() < 1e-9,
        "{cylinder_axis_dir:?}"
    );

    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 3);
    assert!(
        dot(plane_normal, cylinder_axis_dir).abs() < 1e-9,
        "the plane normal is perpendicular to the axis: {plane_normal:?}"
    );
    assert!(
        (dot(plane_normal, p(1.0, 0.0, 0.0)) - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9,
        "the plane rotated: {plane_normal:?}"
    );
    assert!((radius - 3.0).abs() < 1e-9);
    let signed = dot(sub(cylinder_anchor, plane_anchor), plane_normal);
    assert!(
        (signed + radius).abs() < 1e-9,
        "distance = radius on the current side: {signed}"
    );

    // Again is a no-op and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled tangent mate writes nothing"
    );

    // Sliding the plane along the axis and one in-plane direction is preserved.
    let before = box_plane(&controller, 101, 3);
    let offset = add(scale(cylinder_axis_dir, 2.0), p(0.0, 0.0, 3.0));
    translate_body(&mut controller, 101, offset);
    let slid = tangent(&mut controller).expect("slide tangent");
    assert!(slid.objects.is_empty(), "the slide stays unsnapped");
    let (slid_anchor, slid_normal) = box_plane(&controller, 101, 3);
    assert!(
        (dot(slid_normal, before.1) - 1.0).abs() < 1e-9,
        "{slid_normal:?}"
    );
    let expected = add(before.0, offset);
    assert!(
        length(sub(slid_anchor, expected)) < 1e-9,
        "{slid_anchor:?} vs {expected:?}"
    );
}

#[test]
fn a_tangent_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
    tangent(&mut controller).expect("tangent mate");
    // Move the cylinder off the tangent position but keep it on the same side.
    translate_body(&mut controller, 100, p(0.0, 2.0, 0.0));
    let moved = cylinder_axis(&controller, 100).0;
    assert!((moved.y - 9.0).abs() < 1e-9, "{moved:?}");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/4", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);

    let (plane_anchor, plane_normal) = box_plane(&reopened, 101, 4);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&reopened, 100);
    assert!(dot(axis_direction, plane_normal).abs() < 1e-9);
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!((signed + radius).abs() < 1e-9, "{signed}");
    assert!(
        (axis_anchor.y - 7.0).abs() < 1e-9,
        "the reopen re-solved the tangent relation: {axis_anchor:?}"
    );
}

#[test]
fn tangent_uses_the_placement_scaled_cylinder_radius() {
    let mut controller = controller_with(scaled_database());
    select(
        &mut controller,
        &[(201, Some("brep:face:0/4")), (200, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 201, 4);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 200);
    assert!(
        (radius - 6.0).abs() < 1e-9,
        "the placement scale doubles the radius: {radius}"
    );
    assert!(dot(axis_direction, plane_normal).abs() < 1e-9);
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!((signed + radius).abs() < 1e-9, "{signed}");
}

#[test]
fn mateflip_moves_a_plane_cylinder_tangent_to_the_other_side_and_back() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    let (before_anchor, before_direction, radius) = cylinder_axis(&controller, 100);
    let before_signed = dot(sub(before_anchor, plane_anchor), plane_normal);
    assert!((before_signed + radius).abs() < 1e-9, "{before_signed}");

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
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
    let (flipped_anchor, flipped_direction, flipped_radius) = cylinder_axis(&controller, 100);
    assert!((flipped_radius - radius).abs() < 1e-9);
    let flipped_signed = dot(sub(flipped_anchor, plane_anchor), plane_normal);
    assert!(
        (flipped_signed - radius).abs() < 1e-9,
        "the flipped tangent sits on the opposite side at distance = radius: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!(length(sub(flipped_direction, before_direction)) < 1e-9);

    execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _, _) = cylinder_axis(&controller, 100);
    let back_signed = dot(sub(back_anchor, plane_anchor), plane_normal);
    assert!((back_signed - before_signed).abs() < 1e-9, "{back_signed}");
}

#[test]
fn tangent_refuses_other_reference_shapes_by_name() {
    // Whole components.
    let mut components = controller_with(component_database());
    let error = refuse_tangent(&mut components, &[(30, None), (31, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());

    // Whole bodies.
    let mut controller = controller_with(tangent_database());
    let error = refuse_tangent(&mut controller, &[(100, None), (101, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let o = p(20.0, 0.0, 0.0);
    let ax = unit(p(0.0, 1.0, 1.0));
    let cylinder_edge = cad_domain::mesh_edge_key(o, add(o, scale(ax, 10.0)));
    let box_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0));

    let cases: [[(u128, Option<&str>); 2]; 4] = [
        // planar/planar
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/4"))],
        // edge/edge
        [
            (100, Some(cylinder_edge.as_str())),
            (101, Some(box_edge.as_str())),
        ],
        // face/edge
        [
            (101, Some("brep:face:0/4")),
            (100, Some(cylinder_edge.as_str())),
        ],
        // mixed face/whole body
        [(101, Some("brep:face:0/4")), (100, None)],
    ];
    for refs in cases {
        let error = refuse_tangent(&mut controller, &refs);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
    }
}

#[test]
fn tangent_refuses_a_scalar_and_viewer_mode() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Tangent,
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
    let error = tangent(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
