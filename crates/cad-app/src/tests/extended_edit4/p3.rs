#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn line(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}
pub(crate) fn insert(block: u128, transform: Transform3) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(block),
        transform,
        attributes: Vec::new(),
    }
}
pub(crate) fn part(
    id: u128,
    geometry: SemanticGeometry,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn drawing_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing_of(app).revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn model_count(app: &Application) -> usize {
    drawing_of(app).model_space().len()
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
}
pub(crate) fn run_payload(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(CommandId::Extended(ext), payload))
}
pub(crate) fn build(
    entities: Vec<DbEntity>,
    blocks: Vec<BlockDefinition>,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for block in blocks {
        b.insert_block(block).unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    (app, session)
}
#[test]
pub(crate) fn centermark_creates_two_crossing_lines_per_circle_and_undoes_once() {
    let (mut app, mut session) = build(
        vec![part(
            1,
            SemanticGeometry::Circle {
                center: p3(5.0, 5.0, 2.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            LayerId(0),
            SpaceId::Model,
            "AcDbCircle",
            0,
        )],
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1]);

    let outcome = run(&mut app, &mut session, ExtendedCommandId::CenterMark).unwrap();

    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(model_count(&app), 3, "two marks plus the source circle");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");
    let lines: Vec<_> = drawing_of(&app)
        .model_space()
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .map(|entity| entity.geometry.clone())
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(lines.contains(&line(p3(4.0, 5.0, 2.0), p3(6.0, 5.0, 2.0))));
    assert!(lines.contains(&line(p3(5.0, 4.0, 2.0), p3(5.0, 6.0, 2.0))));
}
#[test]
pub(crate) fn centermark_refuses_a_non_circle_selection_by_name_and_writes_nothing() {
    let (mut app, mut session) = build(
        vec![part(
            1,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbLine",
            0,
        )],
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1]);
    let error = run(&mut app, &mut session, ExtendedCommandId::CenterMark).unwrap_err();
    assert!(error.to_string().contains("centermark.unsupported"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(model_count(&app), 1);
}
#[test]
pub(crate) fn centerline_creates_one_midway_line_spanning_the_overlap() {
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::CenterLine).unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(undo_depth(&app), 1);
    let created = drawing_of(&app)
        .entity(EntityId(outcome.objects[0].0))
        .unwrap();
    assert_eq!(created.geometry, line(p3(2.0, 2.0, 0.0), p3(8.0, 2.0, 0.0)));
}
#[test]
pub(crate) fn centerline_creates_the_angle_bisector_for_non_parallel_lines() {
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(0.0, 4.0, 0.0), p3(5.0, 9.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::CenterLine).unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(undo_depth(&app), 1);
    let created = drawing_of(&app)
        .entity(EntityId(outcome.objects[0].0))
        .unwrap();
    // Horizontal x-axis and the 45° line through (0, 4): intersection
    // (-4, 0), bisector 22.5°, four-endpoint projection span
    // [4·cos22.5°, 14·cos22.5°].
    let SemanticGeometry::Line { start, end } = &created.geometry else {
        panic!("CENTERLINE must write a LINE");
    };
    for (actual, expected) in [
        (start.x, std::f64::consts::SQRT_2 - 2.0),
        (start.y, std::f64::consts::SQRT_2),
        (end.x, 7.949747468305833),
        (end.y, 4.949747468305833),
    ] {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "got {actual}, expected {expected}"
        );
    }
    assert_eq!(start.z, 0.0);
    assert_eq!(end.z, 0.0);
}
#[test]
pub(crate) fn centermark_arm_and_centerline_extension_gap_options_apply() {
    // CENTERMARK with an absolute arm.
    let (mut app, mut session) = build(
        vec![part(
            1,
            SemanticGeometry::Circle {
                center: p3(2.0, 3.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            LayerId(0),
            SpaceId::Model,
            "AcDbCircle",
            0,
        )],
        Vec::new(),
    );
    select(&mut session, &[1]);
    let outcome = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterMark,
        CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
            arm: Some(crate::CenterArm::Absolute(3.0)),
            slot: None,
        })),
    )
    .unwrap();
    let lines: Vec<_> = outcome
        .objects
        .iter()
        .map(|object| {
            drawing_of(&app)
                .entity(EntityId(object.0))
                .unwrap()
                .geometry
                .clone()
        })
        .collect();
    assert!(lines.contains(&line(p3(-1.0, 3.0, 0.0), p3(5.0, 3.0, 0.0))));
    assert!(lines.contains(&line(p3(2.0, 0.0, 0.0), p3(2.0, 6.0, 0.0))));

    // CENTERMARK with a radius factor.
    let (mut app, mut session) = build(
        vec![part(
            1,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            LayerId(0),
            SpaceId::Model,
            "AcDbCircle",
            0,
        )],
        Vec::new(),
    );
    select(&mut session, &[1]);
    let outcome = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterMark,
        CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
            arm: Some(crate::CenterArm::Factor(0.25)),
            slot: None,
        })),
    )
    .unwrap();
    let lines: Vec<_> = outcome
        .objects
        .iter()
        .map(|object| {
            drawing_of(&app)
                .entity(EntityId(object.0))
                .unwrap()
                .geometry
                .clone()
        })
        .collect();
    assert!(lines.contains(&line(p3(-2.5, 0.0, 0.0), p3(2.5, 0.0, 0.0))));

    // CENTERLINE EXTENSION 1 GAP 0.5: the overlap (2,8) grows by 0.5 at each end.
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2]);
    let outcome = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterLine,
        CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
            extension: 1.0,
            gap: 0.5,
        })),
    )
    .unwrap();
    let created = drawing_of(&app)
        .entity(EntityId(outcome.objects[0].0))
        .unwrap();
    assert_eq!(created.geometry, line(p3(1.5, 2.0, 0.0), p3(8.5, 2.0, 0.0)));
}
