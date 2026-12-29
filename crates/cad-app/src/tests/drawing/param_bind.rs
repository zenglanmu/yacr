
fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == code)
}

fn stored_hatch(app: &Application, id: u128) -> HatchGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the hatch entity");
    match &entity.geometry {
        SemanticGeometry::Hatch(hatch) => (**hatch).clone(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity exists")
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn update_ids(outcome: &CommandOutcome) -> Vec<u128> {
    let Some(changes) = outcome.changes.as_ref() else {
        return Vec::new();
    };
    changes
        .changes
        .iter()
        .filter_map(|change| match change {
            cad_db::ObjectChange::Update(object, _) => Some(object.0),
            _ => None,
        })
        .collect()
}

/// Every vertex of the single circle loop lies on `radius` around the origin
/// (the fixture circle is centred at `(0, 0)` on the XY plane).
fn assert_loop_radius(hatch: &HatchGeometry, radius: f64) {
    assert_eq!(hatch.loops().len(), 1, "one loop");
    let loop_ = &hatch.loops()[0];
    assert_eq!(loop_.points.len(), 4, "a circle is four quarter arcs");
    for point in &loop_.points {
        let radial = point[0].hypot(point[1]);
        assert!(
            (radial - radius).abs() < 1e-9,
            "loop vertex {point:?} is not on radius {radius}"
        );
    }
}

fn line_geometry(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(x0, y0, 0.0),
        end: p3(x1, y1, 0.0),
    }
}

fn entity_on(id: u128, geometry: SemanticGeometry, layer: LayerId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}

fn set_layer_flags(app: &mut Application, layer: LayerId, off: bool, frozen: bool, locked: bool) {
    let mut database = param::stored_drawing(app).as_ref().clone();
    let mut attributes: LayerAttributes = database.layer_attributes(layer);
    attributes.off = off;
    attributes.frozen = frozen;
    attributes.locked = locked;
    database
        .set_layer_attributes(layer, attributes, TransactionId(900), "layer state")
        .expect("a layer-table attribute write");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(database);
}

/// Two model-space layers (`0` and `HATCH`) and one circle of `radius` on
/// layer `0`. With `parameter = Some(value)` the document also carries the
/// parameter `r = value` bound to the circle's `radius` slot (the stored
/// geometry already matches the derived value).
fn two_layer_circle_app(radius: f64, parameter: Option<f64>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "HATCH")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(entity_on(
            1,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius,
            },
            LayerId(0),
            0,
        ))
        .unwrap();
    if let Some(value) = parameter {
        let table = ParamTable::from_rows([ParamRow::new(
            ParamSeq(1),
            "r",
            ParamKind::Length,
            Expr::Num(value),
        )
        .unwrap()])
        .unwrap();
        builder.set_parameters(table).unwrap();
        builder
            .set_param_bindings(
                EntityId(1),
                ParamBindings::from_entries([("radius".to_string(), Expr::Ref(ParamSeq(1)))])
                    .unwrap(),
            )
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

/// Create a HATCH on `ids` and return its entity id.
fn make_hatch(app: &mut Application, session: &mut SessionState, ids: &[u128]) -> u128 {
    hatch::run(app, session, ids).expect("HATCH").objects[0].0
}

// ---------------------------------------------------------------------------
// Parametric write paths
// ---------------------------------------------------------------------------

#[test]
fn param_bind_and_value_edit_rebuild_the_circle_hatch_and_undo_redo_rederive() {
    let (mut app, mut session) = param::param_app(vec![hatch::circle(1, 0.0, 0.0, 0.0, 10.0)]);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let created = stored_hatch(&app, hatch_id);
    assert!(
        created.assoc().is_some(),
        "creation records the association"
    );
    assert_loop_radius(&created, 10.0);

    param::create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = param::seq_of(&app, "r");
    select(&mut session, &[1]);

    // Binding the circle radius drives the boundary from 10 to 20; the
    // dependent hatch is rebuilt in the same revision and ChangeSet.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = param::bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "bind is one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "bind is one undo step");
    assert_eq!(param::radius(&app, 1), 20.0);
    let after_bind = stored_hatch(&app, hatch_id);
    assert_eq!(
        after_bind.assoc(),
        created.assoc(),
        "a closed boundary keeps the association"
    );
    assert_loop_radius(&after_bind, 20.0);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        update_ids(&outcome),
        vec![1, hatch_id],
        "boundary + hatch in one ChangeSet, once each, ascending"
    );

    // A property value edit is the same param write path and rebuilds again.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = param::set_property(&mut app, &mut session, "param.r", "30").expect("edit");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "edit is one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "edit is one undo step");
    assert_eq!(param::radius(&app, 1), 30.0);
    assert_loop_radius(&stored_hatch(&app, hatch_id), 30.0);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert_eq!(update_ids(&outcome), vec![1, hatch_id]);

    // Undo replays the parametric step: the restored table/binding re-derives
    // the boundary and the same hook re-derives the hatch, so both move back
    // together in one step.
    let undo_outcome = param::undo(&mut app, &mut session);
    assert_eq!(param::radius(&app, 1), 20.0);
    let undone = stored_hatch(&app, hatch_id);
    assert_eq!(undone.assoc(), created.assoc());
    assert_loop_radius(&undone, 20.0);
    assert!(undo_outcome.changes.is_some());

    let redo_outcome = param::redo(&mut app, &mut session);
    assert_eq!(param::radius(&app, 1), 30.0);
    assert_loop_radius(&stored_hatch(&app, hatch_id), 30.0);
    assert!(redo_outcome.changes.is_some());

    // Two more undos: the property edit and then the bind step. The bind undo
    // restores the pre-bind derived geometry and the hatch follows, still one
    // step each.
    param::undo(&mut app, &mut session);
    assert_eq!(param::radius(&app, 1), 20.0);
    assert_loop_radius(&stored_hatch(&app, hatch_id), 20.0);
    param::undo(&mut app, &mut session);
    assert_eq!(param::radius(&app, 1), 10.0);
    assert_loop_radius(&stored_hatch(&app, hatch_id), 10.0);
}

