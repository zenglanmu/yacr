//! The grip display limit and suppression model (`crate::grips`).
//!
//! These pin the pure decision surface: the `GRIPOBJLIMIT` range/default, the
//! strict "more than" comparison (with `0` = no limit), and the readable facts a
//! status projection publishes. No host, drawing or session is involved.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::grips::{
    grip_obj_limit_is_valid, grip_suppression, selection_exceeds_grip_limit, GripSuppression,
    GRIP_OBJ_LIMIT_DEFAULT, GRIP_OBJ_LIMIT_MAX, REASON_GRIP_LOCKED_LAYER, REASON_GRIP_OBJ_LIMIT,
};

#[test]
fn the_default_is_the_documented_initial_value_and_the_range_ends_at_32767() {
    assert_eq!(GRIP_OBJ_LIMIT_DEFAULT, 100);
    assert_eq!(GRIP_OBJ_LIMIT_MAX, 32_767);
    for limit in [0, 1, 2, 100, 32_766, GRIP_OBJ_LIMIT_MAX] {
        assert!(
            grip_obj_limit_is_valid(limit),
            "{limit} is inside the system variable range"
        );
    }
    assert!(
        !grip_obj_limit_is_valid(GRIP_OBJ_LIMIT_MAX + 1),
        "32768 is outside the documented range"
    );
    assert!(!grip_obj_limit_is_valid(u32::MAX));
}

#[test]
fn the_limit_is_exceeded_only_strictly_and_zero_means_no_limit() {
    // At the limit exactly: grips stay.
    assert!(!selection_exceeds_grip_limit(100, 100));
    // One more than the limit: grips are suppressed.
    assert!(selection_exceeds_grip_limit(101, 100));
    // The system variable's own example: `1` suppresses when more than one
    // object is selected.
    assert!(!selection_exceeds_grip_limit(1, 1));
    assert!(selection_exceeds_grip_limit(2, 1));
    // `0` is "grips are always displayed", never "no selection may draw grips".
    for selected in [0, 1, 100, 100_000] {
        assert!(
            !selection_exceeds_grip_limit(selected, 0),
            "0 is the no-limit value for any selection size"
        );
    }
    // An empty selection never exceeds a limit.
    assert!(!selection_exceeds_grip_limit(0, 1));
}

#[test]
fn a_selection_with_nothing_suppressed_reports_no_facts() {
    assert_eq!(grip_suppression(0, 0, 100), None);
    assert_eq!(grip_suppression(100, 0, 100), None);
    assert_eq!(grip_suppression(1, 0, 0), None);
    assert_eq!(grip_suppression(0, 0, 0), None);
}

#[test]
fn an_over_limit_selection_reports_the_limit_the_count_and_the_reason() {
    let facts = grip_suppression(101, 0, 100).expect("over the limit is a suppression");
    assert_eq!(
        facts,
        GripSuppression {
            limit: 100,
            selected: 101,
            over_limit: true,
            locked: 0,
        }
    );
    assert!(facts.is_suppressing());
    assert_eq!(facts.reason(), Some(REASON_GRIP_OBJ_LIMIT));
    // `0` is never over a limit, however large the selection.
    assert_eq!(grip_suppression(100_000, 0, 0), None);
}

#[test]
fn locked_objects_are_reported_without_suppressing_the_unlocked_ones() {
    let facts = grip_suppression(10, 3, 100).expect("locked objects are a suppression");
    assert_eq!(
        facts,
        GripSuppression {
            limit: 100,
            selected: 10,
            over_limit: false,
            locked: 3,
        }
    );
    assert!(facts.is_suppressing());
    assert_eq!(facts.reason(), Some(REASON_GRIP_LOCKED_LAYER));
    // The unlocked majority still exposes its handles: the facts only say how
    // many are hidden, they never claim the whole selection lost its grips.
    assert!(!facts.over_limit);
}

#[test]
fn the_selection_limit_outranks_the_locked_reason_but_both_counts_stay() {
    let facts = grip_suppression(200, 50, 100).expect("both rules apply");
    assert!(facts.over_limit);
    assert_eq!(facts.locked, 50);
    assert_eq!(
        facts.reason(),
        Some(REASON_GRIP_OBJ_LIMIT),
        "the selection-wide rule is the reason every grip is hidden"
    );
}

#[test]
fn a_locked_count_larger_than_the_selection_is_clamped_not_trusted() {
    let facts = grip_suppression(2, 9, 100).expect("2 locked-of-2 is still a suppression");
    assert_eq!(facts.selected, 2);
    assert_eq!(facts.locked, 2);
}

#[test]
fn a_selection_larger_than_u32_reports_a_saturated_count() {
    // The wire count is a `u32`; a selection past its range must saturate
    // instead of wrapping into a smaller number than it really is.
    let facts = grip_suppression(usize::MAX, 0, 1).expect("over a limit of 1");
    assert_eq!(facts.selected, u32::MAX);
    assert!(facts.over_limit);
}
