
fn refs(ids: &[u128], document: u128) -> Vec<SelectionRef> {
    ids.iter()
        .map(|id| SelectionRef {
            document: DocumentId(document),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn in_space(mut entity: DbEntity, space: SpaceId) -> DbEntity {
    entity.space = space;
    entity
}

fn on_layer(mut entity: DbEntity, layer: u128) -> DbEntity {
    entity.layer = LayerId(layer);
    entity
}

#[test]
fn three_overlapping_bodies_report_bounds_then_each_pair_in_selection_order() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
        exact_body(20, p3(5.0, 0.0, 0.0), p3(15.0, 10.0, 10.0)),
        exact_body(30, p3(12.0, 0.0, 0.0), p3(22.0, 10.0, 10.0)),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20, 30]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");

    assert!(outcome.changes.is_none(), "the check writes nothing");
    assert!(outcome.measurement.is_none());
    assert!(outcome.point_report.is_none());
    assert_eq!(
        outcome.objects,
        vec![ObjectId(10), ObjectId(20), ObjectId(30)],
        "objects lists every selected row, never a temporary entity"
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the revision does not move"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        entity_count,
        "no temporary entity is inserted"
    );

    let bounds: Vec<u128> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.bounds")
        .map(|diagnostic| diagnostic.object.expect("bounds names its row").0)
        .collect();
    assert_eq!(
        bounds,
        vec![10, 20, 30],
        "one bounds row per selected entity in selection order"
    );

    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.none",
            "interference.volume",
        ],
        "bounds for all rows, then pairs (10,20), (10,30), (20,30)"
    );

    let none = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.none")
        .expect("the disjoint pair");
    assert!(
        none.message
            .contains("entities 10 and 30 are AABB-disjoint"),
        "{}",
        none.message
    );
    let volumes: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.volume")
        .collect();
    assert_eq!(volumes.len(), 2);
    assert!(
        volumes[0].message.contains("entities 10 and 20 intersect"),
        "{}",
        volumes[0].message
    );
    assert!(
        volumes[1].message.contains("entities 20 and 30 intersect"),
        "{}",
        volumes[1].message
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
    assert_eq!(
        calls.lock().expect("call log").as_slice(),
        &[
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 },
            Call::Boolean(BooleanOp::Intersect),
            Call::Mass { density: 1.0 },
        ],
        "exactly one intersect and one integration per overlapping pair"
    );
}

#[test]
fn five_overlapping_bodies_use_four_exact_pairs_and_report_the_rest_as_pair_budget() {
    let entities: Vec<DbEntity> = (1..=5u128)
        .map(|id| exact_body(id, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)))
        .collect();
    let (mut app, mut session) = app_with(entities);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[1, 2, 3, 4, 5]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");

    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "interference.bounds")
            .count(),
        5,
        "one bounds row per selected entity"
    );
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "interference.volume")
            .count(),
        4,
        "the first four overlapping pairs in lexicographic pair order are exact"
    );
    let budget: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.code == "interference.candidate"
                && diagnostic.message.contains("interference.pair_budget")
        })
        .collect();
    assert_eq!(budget.len(), 6, "10 overlapping pairs - 4 exact pairs");
    for diagnostic in &budget {
        assert!(
            diagnostic
                .message
                .contains("exact intersection budget of 4 pairs is exhausted"),
            "{}",
            diagnostic.message
        );
        assert!(
            diagnostic
                .message
                .contains("rerun with a smaller selection"),
            "{}",
            diagnostic.message
        );
        assert!(
            diagnostic.message.contains("no penetration volume"),
            "{}",
            diagnostic.message
        );
    }
    assert_eq!(
        outcome.diagnostics.len(),
        15,
        "5 bounds + 4 volumes + 6 budget candidates"
    );
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "interference.candidate")
            .count(),
        6,
        "no candidate other than the pair budget"
    );
    // Pairs in order: (1,2) (1,3) (1,4) (1,5) exact, then (2,3) is the first
    // budget refusal.
    assert!(
        budget[0].message.contains("entities 2 and 3"),
        "{}",
        budget[0].message
    );
    assert_eq!(
        outcome.objects,
        vec![
            ObjectId(1),
            ObjectId(2),
            ObjectId(3),
            ObjectId(4),
            ObjectId(5)
        ]
    );
    let log = calls.lock().expect("call log").clone();
    assert_eq!(
        log.iter()
            .filter(|call| matches!(call, Call::Boolean(BooleanOp::Intersect)))
            .count(),
        4,
        "the kernel is asked for at most four intersections"
    );
    assert_eq!(
        log.iter()
            .filter(|call| matches!(call, Call::Mass { .. }))
            .count(),
        4,
        "the kernel is asked for at most four mass-property integrations"
    );
    assert_eq!(log.len(), 8);
}

