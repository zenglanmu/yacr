
#[test]
pub(crate) fn property_rows_edit_locked_and_hide_plot_on_the_viewport_row() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let frame = viewports(&app)[0].frame.unwrap();
    select(&mut session, &[frame.0]);
    let properties = SelectionProperties::extract(drawing(&app), &session.selection);
    let find = |key: &str| {
        properties
            .rows
            .iter()
            .find(|row| row.key == key)
            .unwrap_or_else(|| panic!("row {key}"))
    };
    assert!(find("viewport_locked").editable);
    assert!(find("viewport_hide_plot").editable);
    assert!(find("viewport_off").editable);
    assert!(!find("viewport_layout").editable);
    assert!(!find("layer").editable);

    let before = revision(&app);
    let outcome = app
        .execute(&mut session, set_prop("viewport_locked", "true"))
        .expect("property write locks the viewport row");
    assert_eq!(codes(&outcome), vec!["drawing.property.set"]);
    assert!(viewports(&app)[0].locked);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let properties = SelectionProperties::extract(drawing(&app), &session.selection);
    assert!(properties
        .rows
        .iter()
        .any(|row| row.key == "viewport_locked" && row.value.as_deref() == Some("true")));

    let repeat = app
        .execute(&mut session, set_prop("viewport_locked", "true"))
        .expect("a matching value is a named no-op");
    assert_eq!(codes(&repeat), vec!["property.unchanged"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));

    app.execute(&mut session, set_prop("viewport_hide_plot", "true"))
        .expect("property write stores hide_plot");
    assert!(viewports(&app)[0].hide_plot);
    assert!(plotted_ids(&app).is_empty(), "hide_plot changes the plot");
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].hide_plot);
    assert!(plotted_ids(&app).contains(&frame.0));
    app.execute(&mut session, set_prop("viewport_off", "true"))
        .expect("property write stores off");
    assert!(viewports(&app)[0].off);
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].off);
    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].locked, "undo restores the locked flag");

    let after = revision(&app);
    let depth = undo_depth(&app);
    let invalid = refusal(app.execute(&mut session, set_prop("viewport_locked", "yes")));
    assert!(invalid.contains("property.invalid_value"), "{invalid}");
    let read_only = refusal(app.execute(&mut session, set_prop("layer", "0")));
    assert!(read_only.contains("viewport.read_only"), "{read_only}");

    select(&mut session, &[1]);
    let not_frame = refusal(app.execute(&mut session, set_prop("viewport_locked", "true")));
    assert!(
        not_frame.contains("property.viewport_target"),
        "{not_frame}"
    );

    session.selection = SelectionSet::default();
    let empty = refusal(app.execute(&mut session, set_prop("viewport_locked", "true")));
    assert!(empty.contains("property.selection_empty"), "{empty}");
    assert_eq!(revision(&app), after, "refusals write nothing");
    assert_eq!(undo_depth(&app), depth, "refusals record no undo step");

    // A frame entity with no linked viewport row has no row to write.
    let unlinked = entity_at(
        30,
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbViewport",
    );
    let (mut unlinked_app, mut unlinked_session) = fixture_with(
        vec![unlinked],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    select(&mut unlinked_session, &[30]);
    let error =
        refusal(unlinked_app.execute(&mut unlinked_session, set_prop("viewport_locked", "true")));
    assert!(error.contains("viewport.frame_unlinked"), "{error}");
    assert_eq!(revision(&unlinked_app), Revision(0));
}

