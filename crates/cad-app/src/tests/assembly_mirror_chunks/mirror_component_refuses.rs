
#[test]
fn mirror_component_refuses_bad_selections_arguments_and_viewer_writes() {
    let (mut app, mut session) = mirror_app();

    // An empty selection is its own refusal.
    session.selection = SelectionSet::default();
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.selection",
    );

    // A real model-space entity that is not an INSERT.
    select(&mut session, &[3]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_component",
    );

    // A block-space INSERT is not a top-level model-space component.
    select(&mut session, &[4]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_component",
    );

    // A component reference carrying a sub-element is not addressable.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_addressable",
    );

    // A nested block-instance path is not addressable.
    let mut with_instance = ref_of(1);
    with_instance.instance = InstancePath(vec![EntityId(1)]);
    session.selection = SelectionSet::from_refs([with_instance]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_addressable",
    );

    // A reference from another document is foreign.
    let mut foreign = ref_of(1);
    foreign.document = DocumentId(2);
    session.selection = SelectionSet::from_refs([foreign]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.foreign_document",
    );

    // A deleted/missing row is named.
    select(&mut session, &[999]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.missing",
    );

    // The offset must be finite.
    select(&mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::NAN),
        "mirrorcomponent.offset",
    );
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::INFINITY),
        "mirrorcomponent.offset",
    );
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::MAX),
        "mirrorcomponent.offset",
    );

    // A bare command without the typed payload is refused by name.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let text = app
        .execute(
            &mut session,
            command(CommandId::MirrorComponent, CommandPayload::None),
        )
        .expect_err("a bare command needs the payload")
        .to_string();
    assert!(text.contains("mirrorcomponent.argument"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);

    // Viewer mode refuses the whole command with zero writes and zero undo.
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let inserts_before = model_insert_ids(&app);
    let error = mirror(&mut app, &mut session, WorldAxis::X, None).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert_eq!(model_insert_ids(&app), inserts_before);
    assert_eq!(
        undo_depth(&app),
        0,
        "no undo entry after the Viewer refusal"
    );
}
