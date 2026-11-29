#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn text_insertion_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, TEXT);
    let (content, position, style, height, rotation, font, h_align, v_align, wrap_width, factor) =
        text_parts(&app, TEXT);
    assert_eq!(position, TEXT_AT, "the fixture stores the documented point");

    let target = p3(position.x + 7.5, position.y - 4.25, -1.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(TEXT, GripKind::Insertion, 0, target),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(TEXT)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // Only the stored insertion point moved: the run's text, style, height,
    // rotation, font, attachment and wrap boundary are bit-identical (including
    // `wrap_width: Some(..)`, which is copied, never recomputed).
    let (
        content_after,
        position_after,
        style_after,
        height_after,
        rotation_after,
        font_after,
        h_after,
        v_after,
        wrap_after,
        factor_after,
    ) = text_parts(&app, TEXT);
    assert_eq!(
        position_after, target,
        "the insertion point takes the target"
    );
    assert_eq!(content_after, content, "the string is untouched");
    assert_eq!(style_after, style, "the style id is untouched");
    assert_eq!(height_after.to_bits(), height.to_bits(), "the height");
    assert_eq!(rotation_after.to_bits(), rotation.to_bits(), "the rotation");
    assert_eq!(font_after, font, "the font key");
    assert_eq!(h_after, h_align, "the horizontal attachment");
    assert_eq!(v_after, v_align, "the vertical attachment");
    assert_eq!(
        wrap_after.map(f64::to_bits),
        wrap_width.map(f64::to_bits),
        "the wrap boundary (Some here, so it must survive)"
    );
    assert_eq!(
        factor_after.to_bits(),
        factor.to_bits(),
        "the width factor is untouched"
    );

    // Undo restores the stored geometry exactly (same `f64` bits, not a
    // re-derived approximation).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, TEXT), before, "undo restores the text");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn insert_insertion_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, INSERT);
    let (block, transform) = insert_parts(&app, INSERT);
    let origin = transform.apply_point(p3(0.0, 0.0, 0.0));
    assert_eq!(origin, INSERT_AT, "the fixture stores the documented point");

    let target = p3(origin.x + 7.5, origin.y - 4.25, origin.z + 2.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(INSERT, GripKind::Insertion, 0, target),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(INSERT)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // Only the translation column moved: the whole 3x3 linear part (rotation and
    // the non-uniform scale), row 3 and the block reference are bit-identical, and
    // the insertion point is the target exactly.
    let (block_after, transform_after) = insert_parts(&app, INSERT);
    assert_eq!(block_after, block, "the block reference is untouched");
    assert_eq!(
        linear_bits(&transform_after),
        linear_bits(&transform),
        "the rotation/scale part is bit-identical"
    );
    assert_eq!(
        transform_after.matrix[3], transform.matrix[3],
        "row 3 of the placement is untouched"
    );
    assert_eq!(
        transform_after.apply_point(p3(0.0, 0.0, 0.0)),
        target,
        "the insertion point is the drag target"
    );

    // Undo restores the stored geometry exactly (same `f64` bits, not a
    // re-derived approximation).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        geometry_of(&app, INSERT),
        before,
        "undo restores the insert"
    );
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn point_grip_drag_moves_the_position_in_one_undo_step() {
    let (mut app, mut session) = grip_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(POINT, GripKind::Point, 0, p3(-1.5, 2.25, -3.0)),
    )
    .unwrap();
    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 1);
    assert_eq!(outcome.objects, vec![ObjectId(POINT)]);
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(position_of(&app, POINT), p3(-1.5, 2.25, -3.0));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(position_of(&app, POINT), POINT_AT);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn zero_displacement_is_refused_with_no_revision_change_and_no_undo_entry() {
    // Dragging a handle onto its own stored position is an error, not a silent
    // no-op: accepting it would stage an unchanged entity and leave an empty undo
    // entry behind.
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Endpoint, 0, LINE_START),
    )
    .unwrap_err();
    refused(error, REASON_ZERO_DISPLACEMENT, false);
    assert_untouched(&app, revision, 0);
    assert_eq!(endpoints_of(&app, LINE), (LINE_START, LINE_END));

    // The same for a POINT, in all three coordinates (a Z-only equality counts).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(POINT, GripKind::Point, 0, POINT_AT),
    )
    .unwrap_err();
    refused(error, REASON_ZERO_DISPLACEMENT, false);
    assert_untouched(&app, revision, 0);
    assert_eq!(position_of(&app, POINT), POINT_AT);
}
#[test]
pub(crate) fn stale_or_deleted_handles_are_refused_and_write_nothing() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);

    // Index outside the LINE's handle range (0 = start, 1 = end).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Endpoint, 2, p3(1.0, 1.0, 1.0)),
    )
    .unwrap_err();
    refused(error, REASON_STALE_HANDLE, false);
    assert_untouched(&app, revision, 0);

    // The right entity with the wrong kind of handle.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Point, 0, p3(1.0, 1.0, 1.0)),
    )
    .unwrap_err();
    refused(error, REASON_STALE_HANDLE, false);
    assert_untouched(&app, revision, 0);

    // An id naming an entity that does not exist (never picked, or deleted since
    // the pick) is named as missing, not silently dropped.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(999, GripKind::Endpoint, 0, p3(1.0, 1.0, 1.0)),
    )
    .unwrap_err();
    refused(error, REASON_TARGET_MISSING, false);
    assert_untouched(&app, revision, 0);
    assert_eq!(endpoints_of(&app, LINE), (LINE_START, LINE_END));
}
#[test]
pub(crate) fn ellipse_quadrant_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, ELLIPSE);
    let (center, normal, _, ratio, start, sweep) = ellipse_parts(&app, ELLIPSE);
    // Drag the +major handle to an off-axis point: the major radius becomes the
    // in-plane distance (5, not the x offset 5 alone ... it is the same here, so
    // the target is deliberately off both axes: (3, 4) -> distance 5, x 3).
    let target = p3(center.x + 3.0, center.y + 4.0, center.z + 9.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(ELLIPSE, GripKind::Quadrant, 0, target),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(ELLIPSE)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let (new_center, new_normal, new_major, new_ratio, new_start, new_sweep) =
        ellipse_parts(&app, ELLIPSE);
    assert_eq!(new_center, center, "the centre is bit-identical");
    assert_eq!(new_normal, normal, "the normal is bit-identical");
    assert_eq!(new_start, start, "the start parameter is bit-identical");
    assert_eq!(new_sweep, sweep, "the sweep is bit-identical");
    assert!(
        (length_of(new_major) - 5.0).abs() < 1e-12,
        "the major radius is the in-plane distance, got {new_major:?}"
    );
    assert!(
        new_major.y.abs() < 1e-12 && new_major.z.abs() < 1e-12,
        "the major axis direction never rotates, got {new_major:?}"
    );
    // The stored minor radius (|major| * ratio = 2) is preserved, so the ratio is
    // recomputed to 2 / 5.
    assert!(
        (new_ratio - 2.0 / 5.0).abs() < 1e-12,
        "the minor radius is preserved: ratio {new_ratio} vs {}",
        2.0 / 5.0
    );
    assert_ne!(new_ratio, ratio, "the fixture really changes the ratio");

    // Undo restores the original geometry exactly (bit-identical struct).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        geometry_of(&app, ELLIPSE),
        before,
        "undo restores the ellipse"
    );
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_geometry_without_a_grip_model_is_refused_as_an_unsupported_kind() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    // A MULTILEADER exposes no grip at all (its annotation text is not addressed
    // through a text insertion-point handle here), so any id naming one is the kind
    // refusal — even though the kind/index would also be "stale" against it.
    // (`SPLINE` used to be this fixture, then `INSERT`; both now have handles.)
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(MULTILEADER, GripKind::Endpoint, 0, p3(1.0, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, REASON_UNSUPPORTED_KIND, true);
    assert_untouched(&app, revision, 0);

    // An ELLIPSE *does* have handles, so the wrong kind for it is a stale handle,
    // not an unsupported kind.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(ELLIPSE, GripKind::Endpoint, 0, p3(1.0, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, REASON_STALE_HANDLE, false);
    assert_untouched(&app, revision, 0);

    // A CIRCLE *does* have handles, so the wrong kind for it is a stale handle,
    // not an unsupported kind.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(CIRCLE, GripKind::Endpoint, 0, p3(1.0, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, REASON_STALE_HANDLE, false);
    assert_untouched(&app, revision, 0);
}
#[test]
pub(crate) fn a_non_finite_target_is_refused_before_any_write() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    for to in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, f64::NEG_INFINITY),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::GripStretch,
            drag(LINE, GripKind::Endpoint, 0, to),
        )
        .unwrap_err();
        refused(error, REASON_NON_FINITE_TARGET, false);
        assert_untouched(&app, revision, 0);
    }
    assert_eq!(endpoints_of(&app, LINE), (LINE_START, LINE_END));
}
#[test]
pub(crate) fn a_non_model_space_target_reuses_the_addressability_refusal() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    // A `GripId` carries no instance path and no sub-element, so the reachable
    // "not directly addressable" case is an entity outside model space (here a
    // paper-space line, the same shape a block-definition member has).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(PAPER_LINE, GripKind::Endpoint, 0, p3(2.0, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, "property.not_addressable", true);
    assert_untouched(&app, revision, 0);
    assert_eq!(
        endpoints_of(&app, PAPER_LINE),
        (p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
}
#[test]
pub(crate) fn a_bare_payload_is_refused_instead_of_fabricating_a_drag() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    // The typed `GRIPSTRETCH` selector carries no handle; the command must say so
    // rather than invent one.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("GripStretch"),
        "the refusal names the required payload: {error:?}"
    );
    assert_untouched(&app, revision, 0);
}
