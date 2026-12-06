//! Contract tests for block-instance candidates.
//!
//! The candidate set includes block members through their `InstancePath`, while
//! keeping the top-level `INSERT` selectable. These tests pin that contract and
//! the read-only guarantee.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::SubElementId;

/// "Entire drawing" keeps a top-level `INSERT` as a candidate and also selects
/// its block members through their `InstancePath`.
#[test]
pub(crate) fn qselect_selects_a_block_member_and_keeps_the_insert() {
    let (mut app, mut session) = nested_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(2)), (vec![EntityId(1)], EntityId(100))],
        "the top-level LINE and the block member, each under its own path"
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|d| d.code == "qselect.result")
        .expect("a result diagnostic");
    assert!(
        diagnostic.message.contains("2 matching object(s)"),
        "the member is counted too: {}",
        diagnostic.message
    );

    // `TYPE = INSERT` still matches the top-level INSERT itself.
    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "INSERT"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(1))],
        "the top-level INSERT remains a candidate"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}

/// The current-selection scope keeps a member ref with its instance path but
/// still drops sub-element refs.
#[test]
pub(crate) fn qselect_current_selection_keeps_a_member_ref() {
    let (mut app, mut session) = nested_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    session.selection.replace([
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(100),
            instance: InstancePath(vec![EntityId(1)]),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(100),
            instance: InstancePath(vec![EntityId(1)]),
            sub_element: Some(SubElementId {
                source_key: "edge:0".into(),
                topology_revision: Revision(0),
            }),
        },
    ]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
            SelectionScope::CurrentSelection,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![EntityId(1)], EntityId(100))],
        "the member ref survives; the sub-element ref does not"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}

/// A two-level chain selects the inner member with both INSERT ids in the
/// path, and the nested INSERT is itself a candidate with the outer path.
#[test]
pub(crate) fn qselect_selects_a_two_level_nested_member() {
    let (mut app, mut session) = two_level_block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![EntityId(1), EntityId(101)], EntityId(102))],
        "the LINE lives inside the INNER block under the OUTER reference"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "INSERT"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ref_ids(&session),
        vec![(vec![], EntityId(1)), (vec![EntityId(1)], EntityId(101))],
        "both the top-level and the nested INSERT are candidates"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
