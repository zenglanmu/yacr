//! Pure hidden-line contracts for `MAKE2D`.

use cad_domain::Point3;

use super::geom::{self, ViewAxes};
use super::hlr;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn a_front_edge_is_visible_and_an_edge_behind_a_triangle_is_hidden() {
    let axes = ViewAxes::from_direction("TOP").expect("top");
    let occluder = [
        [p(0.0, 0.0, 10.0), p(10.0, 0.0, 10.0), p(0.0, 10.0, 10.0)],
        [p(10.0, 0.0, 10.0), p(10.0, 10.0, 10.0), p(0.0, 10.0, 10.0)],
    ];
    let edges = vec![
        (p(2.0, 2.0, 20.0), p(8.0, 2.0, 20.0)),
        (p(2.0, 2.0, 0.0), p(8.0, 2.0, 0.0)),
    ];
    let output = hlr::classify(
        &edges,
        &axes,
        &occluder,
        100.0,
        true,
        &mut |_, _| {},
        &|| false,
    )
    .expect("not cancelled");
    assert_eq!(output.visible.len(), 1, "the front edge is one visible run");
    assert_eq!(output.hidden.len(), 1, "the back edge is one hidden run");
    assert!((output.visible[0][0][1] - 2.0).abs() < 1.0e-9);
    assert!((output.hidden[0][0][1] - 2.0).abs() < 1.0e-9);
}

#[test]
fn an_edge_crossing_an_occluder_boundary_splits_into_visible_and_hidden_runs() {
    let axes = ViewAxes::from_direction("TOP").expect("top");
    // Two triangles cover only x in [4, 6] over the whole y range.
    let occluder = [
        [p(4.0, 0.0, 10.0), p(6.0, 0.0, 10.0), p(4.0, 10.0, 10.0)],
        [p(6.0, 0.0, 10.0), p(6.0, 10.0, 10.0), p(4.0, 10.0, 10.0)],
    ];
    let edges = vec![(p(0.0, 2.0, 0.0), p(10.0, 2.0, 0.0))];
    let output = hlr::classify(
        &edges,
        &axes,
        &occluder,
        100.0,
        true,
        &mut |_, _| {},
        &|| false,
    )
    .expect("not cancelled");
    assert_eq!(
        output.visible.len(),
        2,
        "two visible runs around the occluder"
    );
    assert_eq!(output.hidden.len(), 1, "the middle is hidden");
    assert!(output.hidden[0][0][0] >= 3.9 && output.hidden[0][1][0] <= 6.1);
}

#[test]
fn a_cut_clips_triangles_and_produces_section_segments() {
    let axes = ViewAxes::from_direction("TOP").expect("top");
    // A vertical wall triangle from z=0 to z=10.
    let triangle = [p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(10.0, 0.0, 10.0)];
    let clipped = geom::clip_triangle(triangle, &axes, axes.cut_depth(5.0));
    assert!(!clipped.is_empty(), "the lower half is retained");
    assert!(
        clipped
            .iter()
            .flatten()
            .all(|point| point.z <= 5.0 + 1.0e-9),
        "no retained vertex is above the cut"
    );
    let section = geom::section_segments(&[triangle], &axes, axes.cut_depth(5.0), 1.0e-9);
    assert_eq!(section.len(), 1, "one plane/triangle intersection segment");
    assert!((section[0].0.z - 5.0).abs() < 1.0e-9);
}

#[test]
fn direction_tokens_cover_the_six_views_and_reject_others() {
    for direction in ["TOP", "BOTTOM", "FRONT", "BACK", "RIGHT", "LEFT"] {
        assert!(ViewAxes::from_direction(direction).is_some(), "{direction}");
    }
    assert!(ViewAxes::from_direction("ISOMETRIC").is_none());
}
