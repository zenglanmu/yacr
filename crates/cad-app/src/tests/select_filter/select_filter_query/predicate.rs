#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn predicate(
    property: SelectionProperty,
    operator: SelectionOperator,
    value: &str,
) -> SelectionPredicate {
    SelectionPredicate {
        property,
        operator,
        value: value.into(),
    }
}
pub(crate) fn qselect_payload(
    object_type: Option<&str>,
    predicate: SelectionPredicate,
    scope: SelectionScope,
    apply: SelectionApply,
) -> CommandPayload {
    CommandPayload::SelectionTool(Box::new(SelectionToolPayload::QSelect(Box::new(
        QSelectRequest {
            object_type: object_type.map(str::to_string),
            predicate,
            scope,
            apply,
        },
    ))))
}
pub(crate) fn filter_payload(
    expression: FilterExpression,
    scope: SelectionScope,
    apply: SelectionApply,
) -> CommandPayload {
    CommandPayload::SelectionTool(Box::new(SelectionToolPayload::Filter(Box::new(
        FilterRequest {
            expression,
            scope,
            apply,
        },
    ))))
}
pub(crate) fn leaf(
    property: SelectionProperty,
    operator: SelectionOperator,
    value: &str,
) -> FilterExpression {
    FilterExpression::Predicate(predicate(property, operator, value))
}
/// A drawing with one top-level model LINE (id 2), one named block (id 1,
/// "DOOR") whose single member is a layer-0 block-space LINE (id 100), and a
/// top-level INSERT (id 1) of that block placed on `WALLS`.
pub(crate) fn nested_block_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            cad_domain::BlockId(1),
            "DOOR",
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(100),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(100),
            layer: LayerId(0),
            space: SpaceId::Block(cad_domain::BlockId(1)),
            geometry: line((0.0, 0.0), (1.0, 0.0)),
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            EntityId(2),
            "AcDbLine",
            LayerId(0),
            line((10.0, 0.0), (11.0, 0.0)),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            EntityId(1),
            "AcDbBlockReference",
            LayerId(3),
            SemanticGeometry::Insert {
                block: cad_domain::BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
#[test]
pub(crate) fn qselect_operators_select_exact_id_sets() {
    let (mut app, mut session) = filter_app();
    let all_lines = vec![LINE_RED, LINE_PLAIN];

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
    assert_eq!(ids(&session), all_lines, "Equals TYPE LINE");

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::NotEqual, "LINE"),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![CIRCLE, TEXT, MTEXT, LEADER],
        "Not Equal To TYPE LINE"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::Lineweight,
                SelectionOperator::GreaterThan,
                "0.3",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED, CIRCLE],
        "Greater Than linetype weight 0.3 mm"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::Transparency,
                SelectionOperator::LessThanOrEqual,
                "25",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED, LINE_PLAIN],
        "<= 25 percent transparent (symbolic ByLayer is not numeric)"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::LinetypeScale,
                SelectionOperator::LessThan,
                "2",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_PLAIN, CIRCLE, TEXT, MTEXT, LEADER],
        "Less Than linetype scale 2"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::LinetypeScale,
                SelectionOperator::GreaterThanOrEqual,
                "2",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED],
        "Greater Than Or Equal linetype scale 2"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(
                SelectionProperty::Text,
                SelectionOperator::WildcardMatch,
                "Hello*",
            ),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![TEXT, MTEXT, LEADER],
        "*Wildcard Match* on the text content, ASCII case-insensitive"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            Some("LINE"),
            predicate(SelectionProperty::Type, SelectionOperator::SelectAll, ""),
            SelectionScope::EntireDrawing,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), all_lines, "Select All for object type LINE");
}
#[test]
pub(crate) fn qselect_apply_modes_exclude_and_append_exact_sets() {
    let (mut app, mut session) = filter_app();
    session.selection.replace([model_ref(LINE_PLAIN)]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "CIRCLE"),
            SelectionScope::EntireDrawing,
            SelectionApply::Append,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_PLAIN, CIRCLE],
        "Append to Current Selection Set keeps the existing selection"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Layer, SelectionOperator::Equals, "WALLS"),
            SelectionScope::EntireDrawing,
            SelectionApply::ExcludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_PLAIN, TEXT, MTEXT, LEADER],
        "Exclude from New Selection Set removes only the WALLS matches"
    );
}
#[test]
pub(crate) fn qselect_current_selection_scope_filters_the_selection_only() {
    let (mut app, mut session) = filter_app();
    session
        .selection
        .replace([model_ref(CIRCLE), model_ref(TEXT)]);

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::NotEqual, "LINE"),
            SelectionScope::CurrentSelection,
            SelectionApply::IncludeNew,
        ),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![CIRCLE, TEXT],
        "both selected candidates match Not Equal LINE"
    );

    run(
        &mut app,
        &mut session,
        CommandId::QSelect,
        qselect_payload(
            None,
            predicate(SelectionProperty::Type, SelectionOperator::Equals, "CIRCLE"),
            SelectionScope::CurrentSelection,
            SelectionApply::ExcludeNew,
        ),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![TEXT], "current selection minus CIRCLE");
}
