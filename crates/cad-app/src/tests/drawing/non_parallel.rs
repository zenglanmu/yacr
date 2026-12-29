
const PAPER_CENTER_ORDER: i64 = 805;
const CENTERLINE_MESSAGE: &str =
    "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0";

fn paper_ent(id: u128, start: Point3, end: Point3, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: 0,
    }
}

fn circle_ent(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        draw_order: 0,
    }
}

fn fixture(entities: Vec<DbEntity>, active: SpaceId) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    if matches!(active, SpaceId::Paper(_)) {
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = active;
    (app, session)
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn options_payload(extension: f64, gap: f64) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
        extension,
        gap,
    }))
}

fn center_line(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ExtendedCommandId::CenterLine), payload),
    )
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn created(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing(app)
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

fn assert_point(actual: Point3, expected: Point3, tolerance: f64) {
    assert!(
        close(actual.x, expected.x, tolerance)
            && close(actual.y, expected.y, tolerance)
            && close(actual.z, expected.z, tolerance),
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_line_geometry(geometry: &SemanticGeometry, start: Point3, end: Point3, tolerance: f64) {
    match geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => {
            assert_point(*actual_start, start, tolerance);
            assert_point(*actual_end, end, tolerance);
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}

fn assert_no_write(app: &Application, revision_before: Revision, count: usize, depth: usize) {
    assert_eq!(revision(app), revision_before);
    assert_eq!(entity_count(app), count);
    assert_eq!(undo_depth(app), depth);
}

fn assert_model_created(entity: &DbEntity, start: Point3, end: Point3, tolerance: f64) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_line_geometry(&entity.geometry, start, end, tolerance);
}

fn assert_paper_created(entity: &DbEntity, layout: LayoutId, start: Point3, end: Point3) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Paper(layout));
    assert_eq!(entity.draw_order, PAPER_CENTER_ORDER);
    assert_line_geometry(&entity.geometry, start, end, 1e-9);
    let SemanticGeometry::Line {
        start: actual_start,
        end: actual_end,
    } = &entity.geometry
    else {
        unreachable!("assert_line_geometry checked the LINE variant");
    };
    assert_eq!(actual_start.z, 0.0);
    assert_eq!(actual_end.z, 0.0);
}

#[test]
fn non_parallel_model_centerline_is_the_angle_bisector() {
    // Horizontal x-axis and a 45° line through (0, 4): the intersection is
    // (-4, 0) and `normalize(u1 + u2)` is 22.5°.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 4.0, 0.0), p3(5.0, 9.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, CommandPayload::None).expect("non-parallel centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(entity_count(&app), 3);

    let entities = created(&app, &outcome);
    // min/max projections of all four endpoints onto the 22.5° bisector:
    // t_min = 4·cos22.5°, t_max = 14·cos22.5°.
    assert_model_created(
        &entities[0],
        p3(
            std::f64::consts::SQRT_2 - 2.0,
            std::f64::consts::SQRT_2,
            0.0,
        ),
        p3(7.949747468305833, 4.949747468305833, 0.0),
        1e-9,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 2);
}

#[test]
fn non_parallel_model_centerline_uses_the_same_extension_gap_semantics() {
    // Two perpendicular LINEs from the origin at 90°: bisector 45°, projected
    // span 10/√2 from (0, 0) to (5, 5).
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 10.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("base angle");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(5.0, 5.0, 0.0), 1e-9);

    // NET = EXTENSION - GAP = 1 - 0.5 = 0.5 moves both ends outward by 0.5
    // along the bisector: span 10/√2 + 1.
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, options_payload(1.0, 0.5)).expect("extension and gap");
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 1 and gap 0.5"
    );
    let entities = created(&app, &outcome);
    assert_model_created(
        &entities[0],
        p3(-0.3535533905932738, -0.3535533905932738, 0.0),
        p3(5.353553390593274, 5.353553390593274, 0.0),
        1e-9,
    );
    assert_eq!(undo_depth(&app), 2);

    // A gap consuming the whole maintained span refuses before writing.
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[1, 2]);
    let error = center_line(&mut app, &mut session, options_payload(0.0, 4.0))
        .expect_err("gap consumes the angle bisector");
    assert!(
        error.to_string().contains("centerline.degenerate"),
        "{error}"
    );
    assert_no_write(&app, before, count, depth);
}

