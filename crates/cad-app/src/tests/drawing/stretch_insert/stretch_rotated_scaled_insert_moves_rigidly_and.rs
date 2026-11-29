#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn stretch_rotated_scaled_insert_moves_rigidly_and_is_not_refitted() {
    let placement = rotated_scaled_placement();
    let (mut app, mut session) = insert_app(placement);
    let (_, transform_before) = insert_of(&app, 1);
    let geometry_before = geometry_of(&app, 1);
    let before = revision(&app);

    // The insertion point `(5,5)` is inside; the member's far end
    // `(6.7320…, 6.0)` is not, so the enclosure is Partial.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.5, 4.5), point(6.0, 5.5)),
        point(0.0, 0.0),
        point(1.0, -2.0),
    )
    .unwrap();

    let (_, transform_after) = insert_of(&app, 1);
    assert_eq!(
        linear_part(&transform_after),
        linear_part(&transform_before),
        "no re-fit: the rotation/scale columns are copied bit-identically"
    );
    let translated = translation_column(&transform_after);
    assert_eq!(
        translated.x,
        5.0 + 1.0,
        "insertion point + delta, bit for bit"
    );
    assert_eq!(
        translated.y,
        5.0 - 2.0,
        "insertion point + delta, bit for bit"
    );
    assert_eq!(translated.z, 0.0);
    // The reference is still a rigid body: the same offset from the insertion
    // point as before the move.
    assert_eq!(
        cad_geometry::sub(transform_after.apply_point(point(1.0, 0.0)), translated),
        cad_geometry::sub(
            transform_before.apply_point(point(1.0, 0.0)),
            translation_column(&transform_before)
        ),
        "the member keeps its placement relative to the insertion point"
    );
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), geometry_before, "undo is bit-exact");
}
#[test]
pub(crate) fn stretch_insert_and_line_in_one_window_share_one_transaction_and_one_undo() {
    let member = ent_in(
        100,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    );
    let insert = ent(
        1,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        1,
    );
    let line = ent(
        2,
        SemanticGeometry::Line {
            start: point(5.0, 5.2),
            end: point(9.0, 5.2),
        },
        2,
    );
    let (mut app, mut session) = build(
        vec![member, insert, line],
        vec![BlockDefinition {
            id: BlockId(0),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    );
    let insert_before = geometry_of(&app, 1);
    let line_before = geometry_of(&app, 2);
    let before = revision(&app);

    // The same window: the INSERT is partially enclosed with its insertion point
    // inside (rigid move), the LINE has its start `(5,5.2)` inside (per-vertex
    // stretch), and both are handled in the one plan.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.5, 4.5), point(5.75, 5.75)),
        point(0.0, 0.0),
        point(0.0, 2.0),
    )
    .unwrap();

    assert_eq!(
        translation_column(&insert_of(&app, 1).1),
        point(5.0, 7.0),
        "the block reference moves by the delta"
    );
    match geometry_of(&app, 2) {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(start, point(5.0, 7.2), "the in-window line start moved");
            assert_eq!(end, point(9.0, 5.2), "the out-of-window end is put");
        }
        other => panic!("expected a line, got {other:?}"),
    }

    let changes = outcome.changes.as_ref().expect("one committed transaction");
    let updated: Vec<u128> = changes
        .changes
        .iter()
        .map(|change| match change {
            // STRETCH stages with `update_entity` for every kind, so both the rigid
            // INSERT move and the per-vertex LINE stretch carry GEOMETRY.
            cad_db::ObjectChange::Update(object, mask) => {
                assert_eq!(*mask, cad_db::ChangeMask::GEOMETRY);
                object.0
            }
            other => panic!("expected an update, got {other:?}"),
        })
        .collect();
    assert_eq!(updated.len(), 2, "two updates in one transaction");
    assert!(updated.contains(&1) && updated.contains(&2), "{updated:?}");
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry for both");

    // One undo restores both entities bit-exactly.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), insert_before);
    assert_eq!(geometry_of(&app, 2), line_before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn stretch_command_moves_a_partially_enclosed_insert() {
    let (mut app, mut session) = plain_insert_app();
    let before = revision(&app);

    // Command level: build the `Command` exactly as the host does (id + document +
    // viewport + payload) and drive `Application::execute`.
    let cmd = command(
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: window(point(4.5, 4.5), point(5.75, 5.75)),
            base: point(10.0, 10.0),
            delta: point(12.5, 14.0),
        },
    );
    assert_eq!(cmd.id, CommandId::StretchEntities);
    assert_eq!(cmd.document, DocumentId(1));
    assert_eq!(cmd.viewport, ViewportId(1));
    let outcome = app.execute(&mut session, cmd).unwrap();

    // The effective translation is `delta - base`, so the insertion point lands on
    // `(5,5) + (2.5,4)`.
    assert_eq!(translation_column(&insert_of(&app, 1).1), point(7.5, 9.0));
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert!(outcome.changes.is_some(), "one committed transaction");
    assert!(
        outcome.measurement.is_none(),
        "STRETCH reports no measurement"
    );
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.stretch")
        .unwrap_or_else(|| panic!("expected the summary diagnostic: {:?}", outcome.diagnostics));
    assert!(
        summary.message.contains("1 entity"),
        "the summary counts the one changed entity: {}",
        summary.message
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");
}
