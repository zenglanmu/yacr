#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn hatch_generate_boundary_refusals_write_nothing() {
    let mut entities = vec![hatch_fixture()];
    entities.push(entity(
        2,
        LayerId(0),
        SpaceId::Model,
        SemanticGeometry::Line {
            start: p3(-1.0, -1.0, 0.0),
            end: p3(-1.0, 1.0, 0.0),
        },
        0,
    ));
    let (mut app, mut session) = build(entities, AppMode::Work);
    let before_revision = revision(&app);
    let before_count = entity_count(&app);

    // Empty selection.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect_err("an empty selection is refused");
    assert!(error
        .to_string()
        .contains("hatchgenerateboundary.selection"));

    // A selected non-hatch.
    select(&mut session, &[2]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect_err("a LINE is not a hatch");
    assert!(error
        .to_string()
        .contains("hatchgenerateboundary.not_hatch"));

    // A block-instance member is not directly addressable.
    let instance = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(2)]),
        sub_element: None,
    };
    session.selection = SelectionSet::from_refs([instance]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect_err("an instance-path ref is refused");
    assert!(error
        .to_string()
        .contains("hatchgenerateboundary.not_addressable"));

    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_count);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn hatch_generate_boundary_is_refused_in_viewer_mode() {
    let (mut app, mut session) = build(vec![hatch_fixture()], AppMode::Viewer);
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchGenerateBoundary,
        CommandPayload::None,
    )
    .expect_err("Viewer mode refuses a write");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// HATCHTOBACK
