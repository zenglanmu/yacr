//! Closed-loop faces: one stable key, outward (+Z) winding for a plan loop, and
//! named refusals for the shapes that are not one face.

#![allow(unused_imports, unused_macros)]
use super::*;

fn square() -> Vec<Point3> {
    vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ]
}

#[test]
pub(crate) fn a_square_loop_makes_one_two_triangle_face() {
    let face = face_from_loop(&square()).expect("square loop");
    assert!(face.key.starts_with("loop:face:"));
    assert_eq!(face.mesh.triangles.len(), 2);
    assert_eq!(face.mesh.vertices.len(), 4);
    assert!(face
        .mesh
        .face_sources
        .iter()
        .all(|source| source.as_ref().is_some_and(|id| id.source_key == face.key)));
    assert!(face.normal.z > 0.99, "a plan loop faces up");
}

#[test]
pub(crate) fn the_same_loop_reversed_keeps_the_key_and_faces_up() {
    let forward = face_from_loop(&square()).unwrap();
    let mut reversed = square();
    reversed.reverse();
    let backward = face_from_loop(&reversed).unwrap();
    assert_eq!(forward.key, backward.key);
    assert_eq!(backward.mesh.triangles.len(), 2);
    assert!(backward.normal.z > 0.99);
}

#[test]
pub(crate) fn a_triangle_loop_makes_one_face() {
    let face = face_from_loop(&[p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(0.0, 2.0, 0.0)])
        .expect("triangle loop");
    assert_eq!(face.mesh.triangles.len(), 1);
    assert_eq!(face.mesh.vertices.len(), 3);
}

#[test]
pub(crate) fn a_bowtie_loop_is_refused_by_name() {
    let bowtie = [
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(2.0, 1.0, 0.0),
    ];
    let error = face_from_loop(&bowtie).expect_err("a bowtie is not one face");
    let text = error_text(error);
    assert!(
        text.contains("mesh.loop_self_intersecting") || text.contains("mesh.loop_degenerate"),
        "{text}"
    );
}

#[test]
pub(crate) fn a_non_planar_loop_is_refused_by_name() {
    let bent = [
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 1.0),
        p(0.0, 1.0, 0.0),
    ];
    let error = face_from_loop(&bent).expect_err("a bent loop has no one plane");
    assert!(error_text(error).contains("mesh.loop_not_planar"));
}

#[test]
pub(crate) fn a_repeated_non_consecutive_vertex_is_refused_by_name() {
    let repeated = [
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(0.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
    ];
    let error = face_from_loop(&repeated).expect_err("a repeated vertex is not a loop");
    assert!(error_text(error).contains("mesh.loop_duplicate_vertex"));
}

#[test]
pub(crate) fn a_collinear_loop_is_refused_by_name() {
    let line = [p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0)];
    let error = face_from_loop(&line).expect_err("no area");
    assert!(error_text(error).contains("mesh.loop_degenerate"));
}
