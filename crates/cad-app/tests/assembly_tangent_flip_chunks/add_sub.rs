use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
    Transform3,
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
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices, vec![[0, 1, 2]])
}

/// One solid body whose face 0 is a cone along `axis` and face 1 is a plane.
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
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices, vec![[0, 1, 2]])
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

/// Cylinder A (radius 3), a box whose face 4 is the +Y plane, and cylinder C
/// (radius 1): the plane/cylinder and two-cylinder flip fixtures.
fn database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0], 3.0),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
        cylinder_body(110, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0], 1.0),
    ])
}

/// Two cylinders with the same radius: external tangency is fine, the internal
/// (flipped) tangency degenerates to coaxial and is refused.
fn equal_radius_database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0], 3.0),
        cylinder_body(110, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0], 3.0),
    ])
}

/// Two cones (face 0 and planar face 1 each), a box and a cylinder for the
/// cone/cone and cylinder/cone flip fixtures and the cone/cylinder refusal.
fn cone_database() -> DrawingDatabase {
    database_with(vec![
        cone_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
        cylinder_body(102, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0], 3.0),
        cone_body(103, [5.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ])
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

/// The world anchor and unit axis of face 0 (a cone face).
fn cone_axis(controller: &HostController, id: u128) -> (Point3, Point3) {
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
        .expect("cone face");
    let BrepSurface::Cone { origin, axis, .. } = &face.surface else {
        panic!("face 0 is not a cone");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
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

/// The perpendicular separation between two parallel axes, measured from the
/// first anchor and projected off the first direction.
fn axis_separation(first_anchor: Point3, first_direction: Point3, second_anchor: Point3) -> Point3 {
    let separation = sub(second_anchor, first_anchor);
    let along = dot(separation, first_direction);
    sub(separation, scale(first_direction, along))
}
