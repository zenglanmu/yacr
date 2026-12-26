//! Concentric mates on conical B-rep faces: a cone contributes only its axis
//! (the reference-section anchor and unit direction, no radius), so two cones
//! or a cone and a cylinder become coaxial while the axial slide stays free,
//! flip reverses the axis, the row survives reopen, one mate is one undo
//! record, and tangent still refuses conical faces by name. Cone faces raise
//! no new mate kind, field or snapshot minor.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AppMode, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement,
    BrepShell, BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId,
    SubElementId, Transform3,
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

/// Face 1 shared by the cone and cylinder fixtures: a plane, so planar and
/// mixed selections can be refused by name.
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

/// One solid body whose face 0 is a cone along `axis` (radius 3 at `origin`,
/// half-angle with sin 0.6 / cos 0.8) and face 1 is a plane. Its display mesh
/// is one triangle so mesh-edge keys exist too.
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
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices)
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
        plane_face(1, o, ax, u),
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices)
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
        .insert_entity(cone_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("cone A");
    builder
        .insert_entity(cone_body(101, [10.0, 5.0, 7.0], [1.0, 0.0, 0.0]))
        .expect("cone B");
    builder
        .insert_entity(cylinder_body(102, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder C");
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

/// The world anchor and unit axis of face 0 (a cylinder or a cone).
fn face_axis(controller: &HostController, id: u128) -> (Point3, Point3) {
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

fn blank_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, drawing);
    controller
}

fn cone_controller() -> HostController {
    let mut controller = blank_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    controller
}

#[test]
fn two_conical_faces_are_concentric_and_resolve_idempotently() {
    let mut controller = cone_controller();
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

    let (a_anchor, a_axis) = face_axis(&controller, 100);
    let (b_anchor, b_axis) = face_axis(&controller, 101);
    assert!(
        dot(b_axis, a_axis) > 1.0 - 1e-9,
        "the second cone axis points the same way: {b_axis:?}"
    );
    assert!(
        line_distance(b_anchor, a_anchor, a_axis) < 1e-9,
        "the second cone axis lies on the first: {b_anchor:?}"
    );
    assert!(
        (dot(sub(b_anchor, a_anchor), a_axis) - 7.0).abs() < 1e-9,
        "the axial slide keeps the cone origin's z=7 position: {b_anchor:?}"
    );

    // Solving the same pair again is a no-op and dedupes.
    let again = concentric(&mut controller).expect("repeat concentric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled concentric cone mate writes nothing"
    );
    let (again_anchor, again_axis) = face_axis(&controller, 101);
    assert!(dot(again_axis, a_axis) > 1.0 - 1e-9);
    assert!(line_distance(again_anchor, a_anchor, a_axis) < 1e-9);
}

#[test]
fn a_flipped_conical_concentric_mate_reverses_the_axis_and_survives_reopen() {
    let mut controller = cone_controller();
    concentric(&mut controller).expect("concentric mate");
    let (a_anchor, a_axis) = face_axis(&controller, 100);
    let (_, aligned_axis) = face_axis(&controller, 101);
    assert!((dot(aligned_axis, a_axis) - 1.0).abs() < 1e-9);

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=true")
    }));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_axis) = face_axis(&controller, 101);
    assert!(
        (dot(flipped_axis, a_axis) + 1.0).abs() < 1e-9,
        "the flipped cone axis points the other way: {flipped_axis:?}"
    );
    assert!(line_distance(flipped_anchor, a_anchor, a_axis) < 1e-9);
    assert!(
        (dot(sub(flipped_anchor, a_anchor), a_axis) - 7.0).abs() < 1e-9,
        "flipping keeps the axial slide: {flipped_anchor:?}"
    );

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
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("cone-concentric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Concentric
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_axis) = face_axis(&reopened, 101);
    assert!((dot(reopened_axis, a_axis) + 1.0).abs() < 1e-9);
    assert!(line_distance(reopened_anchor, a_anchor, a_axis) < 1e-9);

    // Moving off the axis and re-solving pulls the cone back while keeping
    // the (flipped) direction and the axial slide.
    translate_body(&mut reopened, 101, p(4.0, -3.0, 2.0));
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    concentric(&mut reopened).expect("re-solve concentric");
    let (moved_anchor, moved_axis) = face_axis(&reopened, 101);
    assert!(line_distance(moved_anchor, a_anchor, a_axis) < 1e-9);
    assert!((dot(moved_axis, a_axis) + 1.0).abs() < 1e-9);
    assert!(
        (dot(sub(moved_anchor, a_anchor), a_axis) - 9.0).abs() < 1e-9,
        "the +2 axial move is preserved: {moved_anchor:?}"
    );
}

