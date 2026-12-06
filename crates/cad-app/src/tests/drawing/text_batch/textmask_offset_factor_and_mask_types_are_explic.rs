#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn textmask_offset_factor_and_mask_types_are_explicit() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        textmask_payload(crate::command_payload::TextMaskOptions {
            offset_factor: 1.0,
            kind: crate::command_payload::TextMaskKind::Wipeout,
        }),
    )
    .expect("a custom offset factor");
    let mask = find_by_type(&app, "AcDbWipeout").expect("mask");
    let SemanticGeometry::Mask { boundary, .. } = &mask.geometry else {
        panic!("expected a Mask");
    };
    assert_eq!(boundary[0], p3(-2.0, -2.0, 0.0));
    assert_eq!(boundary[2], p3(10.0, 4.0, 0.0));

    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        textmask_payload(crate::command_payload::TextMaskOptions {
            offset_factor: 0.35,
            kind: crate::command_payload::TextMaskKind::Face3d,
        }),
    )
    .expect_err("the 3dface mask type stays unmodelled");
    assert!(
        matches!(error, CadError::Unsupported(ref message) if message.contains("textmask.mask_type")),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "a refusal writes nothing");

    // The 2D SOLID mask type is modelled (`AcDbSolid`), so it is not refused.
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        textmask_payload(crate::command_payload::TextMaskOptions {
            offset_factor: 0.35,
            kind: crate::command_payload::TextMaskKind::Solid,
        }),
    )
    .expect("a SOLID mask");
    assert!(find_by_type(&app, "AcDbSolid").is_some());

    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        textmask_payload(crate::command_payload::TextMaskOptions {
            offset_factor: -0.1,
            kind: crate::command_payload::TextMaskKind::Wipeout,
        }),
    )
    .expect_err("a negative offset refuses");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("textmask.invalid_offset")),
        "{error:?}"
    );
}
#[test]
pub(crate) fn textmask_rerun_replaces_the_previous_mask_and_does_not_duplicate_groups() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("first TEXTMASK");
    let first_mask = find_by_type(&app, "AcDbWipeout").expect("first mask").id;
    assert_eq!(session.textmask_groups.len(), 1);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("second TEXTMASK");
    assert!(
        entity(&app, first_mask.0).is_none(),
        "the previous mask is erased"
    );
    let masks: Vec<_> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Mask { .. }))
        .collect();
    assert_eq!(masks.len(), 1, "exactly one mask remains");
    assert_eq!(
        session.textmask_groups.len(),
        1,
        "the group is replaced, not duplicated"
    );
    assert_eq!(undo_depth(&app), 2, "each TEXTMASK is one undo step");
}

// --- Catalogue facts ---------------------------------------------------------
#[test]
pub(crate) fn the_batch_is_work_only_and_has_no_second_path() {
    for id in [
        CommandId::JustifyText,
        CommandId::TextScale,
        CommandId::TextAlignEdges,
        CommandId::TextCount,
        CommandId::TextCircle,
        CommandId::TextMask,
        CommandId::TextUnmask,
    ] {
        assert!(id.requires_work_mode(), "{id:?} writes the drawing");
    }
}
