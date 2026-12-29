
#[test]
pub(crate) fn weldsymbol_leader_adds_a_paper_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session, _weld) = weldsymbol_ready();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = symbol_with_leader(
        &mut app,
        &mut session,
        "FILLET",
        40.0,
        45.0,
        Some([80.0, 190.0]),
    )
    .expect("leader symbol");
    assert_eq!(
        outcome.objects.len(),
        4,
        "TEXT, leader LINE and two arrow legs"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&cad_db::DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    for entity in &entities {
        assert_eq!(entity.space, SpaceId::Paper(cad_domain::LayoutId(1)));
        assert_eq!(entity.layer, LayerId(0));
    }
    assert_eq!(entities[0].object.type_key, "AcDbText");
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entities[0].geometry
    else {
        panic!("the symbol is TEXT");
    };
    assert_eq!(text, "FILLET L40.00 A45");
    assert!(symbol_close((position.x, position.y), (35.0, 170.0)));
    assert!((height - 4.0).abs() < 1e-9);
    assert_eq!(entities[0].draw_order, 900, "symbol TEXT band");
    assert_eq!(entities[1].object.type_key, "AcDbLine");
    assert_eq!(entities[2].object.type_key, "AcDbLine");
    assert_eq!(entities[3].object.type_key, "AcDbLine");
    assert_eq!(entities[1].draw_order, 890, "leader line band");
    assert_eq!(entities[2].draw_order, 891, "first arrow leg");
    assert_eq!(entities[3].draw_order, 892, "second arrow leg");
    let (start, end) = symbol_line_points(entities[1]);
    assert!(
        symbol_close(start, (35.0, 170.0)),
        "the leader starts on the symbol anchor: {start:?}"
    );
    assert!(
        symbol_close(end, (80.0, 190.0)),
        "the leader ends on the leader target: {end:?}"
    );
    // The direction runs from the target back toward the symbol anchor; both
    // 3 mm legs leave the target at ±15° around it (the DRAWNOTE arrow rule).
    let dx = 35.0_f64 - 80.0;
    let dy = 170.0 - 190.0;
    let distance = dx.hypot(dy);
    let (ux, uy) = (dx / distance, dy / distance);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (entity, sign) in [(entities[2], 1.0_f64), (entities[3], -1.0_f64)] {
        let (start, end) = symbol_line_points(entity);
        assert!(
            symbol_close(start, (80.0, 190.0)),
            "an arrow leg starts at the target: {start:?}"
        );
        let s = sign * sin;
        let expected = (
            80.0 + 3.0 * (ux * cos - uy * s),
            190.0 + 3.0 * (ux * s + uy * cos),
        );
        assert!(
            symbol_close(end, expected),
            "arrow leg {sign} ends at {expected:?}, got {end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader symbol is still one transaction"
    );
    // The persisted row deliberately has no leader field: the leader is only
    // this write's paper geometry.
    let row = session.weld_symbols[0].to_json();
    let object = row.as_object().expect("a JSON object");
    assert_eq!(object.len(), 4, "{row}");
    assert!(object.contains_key("member"));
    assert!(object.contains_key("kind"));
    assert!(object.contains_key("length"));
    assert!(object.contains_key("angle"));
    assert!(!object.contains_key("leader"), "{row}");
    assert_eq!(session.weld_symbols.len(), 1);
    // One undo removes the TEXT, the leader line and both arrow legs.
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "one undo removes the symbol/leader row {id:?}"
        );
    }
}

#[test]
pub(crate) fn weldsymbol_leader_refuses_non_finite_and_coincident_targets_before_writing() {
    let (mut app, mut session, _weld) = weldsymbol_ready();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for target in [
        Some([f64::NAN, 50.0]),
        Some([50.0, f64::INFINITY]),
        Some([f64::NEG_INFINITY, 50.0]),
    ] {
        let error = symbol_with_leader(&mut app, &mut session, "FILLET", 40.0, 45.0, target)
            .expect_err("non-finite leader");
        let text = format!("{error}");
        assert!(text.contains("weldment.symbol_leader"), "{text}");
        assert!(text.contains("finite"), "{text}");
    }
    // The first symbol's anchor is (35, 170); within 0.5 mm is coincident.
    for target in [[35.0, 170.0], [35.3, 170.2], [34.7, 169.7]] {
        let error = symbol_with_leader(&mut app, &mut session, "FILLET", 40.0, 45.0, Some(target))
            .expect_err("coincident leader");
        let text = format!("{error}");
        assert!(text.contains("weldment.symbol_leader"), "{text}");
        assert!(text.contains("must differ"), "{text}");
    }
    // Existing WeldSymbol::validate refusals still run first.
    let error = symbol_with_leader(
        &mut app,
        &mut session,
        "BAD",
        40.0,
        45.0,
        Some([f64::NAN, 50.0]),
    )
    .expect_err("kind first");
    assert!(
        format!("{error}").contains("weldment.symbol_kind"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refused leader symbols change nothing"
    );
    assert!(session.weld_symbols.is_empty());
    // Just outside the 0.5 mm radius succeeds.
    let outcome = symbol_with_leader(
        &mut app,
        &mut session,
        "FILLET",
        40.0,
        45.0,
        Some([35.6, 170.0]),
    )
    .expect("distinct target");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(session.weld_symbols.len(), 1);
}
