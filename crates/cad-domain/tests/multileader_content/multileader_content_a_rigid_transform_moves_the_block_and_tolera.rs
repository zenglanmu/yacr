#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_rigid_transform_moves_the_block_and_tolerance_content() {
    let leader = created(MLeaderCreateContent::Block {
        block: BlockId(3),
        name: "Door".into(),
        base_point: Some(origin()),
    });
    let moved = leader
        .transformed(&cad_domain::Transform3::translation(point(1.0, 2.0)))
        .expect("a translation is rigid");
    let block = moved.block_content().expect("payload");
    assert_eq!(block.location, point(11.0, 7.0));
    let (_, transform) = block_insert(&moved);
    let placed = transform.apply_point(point(0.0, 0.0));
    assert!((placed.x - 11.0).abs() < 1e-12, "{placed:?}");
    assert!((placed.y - 7.0).abs() < 1e-12, "{placed:?}");

    let tolerance = created(MLeaderCreateContent::Tolerance {
        text: "|0.05".into(),
    });
    let moved = tolerance
        .transformed(&cad_domain::Transform3::translation(point(1.0, 2.0)))
        .expect("a translation is rigid");
    assert_eq!(moved.text().location, point(11.0, 7.0));
    assert_eq!(moved.tolerance_content().expect("payload").height, 0.2);
}