#[test]
fn param_polyline_width_edit_keeps_the_hatch_topology_and_does_not_write_the_hatch() {
    let (mut app, mut session) = param::param_app(vec![hatch::square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());

    param::create(&mut app, &mut session, "w", ParamKind::Length, 4.0);
    let seq = param::seq_of(&app, "w");
    select(&mut session, &[1]);
    let outcome = param::bind(
        &mut app,
        &mut session,
        vec![("width".into(), Expr::Ref(seq))],
    )
    .expect("bind width");
    match param::geometry(&app, 1) {
        SemanticGeometry::Polyline { width, .. } => assert_eq!(width, 4.0),
        other => panic!("expected a polyline, got {other:?}"),
    }
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.loops(),
        before.loops(),
        "a non-topological width edit leaves the hatch loop untouched"
    );
    assert_eq!(after.assoc(), before.assoc(), "the association is kept");
    assert_eq!(
        update_ids(&outcome),
        vec![1],
        "the hook sees the boundary change but rebuilds nothing, so the hatch is not written again"
    );
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
}

#[test]
fn param_edit_skips_a_hatch_on_a_locked_or_frozen_layer_and_keeps_its_association() {
    for (locked, frozen) in [(true, false), (false, true)] {
        let (mut app, mut session) = two_layer_circle_app(20.0, Some(20.0));
        session.active_layer = LayerId(1);
        let hatch_id = make_hatch(&mut app, &mut session, &[1]);
        assert_eq!(stored_entity(&app, hatch_id).layer, LayerId(1));
        let before = stored_hatch(&app, hatch_id);
        assert!(before.assoc().is_some());
        set_layer_flags(&mut app, LayerId(1), false, frozen, locked);

        select(&mut session, &[1]);
        let rev_before = revision(&app);
        let depth = undo_depth(&app);
        let outcome = param::set_property(&mut app, &mut session, "param.r", "30")
            .expect("the boundary on layer 0 is writable");
        assert_eq!(param::radius(&app, 1), 30.0, "the boundary still updates");
        assert_eq!(
            stored_hatch(&app, hatch_id),
            before,
            "the locked/frozen hatch layer skips the update and keeps its association/geometry"
        );
        assert_eq!(revision(&app), Revision(rev_before.0 + 1), "one revision");
        assert_eq!(undo_depth(&app), depth + 1, "one undo step");
        assert_eq!(
            update_ids(&outcome),
            vec![1],
            "the skipped hatch is not written"
        );
        assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
        assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    }
}

