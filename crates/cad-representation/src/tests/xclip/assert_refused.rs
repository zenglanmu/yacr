#![allow(unused_imports, unused_macros)]
use super::*;

/// One refused boundary: the stored clip, the stable code, and whether the
/// geometry must stay fully drawn.
pub(crate) fn assert_refused(clip: BlockClip, code: &str) {
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(member, Transform3::identity(), Some(clip));
    let rep = expand(&db);
    assert!(
        matches!(rep.completeness, Completeness::Partial(_)),
        "a refusal is never Complete"
    );
    assert!(
        rep.diagnostics.iter().any(|d| d.code == code),
        "expected {code}, got {:?}",
        rep.diagnostics
    );
    let runs = lines(&rep);
    assert_eq!(runs.len(), 1, "the member stays drawn");
    let (a, b) = (runs[0][0], runs[0][1]);
    let length = (b.x - a.x).hypot(b.y - a.y);
    assert!(
        (length - 10.0).abs() < 1e-9,
        "a refusal keeps the whole member, never a partial cut; got {length}"
    );
}
#[test]
pub(crate) fn a_self_intersecting_boundary_is_refused_and_drawn_unclipped() {
    assert_refused(
        clip_polygon(&[[0.0, -2.0], [2.0, 2.0], [2.0, -2.0], [0.0, 2.0]]),
        "representation.xclip_self_intersecting",
    );
}
#[test]
pub(crate) fn a_zero_area_boundary_is_refused_and_drawn_unclipped() {
    assert_refused(
        clip_polygon(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]),
        "representation.xclip_degenerate",
    );
}
#[test]
pub(crate) fn a_boundary_with_a_repeated_vertex_is_refused_and_drawn_unclipped() {
    assert_refused(
        clip_polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        "representation.xclip_degenerate",
    );
}
#[test]
pub(crate) fn a_boundary_with_fewer_than_three_points_is_refused_and_drawn_unclipped() {
    assert_refused(
        BlockClip::new(vec![[0.0, 0.0]], true, true),
        "representation.xclip_boundary_arity",
    );
    assert_refused(
        BlockClip::new(Vec::new(), true, true),
        "representation.xclip_boundary_arity",
    );
}
#[test]
pub(crate) fn an_inverted_boundary_is_refused_and_drawn_unclipped() {
    let mut clip = clip_rect(-1.0, -1.0, 1.0, 1.0, true);
    clip.inside = false;
    assert_refused(clip, "representation.xclip_invert_unsupported");
}
#[test]
pub(crate) fn an_off_plane_boundary_is_refused_and_drawn_unclipped() {
    // Y of the block plane maps to world +Z, so the ring leaves world XY.
    let mut m = Transform3::identity().matrix;
    m[1][1] = 0.0;
    m[2][1] = 1.0;
    m[1][2] = -1.0;
    m[2][2] = 0.0;
    let member = line_entity(11, SpaceId::Block(BlockId(1)), p(-5.0, 0.0), p(5.0, 0.0));
    let db = block_db(
        member,
        Transform3 { matrix: m },
        Some(clip_rect(-1.0, -1.0, 1.0, 1.0, true)),
    );
    let rep = expand(&db);
    assert!(
        rep.diagnostics
            .iter()
            .any(|d| d.code == "representation.xclip_plane_unsupported"),
        "got {:?}",
        rep.diagnostics
    );
}
