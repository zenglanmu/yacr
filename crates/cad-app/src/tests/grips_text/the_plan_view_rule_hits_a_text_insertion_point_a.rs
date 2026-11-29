#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_plan_view_rule_hits_a_text_insertion_point_at_another_elevation() {
    // A text stored at z = 5 aimed at from the plan view: the 3D rule measures the
    // elevation difference, the plan-view rule deliberately ignores `z`.
    let entity = ent(76, plain(p3(3.0, 4.0, 5.0)));
    let plan = p3(3.1, 4.0, 0.0);
    assert!(
        grip_hit([entity.clone()].iter(), plan, 1.0).is_none(),
        "the 3D rule misses the elevated handle"
    );
    let hit = grip_hit_planar([entity].iter(), plan, 1.0).expect("the plan-view rule hits");
    assert_eq!(hit.id, grip_id(76, GripKind::Insertion, 0));
    assert_bits_eq(
        hit.position,
        p3(3.0, 4.0, 5.0),
        "the reported position stays the stored 3D insertion point",
    );
}
#[test]
pub(crate) fn an_exact_tie_at_a_shared_point_goes_to_the_first_candidate() {
    // A TEXT and a POINT entity at the very same point: the tie-break is "the
    // first candidate in list order wins", not "Point beats Insertion" or vice
    // versa. This also pins that the query at the insertion point is the
    // insertion grip's hit whenever the text comes first.
    let text = ent(77, plain(p3(2.0, -1.0, 0.0)));
    let point = ent(78, SemanticGeometry::Point(p3(2.0, -1.0, 0.0)));
    let hit = grip_hit(
        [text.clone(), point.clone()].iter(),
        p3(2.0, -1.0, 0.0),
        5.0,
    )
    .expect("a hit");
    assert_eq!(
        hit.id,
        GripId {
            entity: EntityId(77),
            kind: GripKind::Insertion,
            index: 0,
        },
        "the text's insertion grip wins the tie when it is first"
    );
    let hit = grip_hit(
        [point.clone(), text.clone()].iter(),
        p3(2.0, -1.0, 0.0),
        5.0,
    )
    .expect("a hit");
    assert_eq!(
        hit.id,
        GripId {
            entity: EntityId(78),
            kind: GripKind::Point,
            index: 0,
        },
        "input order decides, not the kind"
    );

    // The plan-view rule breaks the same tie the same way.
    let hit = grip_hit_planar([text, point].iter(), p3(2.0, -1.0, 0.0), 5.0).expect("a hit");
    assert_eq!(
        hit.id.entity,
        EntityId(77),
        "first candidate wins in plan view"
    );
}
#[test]
pub(crate) fn a_grip_less_entity_still_exposes_nothing_while_the_text_is_hittable() {
    // A MULTILEADER has no handle (its annotation text is not exposed through a text
    // insertion-point handle here), so it is skipped even when the query sits on one
    // of its leader vertices, while the text's insertion grip is the nearest real
    // candidate. (`INSERT` used to be this fixture; it now has its own
    // insertion-point grip, pinned in `tests::grips_insert`.)
    let leader = ent(79, multi_leader());
    let text = ent(80, plain(p3(0.25, 0.0, 0.0)));
    assert!(grips_for_entity(&leader).is_empty());
    assert_eq!(
        grips_for_entity(&text),
        vec![Grip {
            id: grip_id(80, GripKind::Insertion, 0),
            position: p3(0.25, 0.0, 0.0),
        }]
    );
    let hit = grip_hit([leader, text].iter(), p3(0.0, 0.0, 0.0), 1.0).expect("the text handle");
    assert_eq!(hit.id, grip_id(80, GripKind::Insertion, 0));
}
