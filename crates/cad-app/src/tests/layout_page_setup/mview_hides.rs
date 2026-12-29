
fn entity_at(id: u128, geometry: SemanticGeometry, space: SpaceId, type_key: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: id as i64,
    }
}

fn paper_polyline(id: u128, points: Vec<Point3>, bulges: Vec<f64>, closed: bool) -> DbEntity {
    entity_at(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width: 0.0,
        },
        SpaceId::Paper(LayoutId(1)),
        "AcDbPolyline",
    )
}

fn fixture_with(entities: Vec<DbEntity>, layouts: Vec<Layout>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for layout in layouts {
        builder.insert_layout(layout).unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().expect("valid fixture");
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DOC, [800.0, 600.0]),
    );
    let mut session = SessionState::new(DOC, AppMode::Work);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn simple_sheet() -> (Application, SessionState) {
    fixture_with(
        vec![entity_at(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(10.0, 0.0),
            },
            SpaceId::Model,
            "AcDbLine",
        )],
        vec![Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        }],
    )
}

fn mview(points: Vec<Point3>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        CommandPayload::Points(points),
    )
}

fn mview_state(locked: Option<bool>, hide_plot: Option<bool>, viewport: Option<usize>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        layout_payload(LayoutPayload::ViewportState {
            locked,
            hide_plot,
            off: None,
            viewport,
        }),
    )
}

fn mview_on_off(off: bool, viewport: Option<usize>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        layout_payload(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: None,
            off: Some(off),
            viewport,
        }),
    )
}

fn set_prop(key: &str, value: &str) -> Command {
    command(
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: key.into(),
            value: value.into(),
        },
    )
}

fn vpclip_object(viewport: Option<usize>) -> Command {
    command(
        CommandId::VpClip,
        layout_payload(LayoutPayload::ClipObject { viewport }),
    )
}

fn vpclip_delete() -> Command {
    command(
        CommandId::VpClip,
        layout_payload(LayoutPayload::ClipDelete { viewport: None }),
    )
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DOC,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DOC)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

/// The source entity ids the plot builder emits for one layout, using the same
/// narrow plot rule (`build_paper_space_plot`) the exporter uses.
fn plotted_ids(app: &Application) -> std::collections::BTreeSet<u128> {
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = cad_representation::RepresentationContext::new(
        DOC,
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DOC, 0),
    );
    let representation = cad_representation::build_paper_space_plot(
        &registry,
        drawing(app),
        LayoutId(1),
        &context,
        &|_| true,
    )
    .expect("plot representation");
    representation
        .fragments
        .iter()
        .map(|fragment| fragment.source.entity.0)
        .collect()
}

/// The source entity ids the display builder emits for one layout.
fn displayed_ids(app: &Application) -> std::collections::BTreeSet<u128> {
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = cad_representation::RepresentationContext::new(
        DOC,
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DOC, 0),
    );
    let representation = cad_representation::build_paper_space(
        &registry,
        drawing(app),
        LayoutId(1),
        &context,
        &|_| true,
    )
    .expect("display representation");
    representation
        .fragments
        .iter()
        .map(|fragment| fragment.source.entity.0)
        .collect()
}

