
#[test]
fn a_flipped_axis_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (101, Some(CYL))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (first_anchor, _) = body_axis(&controller, 100);
    let (saved_anchor, saved_axis) = body_axis(&controller, 101);
    approx_point(
        saved_anchor,
        p(-5.0, 0.0, 0.0),
        "flipped onto the negative side",
    );
    approx_point(saved_axis, p(0.0, 0.0, 1.0), "the saved axis direction");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, _) = body_axis(&reopened, 100);
    let (reopened_anchor, reopened_axis) = body_axis(&reopened, 101);
    approx_point(
        reopened_anchor,
        p(-5.0, 0.0, 0.0),
        "reopen solves on the saved flipped side",
    );
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(
        reopened_first,
        first_anchor,
        "reopen keeps the first anchor",
    );
    approx_point(reopened_axis, saved_axis, "reopen keeps the axis direction");
    assert_axis_distance(&reopened, 100, 101, 5.0, "reopened axes at 5");

    // The reopened row resolves to two axes again and re-solves as a no-op on
    // the saved side.
    select(&mut reopened, &[(100, Some(CYL)), (101, Some(CYL))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_axis(&reopened, 101).0.x,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
