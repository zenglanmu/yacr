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

/// One solid body whose face 0 is a cylinder along `axis` with `radius` and
/// face 1 is a plane; its display mesh is one triangle so mesh-edge keys exist.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3], radius: f64) -> DbEntity {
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
                radius,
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

/// Cylinder A (radius 3, tilted axis) and cylinder B (radius 5, different
/// tilted axis) with an initial offset and non-parallel axes.
fn cylinder_database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0], 3.0),
        cylinder_body(110, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0], 5.0),
    ])
}

/// Two coaxial cylinders along Z with anchors separated along that axis.
fn collinear_database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0),
        cylinder_body(110, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0], 5.0),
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

fn tangent_controller(drawing: DrawingDatabase, refs: &[(u128, Option<&str>)]) -> HostController {
    let mut controller = controller_with(drawing);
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

/// The perpendicular separation between two parallel axes, measured from the
/// first anchor and projected off the first direction.
fn axis_separation(first_anchor: Point3, first_direction: Point3, second_anchor: Point3) -> Point3 {
    let separation = sub(second_anchor, first_anchor);
    let along = dot(separation, first_direction);
    sub(separation, scale(first_direction, along))
}

#[test]
fn two_cylinders_are_made_externally_tangent_with_parallel_axes_and_kept_slides() {
    let mut controller = tangent_controller(
        cylinder_database(),
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    let (first_anchor_before, first_direction_before, first_radius) =
        cylinder_axis(&controller, 100);
    let (second_anchor_before, second_direction_before, second_radius) =
        cylinder_axis(&controller, 110);
    assert!((first_radius - 3.0).abs() < 1e-9, "{first_radius}");
    assert!((second_radius - 5.0).abs() < 1e-9, "{second_radius}");
    assert!(
        dot(second_direction_before, first_direction_before).abs() < 1.0 - 1e-6,
        "the initial axes are not parallel"
    );
    let initial_separation = axis_separation(
        first_anchor_before,
        first_direction_before,
        second_anchor_before,
    );
    let initial_radial = unit(initial_separation);
    let initial_along = dot(
        sub(second_anchor_before, first_anchor_before),
        first_direction_before,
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

    // The first cylinder does not move.
    let (first_anchor, first_direction, _) = cylinder_axis(&controller, 100);
    assert!(length(sub(first_anchor, first_anchor_before)) < 1e-9);
    assert!(length(sub(first_direction, first_direction_before)) < 1e-9);

    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 110);
    assert!(
        (dot(second_direction, first_direction) - 1.0).abs() < 1e-9,
        "the second axis points along the first: {second_direction:?}"
    );
    let separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(separation) - (first_radius + second_radius)).abs() < 1e-9,
        "axis distance = r1 + r2: {}",
        length(separation)
    );
    assert!(
        (dot(unit(separation), initial_radial) - 1.0).abs() < 1e-9,
        "the radial side is kept"
    );
    let along_after = dot(sub(second_anchor, first_anchor), first_direction);
    assert!(
        (along_after - initial_along).abs() < 1e-9,
        "axial position is preserved: {along_after} vs {initial_along}"
    );

    // Again is a no-op and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled tangent mate writes nothing"
    );

    // Sliding the second cylinder along its axis keeps the mate settled.
    translate_body(&mut controller, 110, scale(first_direction, 4.0));
    let slid = tangent(&mut controller).expect("slide tangent");
    assert!(slid.objects.is_empty(), "the axial slide stays unsnapped");
    let (slid_anchor, slid_direction, _) = cylinder_axis(&controller, 110);
    let expected = add(second_anchor, scale(first_direction, 4.0));
    assert!(
        length(sub(slid_anchor, expected)) < 1e-9,
        "{slid_anchor:?} vs {expected:?}"
    );
    assert!((dot(slid_direction, first_direction) - 1.0).abs() < 1e-9);
    let slid_separation = axis_separation(first_anchor, first_direction, slid_anchor);
    assert!((length(slid_separation) - (first_radius + second_radius)).abs() < 1e-9);
}

#[test]
fn two_cylinders_are_made_tangent_in_the_reverse_selection_order() {
    let mut controller = tangent_controller(
        cylinder_database(),
        &[(110, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 110);
    let (second_anchor_before, _, second_radius) = cylinder_axis(&controller, 100);
    assert!((first_radius - 5.0).abs() < 1e-9, "{first_radius}");
    assert!((second_radius - 3.0).abs() < 1e-9, "{second_radius}");
    let initial_radial = unit(axis_separation(
        first_anchor,
        first_direction,
        second_anchor_before,
    ));

    tangent(&mut controller).expect("tangent mate");

    // The first (second-selected) component moves, the first-selected stays.
    let (still_first_anchor, still_first_direction, _) = cylinder_axis(&controller, 110);
    assert!(length(sub(still_first_anchor, first_anchor)) < 1e-9);
    assert!(length(sub(still_first_direction, first_direction)) < 1e-9);

    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 100);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
    let separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!((length(separation) - (first_radius + second_radius)).abs() < 1e-9);
    assert!((dot(unit(separation), initial_radial) - 1.0).abs() < 1e-9);

    let again = tangent(&mut controller).expect("repeat tangent");
    assert!(again.objects.is_empty());
}
