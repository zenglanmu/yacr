//! A block expansion that cannot be completed is refused by name, not silently
//! truncated: a cycle is `select_filter.block_expansion`, the depth limit is
//! the same refusal, and an over-budget candidate stream is
//! `select_filter.candidate_budget`. Every refusal leaves the session
//! selection, the drawing revision and undo history untouched.

#![allow(unused_imports, unused_macros)]
use super::*;

fn assert_unchanged(
    app: &Application,
    session: &SessionState,
    expected: &[(Vec<EntityId>, EntityId)],
    revision_before: Revision,
    undo_before: usize,
) {
    assert_eq!(ref_ids(session), expected, "a refusal changes no selection");
    assert_eq!(revision(app), revision_before, "no revision bump");
    assert_eq!(undo_depth(app), undo_before, "no undo entry");
}

#[test]
pub(crate) fn qselect_refuses_a_cyclic_block_chain() {
    let (mut app, mut session) = cyclic_block_app();
    session.selection.replace([model_ref(EntityId(2))]);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::SelectAll, ""),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("select_filter.block_expansion")),
        "{error:?}"
    );
    assert_unchanged(
        &app,
        &session,
        &[(vec![], EntityId(2))],
        revision_before,
        undo_before,
    );
}

#[test]
pub(crate) fn qselect_refuses_a_too_deep_block_chain() {
    let (mut app, mut session) = deep_block_app();
    session.selection.replace([model_ref(EntityId(2))]);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::SelectAll, ""),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("select_filter.block_expansion")
                && message.contains("nested too deeply")),
        "{error:?}"
    );
    // The deep fixture has no entity `2`; the prior ref is kept verbatim.
    assert_unchanged(
        &app,
        &session,
        &[(vec![], EntityId(2))],
        revision_before,
        undo_before,
    );
}

#[test]
pub(crate) fn qselect_refuses_the_candidate_budget() {
    let (mut app, mut session) = budget_block_app();
    session.selection.replace([model_ref(EntityId(2))]);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::SelectAll, ""),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message)
            if message.contains("select_filter.candidate_budget")),
        "{error:?}"
    );
    // The budget fixture has no entity `2`; the prior ref is kept verbatim.
    assert_unchanged(
        &app,
        &session,
        &[(vec![], EntityId(2))],
        revision_before,
        undo_before,
    );
}
