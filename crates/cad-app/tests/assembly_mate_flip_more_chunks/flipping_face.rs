use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement,
    BrepShell, BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId,
    SubElementId, Transform3,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn unit(v: Point3) -> Point3 {
    let len = v.x.hypot(v.y).hypot(v.z);
    p(v.x / len, v.y / len, v.z / len)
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
            let first = corners[cycle[0]];
            let u_dir = unit(sub(corners[cycle[1]], first));
            let normal = unit(cross(
                sub(corners[cycle[1]], first),
                sub(corners[cycle[2]], first),
            ));
            planar_face(face as u32, first, normal, u_dir)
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
    body(id, faces, corners.to_vec(), triangles)
}

fn body(
    id: u128,
    faces: Vec<BrepFace>,
    vertices: Vec<Point3>,
    triangles: Vec<[u32; 3]>,
) -> DbEntity {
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

/// Two boxes at the origin: face 3 of both is the +X plane, so an angle or
/// perpendicular face mate between them starts from identical +X normals.
fn body_database() -> DrawingDatabase {
    database_with(vec![
        box_body(100, [0.0, 0.0, 0.0], 10.0),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
    ])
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

fn insert_at(id: u128, block: BlockId, at: [f64; 2]) -> DbEntity {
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
            transform: Transform3::translation(Point3 {
                x: at[0],
                y: at[1],
                z: 0.0,
            }),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

/// Two whole components: A at the origin and B at (5, 2), both with local X
/// along world X. The origin direction from A to B is (5, 2).
fn insert_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member_id) in [(BlockId(10), "COMP_A", 20), (BlockId(11), "COMP_B", 21)] {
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
        .insert_entity(insert_at(30, BlockId(10), [0.0, 0.0]))
        .expect("insert A");
    builder
        .insert_entity(insert_at(31, BlockId(11), [5.0, 2.0]))
        .expect("insert B");
    builder.finish().expect("database")
}

fn database_with(entities: Vec<DbEntity>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in entities {
        builder.insert_entity(entity).expect("entity");
    }
    builder.finish().expect("database")
}

fn controller_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(drawing);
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

fn select_components(controller: &mut HostController, ids: &[u128]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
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

fn mate_spec(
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

fn x_axis(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("insert");
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => Point3 {
            x: transform.matrix[0][0],
            y: transform.matrix[1][0],
            z: transform.matrix[2][0],
        },
        other => panic!("not an insert: {other:?}"),
    }
}

fn insertion(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("insert");
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => Point3 {
            x: transform.matrix[0][3],
            y: transform.matrix[1][3],
            z: transform.matrix[2][3],
        },
        other => panic!("not an insert: {other:?}"),
    }
}

fn assert_normal(actual: Point3, expected: Point3, context: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{context}: {actual:?} != {expected:?}"
    );
}

fn assert_point(actual: Point3, expected: Point3, context: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{context}: {actual:?} != {expected:?}"
    );
}

fn applied_angle_diagnostic(outcome: &CommandOutcome, token: &str) -> bool {
    outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied"
            && diagnostic.message.contains(token)
            && diagnostic.message.contains("flipped=true")
    })
}

fn q60() -> Point3 {
    p(0.5, 0.0, 3.0_f64.sqrt() / 2.0)
}

#[test]
fn flipping_a_face_angle_mate_mirrors_the_second_normal_and_survives_reopen() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    let (_, first_normal) = box_plane(&controller, 100, 3);
    assert_normal(first_normal, p(1.0, 0.0, 0.0), "first normal");
    let (anchor, normal) = box_plane(&controller, 101, 3);
    assert_normal(
        normal,
        q60(),
        "the initial 60 degree solve lands on one side",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_flipped, normal_flipped) = box_plane(&controller, 101, 3);
    assert_normal(
        normal_flipped,
        p(0.5, 0.0, -3.0_f64.sqrt() / 2.0),
        "the flip mirrors the normal to the other side at the same 60 degrees",
    );
    assert!(
        (dot(first_normal, normal_flipped).clamp(-1.0, 1.0).acos() - 60.0_f64.to_radians()).abs()
            < 1e-9,
        "the unsigned angle is unchanged"
    );
    assert!(
        dot(first_normal, normal_flipped) > 0.0,
        "the second normal is not reversed, only mirrored across the first reference"
    );
    assert_point(anchor_flipped, anchor, "the face anchor stays fixed");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(
        undo_depth(&controller),
        depth_before + 1,
        "one transaction / one undo step"
    );
    assert!(
        applied_angle_diagnostic(&outcome, "angle"),
        "the diagnostic names the angle kind and flipped=true"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    let (_, normal_back) = box_plane(&controller, 101, 3);
    assert_normal(normal_back, q60(), "the second flip mirrors back");
    assert!(!controller.session.assembly_mates[0].flipped);

    // Flip once more and round-trip through a snapshot: the flag is persisted
    // and the reopened solve keeps the mirrored side.
    mateflip(&mut controller).expect("MATEFLIP again");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("flipped-angle".into()),
        )
        .expect("install");
    assert!(reopened.session.assembly_mates[0].flipped);
    let (_, reopened_normal) = box_plane(&reopened, 101, 3);
    assert_normal(
        reopened_normal,
        p(0.5, 0.0, -3.0_f64.sqrt() / 2.0),
        "reopen keeps the flipped side",
    );
}
