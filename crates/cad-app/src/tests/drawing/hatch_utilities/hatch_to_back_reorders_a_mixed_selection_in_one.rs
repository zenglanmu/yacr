#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn hatch_to_back_reorders_a_mixed_selection_in_one_undo_step() {
    // Model space, a layout and a block definition in one run: every scope is
    // planned before anything is staged, so this is still exactly one
    // transaction / one undo step.
    let paper_hatch = entity(
        3,
        LayerId(5),
        SpaceId::Paper(LayoutId(1)),
        hatch_geometry(
            vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            0.0,
        ),
        500,
    );
    let block_hatch = entity(
        4,
        LayerId(5),
        SpaceId::Block(BlockId(0)),
        hatch_geometry(
            vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            0.0,
        ),
        60,
    );
    let block_line = entity(
        5,
        LayerId(0),
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        20,
    );
    let paper_line = entity(
        6,
        LayerId(0),
        SpaceId::Paper(LayoutId(1)),
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        400,
    );
    let (mut app, mut session) = build_with_blocks(
        vec![
            line(1, 10),
            hatch(2, 20),
            paper_hatch,
            block_hatch,
            block_line,
            paper_line,
        ],
        vec![(0, vec![4, 5])],
        AppMode::Work,
    );
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect("HATCHTOBACK over mixed scopes");
    assert_eq!(outcome.objects.len(), 3, "one hatch per scope moved");
    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "one transaction for every scope"
    );
    assert_eq!(drawing_entity(&app, 2).draw_order, 9);
    assert_eq!(drawing_entity(&app, 3).draw_order, 399);
    assert_eq!(drawing_entity(&app, 4).draw_order, 19);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("one undo restores every scope");
    assert_eq!(drawing_entity(&app, 2).draw_order, 20);
    assert_eq!(drawing_entity(&app, 3).draw_order, 500);
    assert_eq!(drawing_entity(&app, 4).draw_order, 60);
}
#[test]
pub(crate) fn hatch_to_back_refuses_an_i64_underflow_without_writing() {
    // The model scope underflows; the layout scope would succeed. The refusal is
    // for the whole run, so the layout hatch must not move either.
    let paper_hatch = entity(
        3,
        LayerId(5),
        SpaceId::Paper(LayoutId(1)),
        hatch_geometry(
            vec![straight_ring(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            0.0,
        ),
        500,
    );
    let paper_line = entity(
        4,
        LayerId(0),
        SpaceId::Paper(LayoutId(1)),
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        400,
    );
    let (mut app, mut session) = build(
        vec![
            line(1, i64::MIN),
            hatch(2, i64::MAX),
            paper_hatch,
            paper_line,
        ],
        AppMode::Work,
    );
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect_err("the target range underflows i64");
    assert!(error.to_string().contains("hatchtoback.order_exhausted"));
    assert_eq!(drawing_entity(&app, 2).draw_order, i64::MAX);
    assert_eq!(drawing_entity(&app, 3).draw_order, 500);
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn hatch_to_back_is_refused_in_viewer_mode() {
    let (mut app, mut session) = build(vec![line(1, 10), hatch(2, 20)], AppMode::Viewer);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::HatchToBack,
        CommandPayload::None,
    )
    .expect_err("Viewer mode refuses a write");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(drawing_entity(&app, 2).draw_order, 20);
    assert_eq!(undo_depth(&app), 0);
}
