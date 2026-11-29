#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_non_finite_stored_placement_is_refused_by_name() {
    // The rigid rule keeps every coefficient except the translation column, so a
    // non-finite stored coefficient would be written straight back — `cad-db`
    // refuses that at commit, so the model names the cause instead of staging it.
    for transform in [
        corrupt_placement(),
        Transform3 {
            matrix: [
                [1.0, 0.0, 0.0, f64::INFINITY],
                [0.0, 1.0, 0.0, 2.0],
                [0.0, 0.0, 1.0, 3.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        },
        Transform3 {
            matrix: [
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, f64::NAN],
                [0.0, 0.0, 0.0, 1.0],
            ],
        },
    ] {
        let geometry = SemanticGeometry::Insert {
            block: BLOCK,
            transform,
            attributes: Vec::new(),
        };
        let error = apply_grip(
            &geometry,
            &grip_id(113, GripKind::Insertion, 0),
            p3(1.0, 1.0, 1.0),
        )
        .expect_err("an unstorable placement is refused");
        assert_reason(error, REASON_DEGENERATE_TRANSFORM);
        // Nothing was written: the rule is pure, so the stored placement still has
        // exactly the corrupt coefficients that went in (compared bit by bit, since
        // `NaN != NaN`).
        let (_, stored) = insert_parts(&geometry);
        for (r, row) in transform.matrix.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                assert_eq!(
                    stored.matrix[r][c].to_bits(),
                    cell.to_bits(),
                    "coefficient [{r}][{c}] is untouched"
                );
            }
        }
    }
}
#[test]
pub(crate) fn a_grip_less_kind_still_reports_unsupported_kind() {
    // `INSERT` left the refusal list in this lane, so the "no grip model at all"
    // code is pinned against the kind that replaced it as the shared fixture.
    let error = apply_grip(
        &multi_leader(),
        &grip_id(114, GripKind::Insertion, 0),
        p3(1.0, 1.0, 1.0),
    )
    .expect_err("a MULTILEADER exposes no grip model");
    assert_reason(error, REASON_UNSUPPORTED_KIND);
}

