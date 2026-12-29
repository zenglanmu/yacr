#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mesh_batch_is_indexed_and_carries_normals_and_edges() {
    let mut cache = SceneCache::default();
    let delta = cache
        .build(&mesh_representation(1, quad()), stamp())
        .unwrap();
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Mesh);
    // Indexed: one vertex per mesh vertex, not per triangle corner.
    assert_eq!(batch.vertices.len(), 4);
    assert_eq!(batch.normals.len(), 4);
    assert_eq!(batch.indices, vec![[0, 1, 2], [0, 2, 3]]);
    assert_eq!(batch.triangle_count(), 2);
    // The overlay is the surface **boundary**: the diagonal (shared by both
    // triangles) cancels, so a quad has 4 boundary segments => 8 positions.
    assert_eq!(batch.edges.len(), 8);
}
#[test]
pub(crate) fn quad_overlay_is_the_surface_boundary_without_the_diagonal() {
    // The overlay is the mesh's surface boundary (odd-use rule), not every
    // triangle edge: the diagonal shared by the quad's two triangles is not an
    // edge of the surface and must never be drawn as one.
    let delta = SceneCache::default()
        .build(&mesh_representation(6, quad()), stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(
        batch.edges.len(),
        8,
        "a quad has four boundary segments, not five triangle edges"
    );
    let segments: Vec<([f32; 3], [f32; 3])> = batch
        .edges
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| (pair[0], pair[1]))
        .collect();
    let has_segment = |a: [f32; 3], b: [f32; 3]| {
        segments
            .iter()
            .any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    };
    // The diagonal is v0=(0,0,0) → v2=(1,1,0).
    assert!(
        !has_segment([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        "the tessellation diagonal must not be drawn as an edge"
    );
    // Every outer edge of the quad is present.
    for (a, b) in [
        ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ([1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        ([1.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 0.0]),
    ] {
        assert!(has_segment(a, b), "missing boundary segment {a:?} -> {b:?}");
    }
}
#[test]
pub(crate) fn a_mesh_with_only_shared_edges_has_no_boundary_and_is_not_a_text_glyph() {
    // A closed mesh (every edge used by both triangles) has an empty boundary.
    // That is the same edge list a text glyph has, so the explicit
    // `text_glyph` field — not an empty `edges` — must decide the class;
    // otherwise an imported closed mesh would vanish during camera motion.
    let mut mesh = quad();
    mesh.triangles = vec![[0, 1, 2], [0, 1, 2]];
    let delta = SceneCache::default()
        .build(&mesh_representation(7, mesh), stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert!(
        batch.edges.is_empty(),
        "every edge is used twice, so nothing is a boundary"
    );
    assert!(!batch.text_glyph, "a closed mesh is not a shaped glyph");
    assert!(!batch.is_text_glyph());
}
#[test]
pub(crate) fn text_glyph_is_explicit_and_stored_edges_are_never_text() {
    // `MeshWithoutEdgeOverlay` is the only primitive that sets the explicit
    // class; it stays true even though the batch also carries no edges.
    let mut glyph_rep = mesh_representation(8, quad());
    glyph_rep.fragments[0].primitive = DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(quad()));
    let glyph_delta = SceneCache::default().build(&glyph_rep, stamp()).unwrap();
    let glyph = &glyph_delta.added[0];
    assert!(glyph.edges.is_empty());
    assert!(glyph.text_glyph, "the glyph class is set explicitly");
    assert!(glyph.is_text_glyph());

    // A body's stored edges are the wireframe source and the batch is never the
    // text class.
    let mesh = quad();
    let stored = vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    let mut body_rep = mesh_representation(9, mesh.clone());
    body_rep.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(stored.into_boxed_slice()),
        derive_when_empty: true,
    };
    let body_delta = SceneCache::default().build(&body_rep, stamp()).unwrap();
    let body = &body_delta.added[0];
    assert_eq!(
        body.edges,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        "the stored segment is the overlay, not the boundary"
    );
    assert!(!body.text_glyph);
    assert!(!body.is_text_glyph());
}
#[test]
pub(crate) fn filled_mesh_can_disable_its_edge_overlay_without_changing_triangle_topology() {
    let mut representation = mesh_representation(2, quad());
    representation.fragments[0].primitive =
        DisplayPrimitive::MeshWithoutEdgeOverlay(std::sync::Arc::new(quad()));
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(batch.indices, vec![[0, 1, 2], [0, 2, 3]]);
    assert!(
        batch.edges.is_empty(),
        "disabled mesh overlay must not allocate edge geometry"
    );
    assert_eq!(batch.upload_size_bytes(), 4 * 12 * 3 + 2 * 12);
}
#[test]
pub(crate) fn text_glyph_class_is_an_indexed_mesh_without_edge_overlay() {
    // The glyph primitive (no per-edge overlay) is the text display class.
    let mut glyph_rep = mesh_representation(3, quad());
    glyph_rep.fragments[0].primitive = DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(quad()));
    let glyph_delta = SceneCache::default().build(&glyph_rep, stamp()).unwrap();
    let glyph = &glyph_delta.added[0];
    assert!(
        glyph.is_text_glyph(),
        "indexed mesh with no edges is a glyph"
    );

    // A normal mesh carries the wireframe overlay: not text.
    let normal_delta = SceneCache::default()
        .build(&mesh_representation(4, quad()), stamp())
        .unwrap();
    let normal = &normal_delta.added[0];
    assert!(!normal.edges.is_empty());
    assert!(
        !normal.is_text_glyph(),
        "a mesh with edge overlay is not text"
    );

    // A zero-triangle mesh has no indices (and no edges): not text.
    let mut empty_mesh = quad();
    empty_mesh.triangles.clear();
    let empty_delta = SceneCache::default()
        .build(&mesh_representation(5, empty_mesh), stamp())
        .unwrap();
    let empty = &empty_delta.added[0];
    assert!(empty.indices.is_empty());
    assert!(!empty.is_text_glyph(), "a zero-triangle mesh is not text");
}
#[test]
pub(crate) fn body_mesh_batch_uses_its_stored_edges_not_the_triangle_derived_ones() {
    // A `Body3d` with a display mesh and stored edges arrives as
    // `DisplayPrimitive::MeshWithStoredEdges`. Its batch must carry the stored
    // endpoint pairs, never the twelve triangle-derived positions of the quad.
    let mesh = quad();
    let stored = vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    let mut representation = mesh_representation(20, mesh.clone());
    representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(stored.into_boxed_slice()),
        derive_when_empty: true,
    };
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Mesh);
    assert_eq!(batch.indices, vec![[0, 1, 2], [0, 2, 3]]);
    assert_eq!(
        batch.edges,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        "one stored segment, relative to the batch origin; not 12 triangle edges"
    );
    assert!(!batch.is_text_glyph());
}
#[test]
pub(crate) fn body_stored_edges_are_deduplicated_and_degenerate_segments_dropped() {
    let mesh = quad();
    let a = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let b = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let c = Point3 {
        x: 1.0,
        y: 1.0,
        z: 0.0,
    };
    let non_finite = Point3 {
        x: f64::NAN,
        y: 0.0,
        z: 0.0,
    };
    let stored = vec![
        a, b, // first occurrence, kept
        b, a, // same unordered pair in the other direction: dropped
        c, c, // zero length: dropped
        non_finite, b, // non-finite endpoint: dropped
        b, c, // a distinct segment, kept
    ];
    let mut representation = mesh_representation(21, mesh.clone());
    representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(stored.into_boxed_slice()),
        derive_when_empty: true,
    };
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(
        batch.edges,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0]
        ],
        "first occurrence of each unordered segment, in input order"
    );
}
#[test]
pub(crate) fn body_stored_edges_are_relative_to_the_batch_local_origin() {
    let mut mesh = quad();
    // Shift every vertex so the batch origin is the first vertex, not (0,0,0).
    for vertex in &mut mesh.vertices {
        vertex.x += 10.0;
        vertex.y += 20.0;
        vertex.z += 30.0;
    }
    let origin = mesh.vertices[0];
    let stored = vec![
        origin,
        Point3 {
            x: origin.x + 2.0,
            y: origin.y,
            z: origin.z,
        },
    ];
    let mut representation = mesh_representation(22, mesh.clone());
    representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(stored.into_boxed_slice()),
        derive_when_empty: true,
    };
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(batch.local_origin, origin);
    assert_eq!(batch.edges, vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
}
#[test]
pub(crate) fn mesh_with_stored_edges_but_no_usable_segment_keeps_the_triangle_overlay() {
    // Defensive only: the provider never emits an empty stored-edge list, but if
    // one reaches the scene the legacy triangle-derived overlay is kept (and the
    // batch is still not a text glyph).
    let mesh = quad();
    let mut representation = mesh_representation(23, mesh.clone());
    representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: Arc::new(mesh),
        edges: Arc::from(Vec::<Point3>::new().into_boxed_slice()),
        derive_when_empty: true,
    };
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(batch.edges.len(), 10);
    assert!(!batch.is_text_glyph());
}
#[test]
pub(crate) fn body_edges_only_fragment_becomes_a_line_batch_with_no_triangles() {
    // A zero-triangle body with non-empty edges arrives as `LineSegments`
    // (consecutive segment endpoint pairs), which builds as a line batch. It
    // never reaches the index-less `RenderTopology::Mesh` path whose
    // `triangle_count` fallback would read `vertices.len() / 3` as invented
    // triangles.
    let mut representation = line_representation(21, unit_points());
    let mut edges = unit_points();
    edges.extend([
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        },
    ]);
    representation.fragments[0].primitive =
        DisplayPrimitive::LineSegments(Arc::from(edges.into_boxed_slice()));
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert!(batch.indices.is_empty());
    assert_eq!(batch.triangle_count(), 0);
    // Two endpoint pairs are four vertices, and none are joined into a polyline.
    assert_eq!(batch.vertices.len(), 4);
}
#[test]
pub(crate) fn body_wireframe_edges_only_fragment_is_a_line_batch_with_no_triangles() {
    // The `VSCURRENT WIREFRAME` body path emits `LineSegments` (stored edges or
    // unique triangle-derived edges). Whatever the source, the scene must build
    // a line batch: no indices, no triangles, and one vertex per endpoint.
    let segments = vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        },
    ];
    let mut representation = line_representation(24, unit_points());
    representation.fragments[0].primitive =
        DisplayPrimitive::LineSegments(Arc::from(segments.into_boxed_slice()));
    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert!(batch.indices.is_empty());
    assert_eq!(batch.triangle_count(), 0);
    assert_eq!(
        batch.vertices.len(),
        6,
        "three endpoint pairs, not a polyline"
    );
}
#[test]
pub(crate) fn body_xray_splits_a_translucent_mesh_batch_and_an_opaque_edge_batch() {
    // The provider's X-Ray output: a fill fragment at `XRAY_BODY_ALPHA` with no
    // edge overlay of its own, plus a separate opaque `LineSegments` fragment.
    // The scene must keep the fill's alpha on its mesh batch and the overlay's
    // alpha 1.0 on its line batch.
    let body = |id: u128| {
        let mut representation = mesh_representation(id, quad());
        representation.fragments[0].alpha = cad_representation::XRAY_BODY_ALPHA;
        representation.fragments[0].primitive = DisplayPrimitive::MeshWithStoredEdges {
            mesh: Arc::new(quad()),
            edges: Arc::from([]),
            derive_when_empty: false,
        };
        representation
    };
    let mut representation = body(25);
    let pt = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let overlay = vec![
        pt(0.0, 0.0, 0.0),
        pt(1.0, 0.0, 0.0),
        pt(1.0, 0.0, 0.0),
        pt(1.0, 1.0, 0.0),
    ];
    let mut edges = line_representation(25, overlay.clone());
    edges.fragments[0].primitive = DisplayPrimitive::LineSegments(Arc::from(
        overlay.into_boxed_slice(),
    ));
    representation.fragments.push(edges.fragments.remove(0));

    let delta = SceneCache::default()
        .build(&representation, stamp())
        .unwrap();
    assert_eq!(delta.added.len(), 2, "one fill batch + one edge batch");
    let mesh = delta
        .added
        .iter()
        .find(|batch| batch.topology == RenderTopology::Mesh)
        .expect("the X-Ray fill is a mesh batch");
    assert!(
        (mesh.alpha - cad_representation::XRAY_BODY_ALPHA).abs() < 1.0e-6,
        "the fill batch keeps the translucent display alpha, got {}",
        mesh.alpha
    );
    assert!(
        mesh.edges.is_empty(),
        "the fill batch carries no triangle-derived or stored edge overlay"
    );
    let line = delta
        .added
        .iter()
        .find(|batch| batch.topology == RenderTopology::Lines)
        .expect("the X-Ray overlay is a line batch");
    assert_eq!(line.alpha, 1.0, "the edge overlay stays opaque");
    assert_eq!(line.vertices.len(), 4, "two endpoint pairs");
}
