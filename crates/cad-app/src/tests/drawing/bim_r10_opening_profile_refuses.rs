// ---------------------------------------------------------------- refusals ---

#[test]
fn openingprofile_refuses_bad_shapes_dimensions_and_payloads_without_writing() {
    let (mut app, mut session, calls) = app_with_wall();
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let shape = "openingprofile.shape";
    let width = "openingprofile.width";
    let height = "openingprofile.height";
    let sill = "openingprofile.sill";
    let offset = "openingprofile.offset";
    let payload = "openingprofile.payload";
    let cases: Vec<(&str, f64, f64, f64, f64, &str, &str)> = vec![
        ("unknown shape", 0.5, 0.2, 0.2, 0.1, "TRIANGLE", shape),
        ("empty shape", 0.5, 0.2, 0.2, 0.1, "   ", shape),
        (
            "circle width != height",
            0.5,
            0.2,
            0.3,
            0.1,
            "CIRCLE",
            shape,
        ),
        (
            "circle height != width",
            0.5,
            0.3,
            0.2,
            0.1,
            "circle",
            shape,
        ),
        (
            "arch height == half width",
            0.5,
            0.4,
            0.2,
            0.1,
            "ARCH",
            shape,
        ),
        (
            "arch height below half width",
            0.5,
            0.4,
            0.1,
            0.1,
            "arch",
            shape,
        ),
        ("zero width", 0.5, 0.0, 0.2, 0.1, "ELLIPSE", width),
        ("negative width", 0.5, -0.2, 0.2, 0.1, "ELLIPSE", width),
        ("nan width", 0.5, f64::NAN, 0.2, 0.1, "ELLIPSE", width),
        (
            "infinite width",
            0.5,
            f64::INFINITY,
            0.2,
            0.1,
            "ELLIPSE",
            width,
        ),
        (
            "width equals wall length",
            0.5,
            1.0,
            0.2,
            0.1,
            "ELLIPSE",
            width,
        ),
        ("zero height", 0.5, 0.2, 0.0, 0.1, "ELLIPSE", height),
        ("negative height", 0.5, 0.2, -0.2, 0.1, "ELLIPSE", height),
        ("nan height", 0.5, 0.2, f64::NAN, 0.1, "ELLIPSE", height),
        (
            "infinite height",
            0.5,
            0.2,
            f64::INFINITY,
            0.1,
            "ELLIPSE",
            height,
        ),
        ("negative sill", 0.5, 0.2, 0.2, -0.1, "ELLIPSE", sill),
        ("sill beyond wall top", 0.5, 0.2, 0.2, 0.9, "ELLIPSE", sill),
        ("nan sill", 0.5, 0.2, 0.2, f64::NAN, "ELLIPSE", sill),
        (
            "offset before wall start",
            -0.1,
            0.2,
            0.2,
            0.1,
            "ELLIPSE",
            offset,
        ),
        (
            "offset past wall end",
            1.0,
            0.2,
            0.2,
            0.1,
            "ELLIPSE",
            offset,
        ),
        (
            "offset leaves no near jamb",
            0.1,
            0.4,
            0.2,
            0.1,
            "ELLIPSE",
            offset,
        ),
        (
            "offset leaves no far jamb",
            0.9,
            0.4,
            0.2,
            0.1,
            "ELLIPSE",
            offset,
        ),
        ("nan offset", f64::NAN, 0.2, 0.2, 0.1, "ELLIPSE", offset),
    ];
    for (_case, o, w, h, s, sh, code) in cases {
        expect_refusal(
            &mut app,
            &mut session,
            &calls,
            profile_input(o, w, h, s, sh),
            code,
        );
    }
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        CommandPayload::None,
        payload,
    );
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        CommandPayload::Architecture(ArchCommand::Opening(HostedOpeningInput {
            offset: 0.5,
            width: 0.2,
            height: 0.2,
            sill: 0.1,
        })),
        payload,
    );
}

#[test]
fn openingprofile_refuses_wrong_selection_foreign_documents_and_sub_elements() {
    let payload = || profile_input(0.5, 0.2, 0.2, 0.1, "CIRCLE");
    let (mut app, mut session, calls) = app_with_wall();

    // No selection at all.
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.selection",
    );
    // More than one selected row.
    session.selection = SelectionSet::from_refs([ref_of(10), ref_of(11)]);
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.selection",
    );
    // A selection row referencing another document.
    let mut foreign = ref_of(10);
    foreign.document = DocumentId(2);
    session.selection = SelectionSet::from_refs([foreign]);
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.selection",
    );
    // A sub-element of the wall is not a whole-body host.
    let mut sub = ref_of(10);
    sub.sub_element = Some(SubElementId {
        source_key: "face-0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([sub]);
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.selection",
    );
    // A block instance member is not the top-level body.
    let mut instance = ref_of(10);
    instance.instance = InstancePath(vec![EntityId(77)]);
    session.selection = SelectionSet::from_refs([instance]);
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.selection",
    );
    // A missing entity is a named host refusal.
    session.selection = SelectionSet::from_refs([ref_of(999)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("no longer exists"), "{text}");
}

#[test]
fn openingprofile_refuses_non_wall_and_incomplete_hosts_without_writing() {
    let payload = || profile_input(0.5, 0.2, 0.2, 0.1, "CIRCLE");

    // A BIM element that is not a wall.
    let mut floor = wall_element();
    floor.category = Some("floor".into());
    let (mut app, mut session, calls) = app_with_host_modeler(wall_body(), Some(floor));
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("not a wall"), "{text}");

    // Missing Dimensions pset (no Thickness/Height/BaseOffset).
    let mut missing = wall_element();
    missing.psets.retain(|set| set.name != "Dimensions");
    let (mut app, mut session, calls) = app_with_host_modeler(wall_body(), Some(missing));
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("Dimensions.BaseOffset"), "{text}");

    // Missing Identity Data pset (no stored baseline).
    let mut missing = wall_element();
    missing.psets.retain(|set| set.name != "Identity Data");
    let (mut app, mut session, calls) = app_with_host_modeler(wall_body(), Some(missing));
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("Identity Data.StartX"), "{text}");

    // A body with no BIM identity.
    let (mut app, mut session, calls) = app_with_host_modeler(wall_body(), None);
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("no BIM identity"), "{text}");

    // A selected entity that is not a 3D body.
    let (mut app, mut session, calls) = app_with_host_modeler(
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        Some(wall_element()),
    );
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingprofile.host",
    );
    assert!(text.contains("not a 3D body"), "{text}");
}

#[test]
fn openingprofile_refuses_without_a_modeler_and_writes_nothing() {
    let (mut app, mut session) = app_with_host(wall_body(), Some(wall_element()));
    app.set_solid_modeler(None);
    session.selection = SelectionSet::from_refs([ref_of(10)]);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entity_count();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfile,
        profile_input(0.5, 0.2, 0.2, 0.1, "CIRCLE"),
    )
    .expect_err("no modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "the stable capability marker: {text}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(undo_depth(&app), 0);
    assert!(drawing(&app)
        .bim_elements()
        .values()
        .all(|element| { element.category.as_deref() != Some("opening") }));
}
