//! Face split: a segment drawn on one planar face becomes a real boundary, new
//! boundary vertices conform with the adjacent triangles, and every refusal is
//! named.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use super::*;
use crate::topology::{classify, weld, MeshClass};

fn source_keys(mesh: &Mesh) -> BTreeSet<String> {
    mesh.face_sources
        .iter()
        .filter_map(|source| source.as_ref().map(|id| id.source_key.clone()))
        .collect()
}

fn count_key(mesh: &Mesh, key: &str) -> usize {
    mesh.face_sources
        .iter()
        .filter(|source| source.as_ref().is_some_and(|id| id.source_key == key))
        .count()
}

#[test]
pub(crate) fn splitting_a_quad_across_two_edges_adds_conforming_vertices() {
    let split = split_face(&cube(), "top", p(1.0, 0.0, 2.0), p(1.0, 2.0, 2.0))
        .expect("split the top quad across both side edges");
    assert_eq!(split.created_key, "top:split:1");
    assert_eq!(split.triangles_before, 12);
    assert_eq!(split.triangles_after, 16);
    let welded = weld(&split.mesh).expect("weld the product");
    assert_eq!(classify(&welded).class, MeshClass::ClosedManifold);
    assert_eq!(signed_volume(&split.mesh), 8.0);
    assert_eq!(count_key(&split.mesh, "top"), 2);
    assert_eq!(count_key(&split.mesh, "top:split:1"), 2);
    // The neighbouring side triangles were split too, not left with a
    // T-junction: two new vertices on the top rim.
    assert_eq!(split.mesh.vertices.len(), 10);
}

#[test]
pub(crate) fn splitting_a_quad_corner_to_corner_keeps_the_same_triangles() {
    let split = split_face(&cube(), "top", p(0.0, 0.0, 2.0), p(2.0, 2.0, 2.0))
        .expect("split along the existing diagonal");
    assert_eq!(split.triangles_after, 12);
    assert_eq!(
        classify(&weld(&split.mesh).unwrap()).class,
        MeshClass::ClosedManifold
    );
    assert_eq!(signed_volume(&split.mesh), 8.0);
    assert_eq!(source_keys(&split.mesh).len(), 2);
    assert_eq!(count_key(&split.mesh, "top"), 1);
    assert_eq!(count_key(&split.mesh, "top:split:1"), 1);
}

#[test]
pub(crate) fn a_second_split_of_the_same_region_uses_the_next_key() {
    let first =
        split_face(&cube(), "top", p(1.0, 0.0, 2.0), p(1.0, 2.0, 2.0)).expect("first split");
    let second = split_face(&first.mesh, "top", p(1.5, 0.0, 2.0), p(1.5, 2.0, 2.0))
        .expect("split the kept region again");
    assert_eq!(second.created_key, "top:split:2");
    assert_eq!(count_key(&second.mesh, "top"), 2);
    assert_eq!(count_key(&second.mesh, "top:split:1"), 2);
    assert_eq!(count_key(&second.mesh, "top:split:2"), 2);
    assert_eq!(
        classify(&weld(&second.mesh).unwrap()).class,
        MeshClass::ClosedManifold
    );
}

#[test]
pub(crate) fn a_dangling_segment_is_refused_by_name() {
    let error = split_face(&cube(), "top", p(1.0, 1.0, 2.0), p(1.0, 2.0, 2.0))
        .expect_err("an endpoint inside the face does not split it");
    assert!(error_text(error).contains("mesh.split_dangling"));
}

#[test]
pub(crate) fn a_segment_off_the_face_plane_is_refused_by_name() {
    let error = split_face(&cube(), "top", p(1.0, 0.0, 2.0), p(1.0, 2.0, 2.5))
        .expect_err("the segment leaves the plane");
    assert!(error_text(error).contains("mesh.split_not_coplanar"));
}

#[test]
pub(crate) fn a_segment_that_misses_the_face_is_refused_by_name() {
    let error = split_face(&cube(), "top", p(3.0, 0.0, 2.0), p(3.0, 2.0, 2.0))
        .expect_err("no boundary crossing");
    assert!(error_text(error).contains("mesh.split_crossings"));
}

