#![allow(unused_imports, unused_macros)]
use super::*;

/// A block-local rectangle boundary.
pub(crate) fn clip_rect(minx: f64, miny: f64, maxx: f64, maxy: f64, visible: bool) -> BlockClip {
    BlockClip::new(vec![[minx, miny], [maxx, maxy]], true, visible)
}
/// A block-local polygon boundary.
pub(crate) fn clip_polygon(vertices: &[[f64; 2]]) -> BlockClip {
    BlockClip::new(vertices.to_vec(), true, true)
}
/// A concave six-point **L** in block space: a 10x10 square with the top-right
/// rectangle `x > 6, y > 4` removed (`4 x 6 = 24`), so its area is exactly 76.
pub(crate) fn l_shape() -> Vec<[f64; 2]> {
    vec![
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 4.0],
        [6.0, 4.0],
        [6.0, 10.0],
        [0.0, 10.0],
    ]
}
pub(crate) fn rotation_z(degrees: f64) -> Transform3 {
    let theta = degrees.to_radians();
    let mut m = Transform3::identity().matrix;
    m[0][0] = theta.cos();
    m[0][1] = -theta.sin();
    m[1][0] = theta.sin();
    m[1][1] = theta.cos();
    Transform3 { matrix: m }
}
/// A database with block 1 (one member `member` in block space) and a model
/// INSERT (entity 1) of it at `transform`, carrying `clip`.
pub(crate) fn block_db(
    member: DbEntity,
    transform: Transform3,
    clip: Option<BlockClip>,
) -> DrawingDatabase {
    let mut b = empty_db();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![member.id],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(member).unwrap();
    let mut insert = insert_entity(1, SpaceId::Model, 1, 0.0);
    insert.geometry = SemanticGeometry::Insert {
        block: BlockId(1),
        transform,
        attributes: Vec::new(),
    };
    b.insert_entity(insert).unwrap();
    let attributes = EntityRenderAttributes {
        clip,
        ..EntityRenderAttributes::default()
    };
    b.set_entity_render_attributes(EntityId(1), attributes)
        .unwrap();
    b.finish().unwrap()
}
pub(crate) fn expand(db: &DrawingDatabase) -> DisplayRepresentation {
    expand_with(db, &context())
}
pub(crate) fn expand_with(
    db: &DrawingDatabase,
    ctx: &RepresentationContext,
) -> DisplayRepresentation {
    ProviderRegistry::with_default_provider()
        .build_expanded(db, db.entity(EntityId(1)).unwrap(), ctx)
        .unwrap()
}
pub(crate) fn circle_entity(id: u128, space: SpaceId, center: Point3, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Circle {
            center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: id as i64,
    }
}
pub(crate) fn lines(rep: &DisplayRepresentation) -> Vec<Vec<Point3>> {
    rep.fragments
        .iter()
        .filter_map(|fragment| match &fragment.primitive {
            DisplayPrimitive::Lines(points) => Some(points.to_vec()),
            _ => None,
        })
        .collect()
}
pub(crate) fn triangle_mesh() -> Mesh {
    Mesh {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        vertices: vec![p(-2.0, -2.0), p(2.0, -2.0), p(0.0, 2.0)],
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
    }
}
/// A filled quad mesh covering `[0, 10]^2`: two triangles, area 100.
pub(crate) fn square_mesh() -> Mesh {
    Mesh {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        vertices: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
    }
}
/// The area of a triangle mesh in the XY plane.
pub(crate) fn mesh_area(mesh: &Mesh) -> f64 {
    let mut total = 0.0;
    for triangle in &mesh.triangles {
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        total += ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5;
    }
    total
}
/// Every mesh fragment of `rep`, flattened into one area.
pub(crate) fn clipped_mesh_area(rep: &DisplayRepresentation) -> f64 {
    rep.fragments
        .iter()
        .filter_map(|fragment| match &fragment.primitive {
            DisplayPrimitive::Mesh(mesh) => Some(mesh_area(mesh)),
            _ => None,
        })
        .sum()
}
#[test]
pub(crate) fn a_crossing_line_is_clipped_into_the_inside_run() {
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(
        member,
        Transform3::identity(),
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1, "one continuous inside run");
    assert_eq!(runs[0].len(), 2);
    assert!((runs[0][0].x + 1.0).abs() < 1e-9);
    assert!((runs[0][1].x - 1.0).abs() < 1e-9);
}
#[test]
pub(crate) fn a_fully_outside_line_emits_nothing() {
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(
        member,
        Transform3::identity(),
        Some(clip_rect(10.0, 10.0, 12.0, 12.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    assert!(
        rep.fragments.is_empty(),
        "an exact omission, not a kept line"
    );
}
#[test]
pub(crate) fn a_conic_is_sliced_analytically() {
    let member = circle_entity(11, SpaceId::Block(BlockId(1)), p(0.0, 0.0), 2.0);
    let db = block_db(
        member,
        Transform3::identity(),
        Some(clip_rect(-3.0, -1.0, 3.0, 1.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    assert!(!rep.fragments.is_empty(), "the circle crosses the window");
    for fragment in &rep.fragments {
        match &fragment.primitive {
            DisplayPrimitive::Conic(conic) => {
                // Still analytic: the center/semi-diameters are untouched and
                // only the parameter interval was cut.
                assert_eq!(conic.center, p(0.0, 0.0));
                assert!(!conic.full, "a clipped slice is not a full circle");
                assert!(conic.sweep.abs() < std::f64::consts::TAU);
                assert_eq!(fragment.precision, Precision::Analytic);
            }
            _ => panic!("expected an analytic conic slice"),
        }
    }
}
#[test]
pub(crate) fn a_mesh_triangle_is_clipped_exactly() {
    let mut member = line_entity(11, SpaceId::Block(BlockId(1)), p(0.0, 0.0), p(0.0, 0.0));
    member.geometry = SemanticGeometry::Mesh(triangle_mesh());
    let db = block_db(
        member,
        Transform3::identity(),
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    let rect = WorldRect {
        min: [-1.0, -1.0],
        max: [1.0, 1.0],
    };
    let mut meshes = 0;
    for fragment in &rep.fragments {
        if let DisplayPrimitive::Mesh(mesh) = &fragment.primitive {
            meshes += 1;
            assert!(!mesh.triangles.is_empty());
            for vertex in &mesh.vertices {
                assert!(
                    rect.contains([vertex.x, vertex.y]),
                    "clipped vertex ({}, {}) outside the boundary",
                    vertex.x,
                    vertex.y
                );
            }
        }
    }
    assert_eq!(meshes, 1, "one clipped mesh fragment");
}
/// Block 1 contains an INSERT (entity 13) of block 2, whose member is a line.
/// Both references carry a boundary, so the child is cut by the intersection.
pub(crate) fn nested_clip_db(
    outer: Option<BlockClip>,
    inner: Option<BlockClip>,
) -> DrawingDatabase {
    nested_clip_db_with_line(outer, inner, p(-5.0, 0.0), p(5.0, 0.0))
}
/// As [`nested_clip_db`], with a chosen block-2 member line.
pub(crate) fn nested_clip_db_with_line(
    outer: Option<BlockClip>,
    inner: Option<BlockClip>,
    start: Point3,
    end: Point3,
) -> DrawingDatabase {
    let mut b = empty_db();
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(21)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(line_entity(21, SpaceId::Block(BlockId(2)), start, end))
        .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(13)],
        dynamic_visibility: None,
    })
    .unwrap();
    let mut nested = insert_entity(13, SpaceId::Block(BlockId(1)), 2, 0.0);
    nested.geometry = SemanticGeometry::Insert {
        block: BlockId(2),
        transform: Transform3::identity(),
        attributes: Vec::new(),
    };
    b.insert_entity(nested).unwrap();
    b.insert_entity(insert_entity(1, SpaceId::Model, 1, 0.0))
        .unwrap();
    let inner_attributes = EntityRenderAttributes {
        clip: inner,
        ..EntityRenderAttributes::default()
    };
    b.set_entity_render_attributes(EntityId(13), inner_attributes)
        .unwrap();
    let outer_attributes = EntityRenderAttributes {
        clip: outer,
        ..EntityRenderAttributes::default()
    };
    b.set_entity_render_attributes(EntityId(1), outer_attributes)
        .unwrap();
    b.finish().unwrap()
}
#[test]
pub(crate) fn nested_clips_intersect() {
    let db = nested_clip_db(
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
        Some(clip_rect(-2.0, -1.0, 2.0, 1.0, true)),
    );
    let rep = expand(&db);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1);
    assert!((runs[0][0].x + 1.0).abs() < 1e-9, "outer boundary wins");
    assert!((runs[0][1].x - 1.0).abs() < 1e-9);
}
#[test]
pub(crate) fn disjoint_nested_clips_omit_the_instance_exactly() {
    let db = nested_clip_db(
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
        Some(clip_rect(10.0, 10.0, 12.0, 12.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    assert!(
        rep.fragments.is_empty(),
        "an empty outer∩inner intersection draws nothing"
    );
}
#[test]
pub(crate) fn a_clip_on_the_inner_reference_alone_still_cuts() {
    let db = nested_clip_db(None, Some(clip_rect(-2.0, -1.0, 2.0, 1.0, true)));
    let rep = expand(&db);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1);
    assert!((runs[0][0].x + 2.0).abs() < 1e-9);
    assert!((runs[0][1].x - 2.0).abs() < 1e-9);
}
#[test]
pub(crate) fn an_off_clip_applies_nothing() {
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(
        member,
        Transform3::identity(),
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, false)),
    );
    let rep = expand(&db);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1);
    assert!(
        (runs[0][0].x + 5.0).abs() < 1e-9,
        "OFF keeps the full member"
    );
    assert!((runs[0][1].x - 5.0).abs() < 1e-9);
}
#[test]
pub(crate) fn a_rotated_insert_clips_to_the_quad_its_corners_span_not_its_envelope() {
    // The block-local square (-1,-1)..(1,1) rotated 45 degrees is a diamond with
    // vertices (0, ±√2) and (±√2, 0). Its axis-aligned envelope is
    // x, y ∈ [-√2, √2], so a line along the rotated block x-axis would survive
    // for length 4 if the envelope were used — the diamond gives length 2.
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(
        member,
        rotation_z(45.0),
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
    );
    let rep = expand(&db);
    assert_eq!(
        rep.completeness,
        Completeness::Complete,
        "a rotated rectangle is a renderable region now: {:?}",
        rep.diagnostics
    );
    assert!(rep.diagnostics.is_empty(), "{:?}", rep.diagnostics);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1, "one inside run along the diagonal");
    let (a, b) = (runs[0][0], runs[0][1]);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    assert!(
        (a.x + half).abs() < 1e-9 && (a.y + half).abs() < 1e-9,
        "{a:?}"
    );
    assert!(
        (b.x - half).abs() < 1e-9 && (b.y - half).abs() < 1e-9,
        "{b:?}"
    );
    let length = (b.x - a.x).hypot(b.y - a.y);
    assert!(
        (length - 2.0).abs() < 1e-9,
        "the quad's own diagonal is 2, the envelope's would be 4; got {length}"
    );
}
#[test]
pub(crate) fn a_sheared_insert_clips_to_the_parallelogram() {
    // A shear (x, y) -> (x, y + x) turns the block-local square into the
    // parallelogram |x| <= 1, |y - x| <= 1. A vertical world line at x = 0.5 is
    // inside for y ∈ [-0.5, 1.5] (length 2); the envelope y ∈ [-2, 2] would keep
    // length 4.
    let mut shear = Transform3::identity().matrix;
    shear[1][0] = 1.0;
    let shear = Transform3 { matrix: shear };
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(0.5, -3.0), p(0.5, 3.0));
    let db = block_db(member, shear, Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)));
    let rep = expand(&db);
    assert_eq!(rep.completeness, Completeness::Complete);
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1);
    let (a, b) = (runs[0][0], runs[0][1]);
    assert!(
        (a.x - 0.5).abs() < 1e-9 && (a.y + 0.5).abs() < 1e-9,
        "{a:?}"
    );
    assert!(
        (b.x - 0.5).abs() < 1e-9 && (b.y - 1.5).abs() < 1e-9,
        "{b:?}"
    );
}