#[test]
fn a_conical_face_and_a_cylindrical_face_are_concentric_in_either_order() {
    // (first, second, slide of the second anchor along the first axis).
    let cases = [
        (100u128, 102u128, 4.0f64, "cone then cylinder"),
        (102u128, 100u128, -8.0f64, "cylinder then cone"),
    ];
    for (first, second, expected_slide, label) in cases {
        let mut controller = blank_with(database());
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        concentric(&mut controller).unwrap_or_else(|error| panic!("{label}: {error}"));
        let (a_anchor, a_axis) = face_axis(&controller, first);
        let (b_anchor, b_axis) = face_axis(&controller, second);
        assert!(
            dot(b_axis, a_axis) > 1.0 - 1e-9,
            "{label}: the second axis points the same way: {b_axis:?}"
        );
        assert!(
            line_distance(b_anchor, a_anchor, a_axis) < 1e-9,
            "{label}: the second axis lies on the first: {b_anchor:?}"
        );
        assert!(
            (dot(sub(b_anchor, a_anchor), a_axis) - expected_slide).abs() < 1e-9,
            "{label}: the axial slide is preserved: {b_anchor:?}"
        );
    }
}

#[test]
fn a_concentric_cone_mate_is_one_undo_record() {
    let mut controller = cone_controller();
    let document = controller.document_id;
    let (before_anchor, before_axis) = face_axis(&controller, 101);
    assert!(
        length(sub(before_anchor, p(10.0, 5.0, 7.0))) < 1e-9,
        "{before_anchor:?}"
    );
    let before_undo = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let outcome = concentric(&mut controller).expect("concentric mate");
    assert!(!outcome.objects.is_empty(), "the second cone is moved");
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
    let (after_anchor, _) = face_axis(&controller, 101);
    assert!(length(sub(after_anchor, before_anchor)) > 1.0);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_axis) = face_axis(&controller, 101);
    assert!(
        length(sub(undone_anchor, before_anchor)) < 1e-9,
        "undo restores the pre-mate cone anchor: {undone_anchor:?}"
    );
    assert!(
        length(sub(undone_axis, before_axis)) < 1e-9,
        "undo restores the pre-mate cone axis: {undone_axis:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn tangent_refuses_conical_faces_by_name() {
    let mut controller = blank_with(database());
    let cases: [[(u128, Option<&str>); 2]; 5] = [
        // cone + plane, plane + cone
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(101, Some("brep:face:0/1")), (100, Some("brep:face:0/0"))],
        // cone + cone
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        // cylinder + cone, cone + cylinder
        [(102, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (102, Some("brep:face:0/0"))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = mate(&mut controller, MateKind::Tangent).expect_err("cone tangent");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
    }
}

#[test]
fn concentric_refuses_non_axis_references_and_cone_faces_need_concentric_or_tangent() {
    // Whole component INSERTs: no sub-element references.
    let mut components = blank_with(component_database());
    select(&mut components, &[(30, None), (31, None)]);
    let error = concentric(&mut components).expect_err("whole components");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());

    // Whole bodies without a sub-element are refused the same way.
    let mut controller = cone_controller();
    select(&mut controller, &[(100, None), (101, None)]);
    let error = concentric(&mut controller).expect_err("whole bodies");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Planar/planar, cone/plane, edge/edge and cone/edge.
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(10.0, 5.0, 7.0), p(20.0, 5.0, 7.0));
    let cases: [[(u128, Option<&str>); 2]; 4] = [
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some(a_edge.as_str())), (101, Some(b_edge.as_str()))],
        [(100, Some("brep:face:0/0")), (101, Some(b_edge.as_str()))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = concentric(&mut controller).expect_err("non-axis references");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
    }

    // A cone face is an axis reference: axis-less sub-element mates refuse it
    // (two cone axes are accepted by concentric and parallel).
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    for kind in [MateKind::Coincident, MateKind::Perpendicular] {
        let error = mate(&mut controller, kind).expect_err("cone axis with axis-less mate");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{kind:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{kind:?}");
    }

    // A conical face cannot stand in for a planar symmetric reference either.
    select(
        &mut controller,
        &[
            (100, Some("brep:face:0/0")),
            (100, Some("brep:face:0/1")),
            (101, Some("brep:face:0/1")),
        ],
    );
    let error = mate(&mut controller, MateKind::Symmetric).expect_err("cone symmetric");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Viewer mode still refuses before any geometry is written.
    let mut viewer = cone_controller();
    viewer.session.switch_mode(AppMode::Viewer).expect("viewer");
    let error = concentric(&mut viewer).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(viewer.session.assembly_mates.is_empty());
}
