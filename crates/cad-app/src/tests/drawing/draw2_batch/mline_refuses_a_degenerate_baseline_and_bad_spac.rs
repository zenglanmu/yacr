#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mline_refuses_a_degenerate_baseline_and_bad_spacing() {
    let (mut app, mut session) = build(Vec::new());
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: Some(0.0),
            offset: 0.0,
            points: vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)],
        },
        "mline.invalid_spacing",
    );
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: Some(1.0),
            offset: 0.0,
            points: vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)],
        },
        "mline.degenerate_baseline",
    );
    // An exact 180° reversal has no finite miter corner.
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Mline,
        Draw2Payload::Mline {
            spacing: Some(1.0),
            offset: 0.0,
            points: vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)],
        },
        "mline.join_degenerate",
    );
}

// -------------------------------------------------------------- MLSTYLE ----
#[test]
pub(crate) fn mlstyle_lists_and_sets_bounded_session_styles() {
    let (mut app, mut session) = build(Vec::new());
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::MlStyle,
        Draw2Payload::MlStyle(MlStyleCommand::List),
    )
    .unwrap();
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("STANDARD")));

    exec(
        &mut app,
        &mut session,
        CommandId::MlStyle,
        Draw2Payload::MlStyle(MlStyleCommand::Set {
            name: "WALL".into(),
            spacing: 2.5,
        }),
    )
    .unwrap();
    assert_eq!(session.ml_styles.current_name(), "WALL");
    assert_eq!(session.ml_styles.current_spacing(), 2.5);
    // A style store is session state: no drawing write, no undo entry.
    assert_eq!(undo_depth(&app), 0);

    for index in 0..14 {
        exec(
            &mut app,
            &mut session,
            CommandId::MlStyle,
            Draw2Payload::MlStyle(MlStyleCommand::Set {
                name: format!("S{index}"),
                spacing: 1.0,
            }),
        )
        .unwrap();
    }
    assert_eq!(session.ml_styles.styles().len(), crate::MULTILINE_STYLE_CAP);
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::MlStyle,
        Draw2Payload::MlStyle(MlStyleCommand::Set {
            name: "OVERFLOW".into(),
            spacing: 1.0,
        }),
        "mlstyle.capacity",
    );
}

// ----------------------------------------------------------------- TREX ----
pub(crate) fn cross_fixture() -> (Application, SessionState) {
    build(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
            0,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(2.0, -5.0, 0.0),
                end: p3(2.0, 5.0, 0.0),
            },
            1,
        ),
    ])
}
#[test]
pub(crate) fn trex_trims_the_selection_against_itself_in_one_undo() {
    let (mut app, mut session) = cross_fixture();
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Trex,
        Draw2Payload::Trex(TrexMode::Trim),
    )
    .unwrap();
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1);
    let trimmed = entity(&app, 1);
    match trimmed.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!((start.x - 2.0).abs() < 1e-9, "kept the midpoint side");
            assert!((end.x - 10.0).abs() < 1e-9);
        }
        other => panic!("expected a line, got {other:?}"),
    }
    undo(&mut app, &mut session);
    match entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(start, p3(0.0, 0.0, 0.0));
            assert_eq!(end, p3(10.0, 0.0, 0.0));
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn trex_refuses_a_single_object() {
    let (mut app, mut session) = cross_fixture();
    select(&mut session, &[1]);
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::Trex,
        Draw2Payload::Trex(TrexMode::Trim),
        "trex.selection",
    );
}

// --------------------------------------------------------------- MPEDIT ----
#[test]
pub(crate) fn mpedit_closes_every_selected_polyline_and_skips_the_line() {
    let (mut app, mut session) = build(vec![
        ent(
            1,
            SemanticGeometry::Polyline {
                points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(4.0, 4.0, 0.0)],
                bulges: vec![0.0; 3],
                closed: false,
                width: 0.0,
            },
            0,
        ),
        ent(
            2,
            SemanticGeometry::Polyline {
                points: vec![p3(10.0, 0.0, 0.0), p3(14.0, 0.0, 0.0), p3(14.0, 4.0, 0.0)],
                bulges: vec![0.0; 3],
                closed: false,
                width: 0.0,
            },
            1,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: p3(0.0, -5.0, 0.0),
                end: p3(1.0, -5.0, 0.0),
            },
            2,
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::Mpedit,
        Draw2Payload::Mpedit(PeditEditCommand {
            option: PeditEditOption::Close,
            convert: false,
        }),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 2);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "mpedit.skipped"));
    for id in [1, 2] {
        match entity(&app, id).geometry {
            SemanticGeometry::Polyline { closed, .. } => assert!(closed),
            other => panic!("expected a polyline, got {other:?}"),
        }
    }
    assert_eq!(undo_depth(&app), 1);
    undo(&mut app, &mut session);
    match entity(&app, 1).geometry {
        SemanticGeometry::Polyline { closed, .. } => assert!(!closed),
        other => panic!("expected a polyline, got {other:?}"),
    }
}