#[test]
pub(crate) fn mview_off_hides_model_content_keeps_the_frame_and_undoes_as_one_step() {
    let (mut app, mut session) = simple_sheet();
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("MVIEW creates");
    let frame = viewports(&app)[0].frame.expect("MVIEW links a frame");
    assert!(displayed_ids(&app).contains(&1));
    assert!(plotted_ids(&app).contains(&1));
    assert!(displayed_ids(&app).contains(&frame.0));
    let before = revision(&app);

    let off = app
        .execute(&mut session, mview_on_off(true, None))
        .expect("MVIEW OFF");
    assert_eq!(codes(&off), vec!["mview.off"]);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(viewports(&app)[0].off);
    assert_eq!(viewports(&app)[0].frame, Some(frame), "frame stays linked");
    let display = displayed_ids(&app);
    assert!(
        !display.contains(&1),
        "off hides the model content from display: {display:?}"
    );
    assert!(
        display.contains(&frame.0),
        "the off viewport's frame stays visible: {display:?}"
    );
    let plot = plotted_ids(&app);
    assert!(
        !plot.contains(&1),
        "off hides the model content from plot: {plot:?}"
    );
    assert!(
        plot.contains(&frame.0),
        "the off viewport's frame still plots unless hidden separately: {plot:?}"
    );

    let depth = undo_depth(&app);
    let repeat = app
        .execute(&mut session, mview_on_off(true, None))
        .expect("repeating MVIEW OFF is a no-op");
    assert_eq!(codes(&repeat), vec!["mview.unchanged"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), depth);

    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].off, "undo restores the on state");
    assert!(displayed_ids(&app).contains(&1));
    redo(&mut app, &mut session);
    assert!(viewports(&app)[0].off, "redo restores off");

    let on = app
        .execute(&mut session, mview_on_off(false, Some(0)))
        .expect("MVIEW ON with an explicit index");
    assert_eq!(codes(&on), vec!["mview.on"]);
    assert!(!viewports(&app)[0].off);
    assert!(displayed_ids(&app).contains(&1));
    assert!(plotted_ids(&app).contains(&1));

    let unknown = refusal(app.execute(&mut session, mview_on_off(true, Some(9))));
    assert!(unknown.contains("mview.unknown_viewport"), "{unknown}");
    assert!(!viewports(&app)[0].off, "a refusal changes nothing");
}

#[test]
pub(crate) fn mview_lock_and_hide_plot_write_the_row_undo_and_change_the_plot() {
    let (mut app, mut session) = simple_sheet();
    let start = revision(&app);
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("MVIEW creates");
    let frame = viewports(&app)[0].frame.expect("MVIEW links a frame");
    let plotted_before = plotted_ids(&app);
    assert!(
        plotted_before.contains(&1),
        "model line plots: {plotted_before:?}"
    );
    assert!(
        plotted_before.contains(&frame.0),
        "frame plots: {plotted_before:?}"
    );

    let locked = app
        .execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK");
    assert_eq!(codes(&locked), vec!["mview.locked"]);
    assert_eq!(
        revision(&app),
        Revision(start.0 + 2),
        "one revision for the flag"
    );
    assert!(viewports(&app)[0].locked);
    assert_eq!(viewports(&app)[0].frame, Some(frame), "frame stays linked");
    assert_eq!(
        plotted_ids(&app),
        plotted_before,
        "lock does not change the plot"
    );

    let depth = undo_depth(&app);
    let repeat = app
        .execute(&mut session, mview_state(Some(true), None, None))
        .expect("repeating MVIEW LOCK is a no-op");
    assert_eq!(codes(&repeat), vec!["mview.unchanged"]);
    assert_eq!(revision(&app), Revision(start.0 + 2));
    assert_eq!(undo_depth(&app), depth, "no undo entry for a no-op");

    undo(&mut app, &mut session);
    assert!(!viewports(&app)[0].locked, "undo clears the lock");
    redo(&mut app, &mut session);
    assert!(viewports(&app)[0].locked, "redo restores the lock");

    let hidden = app
        .execute(&mut session, mview_state(None, Some(true), None))
        .expect("MVIEW HIDEPLOT ON");
    assert_eq!(codes(&hidden), vec!["mview.hide_plot_set"]);
    assert!(viewports(&app)[0].hide_plot);
    assert!(
        plotted_ids(&app).is_empty(),
        "hide_plot drops the frame and its model content from the plot"
    );
    // Display is unchanged: the row is stored, not hidden from the screen.
    let displayed = cad_representation::build_paper_space(
        &cad_representation::ProviderRegistry::with_default_provider(),
        drawing(&app),
        LayoutId(1),
        &cad_representation::RepresentationContext::new(
            DOC,
            cad_domain::TolerancePolicy::default(),
            cad_domain::TaskStamp::new(DOC, 0),
        ),
        &|_| true,
    )
    .expect("display representation");
    assert!(displayed
        .fragments
        .iter()
        .any(|fragment| fragment.source.entity.0 == 1));

    let shown = app
        .execute(&mut session, mview_state(None, Some(false), None))
        .expect("MVIEW HIDEPLOT OFF");
    assert_eq!(codes(&shown), vec!["mview.hide_plot_cleared"]);
    assert!(!viewports(&app)[0].hide_plot);
    assert_eq!(plotted_ids(&app), plotted_before, "plot is restored");
    undo(&mut app, &mut session);
    assert!(viewports(&app)[0].hide_plot, "undo restores hide_plot");
    assert!(plotted_ids(&app).is_empty());
}

