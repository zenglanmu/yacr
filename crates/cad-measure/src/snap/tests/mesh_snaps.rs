//! Mesh snap candidates: real vertices, feature-edge midpoints, and no snap on
//! a triangulation diagonal that is not a face boundary.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{Revision, SubElementId};

fn source(key: &str) -> Option<SubElementId> {
    Some(SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    })
}

/// A 2x2 square in z=0, two triangles. The one diagonal is 0-2.
fn square(left: Option<&str>, right: Option<&str>) -> SemanticGeometry {
    SemanticGeometry::Mesh(Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            p(2.0, 2.0, 0.0),
            p(0.0, 2.0, 0.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        normals: Vec::new(),
        face_sources: vec![
            left.map(source).unwrap_or(None),
            right.map(source).unwrap_or(None),
        ],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    })
}

#[test]
pub(crate) fn mesh_vertices_offer_endpoint_snaps() {
    let t = [target(square(Some("top"), Some("top")))];
    let candidates = snaps(&t, 0.02, 0.02, 0.01);
    let best = candidates.first().expect("a vertex candidate");
    assert_eq!(best.kind, SnapKind::Endpoint);
    assert_eq!(best.point, p(0.0, 0.0, 0.0));
}

#[test]
pub(crate) fn a_feature_edge_offers_a_midpoint_but_the_diagonal_does_not() {
    let t = [target(square(Some("top"), Some("top")))];
    let boundary = snaps(&t, 1.0, 0.02, 0.01);
    let midpoint = boundary
        .iter()
        .find(|candidate| candidate.kind == SnapKind::Midpoint)
        .expect("the bottom edge midpoint");
    assert_eq!(midpoint.point, p(1.0, 0.0, 0.0));

    let diagonal = snaps(&t, 1.0, 1.0, 0.01);
    assert!(
        diagonal
            .iter()
            .all(|candidate| candidate.point != p(1.0, 1.0, 0.0)),
        "a diagonal inside one source face is not a snap edge"
    );
}

#[test]
pub(crate) fn a_mesh_without_face_keys_offers_only_boundary_and_vertex_snaps() {
    let t = [target(square(None, None))];
    let vertex = snaps(&t, 0.02, 0.02, 0.01);
    assert_eq!(vertex[0].kind, SnapKind::Endpoint);
    // The outer boundary is real even without a source key.
    let boundary = snaps(&t, 1.0, 0.02, 0.01);
    assert!(boundary.iter().any(
        |candidate| candidate.kind == SnapKind::Midpoint && candidate.point == p(1.0, 0.0, 0.0)
    ));
    // The interior diagonal (two `None` triangles) is still not an edge.
    let diagonal = snaps(&t, 1.0, 1.0, 0.01);
    assert!(diagonal
        .iter()
        .all(|candidate| candidate.point != p(1.0, 1.0, 0.0)));
}

#[test]
pub(crate) fn an_edge_between_two_source_faces_offers_a_midpoint() {
    let t = [target(square(Some("left"), Some("right")))];
    let diagonal = snaps(&t, 1.0, 1.0, 0.01);
    let midpoint = diagonal
        .iter()
        .find(|candidate| candidate.kind == SnapKind::Midpoint)
        .expect("the split boundary is a real edge");
    assert_eq!(midpoint.point, p(1.0, 1.0, 0.0));
}