#[test]
pub(crate) fn an_open_mesh_is_refused_by_name() {
    let error = split_face(&with_top_hole(), "top", p(1.0, 0.0, 2.0), p(1.0, 2.0, 2.0))
        .expect_err("an open shell has no closed split gate");
    assert!(error_text(error).contains("mesh.split_requires_closed"));
}

#[test]
pub(crate) fn a_parallel_segment_is_projected_onto_the_face_plane() {
    // The segment is at z=0 while the top face is at z=2: a plan-view line on a
    // horizontally parallel face. The projection must make it coplanar.
    let split = split_face_projected(&cube(), "top", p(1.0, 0.0, 0.0), p(1.0, 2.0, 0.0))
        .expect("project and split the top face");
    assert_eq!(split.triangles_after, 16);
    assert_eq!(
        classify(&weld(&split.mesh).unwrap()).class,
        MeshClass::ClosedManifold
    );
    assert_eq!(signed_volume(&split.mesh), 8.0);
}

#[test]
pub(crate) fn a_segment_that_pierces_the_face_plane_is_refused_by_name() {
    let error = split_face_projected(&cube(), "top", p(1.0, 0.0, 1.0), p(1.0, 2.0, 3.0))
        .expect_err("a diagonal segment is not parallel to the face");
    assert!(error_text(error).contains("mesh.split_not_parallel"));
}

#[test]
pub(crate) fn splitting_a_closed_edge_fans_both_triangles_and_keeps_the_volume() {
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 2.0), p(2.0, 0.0, 2.0));
    let split = split_edge_at(&cube(), &key, p(1.0, 0.0, 2.0)).expect("split the top-front edge");
    assert_eq!(split.triangles_before, 12);
    assert_eq!(split.triangles_after, 14);
    assert_eq!(split.mesh.vertices.len(), 9);
    assert_eq!(split.vertex, 8);
    assert_eq!(
        classify(&weld(&split.mesh).unwrap()).class,
        MeshClass::ClosedManifold
    );
    assert_eq!(signed_volume(&split.mesh), 8.0);
    // The old edge key is gone; the two halves are distinct edges.
    let welded = weld(&split.mesh).unwrap();
    assert!(crate::edge_for_key(&welded, &key).is_err());
}

#[test]
pub(crate) fn splitting_a_boundary_edge_keeps_the_shell_open() {
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 2.0), p(2.0, 0.0, 2.0));
    let split = split_edge_at(&with_top_hole(), &key, p(1.0, 0.0, 2.0))
        .expect("split the hole's boundary edge");
    assert_eq!(split.triangles_after, split.triangles_before + 1);
    assert_eq!(
        classify(&weld(&split.mesh).unwrap()).class,
        MeshClass::OpenShell
    );
}

#[test]
pub(crate) fn a_point_off_the_edge_is_refused_by_name() {
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 2.0), p(2.0, 0.0, 2.0));
    let error = split_edge_at(&cube(), &key, p(1.0, 0.0, 1.0)).expect_err("off the edge");
    assert!(error_text(error).contains("mesh.edge_split_off_edge"));
}

#[test]
pub(crate) fn an_endpoint_split_is_refused_by_name() {
    let key = cad_domain::mesh_edge_key(p(0.0, 0.0, 2.0), p(2.0, 0.0, 2.0));
    let error = split_edge_at(&cube(), &key, p(0.0, 0.0, 2.0)).expect_err("endpoint");
    assert!(error_text(error).contains("mesh.edge_split_at_endpoint"));
}

fn source(key: &str) -> Option<SubElementId> {
    Some(SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    })
}

#[test]
pub(crate) fn a_non_manifold_edge_split_is_refused_by_name() {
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
    let error = split_edge_at(&mesh, &key, p(0.5, 0.0, 0.0)).expect_err("three fans");
    assert!(error_text(error).contains("mesh.edge_split_non_manifold"));
}

#[test]
pub(crate) fn an_unknown_edge_key_split_is_refused_by_name() {
    let key = cad_domain::mesh_edge_key(p(9.0, 9.0, 9.0), p(8.0, 8.0, 8.0));
    let error = split_edge_at(&cube(), &key, p(8.5, 8.5, 8.5)).expect_err("no such edge");
    assert!(error_text(error).contains("mesh.edge_split_unknown"));
}
