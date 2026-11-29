#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mleader_creation_options_land_in_the_stored_geometry() {
    let (mut app, mut session) = app_with(Vec::new());
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        create_payload(
            Some(2.5),
            Some(std::f64::consts::FRAC_PI_2),
            Some(MLeaderAttachment { point: 1, left: 4 }),
        ),
    )
    .expect("the typed creation options are admitted");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleader.options_applied"));

    let leader = the_leader(&app);
    let root = &leader.roots()[0];
    // The requested dogleg length is the root's own `LEADER 40`, not the style's.
    assert!(approx(root.dogleg_length, 2.5));
    // The requested direction is the root's `LEADER 11` (`+Y` for 90°): the
    // dogleg travels from the dogleg start toward the annotation.
    assert!(approx(root.dogleg_vector.x, 0.0));
    assert!(approx(root.dogleg_vector.y, 1.0));
    assert!(approx(root.dogleg_vector.z, 0.0));
    // The second vertex is `landing - direction * length` = (10, -0.5).
    let start = leader.lines()[0].points[1];
    assert!(approx(start.x, 10.0));
    assert!(approx(start.y, -0.5));
    // The attachment pair is stored on the annotation text.
    assert_eq!(leader.text().attachment_point, 1);
    assert_eq!(leader.text().left_attachment, 4);
    // No per-line override: the root/style values apply, exactly like a leader
    // created from the style alone.
    assert_eq!(leader.lines()[0].override_flags, 0);
}
#[test]
pub(crate) fn mleader_creation_stays_on_the_style_values_when_no_option_is_typed() {
    let (mut app, mut session) = app_with(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        create_payload(None, None, None),
    )
    .expect("the plain creation path is unchanged");
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|row| row.code != "mleader.options_applied"),
        "no option was typed, so no option report"
    );
    let leader = the_leader(&app);
    // The pinned `standard_metric` row: dogleg 0.36, centred text.
    assert!(approx(leader.roots()[0].dogleg_length, 0.36));
    assert!(approx(leader.roots()[0].dogleg_vector.x, 1.0));
    assert!(approx(leader.roots()[0].dogleg_vector.y, 0.0));
    assert_eq!(
        leader.text().attachment_point,
        cad_domain::CREATED_TEXT_ATTACHMENT_POINT
    );
}
#[test]
pub(crate) fn mleader_creation_refuses_an_unusable_option_by_name() {
    let cases: [(&str, CommandPayload); 5] = [
        (
            "mleader.option_dogleg",
            create_payload(Some(0.0), None, None),
        ),
        (
            "mleader.option_dogleg",
            create_payload(Some(-2.0), None, None),
        ),
        (
            "mleader.option_angle",
            create_payload(None, Some(f64::NAN), None),
        ),
        (
            "mleader.option_attachment",
            create_payload(None, None, Some(MLeaderAttachment { point: 4, left: 4 })),
        ),
        (
            "mleader.option_attachment",
            create_payload(None, None, Some(MLeaderAttachment { point: 2, left: 11 })),
        ),
    ];
    for (code, payload) in cases {
        let (mut app, mut session) = app_with(Vec::new());
        let before = revision(&app);
        let error = execute(&mut app, &mut session, CommandId::MLeader, payload)
            .expect_err("the option is unusable");
        assert!(error.to_string().contains(code), "{code}: {error}");
        assert_eq!(revision(&app), before, "{code}: the refusal wrote nothing");
        assert_eq!(undo_depth(&app), 0, "{code}: and opened no transaction");
        assert!(
            model_entities(&app)
                .iter()
                .all(|entity| !matches!(entity.geometry, SemanticGeometry::MultiLeader(_))),
            "{code}: no leader was stored"
        );
    }
}
