//! `Layer`, `Space` and `Name` must read the member's effective layer, the
//! root `INSERT`'s top-level space and that root block's name, never the
//! member's own `entity.layer` / `SpaceId::Block` / inner block name.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn qselect_layer_matches_the_insert_effective_layer() {
    let (mut app, mut session) = nested_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Layer, SelectionOperator::Equals, "WALLS"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(1)), (vec![EntityId(1)], EntityId(100))],
        "the layer-0 member follows the INSERT onto WALLS"
    );

    // The member's stored layer `0` is not exposed as its layer; only the
    // top-level LINE on layer `0` matches.
    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Layer, SelectionOperator::Equals, "0"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(2))],
        "a member never reports its stored layer 0"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
pub(crate) fn qselect_space_reports_the_containing_space_not_the_block() {
    let (mut app, mut session) = paper_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::Space,
                SelectionOperator::Equals,
                "Sheet1",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(3)), (vec![EntityId(3)], EntityId(100))],
        "the member reports the paper layout, not Block:1"
    );
    assert!(
        !session
            .selection
            .refs()
            .iter()
            .any(|r| r.instance.0.is_empty() && r.entity == EntityId(100)),
        "the member is never reported as a top-level paper entity"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
pub(crate) fn qselect_name_matches_the_root_block_name() {
    let (mut app, mut session) = two_level_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Name, SelectionOperator::Equals, "OUTER"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![
            (vec![], EntityId(1)),
            (vec![EntityId(1)], EntityId(101)),
            (vec![EntityId(1), EntityId(101)], EntityId(102))
        ],
        "every member of the OUTER reference carries the root block name"
    );

    // The inner block's own name is never substituted for the root name.
    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Name, SelectionOperator::Equals, "INNER"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert!(session.selection.is_empty(), "the root name wins");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
