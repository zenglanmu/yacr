#![allow(unused_imports, unused_macros)]
use super::*;

/// Deterministic xorshift so a failing scene is reproducible.
pub(crate) struct XorShift(u64);
impl XorShift {
    pub(crate) fn new(seed: u64) -> Self {
        XorShift(seed | 1)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f64(&mut self, lo: f64, hi: f64) -> f64 {
        let unit = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        lo + (hi - lo) * unit
    }
    fn unit(&mut self) -> f64 {
        self.f64(0.0, 1.0)
    }
    fn index(&mut self, len: usize) -> usize {
        (self.next_u64() % len as u64) as usize
    }
}
pub(crate) fn rand_point(rng: &mut XorShift, span: f64) -> Point3 {
    p(
        rng.f64(-span, span),
        rng.f64(-span, span),
        rng.f64(-span, span),
    )
}
pub(crate) fn rand_mesh(rng: &mut XorShift, span: f64) -> Mesh {
    let base = rand_point(rng, span);
    let vertices = vec![
        base,
        p(base.x + rng.f64(0.5, 3.0), base.y, base.z),
        p(
            base.x,
            base.y + rng.f64(0.5, 3.0),
            base.z + rng.f64(-1.0, 1.0),
        ),
    ];
    // Half the meshes carry a stable face source (sub-element addressable),
    // half do not (the hit then reports an unresolved sub-element reason).
    let face_sources = if rng.unit() < 0.5 {
        vec![Some(SubElementId {
            source_key: "face-0".into(),
            topology_revision: Revision(0),
        })]
    } else {
        Vec::new()
    };
    Mesh {
        vertices,
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources,
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
pub(crate) fn rand_polyline(rng: &mut XorShift, span: f64) -> SemanticGeometry {
    let n = 2 + rng.index(5);
    let points: Vec<Point3> = (0..n).map(|_| rand_point(rng, span)).collect();
    let bulges: Vec<f64> = (0..n)
        .map(|_| {
            if rng.unit() < 0.4 {
                rng.f64(-1.0, 1.0)
            } else {
                0.0
            }
        })
        .collect();
    SemanticGeometry::Polyline {
        points,
        bulges,
        closed: rng.unit() < 0.3,
        width: 0.0,
    }
}
pub(crate) fn rand_spline(rng: &mut XorShift, span: f64) -> SemanticGeometry {
    let n = 3 + rng.index(3);
    let control_points: Vec<Point3> = (0..n).map(|_| rand_point(rng, span)).collect();
    let degree = 2u32;
    let mut knots: Vec<f64> = (0..(n + degree as usize + 1)).map(|i| i as f64).collect();
    // Occasionally malformed weights/knots: the tessellator then falls back
    // to the control points, which must still be bounded conservatively.
    if rng.unit() < 0.3 {
        let k = rng.index(n);
        knots[k] = f64::NAN;
    }
    let weights: Vec<f64> = (0..n)
        .map(|_| {
            if rng.unit() < 0.25 {
                0.0
            } else {
                rng.f64(0.2, 3.0)
            }
        })
        .collect();
    SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        closed: false,
    }
}
pub(crate) fn rand_geometry(rng: &mut XorShift, span: f64) -> SemanticGeometry {
    match rng.index(15) {
        0 => SemanticGeometry::Line {
            start: rand_point(rng, span),
            end: rand_point(rng, span),
        },
        1 => rand_polyline(rng, span),
        2 => SemanticGeometry::Circle {
            center: rand_point(rng, span),
            normal: p(0.0, 0.0, 1.0),
            radius: rng.f64(0.1, span * 0.3),
        },
        3 => SemanticGeometry::Arc {
            center: rand_point(rng, span),
            normal: p(0.0, 0.0, 1.0),
            radius: rng.f64(0.1, span * 0.3),
            start: rng.f64(-3.0, 3.0),
            sweep: rng.f64(-3.0, 3.0),
        },
        4 => SemanticGeometry::Ellipse {
            center: rand_point(rng, span),
            normal: p(0.0, 0.0, 1.0),
            major_axis: p(rng.f64(0.1, span * 0.3), 0.0, 0.0),
            ratio: rng.f64(0.1, 1.0),
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        5 => rand_spline(rng, span),
        6 => SemanticGeometry::Point(rand_point(rng, span)),
        7 => SemanticGeometry::Mesh(rand_mesh(rng, span)),
        8 => SemanticGeometry::Text {
            text: "abc".into(),
            position: rand_point(rng, span),
            style: StyleId(0),
            height: rng.f64(0.5, 5.0),
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        9 => SemanticGeometry::Shape {
            shape_name: "shape".into(),
            code: 1,
            position: rand_point(rng, span),
            size: rng.f64(0.2, 2.0),
            rotation: 0.0,
            font: None,
        },
        10 => SemanticGeometry::Mask {
            boundary: (0..4).map(|_| rand_point(rng, span)).collect(),
            inverted: false,
        },
        11 => SemanticGeometry::Image {
            origin: rand_point(rng, span),
            u: p(rng.f64(0.01, 0.2), 0.0, 0.0),
            v: p(0.0, rng.f64(0.01, 0.2), 0.0),
            pixels: [rng.f64(1.0, 20.0), rng.f64(1.0, 20.0)],
            file: None,
            clip: None,
            visible: true,
            adjust: ImageAdjust::default(),
        },
        12 => SemanticGeometry::Opaque {
            type_key: "AcDbUnknown".into(),
            version: 1,
            payload: vec![1, 2, 3],
        },
        13 => {
            let children = (0..1 + rng.index(3))
                .map(|_| rand_geometry(rng, span))
                .collect();
            SemanticGeometry::Compound(children)
        }
        _ => SemanticGeometry::Line {
            start: rand_point(rng, span),
            end: rand_point(rng, span),
        },
    }
}
/// A random model space with two blocks (one nested), INSERT placements and
/// a spread of every supported geometry family.
pub(crate) fn random_scene(rng: &mut XorShift, entities: usize, span: f64) -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(0x5104));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(900)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(901), EntityId(902)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(space_entity(
        900,
        rand_geometry(rng, span),
        0,
        SpaceId::Block(BlockId(0)),
    ))
    .unwrap();
    b.insert_entity(space_entity(
        901,
        rand_geometry(rng, span),
        0,
        SpaceId::Block(BlockId(1)),
    ))
    .unwrap();
    // A nested INSERT: block 1 places block 0.
    b.insert_entity(space_entity(
        902,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(rand_point(rng, span * 0.2)),
            attributes: Vec::new(),
        },
        1,
        SpaceId::Block(BlockId(1)),
    ))
    .unwrap();
    for i in 0..entities {
        let id = 1000 + i as u128;
        let geometry = if i.is_multiple_of(4) {
            SemanticGeometry::Insert {
                block: if i.is_multiple_of(8) {
                    BlockId(1)
                } else {
                    BlockId(0)
                },
                transform: Transform3::translation(rand_point(rng, span)),
                attributes: Vec::new(),
            }
        } else {
            rand_geometry(rng, span)
        };
        b.insert_entity(model_entity(id, geometry, i as i64))
            .unwrap();
    }
    b.finish().unwrap()
}
pub(crate) fn nondegenerate_ray(rng: &mut XorShift, span: f64) -> Ray3 {
    loop {
        let ray = Ray3 {
            origin: rand_point(rng, span * 1.2),
            direction: rand_point(rng, 1.0),
        };
        let len = ray
            .direction
            .x
            .hypot(ray.direction.y)
            .hypot(ray.direction.z);
        if len > 1e-3 {
            return ray;
        }
    }
}
#[test]
pub(crate) fn indexed_and_exhaustive_picks_agree_over_random_scenes() {
    for seed in 0..16u64 {
        let mut rng = XorShift::new(
            0x00C0_FFEE_0000_u64.wrapping_add(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        );
        let span = [2.0, 50.0, 500.0][(seed % 3) as usize];
        let db = random_scene(&mut rng, 24 + (seed as usize % 5) * 16, span);
        let doc = DocumentId(0x5104);
        let index = PickIndex::build(&db, doc).unwrap();
        for _ in 0..30 {
            let ray = nondegenerate_ray(&mut rng, span);
            let tolerance = [1e-6, 1e-3, 0.5, span * 0.01, span * 0.2][rng.index(5)];
            let options = PickOptions::new(tolerance).unwrap();
            let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
            let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
            assert_eq!(
                indexed, exhaustive,
                "seed={seed} span={span} ray={ray:?} tolerance={tolerance}"
            );
        }
    }
}
#[test]
pub(crate) fn indexed_pick_agrees_at_the_predicate_tolerance_floor() {
    // The smallest legal pick tolerance (the policy's `computation_world`)
    // forces heavy curve tessellation; the index must still agree.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(0x7003));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
            control_points: vec![p(0.0, 0.0, 0.0), p(4.0, 6.0, 1.0), p(8.0, -3.0, 2.0)],
            weights: vec![1.0, 1.0, 1.0],
            closed: false,
        },
        0,
    ))
    .unwrap();
    b.insert_entity(model_entity(
        2,
        SemanticGeometry::Polyline {
            points: vec![p(1.0, 1.0, 0.0), p(5.0, 1.0, 0.0), p(9.0, 3.0, 0.0)],
            bulges: vec![0.5, -0.25, 0.0],
            closed: false,
            width: 0.0,
        },
        1,
    ))
    .unwrap();
    b.insert_entity(model_entity(
        3,
        SemanticGeometry::Circle {
            center: p(4.0, 4.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 3.0,
        },
        2,
    ))
    .unwrap();
    b.insert_entity(model_entity(
        4,
        SemanticGeometry::Mesh(rand_mesh(&mut XorShift::new(5), 4.0)),
        3,
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let doc = DocumentId(0x7003);
    let index = PickIndex::build(&db, doc).unwrap();
    let options = PickOptions::new(TolerancePolicy::default().computation_world).unwrap();
    let mut rng = XorShift::new(0x5A5A_5A5A);
    for _ in 0..40 {
        let ray = nondegenerate_ray(&mut rng, 6.0);
        let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
        let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
        assert_eq!(indexed, exhaustive, "ray={ray:?}");
    }
}
#[test]
pub(crate) fn indexed_pick_agrees_on_a_ray_that_hits_nothing() {
    let mut rng = XorShift::new(0x1234_5678);
    let db = random_scene(&mut rng, 60, 10.0);
    let doc = DocumentId(0x5104);
    let index = PickIndex::build(&db, doc).unwrap();
    // A vertical ray far above everything: no geometry can be within tol.
    let ray = Ray3 {
        origin: p(1e6, 1e6, 1e6),
        direction: p(0.0, 0.0, -1.0),
    };
    let options = PickOptions::new(1e-6).unwrap();
    let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
    let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
    assert_eq!(indexed, exhaustive);
    assert!(indexed.hit.is_none());
}