// ------------------------------------------------------------- DRAWORDER ----
pub(crate) fn order_fixture() -> (Application, SessionState) {
    build(
        (1..=4)
            .map(|id| {
                ent(
                    id,
                    SemanticGeometry::Point(p3(id as f64, 0.0, 0.0)),
                    id as i64 - 1,
                )
            })
            .collect(),
    )
}
pub(crate) fn order(app: &Application, id: u128) -> i64 {
    entity(app, id).draw_order
}
/// A simple LINE for the per-scope DRAWORDER fixtures.
pub(crate) fn line_geometry() -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(0.0, 0.0, 0.0),
        end: p3(1.0, 0.0, 0.0),
    }
}
#[test]
pub(crate) fn draworder_front_and_back_move_the_selection_as_a_block() {
    let (mut app, mut session) = order_fixture();
    select(&mut session, &[1, 2]);
    exec(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Front),
    )
    .unwrap();
    assert_eq!((order(&app, 1), order(&app, 2)), (4, 5));
    assert_eq!(undo_depth(&app), 1);
    undo(&mut app, &mut session);
    assert_eq!((order(&app, 1), order(&app, 2)), (0, 1));

    select(&mut session, &[2, 3]);
    exec(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Back),
    )
    .unwrap();
    assert_eq!((order(&app, 2), order(&app, 3)), (-2, -1));
}
#[test]
pub(crate) fn draworder_above_and_below_use_the_first_selected_as_reference() {
    let (mut app, mut session) = order_fixture();
    // ABOVE: reference id 2 (order 1), moving id 1 (order 0). The objects above
    // shift up to make room.
    select(&mut session, &[2, 1]);
    exec(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Above),
    )
    .unwrap();
    assert_eq!(order(&app, 1), 2);
    assert_eq!(order(&app, 3), 3);
    assert_eq!(order(&app, 4), 4);
    assert_eq!(order(&app, 2), 1, "the reference does not move");
    undo(&mut app, &mut session);

    // BELOW: reference id 2 (order 1), moving id 3 (order 2). The objects below
    // shift down to make room.
    select(&mut session, &[2, 3]);
    exec(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Below),
    )
    .unwrap();
    assert_eq!(order(&app, 3), 0);
    assert_eq!(order(&app, 1), -1);
    assert_eq!(order(&app, 2), 1);
}
#[test]
pub(crate) fn draworder_above_needs_a_reference_object() {
    let (mut app, mut session) = order_fixture();
    select(&mut session, &[1]);
    assert_refused_unchanged(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Above),
        "draworder.reference_required",
    );
}
/// FRONT/BACK are planned **per draw-order scope**: a block definition's and a
/// paper layout's rows move within their own sequence and never against model
/// space (the pre-promotion behaviour only ever looked at `SpaceId::Model`).
#[test]
pub(crate) fn draworder_front_moves_block_and_paper_rows_inside_their_own_scope() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: BlockId(7),
            entities: vec![EntityId(11), EntityId(12), EntityId(13)],
            dynamic_visibility: None,
        })
        .unwrap();
    // Model space: one line at order 0 that must not move.
    builder.insert_entity(ent(1, line_geometry(), 0)).unwrap();
    // Block members: 11 (order 0, selected), 12 (order 1, selected), 13 (order 9).
    for (id, order) in [(11u128, 0i64), (12, 1), (13, 9)] {
        let mut member = ent(id, line_geometry(), order);
        member.space = SpaceId::Block(BlockId(7));
        builder.insert_entity(member).unwrap();
    }
    // Paper rows: 21 (order 0, selected) and 22 (order 4).
    for (id, order) in [(21u128, 0i64), (22, 4)] {
        let mut paper = ent(id, line_geometry(), order);
        paper.space = SpaceId::Paper(cad_domain::LayoutId(1));
        builder.insert_entity(paper).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    select(&mut session, &[11, 12, 21]);

    let outcome = exec(
        &mut app,
        &mut session,
        CommandId::DrawOrder,
        Draw2Payload::DrawOrder(DrawOrderMode::Front),
    )
    .expect("per-scope FRONT is planned");
    assert_eq!(outcome.objects.len(), 3);
    // Block scope: above its own member 13 (order 9), relative order kept.
    assert_eq!((order(&app, 11), order(&app, 12)), (10, 11));
    assert_eq!(order(&app, 13), 9, "the non-selected member stays");
    // Paper scope: above its own row 22 (order 4).
    assert_eq!(order(&app, 21), 5);
    assert_eq!(order(&app, 22), 4);
    // Model space is a different sequence and is untouched.
    assert_eq!(order(&app, 1), 0);
    assert_eq!(undo_depth(&app), 1);

    undo(&mut app, &mut session);
    assert_eq!((order(&app, 11), order(&app, 12)), (0, 1));
    assert_eq!(order(&app, 21), 0);
}
