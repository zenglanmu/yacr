use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);
type Axis = (Point3, Point3);

/// Face 0 of the cylinder/cone bodies is the axis surface; face 1 is a plane.
const CYL: &str = "brep:face:0/0";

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