#[test]
fn selection_order_and_direction_reversal_pick_the_ordered_bisector() {
    // Reversing selection order does not change `u1 + u2` or the geometry.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 10.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[2, 1]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("swapped order");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(5.0, 5.0, 0.0), 1e-9);

    // Reversing the second LINE's stored start→end direction swaps to the
    // other angle bisector: normalize((1,0) + (0,-1)) = 45° down-right.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 10.0, 0.0), p3(0.0, 0.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("reversed line");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(-5.0, 5.0, 0.0), p3(5.0, -5.0, 0.0), 1e-9);
}

#[test]
fn parallel_pairs_keep_the_old_midway_geometry_and_near_parallel_threshold() {
    // Parallel overlap (2, 8) -> midway y = 2, exactly the old behavior.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0), 1e-9);
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);

    // Anti-parallel second line: old sign flip yields the same midway LINE.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(8.0, 4.0, 0.0), p3(2.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("anti-parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0), 1e-9);

    // Collinear lines: old path keeps the projection overlap on line A.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(2.0, 0.0, 0.0), p3(8.0, 0.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("collinear");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(2.0, 0.0, 0.0), p3(8.0, 0.0, 0.0), 1e-9);

    // Within the old PARALLEL_TOLERANCE (|u1 × u2| = 1e-11): the pair stays on
    // the old midway path instead of becoming an angle bisector.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(10.0, 1e-10, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("near parallel");
    let entities = created(&app, &outcome);
    assert_model_created(&entities[0], p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), 1e-9);

    // Parallel lines with no overlapping projection still refuse by name.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(20.0, 4.0, 0.0), p3(30.0, 4.0, 0.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[1, 2]);
    let error = center_line(&mut app, &mut session, CommandPayload::None).expect_err("no overlap");
    assert!(
        error.to_string().contains("centerline.no_overlap"),
        "{error}"
    );
    assert_no_write(&app, before, count, depth);
}

#[test]
fn just_above_the_parallel_threshold_takes_a_finite_far_bisector() {
    // |u1 × u2| = 2e-9 > 1e-9: non-parallel, intersection at x = -5e9. The
    // bisector stays finite and tracks the midway y ≈ 5 across the endpoints.
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(
                2,
                p3(0.0, 10.0, 0.0),
                p3(10.0, 10.0 + 2e-8, 0.0),
                SpaceId::Model,
            ),
        ],
        SpaceId::Model,
    );
    select(&mut session, &[1, 2]);
    let outcome =
        center_line(&mut app, &mut session, CommandPayload::None).expect("far finite intersection");
    let entities = created(&app, &outcome);
    assert_eq!(outcome.objects.len(), 1);
    let SemanticGeometry::Line { start, end } = &entities[0].geometry else {
        panic!("expected a LINE");
    };
    assert!(start.x.is_finite() && start.y.is_finite() && start.z.is_finite());
    assert!(end.x.is_finite() && end.y.is_finite() && end.z.is_finite());
    // Cancellation at the 5e9 intersection leaves ~1e-6-scale error.
    assert_point(*start, p3(0.0, 5.0, 0.0), 1e-4);
    assert_point(*end, p3(10.0, 5.0, 0.0), 1e-4);
    let direction = cad_geometry::sub(*end, *start);
    let span = cad_geometry::length(direction);
    assert!((span - 10.0).abs() < 1e-4, "span {span}");
}

#[test]
fn angle_bisector_keeps_selection_and_degenerate_refusals() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 4.0, 0.0), p3(5.0, 9.0, 0.0), SpaceId::Model),
            paper_ent(3, p3(0.0, 20.0, 0.0), p3(10.0, 20.0, 0.0), SpaceId::Model),
            circle_ent(4, p3(5.0, 5.0, 0.0), 2.0, SpaceId::Model),
            paper_ent(5, p3(5.0, 5.0, 0.0), p3(5.0, 5.0, 0.0), SpaceId::Model),
            // Vertical in 3D, so its XY projection has no 2D direction.
            paper_ent(6, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 10.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    for (ids, code) in [
        (vec![1u128], "centerline.selection"),
        (vec![1, 2, 3], "centerline.selection"),
        (vec![1, 4], "centerline.unsupported"),
        (vec![1, 5], "centerline.degenerate"),
        (vec![1, 6], "centerline.degenerate"),
    ] {
        select(&mut session, &ids);
        let error = center_line(&mut app, &mut session, CommandPayload::None)
            .expect_err("refused centerline");
        let text = error.to_string();
        assert!(text.contains(code), "{ids:?}: expected {code}, got {text}");
    }
    assert_no_write(&app, before, count, depth);
}