// ---------------------------------------------------------------------------
// 4. Hit-testing and tie-break: unchanged rules, one ordinary candidate
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_query_at_the_insertion_point_hits_the_insertion_grip() {
    let entity = ent(115, rotated());
    let hit = grip_hit([entity.clone()].iter(), ROTATED_AT, 0.0).expect("an exact hit");
    assert_eq!(hit.id, grip_id(115, GripKind::Insertion, 0));
    assert_bits_eq(hit.position, ROTATED_AT, "the reported handle");

    // A query elsewhere is a miss; the tolerance boundary behaves like every other
    // handle (exactly at the tolerance hits, beyond it misses).
    let off = |dy: f64| p3(ROTATED_AT.x, ROTATED_AT.y + dy, ROTATED_AT.z);
    assert!(grip_hit([entity.clone()].iter(), off(5.0), 1.0).is_none());
    assert!(grip_hit([entity.clone()].iter(), off(1.0), 1.0).is_some());
    assert!(grip_hit([entity.clone()].iter(), off(1.0 + 1e-9), 1.0).is_none());
    // Non-finite queries and tolerances never hit.
    for (world, tolerance) in [
        (p3(f64::NAN, 0.0, 0.0), 1.0),
        (p3(0.0, f64::INFINITY, 0.0), 1.0),
        (ROTATED_AT, f64::NAN),
        (ROTATED_AT, f64::INFINITY),
        (ROTATED_AT, -1.0),
    ] {
        assert!(
            grip_hit([entity.clone()].iter(), world, tolerance).is_none(),
            "query {world:?} at tolerance {tolerance:?} must not hit"
        );
    }
}
#[test]
pub(crate) fn the_plan_view_rule_hits_an_insert_at_another_elevation() {
    // The reference sits at z = 5; a plan-view pointer resolves onto the work plane
    // (z = 0), so only the plan-view rule can arm its handle while the position that
    // is committed stays the stored 3D point.
    let at = p3(3.0, 4.0, 5.0);
    let entity = ent(116, translated_at(at));
    let plan = p3(3.1, 4.0, 0.0);
    assert!(
        grip_hit([entity.clone()].iter(), plan, 1.0).is_none(),
        "the 3D rule measures the elevation difference"
    );
    let hit = grip_hit_planar([entity].iter(), plan, 1.0).expect("the plan-view rule hits");
    assert_eq!(hit.id, grip_id(116, GripKind::Insertion, 0));
    assert_bits_eq(
        hit.position,
        at,
        "the reported position stays the stored 3D insertion point",
    );
}
#[test]
pub(crate) fn an_exact_tie_at_a_shared_point_goes_to_the_first_candidate() {
    // An INSERT and a POINT entity at the very same point: the tie-break is "the
    // first candidate in list order wins", not "Insertion beats Point" or vice
    // versa.
    let insert = ent(117, translated_at(p3(2.0, -1.0, 0.0)));
    let point = ent(118, SemanticGeometry::Point(p3(2.0, -1.0, 0.0)));
    let query = p3(2.0, -1.0, 0.0);
    let hit = grip_hit([insert.clone(), point.clone()].iter(), query, 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(117, GripKind::Insertion, 0),
        "the first candidate wins"
    );
    let hit = grip_hit([point.clone(), insert.clone()].iter(), query, 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(118, GripKind::Point, 0),
        "input order decides, not the kind"
    );
    let hit = grip_hit_planar([insert, point].iter(), query, 5.0).expect("a plan-view hit");
    assert_eq!(
        hit.id.entity,
        EntityId(117),
        "the plan-view rule breaks the tie the same way"
    );
}
#[test]
pub(crate) fn a_non_finite_insertion_point_is_never_a_hit() {
    // A corrupt placement (a `NaN` translation column) still exposes its one grip,
    // like every other non-finite stored handle, but neither hit rule reports it.
    let entity = ent(
        119,
        SemanticGeometry::Insert {
            block: BLOCK,
            transform: nan_translation_placement(),
            attributes: Vec::new(),
        },
    );
    let grips = grips_for_entity(&entity);
    assert_eq!(
        grips.len(),
        1,
        "the handle list is honest about the geometry"
    );
    assert!(
        grips[0].position.x.is_nan(),
        "the position is the stored column"
    );
    assert!(grip_hit([entity.clone()].iter(), p3(0.0, 0.0, 0.0), 1.0).is_none());
    assert!(grip_hit_planar([entity].iter(), p3(0.0, 0.0, 0.0), 1.0).is_none());
}

// ---------------------------------------------------------------------------
// 5. The handle keeps the shared `Grip`/`GripId` shape (no new kind, no new field)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_insert_handle_is_the_same_grip_value_shape_as_every_other_kind() {
    // The renderer marker and the host's plan-view hit consume `Grip`/`GripId`
    // generically, so a block reference must not need a bespoke payload.
    let entity = ent(120, translated_at(PLAIN_AT));
    assert_eq!(
        grips_for_entity(&entity),
        vec![Grip {
            id: GripId {
                entity: EntityId(120),
                kind: GripKind::Insertion,
                index: 0,
            },
            position: PLAIN_AT,
        }]
    );
}
/// A placement with a non-finite coefficient: unstorable, so only a corrupt
/// in-memory entity carries one.
pub(crate) fn corrupt_placement() -> Transform3 {
    Transform3 {
        matrix: [
            [f64::NAN, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 2.0],
            [0.0, 0.0, 1.0, 3.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    }
}
/// A placement whose **translation column** is non-finite: the handle position
/// itself is then non-finite, which is the "corrupt handle" case the hit rules
/// must skip (exactly like a `NaN` line endpoint).
pub(crate) fn nan_translation_placement() -> Transform3 {
    Transform3 {
        matrix: [
            [1.0, 0.0, 0.0, f64::NAN],
            [0.0, 1.0, 0.0, 3.0],
            [0.0, 0.0, 1.0, 4.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    }
}
