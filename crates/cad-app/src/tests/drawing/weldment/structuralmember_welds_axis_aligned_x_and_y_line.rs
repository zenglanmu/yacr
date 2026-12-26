#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn structuralmember_welds_axis_aligned_x_and_y_lines() {
    let (mut app, mut session) = member_app(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 50.0),
                end: p3(60.0, 0.0, 50.0),
            },
            1,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 50.0),
                end: p3(0.0, 40.0, 50.0),
            },
            2,
        ),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    let outcome = member(&mut app, &mut session, 5.0).expect("transverse members");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(session.weldment_members.len(), 2);
    assert_eq!(session.weldment_members[0].line, EntityId(1));
    assert_eq!(session.weldment_members[1].line, EntityId(2));
    let bodies = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 2);
}
#[test]
pub(crate) fn structuralmember_accepts_a_skewed_line_with_a_perpendicular_section() {
    let (mut app, mut session) = member_app(vec![ent(
        1,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(60.0, 40.0, 80.0),
        },
        1,
    )]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1]);
    let outcome = member(&mut app, &mut session, 5.0).expect("skewed member");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weldment_members.len(), 1);
    assert_eq!(session.weldment_members[0].line, EntityId(1));
    let bodies = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_)))
        .count();
    assert_eq!(bodies, 1);
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn profile(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: &str,
    kind: &str,
    width: f64,
    second: f64,
    rename_to: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::WeldProfile,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::WeldProfile(crate::WeldProfileInput {
                action: action.into(),
                name: name.into(),
                kind: kind.into(),
                width,
                height: second,
                wall: second,
                rename_to: rename_to.into(),
            }),
        },
    )
}
pub(crate) fn profile_member(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::StructuralMember,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::StructuralMemberProfile(name.into()),
        },
    )
}
#[test]
pub(crate) fn weldprofile_catalog_drives_tube_members_and_rename() {
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(&mut app, &mut session, "ADD", "T40", "TUBE", 40.0, 4.0, "").expect("tube profile");
    assert_eq!(session.weld_profiles.len(), 1);
    assert_eq!(session.weld_profiles[0].wall, Some(4.0));
    select(&mut session, &[1]);
    let outcome = profile_member(&mut app, &mut session, "T40").expect("tube member");
    assert_eq!(outcome.objects.len(), 1);
    let member = &session.weldment_members[0];
    assert_eq!(member.profile.as_deref(), Some("T40"));
    assert_eq!(member.size, 40.0);
    // Rename updates the using member.
    profile(&mut app, &mut session, "RENAME", "T40", "", 0.0, 0.0, "T50").expect("rename");
    assert_eq!(session.weld_profiles[0].name, "T50");
    assert_eq!(session.weldment_members[0].profile.as_deref(), Some("T50"));
    // An in-use profile cannot be deleted; an unknown one is refused.
    let error =
        profile(&mut app, &mut session, "DELETE", "T50", "", 0.0, 0.0, "").expect_err("in use");
    assert!(
        format!("{error}").contains("weldment.profile_in_use"),
        "{error}"
    );
    let error = profile(
        &mut app,
        &mut session,
        "DELETE",
        "MISSING",
        "",
        0.0,
        0.0,
        "",
    )
    .expect_err("missing");
    assert!(
        format!("{error}").contains("weldment.profile_missing"),
        "{error}"
    );
    // Duplicate and invalid definitions are refused before any write.
    profile(&mut app, &mut session, "ADD", "R20", "RECT", 20.0, 30.0, "").expect("rect");
    let error = profile(&mut app, &mut session, "ADD", "R20", "RECT", 20.0, 30.0, "")
        .expect_err("duplicate");
    assert!(
        format!("{error}").contains("weldment.profile_exists"),
        "{error}"
    );
    let error = profile(&mut app, &mut session, "ADD", "BAD", "TUBE", 10.0, 6.0, "")
        .expect_err("wall too thick");
    assert!(
        format!("{error}").contains("weldment.profile_wall"),
        "{error}"
    );
    let error = profile_member(&mut app, &mut session, "UNKNOWN").expect_err("unknown profile");
    assert!(
        format!("{error}").contains("weldment.profile_missing"),
        "{error}"
    );
}
#[test]
pub(crate) fn cut_list_groups_members_by_section_and_sums_their_lengths() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        ent(
            2,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(60.0, 0.0, 0.0),
            },
            2,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: p3(0.0, 40.0, 0.0),
                end: p3(0.0, 70.0, 0.0),
            },
            3,
        ),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(
        &mut app,
        &mut session,
        "ADD",
        "T40x4",
        "TUBE",
        40.0,
        4.0,
        "",
    )
    .expect("profile");
    select(&mut session, &[1, 2]);
    profile_member(&mut app, &mut session, "T40x4").expect("tube members");
    select(&mut session, &[3]);
    member(&mut app, &mut session, 5.0).expect("square member");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let rows = crate::weldment_cut_rows(&session.weldment_members, &drawing);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].section, "SQUARE 5");
    assert_eq!(rows[0].kind, "square");
    assert_eq!(rows[0].quantity, 1);
    assert!((rows[0].length - 30.0).abs() < 1e-9);
    assert_eq!(rows[1].section, "T40x4");
    assert_eq!(rows[1].kind, "profile");
    assert_eq!(rows[1].quantity, 2);
    assert!((rows[1].length - 160.0).abs() < 1e-9);
    assert!((rows[1].size - 40.0).abs() < 1e-9);
}
pub(crate) fn endtrim(
    app: &mut Application,
    session: &mut SessionState,
    angle: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::EndTrim,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::EndTrim(angle),
        },
    )
}
#[test]
pub(crate) fn endtrim_cuts_square_members_at_a_fixed_angle() {
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1]);
    member(&mut app, &mut session, 5.0).expect("member");
    let body = session.weldment_members[0].entity;
    select(&mut session, &[body.0]);
    let outcome = endtrim(&mut app, &mut session, 20.0).expect("trim");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.weldment_members[0].end_trim, Some(20.0));
    // A second trim and a profile member are refused.
    let error = endtrim(&mut app, &mut session, 10.0).expect_err("already trimmed");
    assert!(
        format!("{error}").contains("weldment.trim_exists"),
        "{error}"
    );
    let (mut app, mut session) = member_app(vec![vertical(1, 0.0, 0.0, 0.0, 100.0)]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    profile(
        &mut app,
        &mut session,
        "ADD",
        "T40x4",
        "TUBE",
        40.0,
        4.0,
        "",
    )
    .expect("profile");
    select(&mut session, &[1]);
    profile_member(&mut app, &mut session, "T40x4").expect("profile member");
    let member = session.weldment_members[0].entity;
    select(&mut session, &[member.0]);
    let error = endtrim(&mut app, &mut session, 20.0).expect_err("profile member");
    assert!(
        format!("{error}").contains("weldment.trim_profile"),
        "{error}"
    );
    // Angle bounds and non-member selections are refused.
    for angle in [0.0, 61.0, f64::NAN] {
        let error = endtrim(&mut app, &mut session, angle).expect_err("bounds");
        assert!(
            format!("{error}").contains("weldment.trim_angle"),
            "{error}"
        );
    }
    select(&mut session, &[1]);
    let error = endtrim(&mut app, &mut session, 20.0).expect_err("line is not a member");
    assert!(format!("{error}").contains("weldment.member"), "{error}");
}
pub(crate) fn symbol(
    app: &mut Application,
    session: &mut SessionState,
    kind: &str,
    length: f64,
    angle: f64,
) -> CadResult<CommandOutcome> {
    symbol_with_leader(app, session, kind, length, angle, None)
}
pub(crate) fn symbol_with_leader(
    app: &mut Application,
    session: &mut SessionState,
    kind: &str,
    length: f64,
    angle: f64,
    leader: Option<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::WeldSymbol,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::WeldSymbol(crate::WeldSymbolInput {
                kind: kind.into(),
                length,
                angle,
                leader,
            }),
        },
    )
}
#[test]
pub(crate) fn weldsymbol_records_the_typed_symbol_and_prints_a_paper_annotation() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    weldbead(&mut app, &mut session, 6.0, 40.0).expect("weld");
    let weld = session.weldment_welds[0].entity.0;
    // The annotation needs a sheet.
    select(&mut session, &[weld]);
    let error = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect_err("no sheet");
    assert!(
        format!("{error}").contains("drawing.sheet_missing"),
        "{error}"
    );
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("sheet");
    let outcome = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect("symbol");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weld_symbols.len(), 1);
    assert_eq!(session.weld_symbols[0].member, EntityId(weld));
    assert_eq!(session.weld_symbols[0].kind, "FILLET");
    let texts: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        texts.iter().any(|text| text == "FILLET L40.00 A45"),
        "{texts:?}"
    );
    // Duplicates, non-weld selections and invalid values are refused.
    let error = symbol(&mut app, &mut session, "SQUARE", 20.0, 0.0).expect_err("duplicate");
    assert!(
        format!("{error}").contains("weldment.symbol_exists"),
        "{error}"
    );
    select(&mut session, &[members[0]]);
    let error = symbol(&mut app, &mut session, "FILLET", 40.0, 45.0).expect_err("not weld");
    assert!(
        format!("{error}").contains("weldment.weld_member"),
        "{error}"
    );
    let weld_id = session.weldment_welds[0].entity.0;
    select(&mut session, &[weld_id]);
    for (kind, length, angle, code) in [
        ("BAD", 40.0, 45.0, "weldment.symbol_kind"),
        ("FILLET", 0.0, 45.0, "weldment.symbol_length"),
        ("FILLET", 40.0, 91.0, "weldment.symbol_angle"),
    ] {
        let error = symbol(&mut app, &mut session, kind, length, angle).expect_err("invalid");
        assert!(format!("{error}").contains(code), "{error}");
    }
}