#[test]
fn non_exact_pairs_do_not_consume_the_exact_pair_budget() {
    let entities = vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
        cube(20, 0.0, 10.0),
        exact_body(30, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
        exact_body(40, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
        exact_body(50, p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 10.0)),
    ];
    let (mut app, mut session) = app_with(entities);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20, 30, 40, 50]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect("INTERFERENCECHECK");

    // Pair order: (10,20) mesh; (10,30) (10,40) (10,50) exact;
    // (20,30) (20,40) (20,50) mesh; (30,40) exact; (30,50) (40,50) budget.
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "interference.volume")
            .count(),
        4,
        "four exact pairs still fit the budget after four mesh pairs were skipped"
    );
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| {
                diagnostic.code == "interference.candidate"
                    && diagnostic
                        .message
                        .contains("interference.mesh_not_supported")
            })
            .count(),
        4,
        "a mesh pair keeps its own named reason"
    );
    let budget: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic.code == "interference.candidate"
                && diagnostic.message.contains("interference.pair_budget")
        })
        .collect();
    assert_eq!(budget.len(), 2);
    assert!(
        budget[0].message.contains("entities 30 and 50"),
        "{}",
        budget[0].message
    );
    assert!(
        budget[1].message.contains("entities 40 and 50"),
        "{}",
        budget[1].message
    );
    let log = calls.lock().expect("call log");
    assert_eq!(
        log.iter()
            .filter(|call| matches!(call, Call::Boolean(BooleanOp::Intersect)))
            .count(),
        4
    );
    assert_eq!(
        log.iter()
            .filter(|call| matches!(call, Call::Mass { .. }))
            .count(),
        4
    );
}

#[test]
fn the_check_accepts_two_to_eight_and_refuses_other_arities() {
    let entities: Vec<DbEntity> = (1..=9u128)
        .map(|id| exact_body(id, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)))
        .collect();
    let (mut app, mut session) = app_with(entities);
    let calls = with_modeler(&mut app, Answer::Overlap);
    // An empty selection now auto-collects the nine model-space bodies, so its
    // refusal reports nine; an explicit selection keeps its own count.
    for (count, expected_count) in [(0usize, "got 9"), (1, "got 1"), (9, "got 9")] {
        let ids: Vec<u128> = (1..=count as u128).collect();
        select(&mut session, &ids);
        let error = run(
            &mut app,
            &mut session,
            CommandPayload::InterferenceCheck {
                ignore_hidden: false,
            },
        )
        .expect_err("an arity outside 2..=8 is refused");
        let text = format!("{error}");
        assert!(text.contains("interference.selection"), "{text}");
        assert!(
            text.contains("needs between 2 and 8 selected bodies or meshes"),
            "{text}"
        );
        assert!(text.contains(expected_count), "{text}");
    }
    assert!(
        calls.lock().expect("call log").is_empty(),
        "arity is refused before the kernel"
    );
}

#[test]
fn multi_selections_still_refuse_non_solid_foreign_and_missing_refs_without_writing() {
    let (mut app, mut session) = app_with(vec![
        exact_body(1, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(2, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        ent(
            3,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            3,
        ),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();

    select(&mut session, &[1, 2, 3]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("a LINE is not a body");
    assert!(
        format!("{error}").contains("interference.not_solid"),
        "{error}"
    );

    // A third ref that belongs to another document is foreign even in a
    // multi-row selection.
    let mut foreign = refs(&[1, 2], 1);
    foreign.extend(refs(&[3], 2));
    session.selection.replace(foreign);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("a foreign ref");
    assert!(
        format!("{error}").contains("interference.foreign_document"),
        "{error}"
    );

    let mut missing = refs(&[1, 2], 1);
    missing.extend(refs(&[999], 1));
    session.selection.replace(missing);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::InterferenceCheck {
            ignore_hidden: false,
        },
    )
    .expect_err("a missing ref");
    assert!(
        format!("{error}").contains("interference.missing"),
        "{error}"
    );

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "refused selections never touch the drawing"
    );
    assert!(
        calls.lock().expect("call log").is_empty(),
        "no kernel call on a refused selection"
    );
}
