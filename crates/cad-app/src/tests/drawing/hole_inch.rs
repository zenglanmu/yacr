
#[test]
fn hole_inch_thread_tolerance_unknown_names_and_nominal_check() {
    // Within 1e-6 the tap-drill diameter matches; outside it refuses.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        fine_hole(5.1054 + 5e-7, 6.35, "1/4-20"),
    )
    .expect("within the 1e-6 tolerance");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.175);

    // A directly built designation with surrounding spaces resolves like the
    // metric table.
    let (mut app, mut session, _calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    run_hole(
        &mut app,
        &mut session,
        fine_hole(13.49375, 15.875, " 5/8-11 "),
    )
    .expect("trimmed inch designation");
    expect_thread_circle(&app, [0.5, 0.5, 1.0], 7.9375);

    for (diameter, name, nominal) in [
        (5.1054 + 1e-5, "1/4-20", 6.35),
        (5.0, "1/4-32", 6.35),
        (5.0, "1/4-20UNC", 6.35),
        (5.0, "#12-24", 6.35),
        (5.0, "1/4", 6.35),
        (5.0, "1/4x20", 6.35),
        (8.0, "5/8-10", 15.875),
        (8.0, "3/16-20", 9.525),
    ] {
        let (mut app, mut session, calls) = hole_fixture();
        select(&mut session, vec![ref_of(BODY)]);
        let before = revision(&app);
        let error = run_hole(
            &mut app,
            &mut session,
            HoleInput {
                thread_nominal: Some(nominal),
                thread_standard: Some(name.to_string()),
                ..fine_hole(diameter, nominal, "1/4-20")
            },
        )
        .expect_err("an invalid inch standard thread payload");
        let expected = if name == "1/4-20" {
            "hole.thread_standard"
        } else {
            "hole.thread"
        };
        let text = refusal_text(error);
        assert!(text.starts_with(expected), "{name} d={diameter}: {text}");
        assert_eq!(revision(&app), before, "{name}: no revision");
        assert!(!app.can_undo(&DocumentId(1)), "{name}: no undo");
        assert!(calls.lock().unwrap().is_empty(), "{name}: no kernel call");
        assert!(thread_circles(&app).is_empty(), "{name}: no circle");
    }

    // A standard-name payload still runs the nominal checks after the
    // tap-drill check: the matching tap drill with a nominal equal to it is
    // `hole.thread_diameter`, and a non-finite nominal is `hole.thread`.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(5.1054),
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect_err("nominal equal to the hole diameter");
    assert!(refusal_text(error).starts_with("hole.thread_diameter"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());

    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let error = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            thread_nominal: Some(f64::NAN),
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect_err("non-finite nominal");
    assert!(refusal_text(error).starts_with("hole.thread"));
    assert!(calls.lock().unwrap().is_empty());
    assert!(thread_circles(&app).is_empty());
}

#[test]
fn hole_inch_thread_works_for_the_point_form_and_cbore() {
    let (mut app, mut session, calls) = hole_fixture_with(vec![
        exact_target(BODY),
        point_entity(POINT_ID, 0.75, 0.25, 99.0),
    ]);
    select(&mut session, vec![ref_of(POINT_ID), ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            center_from_point: true,
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect("HOLE POINT ... THREAD 1/4-20");
    assert_eq!(calls.lock().unwrap().len(), 2, "extrude and subtract once");
    let circle_id = expect_thread_circle(&app, [0.75, 0.25, 1.0], 3.175);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);

    // CBORE: the wider mouth does not replace the inch tap-drill check and
    // the circle still uses the inch nominal 6.35.
    let (mut app, mut session, calls) = hole_fixture();
    select(&mut session, vec![ref_of(BODY)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        HoleInput {
            depth: Some(2.0),
            counterbore: Some(HoleCounterbore {
                diameter: 12.0,
                depth: 0.2,
            }),
            ..fine_hole(5.1054, 6.35, "1/4-20")
        },
    )
    .expect("HOLE ... CBORE 12 0.2 THREAD 1/4-20");
    assert_eq!(calls.lock().unwrap().len(), 4, "counterbore then main hole");
    let circle_id = expect_thread_circle(&app, [0.5, 0.5, 1.0], 3.175);
    assert_eq!(outcome.objects, vec![ObjectId(BODY), ObjectId(circle_id.0)]);
}
