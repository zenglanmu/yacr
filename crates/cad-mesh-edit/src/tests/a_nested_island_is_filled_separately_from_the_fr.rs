#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_nested_island_is_filled_separately_from_the_frame_annulus() {
    let mesh = plate_with_island();
    let result = fill_holes(&mesh).expect("the nested loops are reported");
    assert_eq!(
        result.filled, 3,
        "outer frame, its hole, and the island close"
    );
    assert_eq!(result.refused, 0);
    assert_eq!(result.topology.boundary_edges, 0);
    let patch_owners = result
        .holes
        .iter()
        .filter(|hole| hole.triangles > 0)
        .count();
    let nested_holes = result
        .holes
        .iter()
        .filter(|hole| hole.filled && hole.triangles == 0)
        .count();
    assert_eq!(
        patch_owners, 2,
        "the frame annulus and the island each get a patch"
    );
    assert_eq!(
        nested_holes, 1,
        "only the frame hole is owned by the outer patch"
    );
    assert!(result
        .holes
        .iter()
        .any(|hole| hole.filled && hole.detail.contains("nested hole")));
}
#[test]
pub(crate) fn a_square_tube_caps_both_annulus_rims_without_covering_the_hole() {
    let mesh = square_tube();
    let result = fill_holes(&mesh).expect("two annulus rims fill");
    assert_eq!(result.filled, 4, "two outer and two nested loops close");
    assert_eq!(result.refused, 0);
    assert_eq!(
        classify(&weld(&result.mesh).unwrap()).class,
        MeshClass::ClosedManifold
    );
    assert_eq!(result.topology.boundary_edges, 0);
    // 2×2×2 outside minus a 1×1×2 through-hole.
    assert!((signed_volume(&result.mesh) - 6.0).abs() < 1e-9);
}
#[test]
pub(crate) fn a_closed_mesh_refuses_hole_filling_by_name() {
    let error = fill_holes(&cube()).expect_err("no holes");
    assert!(error_text(error).contains("mesh.no_holes"));
}
#[test]
pub(crate) fn a_non_planar_hole_is_filled_by_projection_and_reported() {
    let mut mesh = with_top_hole();
    // Lift one top-rim vertex out of the plane.
    mesh.vertices[4].z += 1.0;
    let result = fill_holes(&mesh).expect("a simple projected loop fills");
    assert_eq!(result.filled, 1);
    assert_eq!(result.refused, 0);
    assert!(result.holes[0].non_planar);
    assert!(result.holes[0].detail.contains("non-planar"));
    assert!(result.topology.class.is_closed());
    require_filled(&result).expect("one hole was filled");
}
#[test]
pub(crate) fn a_degenerate_hole_is_reported_and_left_open() {
    let mesh = Mesh {
        vertices: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0)],
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources: vec![None],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let result = fill_holes(&mesh).expect("the report is still a product");
    assert_eq!(result.filled, 0);
    assert_eq!(result.refused, 1);
    assert_eq!(result.holes[0].code, Some("mesh.hole_degenerate"));
    let error = require_filled(&result).expect_err("nothing was filled");
    assert!(error_text(error).contains("mesh.fill_failed"));
}
#[test]
pub(crate) fn a_zero_distance_press_pull_is_refused() {
    let error = extrude_faces(&cube(), &["top"], 0.0).expect_err("zero distance");
    assert!(error_text(error).contains("mesh.edit_zero_distance"));
}