#[test]
pub(crate) fn weldsymbol_reads_the_session_parameters_when_no_payload_is_sent() {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    weldbead(&mut app, &mut session, 6.0, 40.0).expect("weld");
    let weld = session.weldment_welds[0].entity.0;
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("sheet");
    select(&mut session, &[weld]);
    session
        .set_tool_parameter(ToolParameter::WeldSymbolKind, ToolValue::Number(2.0))
        .expect("kind");
    session
        .set_tool_parameter(ToolParameter::WeldSymbolLength, ToolValue::Number(30.0))
        .expect("length");
    session
        .set_tool_parameter(ToolParameter::WeldSymbolAngle, ToolValue::Number(15.0))
        .expect("angle");
    let outcome = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::WeldSymbol,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect("interactive WELDSYMBOL");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(session.weld_symbols.len(), 1);
    assert_eq!(session.weld_symbols[0].member, EntityId(weld));
    assert_eq!(session.weld_symbols[0].kind, "V");
    assert_eq!(session.weld_symbols[0].length, 30.0);
    assert_eq!(session.weld_symbols[0].angle, 15.0);
}

/// A session with one weld bead and one drawing sheet, ready for a `WELDSYMBOL`.
fn weldsymbol_ready() -> (Application, SessionState, u128) {
    let (mut app, mut session) = member_app(vec![
        vertical(1, 0.0, 0.0, 0.0, 100.0),
        vertical(2, 40.0, 0.0, 0.0, 80.0),
    ]);
    app.set_solid_modeler(Some(Arc::new(FakeMemberModeler)));
    select(&mut session, &[1, 2]);
    member(&mut app, &mut session, 5.0).expect("members");
    let members: Vec<u128> = session
        .weldment_members
        .iter()
        .map(|member| member.entity.0)
        .collect();
    select(&mut session, &members);
    weldbead(&mut app, &mut session, 6.0, 40.0).expect("weld");
    let weld = session.weldment_welds[0].entity.0;
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("sheet");
    select(&mut session, &[weld]);
    (app, session, weld)
}

fn symbol_line_points(entity: &cad_db::DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("a leader row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn symbol_close(pair: (f64, f64), expected: (f64, f64)) -> bool {
    (pair.0 - expected.0).abs() < 1e-9 && (pair.1 - expected.1).abs() < 1e-9
}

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