#[test]
fn refused_param_edit_on_a_locked_boundary_writes_no_hatch_partial_update() {
    let (mut app, mut session) = two_layer_circle_app(20.0, Some(20.0));
    session.active_layer = LayerId(1);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let hatch_before = stored_hatch(&app, hatch_id);
    assert!(hatch_before.assoc().is_some());
    let row_before = param::stored_drawing(&app)
        .parameters()
        .get_by_name("r")
        .expect("the parameter row")
        .clone();
    set_layer_flags(&mut app, LayerId(0), false, false, true);

    select(&mut session, &[1]);
    let rev_before = revision(&app);
    let depth = undo_depth(&app);
    let error = param::set_property(&mut app, &mut session, "param.r", "30")
        .expect_err("a locked boundary refuses the derived geometry write");
    assert!(
        format!("{error:?}").contains("layer.locked"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), rev_before, "nothing is written");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(param::radius(&app, 1), 20.0, "the boundary is unchanged");
    assert_eq!(
        param::stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the parameter row")
            .clone(),
        row_before,
        "the table row is not partially written"
    );
    assert_eq!(
        stored_hatch(&app, hatch_id),
        hatch_before,
        "no partial hatch update on a refused batch"
    );
}

#[test]
fn a_non_associative_hatch_is_not_touched_by_a_param_change() {
    let (mut app, mut session) = param::param_app(vec![hatch::circle(1, 0.0, 0.0, 0.0, 10.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_none(), "HPASSOC 0 records no association");

    param::create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = param::seq_of(&app, "r");
    select(&mut session, &[1]);
    let outcome = param::bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(param::radius(&app, 1), 20.0);
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "a non-associative hatch is not rebuilt or degraded"
    );
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(update_ids(&outcome), vec![1]);
}

#[test]
fn param_config_switch_rebuilds_the_hatch_without_an_undo_step() {
    let (mut app, mut session) = param::configured_app();
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());
    assert_eq!(param::radius(&app, 1), 20.0);

    let rev_before = revision(&app);
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("config small");
    assert_eq!(
        param::radius(&app, 1),
        5.0,
        "the overlay re-derives the circle"
    );
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc(), "the association is kept");
    assert_ne!(
        after.loops(),
        before.loops(),
        "the derived boundary change rebuilds the hatch loops"
    );
    assert_eq!(revision(&app), Revision(rev_before.0 + 1), "one revision");
    assert_eq!(
        undo_depth(&app),
        depth_before,
        "a config selection is still not undoable"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
}

// ---------------------------------------------------------------------------
// Constraint write path
// ---------------------------------------------------------------------------

fn four_line_rectangle() -> (Application, SessionState) {
    hatch::hatch_app(vec![
        (10, line_geometry(0.0, 0.0, 10.0, 0.0)),
        (11, line_geometry(10.0, 0.0, 10.0, 10.0)),
        (12, line_geometry(10.0, 10.0, 0.0, 10.0)),
        (13, line_geometry(0.0, 10.0, 0.0, 0.0)),
    ])
}

fn rectangle_hatch_app() -> (Application, SessionState, u128) {
    let (mut app, mut session) = four_line_rectangle();
    let hatch_id = make_hatch(&mut app, &mut session, &[10, 11, 12, 13]);
    (app, session, hatch_id)
}

fn coincident_ring(app: &mut Application, session: &mut SessionState) -> CadResult<()> {
    for pair in [(10, 11), (11, 12), (12, 13), (13, 10)] {
        select(session, &[pair.0, pair.1]);
        execute(
            app,
            session,
            CommandId::Extended(ExtendedCommandId::GeomConstraint),
            CommandPayload::SketchConstraint(SketchConstraint::Coincident),
        )?;
    }
    Ok(())
}
