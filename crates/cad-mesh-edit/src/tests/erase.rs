//! ERASE on mesh faces: whole source faces leave, the row keeps its other
//! triangles, and every refusal is named.

#![allow(unused_imports, unused_macros)]
use super::*;

fn with_top_and_bottom() -> Mesh {
    let mut mesh = cube();
    let bottom = SubElementId {
        source_key: "bottom".into(),
        topology_revision: Revision(0),
    };
    // The two bottom triangles of `cube()` are indices 0 and 1.
    mesh.face_sources[0] = Some(bottom.clone());
    mesh.face_sources[1] = Some(bottom);
    mesh
}

#[test]
pub(crate) fn erasing_a_quad_face_removes_both_triangles_and_keeps_the_rest() {
    let mesh = cube();
    let erased = erase_faces(&mesh, &["top"]).expect("erase the top face");
    assert_eq!(erased.faces_removed, 1);
    assert_eq!(erased.triangles_removed, 2);
    assert_eq!(erased.triangles_remaining, 10);
    assert_eq!(erased.mesh.triangles.len(), 10);
    assert_eq!(erased.mesh.vertices.len(), mesh.vertices.len());
    assert!(!erased
        .mesh
        .face_sources
        .iter()
        .any(|source| source.as_ref().is_some_and(|id| id.source_key == "top")));
    // Only the top is gone: the remaining triangles form an open shell with one
    // four-edge boundary (the top square), not a silently rebuilt solid.
    let welded = weld(&erased.mesh).expect("weld");
    let report = classify(&welded);
    assert_eq!(report.class, MeshClass::OpenShell);
    assert_eq!(report.boundary_edges, 4);
}

#[test]
pub(crate) fn erasing_two_source_faces_at_once_removes_both_and_counts_them_once() {
    let mesh = with_top_and_bottom();
    let erased = erase_faces(&mesh, &["top", "bottom", "top"]).expect("erase both faces");
    assert_eq!(erased.faces_removed, 2);
    assert_eq!(erased.triangles_removed, 4);
    assert_eq!(erased.triangles_remaining, 8);
    assert!(erased.mesh.face_sources.iter().all(Option::is_none));
}

#[test]
pub(crate) fn an_unknown_face_key_is_refused_by_name() {
    let error = erase_faces(&cube(), &["missing"]).expect_err("no triangle carries the key");
    assert!(error_text(error).contains("mesh.erase_face_unknown"));
}

#[test]
pub(crate) fn erasing_the_last_face_is_refused_by_name() {
    let mut mesh = cube();
    // Keep only the two `top` triangles.
    mesh.triangles.truncate(4);
    mesh.face_sources.truncate(4);
    mesh.triangles.drain(0..2);
    mesh.face_sources.drain(0..2);
    let error = erase_faces(&mesh, &["top"]).expect_err("the last face stays");
    assert!(error_text(error).contains("mesh.erase_last_face"));
}

#[test]
pub(crate) fn an_edge_key_is_refused_with_its_own_code() {
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 2.0), p(2.0, 0.0, 2.0));
    let error = erase_faces(&cube(), &[key.as_str()]).expect_err("edges are not faces");
    assert!(error_text(error).contains("mesh.erase_edges_not_implemented"));
}

#[test]
pub(crate) fn a_mesh_without_face_identity_is_refused_by_name() {
    let mut mesh = cube();
    mesh.face_sources.clear();
    let error = erase_faces(&mesh, &["top"]).expect_err("no face identity");
    assert!(error_text(error).contains("mesh.face_identity_unavailable"));
}

fn source(key: &str) -> Option<SubElementId> {
    Some(SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    })
}

/// Two coplanar quads sharing the edge x=1, each stored as two triangles with
/// its own source key.
fn two_coplanar_quads() -> Mesh {
    Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(2.0, 1.0, 0.0),
        ],
        triangles: vec![[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]],
        normals: Vec::new(),
        face_sources: vec![
            source("left"),
            source("left"),
            source("right"),
            source("right"),
        ],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}

fn shared_edge_key() -> String {
    cad_domain::mesh_edge_key(p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0))
}

#[test]
pub(crate) fn erasing_a_coplanar_shared_edge_merges_the_two_faces_and_keeps_triangles() {
    let mesh = two_coplanar_quads();
    let erased = erase_edge(&mesh, &shared_edge_key()).expect("merge coplanar faces");
    assert_eq!(erased.triangles_removed, 0);
    assert!(!erased.face_removed);
    assert_eq!(erased.kept_key.as_deref(), Some("left"));
    assert_eq!(erased.merged_key.as_deref(), Some("right"));
    assert_eq!(erased.mesh.triangles.len(), 4);
    assert!(erased
        .mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_some_and(|id| id.source_key == "left")));
}

#[test]
pub(crate) fn erasing_a_boundary_edge_removes_its_one_face_and_keeps_the_other() {
    let mesh = two_coplanar_quads();
    let boundary = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    let erased = erase_edge(&mesh, &boundary).expect("erase the boundary edge's face");
    assert!(erased.face_removed);
    assert_eq!(erased.triangles_removed, 2);
    assert_eq!(erased.mesh.triangles.len(), 2);
    assert!(erased
        .mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_some_and(|id| id.source_key == "right")));
}

#[test]
pub(crate) fn erasing_a_non_coplanar_shared_edge_is_refused_by_name() {
    let mesh = Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 0.0, 1.0),
            p(0.0, 1.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(1.0, 1.0, 1.0),
        ],
        triangles: vec![[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]],
        normals: Vec::new(),
        face_sources: vec![
            source("floor"),
            source("floor"),
            source("wall"),
            source("wall"),
        ],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let error = erase_edge(&mesh, &shared_edge_key()).expect_err("a bent pair is not one face");
    assert!(error_text(error).contains("mesh.erase_edge_not_coplanar"));
}

#[test]
pub(crate) fn an_interior_triangulation_edge_is_refused_by_name() {
    let mesh = Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        normals: Vec::new(),
        face_sources: vec![source("quad"), source("quad")],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let diagonal = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(1.0, 1.0, 0.0));
    let error = erase_edge(&mesh, &diagonal).expect_err("same face on both sides");
    assert!(error_text(error).contains("mesh.erase_edge_face_interior"));
}

#[test]
pub(crate) fn a_non_manifold_edge_is_refused_by_name() {
    let mesh = Mesh {
        vertices: vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 0.0, 1.0),
            p(0.0, -1.0, 0.0),
        ],
        triangles: vec![[0, 1, 2], [1, 0, 3], [0, 1, 4]],
        normals: Vec::new(),
        face_sources: vec![source("a"), source("b"), source("c")],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
    let error = erase_edge(&mesh, &key).expect_err("three faces on one edge");
    assert!(error_text(error).contains("mesh.erase_edge_non_manifold"));
}

#[test]
pub(crate) fn an_unknown_edge_key_is_refused_by_name() {
    let key = cad_domain::mesh_edge_key(p(9.0, 9.0, 9.0), p(8.0, 8.0, 8.0));
    let error = erase_edge(&two_coplanar_quads(), &key).expect_err("no such edge");
    assert!(error_text(error).contains("mesh.erase_edge_unknown"));
}
