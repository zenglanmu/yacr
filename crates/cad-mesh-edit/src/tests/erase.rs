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
