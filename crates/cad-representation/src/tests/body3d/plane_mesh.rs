#![allow(unused_imports, unused_macros)]
use super::*;

/// A planar square cache: four vertices, two triangles, unit normals.
pub(crate) fn plane_mesh() -> Mesh {
    Mesh {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        vertices: vec![
            p3(0.0, 0.0, 0.0),
            p3(1.0, 0.0, 0.0),
            p3(1.0, 1.0, 0.0),
            p3(0.0, 1.0, 0.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        normals: vec![p3(0.0, 0.0, 1.0); 4],
        face_sources: Vec::new(),
        colors: Vec::new(),
    }
}
pub(crate) fn body_entity(
    id: u128,
    kind: BodyKind,
    exact: BodyExact,
    display: BodyDisplay,
) -> DbEntity {
    let mut entity = entity(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind,
            exact,
            display,
        })),
    );
    entity.object.type_key = "AcDb3dSolid".into();
    entity
}
/// Build through the real expansion path, so the entity's default
/// `geometry_source == Analytic` attribute is in play.
pub(crate) fn expanded_body(entity: DbEntity) -> DisplayRepresentation {
    expanded_body_with(entity, &context())
}
pub(crate) fn expanded_body_with(
    entity: DbEntity,
    context: &RepresentationContext,
) -> DisplayRepresentation {
    let id = entity.id;
    let db = geometry_db(entity);
    ProviderRegistry::with_default_provider()
        .build_expanded(&db, db.entity(id).expect("inserted body"), context)
        .unwrap()
}
#[test]
pub(crate) fn exact_sheet_body_mesh_keeps_kernel_source_and_body_precision() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        // One stored 2-point polyline = one independent endpoint pair. It is the
        // body's wireframe source, so the fragment carries it beside the mesh.
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: Some(0.01),
        precision: Precision::Approximate {
            error_bound: Some(0.01),
        },
        completeness: Completeness::Complete,
    };
    let rep = expanded_body(body_entity(
        90,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(square_brep(false))),
        display,
    ));
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(
        rep.fragments[0].geometry_source,
        GeometrySource::KernelMesh,
        "an exact body's cache was derived from the kernel"
    );
    assert_eq!(
        rep.fragments[0].precision,
        Precision::Approximate {
            error_bound: Some(0.01)
        },
        "precision is the body display's own, not an assumed Analytic"
    );
    assert_eq!(rep.completeness, Completeness::Complete);
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithStoredEdges { mesh, edges, .. } => {
            assert_eq!(mesh.triangles.len(), 2);
            assert_eq!(edges.len(), 2, "one stored pair, not per-triangle edges");
            assert_eq!(edges[0], p(0.0, 0.0));
            assert_eq!(edges[1], p(1.0, 0.0));
        }
        _ => panic!("a body with a display mesh and stored edges carries both"),
    }
}
#[test]
pub(crate) fn body_stored_edges_are_flattened_to_independent_pairs() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![
            vec![p(0.0, 0.0), p(1.0, 0.0)],
            vec![p3(0.0, 0.0, 1.0), p3(1.0, 0.0, 1.0), p3(1.0, 1.0, 1.0)],
        ],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body(body_entity(
        94,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(square_brep(false))),
        display,
    ));
    assert_eq!(rep.fragments.len(), 1);
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithStoredEdges { edges, .. } => {
            // 1 segment + 2 segments = 3 independent pairs = 6 endpoints.
            assert_eq!(edges.len(), 6);
            assert_eq!(edges[0], p(0.0, 0.0));
            assert_eq!(edges[1], p(1.0, 0.0));
            assert_eq!(edges[2], p3(0.0, 0.0, 1.0));
            assert_eq!(edges[3], p3(1.0, 0.0, 1.0));
            assert_eq!(edges[4], p3(1.0, 0.0, 1.0));
            assert_eq!(edges[5], p3(1.0, 1.0, 1.0));
        }
        _ => panic!("stored edges must travel with the mesh"),
    }
}
#[test]
pub(crate) fn body_mesh_without_stored_edges_keeps_the_plain_mesh_primitive() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body(body_entity(
        95,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(square_brep(false))),
        display,
    ));
    assert_eq!(rep.fragments.len(), 1);
    assert!(
        matches!(&rep.fragments[0].primitive, DisplayPrimitive::Mesh(_)),
        "no stored edges keeps the legacy plain Mesh (triangle-derived overlay)"
    );
}
#[test]
pub(crate) fn body_wireframe_emits_the_stored_edges_as_segments_only() {
    // `VSCURRENT WIREFRAME`: a body with stored edges draws exactly those pairs;
    // no mesh fragment is emitted at all.
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![
            vec![p(0.0, 0.0), p(1.0, 0.0)],
            vec![p3(0.0, 0.0, 1.0), p3(1.0, 0.0, 1.0), p3(1.0, 1.0, 1.0)],
        ],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            98,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_wireframe(true),
    );
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(rep.completeness, Completeness::Complete);
    assert_eq!(
        rep.fragments[0].geometry_source,
        GeometrySource::KernelMesh,
        "wireframe does not change the geometry source"
    );
    match &rep.fragments[0].primitive {
        DisplayPrimitive::LineSegments(points) => {
            assert_eq!(points.len(), 6, "1 + 2 stored segments");
            assert_eq!(points[0], p(0.0, 0.0));
            assert_eq!(points[1], p(1.0, 0.0));
            assert_eq!(points[2], p3(0.0, 0.0, 1.0));
            assert_eq!(points[3], p3(1.0, 0.0, 1.0));
            assert_eq!(points[4], p3(1.0, 0.0, 1.0));
            assert_eq!(points[5], p3(1.0, 1.0, 1.0));
        }
        _ => panic!("WIREFRAME must emit LineSegments"),
    }
    assert!(
        !rep.fragments
            .iter()
            .any(|f| matches!(&f.primitive, DisplayPrimitive::Mesh(_))),
        "no mesh fragment travels with a wireframe body"
    );
}
#[test]
pub(crate) fn body_wireframe_without_stored_edges_derives_unique_triangle_segments() {
    // A sphere/torus full primitive has triangles but no stored boundary edges.
    // WIREFRAME derives the triangle edges, de-duplicated by unordered pair, so
    // the body is neither invisible nor drawn twice on its shared diagonal.
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            99,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_wireframe(true),
    );
    assert_eq!(rep.fragments.len(), 1);
    let points = match &rep.fragments[0].primitive {
        DisplayPrimitive::LineSegments(points) => points.to_vec(),
        _ => panic!("WIREFRAME must emit LineSegments"),
    };
    // A quad: four boundary edges + one loaded diagonal = five unique segments.
    // The second triangle's (0,2) edge is the first triangle's (2,0) edge.
    assert_eq!(points.len(), 10, "five unique unordered pairs");
    let mut pairs = std::collections::HashSet::new();
    for pair in points.as_chunks::<2>().0 {
        let key = |point: Point3| [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()];
        let (a, b) = (key(pair[0]), key(pair[1]));
        let unordered = if a <= b { [a, b] } else { [b, a] };
        assert!(pairs.insert(unordered), "duplicate segment {pair:?}");
    }
    assert_eq!(pairs.len(), 5);
}
#[test]
pub(crate) fn body_wireframe_off_keeps_the_mesh_with_stored_edges() {
    // The default (`SHADED`) path is untouched: the same cache still carries its
    // filled mesh plus the stored-edge overlay.
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            100,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_wireframe(false),
    );
    assert_eq!(rep.fragments.len(), 1);
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithStoredEdges { mesh, edges, .. } => {
            assert_eq!(mesh.triangles.len(), 2);
            assert_eq!(edges.len(), 2);
        }
        _ => panic!("SHADED keeps MeshWithStoredEdges"),
    }
}
#[test]
pub(crate) fn body_edges_off_keeps_the_fill_without_the_overlay() {
    // SketchUp's Edges style off: the filled mesh remains, the stored edge
    // overlay is dropped (and the scene must not derive one).
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            101,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_edges(false),
    );
    assert_eq!(rep.fragments.len(), 1);
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
            assert_eq!(mesh.triangles.len(), 2);
        }
        _ => panic!("EDGES OFF keeps MeshWithoutEdgeOverlay"),
    }
}
#[test]
pub(crate) fn an_edge_colour_splits_the_stored_overlay_into_a_coloured_line_fragment() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            103,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_edge_color(Some([255, 0, 0])),
    );
    assert_eq!(rep.fragments.len(), 2, "fill + coloured edges");
    assert!(matches!(
        rep.fragments[0].primitive,
        DisplayPrimitive::MeshWithoutEdgeOverlay(_)
    ));
    match &rep.fragments[1].primitive {
        DisplayPrimitive::LineSegments(points) => assert_eq!(points.len(), 2),
        _ => panic!("the overlay is a line fragment"),
    }
    assert!((rep.fragments[1].color[0] - 1.0).abs() < 1.0e-6);
    assert!(rep.fragments[1].color[1].abs() < 1.0e-6);
}
#[test]
pub(crate) fn body_edges_off_hides_a_wire_only_body() {
    let display = BodyDisplay {
        mesh: Mesh::default(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            102,
            BodyKind::Wire,
            BodyExact::Unavailable {
                reason: "wire".into(),
            },
            display,
        ),
        &context().with_body_edges(false),
    );
    assert!(
        rep.fragments.is_empty(),
        "a wire body has no fill and no edges"
    );
    assert_eq!(
        rep.completeness,
        Completeness::Complete,
        "this is a style result"
    );
}
#[test]
pub(crate) fn body_wireframe_leaves_a_wire_body_as_its_line_segments() {
    // A wire body (no mesh) already draws as `LineSegments`; the visual style
    // must not change that or invent a mesh.
    let display = BodyDisplay {
        mesh: Mesh::default(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Partial(vec!["wire body has no exact brep".into()]),
    };
    let rep = expanded_body_with(
        body_entity(
            101,
            BodyKind::Wire,
            BodyExact::Unavailable {
                reason: "wire".into(),
            },
            display,
        ),
        &context().with_body_wireframe(true),
    );
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(
        rep.completeness,
        Completeness::Partial(vec!["wire body has no exact brep".into()]),
        "completeness is still the body's own"
    );
    match &rep.fragments[0].primitive {
        DisplayPrimitive::LineSegments(points) => assert_eq!(points.len(), 2),
        _ => panic!("a wire body stays LineSegments"),
    }
}
#[test]
pub(crate) fn body_xray_keeps_the_fill_translucent_and_edges_opaque() {
    // `VSCURRENT XRAY`: the fill mesh carries the fixed translucent display
    // alpha while the stored-edge overlay leaves as its own opaque line
    // fragment (not folded into the transparent fill batch).
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            104,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_xray(true),
    );
    assert_eq!(rep.completeness, Completeness::Complete);
    assert_eq!(rep.fragments.len(), 2, "transparent fill + opaque edges");
    assert!(
        (rep.fragments[0].alpha - crate::XRAY_BODY_ALPHA).abs() < 1.0e-6,
        "the X-Ray fill uses the fixed display alpha, got {}",
        rep.fragments[0].alpha
    );
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithStoredEdges {
            mesh,
            edges,
            derive_when_empty,
        } => {
            assert_eq!(mesh.triangles.len(), 2);
            assert!(
                edges.is_empty(),
                "the fill fragment carries no stored edges; the overlay is separate"
            );
            assert!(
                !derive_when_empty,
                "the transparent batch must not derive a triangle overlay"
            );
        }
        _ => panic!("XRAY emits the fill as a mesh fragment"),
    }
    assert_eq!(
        rep.fragments[1].alpha, 1.0,
        "the body edge overlay stays opaque"
    );
    match &rep.fragments[1].primitive {
        DisplayPrimitive::LineSegments(points) => {
            assert_eq!(points.len(), 2, "one stored endpoint pair");
            assert_eq!(points[0], p(0.0, 0.0));
            assert_eq!(points[1], p(1.0, 0.0));
        }
        _ => panic!("the X-Ray edge overlay is LineSegments"),
    }
}
#[test]
pub(crate) fn body_xray_without_stored_edges_derives_an_opaque_overlay() {
    // A sphere/torus-style cache has triangles but no stored boundary edges:
    // X-Ray still draws an opaque triangle-derived overlay, separately from the
    // translucent fill, so the body stays readable.
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            105,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_xray(true),
    );
    assert_eq!(rep.fragments.len(), 2);
    assert!((rep.fragments[0].alpha - crate::XRAY_BODY_ALPHA).abs() < 1.0e-6);
    assert!(matches!(
        rep.fragments[0].primitive,
        DisplayPrimitive::MeshWithStoredEdges { .. }
    ));
    assert_eq!(rep.fragments[1].alpha, 1.0);
    match &rep.fragments[1].primitive {
        DisplayPrimitive::LineSegments(points) => {
            assert_eq!(points.len(), 10, "five unique triangle-derived pairs");
        }
        _ => panic!("the derived X-Ray overlay is LineSegments"),
    }
}
#[test]
pub(crate) fn body_xray_with_edges_off_keeps_only_the_translucent_fill() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            106,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_xray(true).with_body_edges(false),
    );
    assert_eq!(rep.completeness, Completeness::Complete);
    assert_eq!(
        rep.fragments.len(),
        1,
        "EDGES OFF drops the overlay, never the X-Ray fill"
    );
    assert!((rep.fragments[0].alpha - crate::XRAY_BODY_ALPHA).abs() < 1.0e-6);
    assert!(matches!(
        rep.fragments[0].primitive,
        DisplayPrimitive::MeshWithStoredEdges { .. }
    ));
}
#[test]
pub(crate) fn body_wireframe_wins_over_xray_when_both_flags_are_set() {
    // The wireframe form never draws a fill; X-Ray must not leak a transparent
    // mesh into an edges-only request.
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: vec![vec![p(0.0, 0.0), p(1.0, 0.0)]],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    };
    let rep = expanded_body_with(
        body_entity(
            107,
            BodyKind::Sheet,
            BodyExact::Exact(Box::new(square_brep(false))),
            display,
        ),
        &context().with_body_wireframe(true).with_body_xray(true),
    );
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(rep.fragments[0].alpha, 1.0);
    assert!(matches!(
        rep.fragments[0].primitive,
        DisplayPrimitive::LineSegments(_)
    ));
}
#[test]
pub(crate) fn transforming_a_body_primitive_moves_its_stored_edges() {
    let primitive = DisplayPrimitive::MeshWithStoredEdges {
        mesh: std::sync::Arc::new(plane_mesh()),
        edges: std::sync::Arc::from(vec![p(0.0, 0.0), p(1.0, 0.0)].into_boxed_slice()),
        derive_when_empty: true,
    };
    let moved = primitive.transformed(&Transform3::translation(p(10.0, 5.0)));
    match moved {
        DisplayPrimitive::MeshWithStoredEdges { mesh, edges, .. } => {
            assert_eq!(edges[0], p(10.0, 5.0));
            assert_eq!(edges[1], p(11.0, 5.0));
            assert_eq!(mesh.vertices[0], p(10.0, 5.0));
        }
        _ => panic!("transforming a body primitive keeps the variant"),
    }
}
