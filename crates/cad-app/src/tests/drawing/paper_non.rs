
#[test]
fn paper_non_parallel_centerline_matches_the_model_geometry_and_paper_rules() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(
                1,
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                SpaceId::Paper(LayoutId(1)),
            ),
            paper_ent(
                2,
                p3(0.0, 4.0, 0.0),
                p3(5.0, 9.0, 0.0),
                SpaceId::Paper(LayoutId(1)),
            ),
        ],
        SpaceId::Paper(LayoutId(1)),
    );
    let before = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None).expect("paper angle");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(entity_count(&app), 3);
    let entities = created(&app, &outcome);
    assert_paper_created(
        &entities[0],
        LayoutId(1),
        p3(
            std::f64::consts::SQRT_2 - 2.0,
            std::f64::consts::SQRT_2,
            0.0,
        ),
        p3(7.949747468305833, 4.949747468305833, 0.0),
    );

    // The options are paper mm on the same bisector.
    select(&mut session, &[1, 2]);
    let outcome = center_line(&mut app, &mut session, options_payload(1.0, 0.5))
        .expect("paper angle options");
    let entities = created(&app, &outcome);
    let direction = p3(0.9238795325112867, 0.3826834323650898, 0.0);
    assert_paper_created(
        &entities[0],
        LayoutId(1),
        p3(
            std::f64::consts::SQRT_2 - 2.0 - 0.5 * direction.x,
            std::f64::consts::SQRT_2 - 0.5 * direction.y,
            0.0,
        ),
        p3(
            7.949747468305833 + 0.5 * direction.x,
            4.949747468305833 + 0.5 * direction.y,
            0.0,
        ),
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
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

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn copy_line(
    app: &Application,
    layer: LayerId,
    pick: impl Fn(&DbEntity) -> bool,
) -> (u128, Point3, Point3) {
    let entity = drawing(app)
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model && pick(entity))
        .unwrap_or_else(|| panic!("missing copy on layer {}", layer.0));
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("copy is a LINE: {entity:?}");
    };
    (entity.id.0, *start, *end)
}

#[test]
fn front_copy_non_parallel_lines_write_the_paper_angle_bisector() {
    let (mut app, mut session) = fixture(
        vec![
            paper_ent(1, p3(0.0, 0.0, 10.0), p3(100.0, 0.0, 10.0), SpaceId::Model),
            paper_ent(2, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 50.0), SpaceId::Model),
        ],
        SpaceId::Model,
    );
    execute(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("MAKEDRAWING");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .expect("DRAWVIEW FRONT");

    let front = layer_id(&app, "VIEW_FRONT");
    let (x_copy, x_start, x_end) = copy_line(&app, front, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.y - 10.0).abs() <= 1e-9 && (end.y - 10.0).abs() <= 1e-9
        )
    });
    let (z_copy, z_start, z_end) = copy_line(&app, front, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.x - end.x).abs() <= 1e-9 && (start.y - end.y).abs() > 1.0
        )
    });
    // FRONT: paper x = model x, paper y = model z; stored endpoint order is
    // kept, so the copies are (0,10)→(100,10) and (0,0)→(0,50).
    assert_point(x_start, p3(0.0, 10.0, 0.0), 1e-9);
    assert_point(x_end, p3(100.0, 10.0, 0.0), 1e-9);
    assert_point(z_start, p3(0.0, 0.0, 0.0), 1e-9);
    assert_point(z_end, p3(0.0, 50.0, 0.0), 1e-9);

    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a paper sheet: {other:?}"),
    };
    let row = drawing(&app).layout(layout).expect("layout").clone();
    let transform = match cad_representation::layout::viewport_transform(&row.viewports[1]) {
        cad_representation::layout::ViewportState::Supported(transform) => transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("FRONT viewport must be supported: {}", reason.message)
        }
    };
    let copy_a_before = drawing(&app).entity(EntityId(x_copy)).unwrap().clone();
    let copy_b_before = drawing(&app).entity(EntityId(z_copy)).unwrap().clone();

    let before = revision(&app);
    let count = entity_count(&app);
    let depth = undo_depth(&app);
    select(&mut session, &[x_copy, z_copy]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None)
        .expect("non-parallel copy centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(outcome.diagnostics[0].message, CENTERLINE_MESSAGE);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), depth + 1);
    assert_eq!(entity_count(&app), count + 1);

    // Copy coords: P = (0, 10), bis = 45°, endpoint projections min = -10/√2
    // and max = 100/√2, so the copy-space LINE runs (-5, 5) → (50, 60); the
    // viewport then maps it to paper.
    let raw_start = transform.model_to_paper(p3(-5.0, 5.0, 0.0));
    let raw_end = transform.model_to_paper(p3(50.0, 60.0, 0.0));
    let expected_start = p3(raw_start.x, raw_start.y, 0.0);
    let expected_end = p3(raw_end.x, raw_end.y, 0.0);
    let entities = created(&app, &outcome);
    assert_paper_created(&entities[0], layout, expected_start, expected_end);

    // The copy rows themselves stay untouched.
    assert_eq!(
        drawing(&app).entity(EntityId(x_copy)).unwrap().geometry,
        copy_a_before.geometry
    );
    assert_eq!(
        drawing(&app).entity(EntityId(z_copy)).unwrap().geometry,
        copy_b_before.geometry
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), count);
    assert_eq!(undo_depth(&app), depth);
}
