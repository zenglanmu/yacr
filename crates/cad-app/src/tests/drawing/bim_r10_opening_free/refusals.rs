// ---- refusal contracts ------------------------------------------------------

#[test]
fn openingfree_second_modeler_failure_writes_nothing() {
    let host_a_box = box_brep(pt(0.0, 0.0, 0.0), pt(2.0, 2.0, 2.0));
    let host_b_box = box_brep(pt(3.0, 0.0, 0.0), pt(5.0, 2.0, 2.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_a_box.clone()),
        host_entity(HOST_B, host_b_box.clone()),
    ]);
    let calls = install_modeler(&mut app, result_box(), Some(2));
    select(&mut session, &[HOST_A, HOST_B]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        opening_payload(2.5, 1.0, 1.0, 2.0, 1.0, 1.0),
    )
    .expect_err("the second Subtract fails");
    let text = refusal_text(error);
    assert!(text.contains("injected modeler failure"), "{text}");
    assert_eq!(
        calls.lock().unwrap().len(),
        2,
        "all modeler calls run before the candidate is built"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(opening_bim_count(&app), 0);
    assert_eq!(
        brep_of(&app, HOST_A),
        host_a_box,
        "the first host is not partially replaced"
    );
    assert_eq!(brep_of(&app, HOST_B), host_b_box);
}

#[test]
fn openingfree_refuses_when_no_host_intersects_the_box() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(1.0, 1.0, 1.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box)]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A]);

    // Far away: completely disjoint.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(10.0, 10.0, 10.0, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    // Exact touch at x = 1: [1, 2] x [0, 1] x [0, 1] grazes the host face.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(1.5, 0.5, 0.5, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    // Contact within 1e-9 of overlap is treated as touching, not intersecting:
    // the cut box starts at 1 - 5e-10.
    assert_refusal(
        &mut app,
        &mut session,
        opening_payload(1.5 - 5e-10, 0.5, 0.5, 1.0, 1.0, 1.0),
        "openingfree.empty",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no modeler call is made when nothing intersects"
    );
}

#[test]
fn openingfree_refuses_bad_payload_and_box_arguments_before_the_modeler() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box)]);
    let calls = install_modeler(&mut app, result_box(), None);
    select(&mut session, &[HOST_A]);

    assert_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "openingfree.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandPayload::Architecture(ArchCommand::ReloadLatest),
        "openingfree.payload",
    );

    let cases: [(CommandPayload, &str); 22] = [
        (
            opening_payload(f64::NAN, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(f64::INFINITY, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(1_000_001.0, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(-1_000_001.0, 1.5, 1.0, 1.0, 1.0, 0.8),
            "openingfree.x",
        ),
        (
            opening_payload(2.0, f64::NAN, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, f64::INFINITY, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, 1_000_001.0, 1.0, 1.0, 1.0, 0.8),
            "openingfree.y",
        ),
        (
            opening_payload(2.0, 1.5, f64::NAN, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, f64::NEG_INFINITY, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, -1_000_001.0, 1.0, 1.0, 0.8),
            "openingfree.z",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 0.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, -1.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, f64::NAN, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, f64::INFINITY, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1_000_001.0, 1.0, 0.8),
            "openingfree.width",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 0.0, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, -0.5, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, f64::INFINITY, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1_000_001.0, 0.8),
            "openingfree.depth",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.0),
            "openingfree.height",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, -1.0),
            "openingfree.height",
        ),
        (
            opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 1_000_001.0),
            "openingfree.height",
        ),
    ];
    for (payload, marker) in cases {
        assert_refusal(&mut app, &mut session, payload, marker);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "argument refusals happen before any modeler call"
    );
}

#[test]
fn openingfree_refuses_bad_selection_before_the_modeler() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![
        host_entity(HOST_A, host_box.clone()),
        ent(
            3103,
            SemanticGeometry::Line {
                start: pt(0.0, 0.0, 0.0),
                end: pt(1.0, 0.0, 0.0),
            },
            1,
        ),
        unavailable_body_entity(3104),
    ]);
    let calls = install_modeler(&mut app, result_box(), None);
    let payload = || opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8);

    // Empty selection.
    select_refs(&mut session, Vec::new());
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // More than 8 rows (the count check precedes entity resolution).
    let nine: Vec<SelectionRef> = (0..9).map(|i| ref_of(HOST_A + i)).collect();
    select_refs(&mut session, nine);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A reference to another document.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(2),
            entity: EntityId(HOST_A),
            instance: InstancePath::default(),
            sub_element: None,
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A sub-element reference on the host body.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(1),
            entity: EntityId(HOST_A),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "brep:face:0/1".into(),
                topology_revision: Revision(0),
            }),
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A block-member instance path.
    select_refs(
        &mut session,
        vec![SelectionRef {
            document: DocumentId(1),
            entity: EntityId(HOST_A),
            instance: InstancePath(vec![EntityId(999)]),
            sub_element: None,
        }],
    );
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    // A non-body entity.
    select(&mut session, &[3103]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.not_body");

    // A body without an exact B-rep.
    select(&mut session, &[3104]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.not_body");

    // A missing entity.
    select(&mut session, &[3999]);
    assert_refusal(&mut app, &mut session, payload(), "openingfree.selection");

    assert!(
        calls.lock().unwrap().is_empty(),
        "selection refusals happen before any modeler call"
    );
}

#[test]
fn openingfree_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let host_box = box_brep(pt(0.0, 0.0, 0.0), pt(4.0, 3.0, 2.0));
    let (mut app, mut session) = app_with(vec![host_entity(HOST_A, host_box.clone())]);
    select(&mut session, &[HOST_A]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_undo = undo_depth(&app);

    let error = run(
        &mut app,
        &mut session,
        opening_payload(2.0, 1.5, 1.0, 1.0, 1.0, 0.8),
    )
    .expect_err("no modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(opening_bim_count(&app), 0);
    assert_eq!(brep_of(&app, HOST_A), host_box);
}