#[test]
pub(crate) fn maxactvp_sysvar_reports_and_writes_the_drawing_header_without_undo() {
    let (mut app, mut session) = simple_sheet();
    let report = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::SetVar("MAXACTVP".into())),
        )
        .expect("SETVAR MAXACTVP reports");
    assert_eq!(codes(&report), vec!["setvar.value"]);
    assert!(
        report.diagnostics[0]
            .message
            .contains("MAXACTVP = 64 (integer)"),
        "{}",
        report.diagnostics[0].message
    );

    let before = revision(&app);
    let depth = undo_depth(&app);
    let write = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::MaxActiveViewports(1)),
        )
        .expect("SETVAR MAXACTVP 1 writes the header");
    assert_eq!(codes(&write), vec!["drawing.maxactvp"]);
    assert_eq!(drawing(&app).max_act_viewports(), 1);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "one header revision"
    );
    assert_eq!(undo_depth(&app), depth, "header writes record no undo step");

    let repeat = app
        .execute(
            &mut session,
            command(CommandId::SetVar, CommandPayload::MaxActiveViewports(1)),
        )
        .expect("matching MAXACTVP is a no-op");
    assert_eq!(codes(&repeat), vec!["drawing.maxactvp"]);
    assert!(
        repeat.diagnostics[0].message.contains("already stored"),
        "{}",
        repeat.diagnostics[0].message
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    let bad = refusal(app.execute(
        &mut session,
        command(CommandId::SetVar, CommandPayload::MaxActiveViewports(0)),
    ));
    assert!(bad.contains("maxactvp.out_of_range"), "{bad}");
    assert_eq!(
        drawing(&app).max_act_viewports(),
        1,
        "refusal writes nothing"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
}

#[test]
pub(crate) fn mview_state_options_target_current_or_explicit_and_refuse_stale_or_missing() {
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
    assert_eq!(viewports(&app).len(), 2);

    // No explicit index: the marker default (viewport 0) is targeted.
    app.execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK targets viewport 0");
    assert!(viewports(&app)[0].locked);
    assert!(!viewports(&app)[1].locked);
    // The stored CVPORT marker retargets the no-index form.
    session.set_viewport_marker(LayoutId(1), 1);
    app.execute(&mut session, mview_state(Some(true), None, None))
        .expect("MVIEW LOCK targets the marker viewport");
    assert!(viewports(&app)[1].locked);
    // An explicit index always wins over the marker.
    app.execute(&mut session, mview_state(Some(false), None, Some(0)))
        .expect("MVIEW UNLOCK with an explicit index");
    assert!(!viewports(&app)[0].locked);
    assert!(viewports(&app)[1].locked);
    assert!(viewports(&app)
        .iter()
        .all(|viewport| viewport.frame.is_some()));

    let before = revision(&app);
    let depth = undo_depth(&app);
    let unknown = refusal(app.execute(&mut session, mview_state(Some(true), None, Some(9))));
    assert!(unknown.contains("mview.unknown_viewport"), "{unknown}");
    session.set_viewport_marker(LayoutId(1), 7);
    let stale = refusal(app.execute(&mut session, mview_state(Some(true), None, None)));
    assert!(
        stale.contains("mview.current_viewport_out_of_range"),
        "{stale}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);

    let (mut empty_app, mut empty_session) = simple_sheet();
    let none = refusal(empty_app.execute(&mut empty_session, mview_state(Some(true), None, None)));
    assert!(none.contains("mview.no_viewport"), "{none}");

    let (mut model_app, mut model_session) = simple_sheet();
    model_session.active_space = SpaceId::Model;
    let model = refusal(model_app.execute(&mut model_session, mview_state(Some(true), None, None)));
    assert!(model.contains("mview.paper_space_required"), "{model}");
}
