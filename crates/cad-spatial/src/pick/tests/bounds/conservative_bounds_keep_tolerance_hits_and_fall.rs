#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn conservative_bounds_keep_tolerance_hits_and_fall_back_for_bulged_polylines() {
    let ray = ray(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let options = PickOptions::new(0.1).unwrap();
    let near = SemanticGeometry::Circle {
        center: p(0.15, 0.0, 3.0),
        normal: p(0.0, 0.0, 1.0),
        radius: 0.05,
    };
    assert!(matches!(
        hit_geometry(&ray, &near, &Transform3::identity(), &options).unwrap(),
        PickOutcome::Hit(_)
    ));
    let bulged = SemanticGeometry::Polyline {
        points: vec![p(100.0, 0.0, 0.0), p(101.0, 0.0, 0.0)],
        bulges: vec![1.0],
        closed: false,
        width: 0.0,
    };
    assert!(local_pick_bounds(&bulged).is_none());
    assert!(local_pick_bounds(&SemanticGeometry::Opaque {
        type_key: "UNKNOWN".into(),
        version: 1,
        payload: Vec::new()
    })
    .is_none());
}
#[test]
pub(crate) fn conservative_bounds_account_for_transforms_and_mesh_vertices() {
    let mut transform = Transform3::identity();
    transform.matrix[0][3] = 20.0;
    let point = SemanticGeometry::Point(p(0.0, 0.0, 2.0));
    let ray = ray(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let options = PickOptions::new(0.01).unwrap();
    assert_eq!(
        hit_geometry(&ray, &point, &transform, &options).unwrap(),
        PickOutcome::Miss
    );

    let mesh = SemanticGeometry::Mesh(Mesh {
        vertices: vec![p(30.0, 0.0, 1.0)],
        triangles: Vec::new(),
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    });
    assert_eq!(
        hit_geometry(&ray, &mesh, &Transform3::identity(), &options).unwrap(),
        PickOutcome::Miss
    );
}
#[test]
pub(crate) fn huge_mesh_preserves_barycentric_slack_outside_tolerance_bounds() {
    // The existing triangle test allows u down to -1e-12. Across an edge
    // 1e9 units long, this accepts a point 5e-7 units outside the triangle,
    // even though the pick tolerance is only 1e-9.
    let mesh = SemanticGeometry::Mesh(Mesh {
        vertices: vec![p(0.0, 0.0, 1.0), p(1e9, 0.0, 1.0), p(0.0, 1e9, 1.0)],
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    });
    assert!(local_pick_bounds(&mesh).is_none());
    let ray = ray(p(-5e-7, 1.0, 0.0), p(0.0, 0.0, 1.0));
    let options = PickOptions::new(1e-9)
        .unwrap()
        .with_back_faces(BackFacePolicy::DoubleSided);
    assert!(matches!(
        hit_geometry(&ray, &mesh, &Transform3::identity(), &options).unwrap(),
        PickOutcome::Hit(_)
    ));
}
#[test]
pub(crate) fn hatch_local_pick_bounds_are_the_boundary_vertices() {
    // ADR 0018 A.2/E: the hatch keeps its precise local bound rather than
    // degrading to the item AABB (the previous wildcard returned `None`).
    let hatch = hatch_semantics();
    let (min, max) = local_pick_bounds(&hatch).expect("precise hatch bounds");
    assert!((min.x).abs() < 1e-9 && (min.y).abs() < 1e-9, "{min:?}");
    assert!((max.x - 10.0).abs() < 1e-9, "{max:?}");
    assert!((max.y - 10.0).abs() < 1e-9, "{max:?}");
}
#[test]
pub(crate) fn hatch_cached_pick_bounds_match_the_precise_leaf_bound() {
    let hatch = hatch_semantics();
    let precise = local_pick_bounds(&hatch).expect("precise hatch bounds");
    let mut cache = PickBoundsCache::new();
    let cached = cached_local_pick_bounds(&hatch, &mut cache).expect("cached hatch bounds");
    assert_eq!(cached, precise);
}
#[test]
pub(crate) fn hatch_cached_pick_bounds_are_reused_like_a_compound() {
    // Cache parity with compound/dimension (P6a-1 follow-up): a hatch is cached
    // on its own key, so a shared placement computes its boundary bound once.
    let hatch = hatch_semantics();
    let mut cache = PickBoundsCache::new();
    PICK_BOUNDS_COMPUTED.with(|count| count.set(0));
    let first = cached_local_pick_bounds(&hatch, &mut cache).expect("cached hatch bounds");
    let second = cached_local_pick_bounds(&hatch, &mut cache).expect("cached hatch bounds");
    assert_eq!(first, second);
    assert_eq!(cache.len(), 1, "the hatch is cached on its own key");
    PICK_BOUNDS_COMPUTED
        .with(|count| assert_eq!(count.get(), 1, "a repeated hatch reuses its cached bound"));
}
/// Regression guard for `bulge_arc_bounds`: the arc's centre (and therefore the
/// bound) must be on the side the signed bulge encodes. The old mirrored centre
/// put the centre on the apex side, which move the box by a full diameter for
/// every non-semicircle arc — and went unnoticed because semicircles are
/// invariant. Cases come from the shared table in
/// `cad-domain/tests/support/bulge_cases.rs`.
#[test]
pub(crate) fn bulge_pick_bounds_use_the_analytic_centre_side() {
    bulge_cases::assert_table_is_hand_computed();
    for case in bulge_cases::table() {
        let geometry = SemanticGeometry::Polyline {
            points: vec![
                p(case.p0[0], case.p0[1], 0.0),
                p(case.p1[0], case.p1[1], 0.0),
            ],
            bulges: vec![case.bulge],
            closed: false,
            width: 0.0,
        };
        let (min, max) = pick_world_bounds(&geometry, &Transform3::default())
            .expect("a bulged polyline has a conservative bound");
        // The broad-phase box adds a relative 1e-9 slack; the tolerance covers
        // it with room to spare at the tiny bulge's ~1e3 radius.
        let tol = 1e-6 * (1.0 + case.radius + case.center[0].abs() + case.center[1].abs());
        bulge_cases::assert_bounds(
            "cad-spatial pick bounds (bulge_arc_bounds)",
            &case,
            [min.x, min.y],
            [max.x, max.y],
            tol,
        );
    }
}
/// A body's bound is the union of its display cache: mesh vertices and edge
/// polyline points. An empty body contributes no box at all.
#[test]
pub(crate) fn body_bounds_union_the_mesh_and_its_edges() {
    let with_edges_only = body(
        BodyKind::Wire,
        Mesh {
            vertices: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        },
        vec![vec![p(-1.0, -3.0, 0.0), p(4.0, 2.0, 5.0)]],
    );
    let (min, max) = pick_world_bounds(&with_edges_only, &Transform3::identity())
        .expect("an edge-only body has a bound");
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    assert!(near(min.x, -1.0), "min.x = {}", min.x);
    assert!(near(min.y, -3.0), "min.y = {}", min.y);
    assert!(near(min.z, 0.0), "min.z = {}", min.z);
    assert!(near(max.x, 4.0), "max.x = {}", max.x);
    assert!(near(max.y, 2.0), "max.y = {}", max.y);
    assert!(near(max.z, 5.0), "max.z = {}", max.z);

    // The mesh and the edges both contribute: the union grows to hold both.
    let mixed = body(
        BodyKind::Sheet,
        Mesh {
            vertices: vec![p(0.0, 0.0, 10.0)],
            triangles: Vec::new(),
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        },
        vec![vec![p(-2.0, 0.0, 0.0), p(0.0, 3.0, 0.0)]],
    );
    let (min, max) =
        pick_world_bounds(&mixed, &Transform3::identity()).expect("a mixed body has a bound");
    assert!(near(min.x, -2.0), "min.x = {}", min.x);
    assert!(near(min.y, 0.0), "min.y = {}", min.y);
    assert!(near(min.z, 0.0), "min.z = {}", min.z);
    assert!(near(max.x, 0.0), "max.x = {}", max.x);
    assert!(near(max.y, 3.0), "max.y = {}", max.y);
    assert!(near(max.z, 10.0), "max.z = {}", max.z);

    // Empty display: no invented box, exactly like an empty mesh.
    let empty = body(
        BodyKind::Unknown,
        Mesh {
            vertices: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        },
        Vec::new(),
    );
    assert_eq!(pick_world_bounds(&empty, &Transform3::identity()), None);
}