// ---------------------------------------------------------------------------
pub(crate) fn line(id: u128, order: i64) -> DbEntity {
    entity(
        id,
        LayerId(0),
        SpaceId::Model,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        order,
    )
}
pub(crate) fn hatch(id: u128, order: i64) -> DbEntity {
    entity(
        id,
        LayerId(5),
        SpaceId::Model,
        hatch_geometry(
            vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            0.0,
        ),
        order,
    )
}
#[test]
pub(crate) fn hatch_to_back_stages_every_hatch_below_the_lowest_non_hatch_in_relative_order() {
    let (mut app, mut session) = build(
        vec![
            line(1, 10),
            hatch(2, 30),
            line(3, 15),
            hatch(4, 20),
            hatch(5, 7),
        ],
        AppMode::Work,
    );
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("HATCHTOBACK must succeed");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hatchtoback.applied"));
    // Entity 5 is already at its target (7); only 4 and 2 change.
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // min_order = 10, three hatches -> 7..=9, preserving 5 < 4 < 2.
    assert_eq!(drawing_entity(&app, 1).draw_order, 10);
    assert_eq!(drawing_entity(&app, 3).draw_order, 15);
    assert_eq!(drawing_entity(&app, 5).draw_order, 7);
    assert_eq!(drawing_entity(&app, 4).draw_order, 8);
    assert_eq!(drawing_entity(&app, 2).draw_order, 9);

    // Geometry is untouched: only the stored draw order changed.
    let hatches: Vec<DbEntity> = [2u128, 4, 5]
        .iter()
        .map(|id| drawing_entity(&app, *id))
        .collect();
    assert!(hatches
        .iter()
        .all(|row| matches!(row.geometry, SemanticGeometry::Hatch(_))));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo restores the draw orders");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(drawing_entity(&app, 1).draw_order, 10);
    assert_eq!(drawing_entity(&app, 3).draw_order, 15);
    assert_eq!(drawing_entity(&app, 2).draw_order, 30);
    assert_eq!(drawing_entity(&app, 4).draw_order, 20);
    assert_eq!(drawing_entity(&app, 5).draw_order, 7);
}
#[test]
pub(crate) fn hatch_to_back_is_a_no_op_without_hatches_or_when_every_hatch_is_already_behind() {
    // No hatch at all.
    let (mut app, mut session) = build(vec![line(1, 10)], AppMode::Work);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("no hatch is a named no-op, not an error");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "hatchtoback.none");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);

    // Every hatch already strictly below min_order.
    let (mut app, mut session) = build(vec![line(1, 10), hatch(2, 3)], AppMode::Work);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("already-behind is a named no-op");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "hatchtoback.unchanged");
    assert_eq!(drawing_entity(&app, 2).draw_order, 3);
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn hatch_to_back_reorders_each_space_within_its_own_draw_order_sequence() {
    // Model space and layout `Sheet1` are independent sequences: the model hatch
    // runs below the model rows, the layout hatches below the layout rows, and
    // neither order is compared with the other space.
    let paper = |id: u128, order: i64| {
        entity(
            id,
            LayerId(5),
            SpaceId::Paper(LayoutId(1)),
            hatch_geometry(
                vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
                0.0,
            ),
            order,
        )
    };
    let (mut app, mut session) = build(
        vec![
            line(1, 10),
            line(2, 30),
            hatch(3, 40),
            entity(
                4,
                LayerId(0),
                SpaceId::Paper(LayoutId(1)),
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                100,
            ),
            paper(5, 120),
            paper(6, 90),
            // `Sheet2` holds no hatch: a no-op scope, not an error.
            entity(
                7,
                LayerId(0),
                SpaceId::Paper(LayoutId(2)),
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                7,
            ),
        ],
        AppMode::Work,
    );
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("HATCHTOBACK must succeed");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "hatchtoback.applied")
        .expect("the success diagnostic lists every scope");
    assert!(
        diagnostic.message.contains("model space: 1 moved"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("layout 'Sheet1': 2 moved"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("layout 'Sheet2': no hatch"),
        "{}",
        diagnostic.message
    );
    assert_eq!(
        outcome.objects.len(),
        3,
        "one model hatch plus two paper ones"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // Model: min non-hatch 10, one hatch -> 9.
    assert_eq!(drawing_entity(&app, 3).draw_order, 9);
    // Layout: min non-hatch 100, two hatches -> 98..=99 in relative order 6 < 5.
    assert_eq!(drawing_entity(&app, 6).draw_order, 98);
    assert_eq!(drawing_entity(&app, 5).draw_order, 99);
    // Every other row keeps its order, the hatch-free layout included.
    assert_eq!(drawing_entity(&app, 1).draw_order, 10);
    assert_eq!(drawing_entity(&app, 2).draw_order, 30);
    assert_eq!(drawing_entity(&app, 4).draw_order, 100);
    assert_eq!(drawing_entity(&app, 7).draw_order, 7);
    for id in [3u128, 5, 6] {
        assert!(
            matches!(
                drawing_entity(&app, id).geometry,
                SemanticGeometry::Hatch(_)
            ),
            "entity {id} keeps its geometry"
        );
    }

    // One undo restores every space's exact previous orders.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo restores both spaces");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(drawing_entity(&app, 3).draw_order, 40);
    assert_eq!(drawing_entity(&app, 5).draw_order, 120);
    assert_eq!(drawing_entity(&app, 6).draw_order, 90);
}
#[test]
pub(crate) fn hatch_to_back_reorders_a_block_definition_behind_its_own_members() {
    // Block definitions carry their own member draw order (that is what an INSERT
    // draws), so the reorder must run inside the definition too.
    let member = |id: u128, is_hatch: bool, order: i64| {
        let geometry = if is_hatch {
            hatch_geometry(
                vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
                0.0,
            )
        } else {
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            }
        };
        entity(id, LayerId(0), SpaceId::Block(BlockId(0)), geometry, order)
    };
    let (mut app, mut session) = build_with_blocks(
        vec![
            member(10, false, 5),
            member(11, true, 9),
            member(12, true, 2),
        ],
        vec![(0, vec![10, 11, 12])],
        AppMode::Work,
    );
    let revision_before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("HATCHTOBACK must reorder a block definition");
    let diagnostic = &outcome.diagnostics[0];
    assert!(
        diagnostic.message.contains("block 'B0'") || diagnostic.message.contains("block #0"),
        "{}",
        diagnostic.message
    );
    assert_eq!(outcome.objects.len(), 2, "both member hatches moved");
    assert_eq!(revision(&app), Revision(revision_before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    // min non-hatch is 5, two hatches -> 3..=4, keeping 12 (2) before 11 (9).
    assert_eq!(drawing_entity(&app, 12).draw_order, 3);
    assert_eq!(drawing_entity(&app, 11).draw_order, 4);
    assert_eq!(drawing_entity(&app, 10).draw_order, 5);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo restores the block member orders");
    assert_eq!(drawing_entity(&app, 11).draw_order, 9);
    assert_eq!(drawing_entity(&app, 12).draw_order, 2);
}