#[test]
pub(crate) fn vpclip_object_writes_the_selected_polyline_clip_and_syncs_the_frame() {
    let triangle = vec![point(20.0, 20.0), point(70.0, 20.0), point(45.0, 60.0)];
    let boundary_geometry = SemanticGeometry::Polyline {
        points: triangle.clone(),
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    };
    let (mut app, mut session) = fixture_with(
        vec![paper_polyline(20, triangle.clone(), Vec::new(), true)],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let original = viewports(&app)[0].clone();
    let frame = original.frame.expect("MVIEW links a frame");
    let original_frame_geometry = drawing(&app).entity(frame).unwrap().geometry.clone();

    select(&mut session, &[20]);
    let before = revision(&app);
    let outcome = app
        .execute(&mut session, vpclip_object(None))
        .expect("VPCLIP OBJECT writes the selected polyline boundary");
    assert_eq!(codes(&outcome), vec!["vpclip.applied_object"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let written = viewports(&app)[0].clone();
    assert_eq!(written.clip, triangle, "the selected ring becomes the clip");
    assert_eq!(written.frame, Some(frame), "the frame link is kept");
    assert_eq!(
        drawing(&app).entity(frame).unwrap().geometry,
        boundary_geometry,
        "the linked frame entity's boundary is synced in the same step"
    );
    assert_eq!(
        drawing(&app).entity(EntityId(20)).unwrap().geometry,
        boundary_geometry,
        "the selected boundary object is kept unchanged"
    );
    assert_eq!(
        outcome.objects,
        vec![ObjectId(frame.0)],
        "the outcome reports the updated frame"
    );

    undo(&mut app, &mut session);
    assert_eq!(viewports(&app)[0], original, "undo restores the clip");
    assert_eq!(
        drawing(&app).entity(frame).unwrap().geometry,
        original_frame_geometry,
        "undo restores the frame geometry too"
    );
    redo(&mut app, &mut session);
    assert_eq!(viewports(&app)[0].clip, triangle);
}

#[test]
pub(crate) fn vpclip_object_and_delete_refuse_unsupported_inputs_without_writing() {
    let triangle = vec![point(20.0, 20.0), point(70.0, 20.0), point(45.0, 60.0)];
    let entities = vec![
        entity_at(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Model,
            "AcDbLine",
        ),
        paper_polyline(21, triangle.clone(), Vec::new(), false),
        paper_polyline(22, triangle.clone(), vec![0.5, 0.0, 0.0], true),
        entity_at(
            23,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Paper(LayoutId(1)),
            "AcDbLine",
        ),
        paper_polyline(24, triangle.clone(), Vec::new(), true),
        paper_polyline(25, triangle, Vec::new(), true),
    ];
    let (mut app, mut session) = fixture_with(
        entities,
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    );
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);

    let none = refusal(app.execute(&mut session, vpclip_object(None)));
    assert!(none.contains("vpclip.object_no_selection"), "{none}");

    select(&mut session, &[24, 25]);
    let multiple = refusal(app.execute(&mut session, vpclip_object(None)));
    assert!(
        multiple.contains("vpclip.object_multiple_selection"),
        "{multiple}"
    );

    for (entity, expected) in [
        (21, "vpclip.object_open_polyline"),
        (22, "vpclip.object_bulge_not_implemented"),
        (23, "vpclip.object_unsupported_geometry"),
        (1, "vpclip.object_wrong_space"),
    ] {
        select(&mut session, &[entity]);
        let error = refusal(app.execute(&mut session, vpclip_object(None)));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }

    let delete = refusal(app.execute(&mut session, vpclip_delete()));
    assert!(delete.contains("vpclip.delete_not_implemented"), "{delete}");
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert_eq!(undo_depth(&app), depth, "refusals record no undo step");
}

#[test]
pub(crate) fn locked_viewport_refuses_scale_alignment_and_sync_writes() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(0.0, 0.0), point(10.0, 10.0)]),
    )
    .unwrap();
    app.execute(
        &mut session,
        mview(vec![point(20.0, 20.0), point(30.0, 30.0)]),
    )
    .unwrap();
    app.execute(&mut session, mview_state(Some(true), None, Some(0)))
        .expect("lock viewport 0");
    let before = revision(&app);
    let scale = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:50".into(),
                viewport: Some(0),
            }),
        ),
    ));
    assert!(scale.contains("vpscale.viewport_locked"), "{scale}");
    assert_eq!(revision(&app), before);

    // An unlocked viewport still scales normally.
    app.execute(
        &mut session,
        command(
            CommandId::VpScale,
            layout_payload(LayoutPayload::Scale {
                name: "1:50".into(),
                viewport: Some(1),
            }),
        ),
    )
    .expect("the unlocked viewport scales");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(viewports(&app)[1].model_to_paper.matrix[0][0], 50.0);

    let align = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::AlignSpace),
            CommandPayload::Points(vec![
                point(0.0, 0.0),
                point(0.0, 0.0),
                point(0.0, 10.0),
                point(0.0, 10.0),
            ]),
        ),
    ));
    assert!(align.contains("alignspace.viewport_locked"), "{align}");

    app.execute(&mut session, mview_state(Some(true), None, Some(1)))
        .expect("lock viewport 1");
    let sync = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::VpSync),
            CommandPayload::None,
        ),
    ));
    assert!(sync.contains("vpsync.viewport_locked"), "{sync}");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 2),
        "the two refusals wrote nothing"
    );
}
