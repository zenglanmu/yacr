#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn grip_hit_finds_a_dimension_definition_point() {
    let definition = linear_definition();
    let entity = dimension_entity(61, definition);
    // Exactly on `second`, with zero tolerance: a hit, not a near-miss.
    let hit = grip_hit([entity.clone()].iter(), p3(12.25, 3.5, 0.25), 0.0)
        .expect("the definition point is a handle");
    assert_eq!(hit.id, grip_id(61, GripKind::DefinitionPoint, 1));
    assert_bits_eq(hit.position, p3(12.25, 3.5, 0.25), "the stored point");

    // ...and the text middle point is a handle of its own.
    let hit = grip_hit([entity].iter(), p3(6.125, -8.5, 0.25), 0.0).expect("text middle");
    assert_eq!(hit.id, grip_id(61, GripKind::DefinitionPoint, 3));
}
#[test]
pub(crate) fn grip_hit_planar_finds_a_dimension_point_at_another_elevation() {
    let definition = linear_definition();
    let entity = dimension_entity(62, definition);
    // The fixture sits at z = 0.25; the plan-view pointer resolves to z = 0.
    let plan = p3(12.25, 3.5, 0.0);
    assert!(
        grip_hit([entity.clone()].iter(), plan, 1e-9).is_none(),
        "the 3D rule measures the elevation difference"
    );
    let hit = grip_hit_planar([entity].iter(), plan, 0.0).expect("the plan-view rule hits");
    assert_eq!(hit.id, grip_id(62, GripKind::DefinitionPoint, 1));
    assert_bits_eq(
        hit.position,
        p3(12.25, 3.5, 0.25),
        "the position stays the stored 3D point",
    );
}
#[test]
pub(crate) fn grip_hit_tie_goes_to_the_lower_dimension_index() {
    // `first` and `second` are symmetric about the query point, so both are exactly
    // 2.0 away: the earlier list entry (`index` 0) wins, like every other family.
    let definition = DimensionDefinition {
        kind: DimensionKind::Linear { rotation: 0.0 },
        points: DimensionPoints::Linear {
            first: p3(0.5, 0.0, 0.0),
            second: p3(4.5, 0.0, 0.0),
            dimension_line: p3(0.5, -3.5, 0.0),
        },
        text_middle: p3(2.5, -4.5, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    };
    let entity = dimension_entity(63, definition);
    let hit = grip_hit([entity].iter(), p3(2.5, 0.0, 0.0), 3.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(63, GripKind::DefinitionPoint, 0),
        "the lower index keeps an exact tie"
    );
}
#[test]
pub(crate) fn grip_hit_misses_a_dimension_whose_points_are_out_of_tolerance() {
    let entity = dimension_entity(64, linear_definition());
    // Between two handles (the midpoint of `first`..`second` at the fixture's own z)
    // is not a handle: a dimension exposes its definition points only.
    let between = p3((0.5 + 12.25) * 0.5, (-1.75 + 3.5) * 0.5, 0.25);
    assert!(grip_hit([entity.clone()].iter(), between, 0.5).is_none());
    assert!(grip_hit_planar([entity].iter(), between, 0.5).is_none());
}
