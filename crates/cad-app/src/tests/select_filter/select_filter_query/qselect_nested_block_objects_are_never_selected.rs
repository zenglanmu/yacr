#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn qselect_nested_block_objects_are_never_selected_or_counted() {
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
        ids(&session),
        vec![EntityId(2)],
        "only the top-level model LINE is a candidate"
    );
    assert!(
        !session
            .selection
            .refs()
            .iter()
            .any(|r| r.entity == EntityId(100)),
        "the block-definition member is not selected"
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|d| d.code == "qselect.result")
        .expect("a result diagnostic");
    assert!(
        diagnostic.message.contains("1 matching object(s)"),
        "the nested member is not counted: {}",
        diagnostic.message
    );

    // A current-selection ref that addresses the block member is dropped too.
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(100),
        instance: InstancePath(vec![EntityId(1)]),
        sub_element: None,
    }]);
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
    assert!(
        session.selection.is_empty(),
        "an instance-path ref is not addressable by QSELECT"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn filter_logical_operators_select_exact_id_sets() {
    let (mut app, mut session) = filter_app();

    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter_payload(
            FilterExpression::Group {
                logic: FilterLogic::And,
                members: vec![
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
                    leaf(SelectionProperty::Layer, SelectionOperator::Equals, "WALLS"),
                ],
            },
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED], "AND");

    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter_payload(
            FilterExpression::Group {
                logic: FilterLogic::Or,
                members: vec![
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "CIRCLE"),
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "MTEXT"),
                ],
            },
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![CIRCLE, MTEXT], "OR");

    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter_payload(
            FilterExpression::Group {
                logic: FilterLogic::Xor,
                members: vec![
                    leaf(SelectionProperty::Layer, SelectionOperator::Equals, "WALLS"),
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
                ],
            },
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_PLAIN, CIRCLE],
        "XOR is the symmetric difference"
    );

    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter_payload(
            FilterExpression::Group {
                logic: FilterLogic::Not,
                members: vec![leaf(
                    SelectionProperty::Layer,
                    SelectionOperator::Equals,
                    "WALLS",
                )],
            },
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_PLAIN, TEXT, MTEXT, LEADER], "NOT");
}
#[test]
pub(crate) fn filter_nested_expression_is_balanced_and_read_only() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    // AND(OR(LINE, CIRCLE), NOT(WALLS)) => only the layer-0 LINE.
    let expression = FilterExpression::Group {
        logic: FilterLogic::And,
        members: vec![
            FilterExpression::Group {
                logic: FilterLogic::Or,
                members: vec![
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "CIRCLE"),
                ],
            },
            FilterExpression::Group {
                logic: FilterLogic::Not,
                members: vec![leaf(
                    SelectionProperty::Layer,
                    SelectionOperator::Equals,
                    "WALLS",
                )],
            },
        ],
    };
    run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter_payload(
            expression,
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_PLAIN]);
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn filter_refuses_invalid_logical_arity_and_relative_types_by_name() {
    let (mut app, mut session) = filter_app();
    session.selection.replace([model_ref(CIRCLE)]);
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let cases: Vec<(FilterExpression, &str)> = vec![
        (
            FilterExpression::Group {
                logic: FilterLogic::Xor,
                members: vec![leaf(
                    SelectionProperty::Type,
                    SelectionOperator::Equals,
                    "LINE",
                )],
            },
            "filter.xor_arity",
        ),
        (
            FilterExpression::Group {
                logic: FilterLogic::Not,
                members: vec![
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "LINE"),
                    leaf(SelectionProperty::Type, SelectionOperator::Equals, "CIRCLE"),
                ],
            },
            "filter.not_arity",
        ),
        (
            FilterExpression::Group {
                logic: FilterLogic::And,
                members: Vec::new(),
            },
            "filter.group_arity",
        ),
        (
            leaf(
                SelectionProperty::Layer,
                SelectionOperator::GreaterThan,
                "1",
            ),
            "filter.relative_non_numeric",
        ),
        (
            leaf(
                SelectionProperty::Lineweight,
                SelectionOperator::LessThan,
                "heavy",
            ),
            "filter.relative_non_numeric",
        ),
    ];
    for (expression, code) in cases {
        let error = run(
            &mut app,
            &mut session,
            CommandId::FilterSelect,
            filter_payload(
                expression,
                SelectionScope::EntireDrawing,
                SelectionApply::IncludeNew,
            ),
        )
        .unwrap_err();
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(code)),
            "expected {code}, got {error:?}"
        );
    }
    assert_eq!(ids(&session), vec![CIRCLE], "refusals change nothing");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn qselect_and_filter_refuse_named_nfl_filters_by_name() {
    let (mut app, mut session) = filter_app();
    let error = run(
        &mut app,
        &mut session,
        CommandId::FilterSelect,
        filter("NAMED", "myfilter.nfl", SelectionMode::Add),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref m) if m.contains("filter.named_unsupported")),
        "{error:?}"
    );
}
