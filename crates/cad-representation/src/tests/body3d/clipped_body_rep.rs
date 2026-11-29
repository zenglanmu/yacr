#![allow(unused_imports, unused_macros)]
use super::*;

/// Expand a model INSERT of block 1 whose single member is a body carrying
/// `display`, under the given block clip.
pub(crate) fn clipped_body_rep(
    id: u128,
    clip: BlockClip,
    display: BodyDisplay,
) -> DisplayRepresentation {
    let member = body_entity(
        id,
        BodyKind::Sheet,
        BodyExact::Exact(Box::new(square_brep(false))),
        display,
    );
    let member_id = member.id;
    let mut b = empty_db();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![member_id],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(member).unwrap();
    let mut insert = insert_entity(1, SpaceId::Model, 1, 0.0);
    insert.geometry = SemanticGeometry::Insert {
        block: BlockId(1),
        transform: Transform3::identity(),
        attributes: Vec::new(),
    };
    b.insert_entity(insert).unwrap();
    b.set_entity_render_attributes(
        EntityId(1),
        EntityRenderAttributes {
            clip: Some(clip),
            ..EntityRenderAttributes::default()
        },
    )
    .unwrap();
    let db = b.finish().unwrap();
    ProviderRegistry::with_default_provider()
        .build_expanded(&db, db.entity(EntityId(1)).unwrap(), &context())
        .unwrap()
}
pub(crate) fn body_with_edges(edges: Vec<Vec<Point3>>) -> BodyDisplay {
    BodyDisplay {
        mesh: plane_mesh(),
        edges,
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    }
}
#[test]
pub(crate) fn fully_inside_clipped_body_keeps_its_stored_edges_and_reports_nothing() {
    // The clip region strictly contains the body's mesh and every stored edge
    // endpoint, so no cut can change it: the variant (and its stored edges) must
    // survive with no degradation diagnostic.
    let rep = clipped_body_rep(
        97,
        BlockClip::new(vec![[-1.0, -1.0], [2.0, 2.0]], true, true),
        body_with_edges(vec![vec![p(0.0, 0.0), p(1.0, 0.0)]]),
    );
    assert_eq!(rep.fragments.len(), 1);
    match &rep.fragments[0].primitive {
        DisplayPrimitive::MeshWithStoredEdges { edges, .. } => {
            assert_eq!(edges.len(), 2, "the stored edge pair survives uncut");
        }
        _ => panic!("a body wholly inside the clip keeps MeshWithStoredEdges"),
    }
    assert!(
        !rep.diagnostics
            .iter()
            .any(|d| d.code == "representation.xclip_body_edges_derived"),
        "an unchanged body must not report a derived-overlay degradation, got {:?}",
        rep.diagnostics
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>()
    );
}
#[test]
pub(crate) fn clipped_body_mesh_falls_back_to_triangle_edges_with_a_named_diagnostic() {
    // A body straddling a clipped block reference: the block clip cuts the mesh
    // only, so the surviving piece is a plain `Mesh` (triangle-derived overlay)
    // and one `representation.xclip_body_edges_derived` diagnostic records the
    // loss.
    let rep = clipped_body_rep(
        96,
        BlockClip::new(vec![[0.0, 0.0], [0.5, 1.0]], true, true),
        body_with_edges(vec![vec![p(0.0, 0.0), p(1.0, 0.0)]]),
    );
    assert!(
        rep.fragments
            .iter()
            .all(|f| matches!(&f.primitive, DisplayPrimitive::Mesh(_))),
        "a clipped body piece is a plain Mesh"
    );
    assert!(
        !rep.fragments.is_empty(),
        "the half of the square inside the clip survives"
    );
    assert_eq!(
        rep.diagnostics
            .iter()
            .filter(|d| d.code == "representation.xclip_body_edges_derived")
            .count(),
        1,
        "one degradation diagnostic per clipped body, got {:?}",
        rep.diagnostics
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>()
    );
}
#[test]
pub(crate) fn wire_body_draws_its_edges_as_segments_without_a_mesh() {
    let display = BodyDisplay {
        mesh: Mesh::default(),
        edges: vec![
            vec![p(0.0, 0.0), p(1.0, 0.0)],
            vec![p3(0.0, 0.0, 1.0), p3(1.0, 0.0, 1.0), p3(1.0, 1.0, 1.0)],
        ],
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Partial(vec!["wire body has no exact brep".into()]),
    };
    let rep = expanded_body(body_entity(
        91,
        BodyKind::Wire,
        BodyExact::Unavailable {
            reason: "wire".into(),
        },
        display,
    ));
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(rep.fragments[0].geometry_source, GeometrySource::DirectMesh);
    assert_eq!(
        rep.completeness,
        Completeness::Partial(vec!["wire body has no exact brep".into()]),
        "the body's own completeness is carried, not upgraded"
    );
    match &rep.fragments[0].primitive {
        DisplayPrimitive::LineSegments(points) => {
            // One segment (2 points) plus two segments (3 points): every pair is
            // an explicit endpoint pair, never a joined polyline.
            assert_eq!(points.len(), 6);
            assert_eq!(points[0], p(0.0, 0.0));
            assert_eq!(points[1], p(1.0, 0.0));
        }
        _ => panic!("an edge-only body draws as LineSegments"),
    }
    assert!(!rep
        .fragments
        .iter()
        .any(|f| matches!(&f.primitive, DisplayPrimitive::Mesh(_))));
}
#[test]
pub(crate) fn body_with_neither_mesh_nor_edges_is_missing_not_an_empty_success() {
    // Built through the provider directly: `cad-db` rejects a <2-point edge
    // polyline on write, but the provider still refuses to invent a vertex for
    // one it is handed.
    let entity = body_entity(
        92,
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "unparsed payload".into(),
        },
        BodyDisplay {
            mesh: Mesh::default(),
            edges: vec![vec![p(0.0, 0.0)]],
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Complete,
        },
    );
    let rep = DefaultRepresentationProvider
        .build(&entity, &context())
        .unwrap();
    assert!(rep.fragments.is_empty(), "no geometry is fabricated");
    assert!(
        matches!(rep.completeness, Completeness::Missing(_)),
        "an empty body cache is missing geometry, got {:?}",
        rep.completeness
    );
    assert!(rep
        .diagnostics
        .iter()
        .any(|d| d.code == "representation.body_empty"));
}
#[test]
pub(crate) fn unavailable_exact_body_reports_direct_mesh_and_keeps_its_completeness() {
    let display = BodyDisplay {
        mesh: plane_mesh(),
        edges: Vec::new(),
        tolerance: Some(0.05),
        precision: Precision::Approximate {
            error_bound: Some(0.05),
        },
        completeness: Completeness::Partial(vec!["kernel tessellation was degraded".into()]),
    };
    let rep = expanded_body(body_entity(
        93,
        BodyKind::Sheet,
        BodyExact::Unavailable {
            reason: "no kernel result".into(),
        },
        display,
    ));
    assert_eq!(rep.fragments.len(), 1);
    assert_eq!(
        rep.fragments[0].geometry_source,
        GeometrySource::DirectMesh,
        "a display-only body is not kernel-derived"
    );
    assert_eq!(
        rep.fragments[0].precision,
        Precision::Approximate {
            error_bound: Some(0.05)
        }
    );
    assert_eq!(
        rep.completeness,
        Completeness::Partial(vec!["kernel tessellation was degraded".into()]),
        "completeness is never upgraded to Complete"
    );
}
