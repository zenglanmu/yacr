//! Concentric mates on two cylindrical B-rep faces: the second axis is made
//! collinear with the first, the axial slide is kept, flip reverses the axis,
//! and the persisted row survives reopen. Non-cylindrical references, whole
//! components, scalars and viewer mode are refused by name.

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

/// One solid body whose face 0 is a cylinder along `axis` and face 1 is a
/// plane (so planar/edge/mixed selections can be refused). Its display mesh is
/// one triangle so mesh-edge keys exist too.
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
        .insert_entity(cylinder_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("body A");
    builder
        .insert_entity(cylinder_body(101, [10.0, 5.0, 7.0], [1.0, 0.0, 0.0]))
        .expect("body B");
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

fn concentric(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Concentric,
            value: None,
        }),
    )
}

/// The world anchor and unit axis of face 0's cylinder.
fn cylinder_axis(controller: &HostController, id: u128) -> (Point3, Point3) {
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
    let BrepSurface::Cylinder { origin, axis, .. } = &face.surface else {
        panic!("face 0 is not a cylinder");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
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

fn concentric_controller() -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    controller
}

#[test]
fn a_concentric_mate_aligns_two_cylinder_axes_and_keeps_the_axial_slide() {
    let mut controller = concentric_controller();
    let outcome = concentric(&mut controller).expect("concentric mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Concentric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (a_anchor, a_axis) = cylinder_axis(&controller, 100);
    let (b_anchor, b_axis) = cylinder_axis(&controller, 101);
    assert!(
        dot(b_axis, a_axis) > 1.0 - 1e-9,
        "the second axis points the same way: {b_axis:?}"
    );
    assert!(
        line_distance(b_anchor, a_anchor, a_axis) < 1e-9,
        "the second axis lies on the first: {b_anchor:?}"
    );
    assert!(
        (dot(sub(b_anchor, a_anchor), a_axis) - 7.0).abs() < 1e-9,
        "the axial slide keeps B's z=7 position: {b_anchor:?}"
    );

    // Solving the same pair again is a no-op and dedupes.
    let again = concentric(&mut controller).expect("repeat concentric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled concentric mate writes nothing"
    );
    let (again_anchor, again_axis) = cylinder_axis(&controller, 101);
    assert!(dot(again_axis, a_axis) > 1.0 - 1e-9);
    assert!(line_distance(again_anchor, a_anchor, a_axis) < 1e-9);
}

#[test]
fn a_component_that_moves_off_the_axis_is_pulled_back_without_losing_its_slide() {
    let mut controller = concentric_controller();
    concentric(&mut controller).expect("concentric mate");
    let (a_anchor, a_axis) = cylinder_axis(&controller, 100);

    translate_body(&mut controller, 101, p(4.0, -3.0, 2.0));
    let (moved_anchor, _) = cylinder_axis(&controller, 101);
    assert!(line_distance(moved_anchor, a_anchor, a_axis) > 1.0);

    concentric(&mut controller).expect("re-solve concentric");
    let (pulled_anchor, pulled_axis) = cylinder_axis(&controller, 101);
    assert!(dot(pulled_axis, a_axis) > 1.0 - 1e-9);
    assert!(line_distance(pulled_anchor, a_anchor, a_axis) < 1e-9);
    assert!(
        (dot(sub(pulled_anchor, a_anchor), a_axis) - 9.0).abs() < 1e-9,
        "the +2 axial move is preserved: {pulled_anchor:?}"
    );
}

#[test]
fn a_concentric_flip_reverses_the_axis_and_survives_reopen() {
    let mut controller = concentric_controller();
    concentric(&mut controller).expect("concentric mate");
    let (a_anchor, a_axis) = cylinder_axis(&controller, 100);
    let (_, aligned_axis) = cylinder_axis(&controller, 101);
    assert!((dot(aligned_axis, a_axis) - 1.0).abs() < 1e-9);

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=true")
    }));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_axis) = cylinder_axis(&controller, 101);
    assert!(
        (dot(flipped_axis, a_axis) + 1.0).abs() < 1e-9,
        "the flipped axis points the other way: {flipped_axis:?}"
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
            Some("concentric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Concentric
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_axis) = cylinder_axis(&reopened, 101);
    assert!((dot(reopened_axis, a_axis) + 1.0).abs() < 1e-9);
    assert!(line_distance(reopened_anchor, a_anchor, a_axis) < 1e-9);
}

#[test]
fn concentric_refuses_whole_components_and_non_cylindrical_references_by_name() {
    // Whole component INSERTs: no sub-element references.
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, component_database());
    select(&mut controller, &[(30, None), (31, None)]);
    let error = concentric(&mut controller).expect_err("whole components");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Whole body entities without a sub-element are refused the same way.
    let mut controller = concentric_controller();
    select(&mut controller, &[(100, None), (101, None)]);
    let error = concentric(&mut controller).expect_err("whole bodies");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Two cylinders: planar/planar, edge/edge, face/edge and cylinder/edge.
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(10.0, 5.0, 7.0), p(20.0, 5.0, 7.0));
    let mut controller = concentric_controller();
    let cases: [[(u128, Option<&str>); 2]; 4] = [
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
        [(100, Some(a_edge.as_str())), (101, Some(b_edge.as_str()))],
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/0")), (101, Some(b_edge.as_str()))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = concentric(&mut controller).expect_err("non-cylindrical references");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
    }

    // Cylindrical faces are still refused by an axis-less coincident mate.
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Coincident,
            value: None,
        }),
    )
    .expect_err("axis with coincident");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
}

#[test]
fn concentric_refuses_a_scalar_and_viewer_mode() {
    let mut controller = concentric_controller();
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Concentric,
            value: Some(5.0),
        }),
    )
    .expect_err("a scalar");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.value")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs([
        SelectionRef {
            document,
            entity: EntityId(100),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            }),
        },
        SelectionRef {
            document,
            entity: EntityId(101),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/0".into(),
                topology_revision: Revision(0),
            }),
        },
    ]);
    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = concentric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
