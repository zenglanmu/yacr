#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}
/// One straight-line MULTILEADER with text content: one root, one line with an
/// arrow vertex and a dogleg vertex, and the text at `text_position`.
pub(crate) fn leader(
    id: u128,
    text: &str,
    text_position: Point3,
    arrow: Point3,
    dogleg: Point3,
) -> DbEntity {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 1.0,
            landing_gap: 0.1,
            arrowhead_size: 0.5,
            text_height: 0.2,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: "Standard".into(),
        override_mask: 0,
        content: MLeaderContent::Text,
        text: MLeaderText {
            string: text.into(),
            location: text_position,
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: text_position,
            dogleg_vector: p3(1.0, 0.0, 0.0),
            dogleg_length: 1.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![arrow, dogleg],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbMultiLeader".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::MultiLeader(Box::new(geometry)),
        draw_order: id as i64,
    }
}
/// A drawing with layers 0/WALLS and the given entities.
pub(crate) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
/// A drawing with layers 0/WALLS, paper layout 1 (no viewports) and the given
/// entities.
pub(crate) fn app_with_paper_layout(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![],
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn model_entities(app: &Application) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .into_iter()
        .cloned()
        .collect()
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(CommandId::Extended(ext), payload))
}
pub(crate) fn segment(geometry: &SemanticGeometry) -> (Point3, Point3) {
    match geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a LINE, got {other:?}"),
    }
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn has_segment(entities: &[DbEntity], start: Point3, end: Point3) -> bool {
    entities.iter().any(|entity| {
        let (s, e) = segment(&entity.geometry);
        approx(s.x, start.x) && approx(s.y, start.y) && approx(e.x, end.x) && approx(e.y, end.y)
    })
}
pub(crate) fn leader_of(entity: &DbEntity) -> &MultiLeaderGeometry {
    match &entity.geometry {
        SemanticGeometry::MultiLeader(leader) => leader,
        other => panic!("expected a MULTILEADER, got {other:?}"),
    }
}
pub(crate) fn mledit_payload(
    mode: MlEditMode,
    first: Point3,
    second: Option<Point3>,
) -> CommandPayload {
    CommandPayload::MlEdit(Box::new(MlEditCommand {
        mode,
        first,
        second,
    }))
}

// ---------------------------------------------------------------------------
// MLEDIT / -MLEDIT
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn mledit_close_trims_and_extends_two_lines_to_their_intersection() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        line(2, p3(2.0, -2.0, 0.0), p3(2.0, -1.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(MlEditMode::Closed, p3(2.0, 0.0, 0.0), None),
    )
    .expect("MLEDIT CLOSED is admitted");
    assert!(outcome.changes.is_some(), "MLEDIT writes one transaction");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mledit.applied"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mledit.residual"));
    let entities = model_entities(&app);
    assert_eq!(entities.len(), 2);
    // Line 1 keeps its far end and its nearest end moved onto (2, 0).
    assert!(has_segment(&entities, p3(2.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)));
    // Line 2 was extended to the intersection.
    assert!(has_segment(
        &entities,
        p3(2.0, -2.0, 0.0),
        p3(2.0, 0.0, 0.0)
    ));
}
#[test]
pub(crate) fn mledit_close_is_a_named_no_op_when_the_lines_already_meet() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        line(2, p3(2.0, -1.0, 0.0), p3(2.0, 0.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(MlEditMode::Merge, p3(2.0, 0.0, 0.0), None),
    )
    .expect("the no-op report is admitted");
    assert!(outcome.changes.is_none(), "no transaction for a no-op");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mledit.unchanged"));
}
#[test]
pub(crate) fn mledit_cleanup_refuses_parallel_lines() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        line(2, p3(0.0, 1.0, 0.0), p3(5.0, 1.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(MlEditMode::Cross, p3(2.0, 0.0, 0.0), None),
    )
    .expect_err("parallel lines have no intersection");
    assert!(error.to_string().contains("mledit.parallel"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn mledit_open_splits_both_lines_at_the_crossing() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        line(2, p3(2.0, -2.0, 0.0), p3(2.0, 2.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::DashMlEdit,
        mledit_payload(MlEditMode::Open, p3(2.0, 0.0, 0.0), None),
    )
    .expect("-MLEDIT OPEN is admitted");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    let entities = model_entities(&app);
    assert_eq!(entities.len(), 4);
    for (start, end) in [
        (p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        (p3(2.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        (p3(2.0, -2.0, 0.0), p3(2.0, 0.0, 0.0)),
        (p3(2.0, 0.0, 0.0), p3(2.0, 2.0, 0.0)),
    ] {
        assert!(
            has_segment(&entities, start, end),
            "missing {start:?}->{end:?}"
        );
    }
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mledit.residual"));
}
#[test]
pub(crate) fn mledit_break_removes_the_band_from_two_parallel_lines() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        line(2, p3(0.0, 2.0, 0.0), p3(10.0, 2.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(
            MlEditMode::Break,
            p3(4.0, 0.0, 0.0),
            Some(p3(6.0, 0.0, 0.0)),
        ),
    )
    .expect("MLEDIT BREAK is admitted");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    let entities = model_entities(&app);
    assert_eq!(entities.len(), 4);
    for (start, end) in [
        (p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        (p3(6.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 2.0, 0.0), p3(4.0, 2.0, 0.0)),
        (p3(6.0, 2.0, 0.0), p3(10.0, 2.0, 0.0)),
    ] {
        assert!(
            has_segment(&entities, start, end),
            "missing {start:?}->{end:?}"
        );
    }
}
#[test]
pub(crate) fn mledit_break_refuses_non_parallel_lines_and_a_band_outside_them() {
    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        line(2, p3(0.0, 2.0, 0.0), p3(10.0, 4.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(
            MlEditMode::Break,
            p3(4.0, 0.0, 0.0),
            Some(p3(6.0, 0.0, 0.0)),
        ),
    )
    .expect_err("non-parallel lines have no common band");
    assert!(
        error.to_string().contains("mledit.break_parallel"),
        "{error}"
    );

    let (mut app, mut session) = app_with(vec![
        line(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        line(2, p3(0.0, 2.0, 0.0), p3(10.0, 2.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(
            MlEditMode::Break,
            p3(12.0, 0.0, 0.0),
            Some(p3(14.0, 0.0, 0.0)),
        ),
    )
    .expect_err("the band is outside both lines");
    assert!(error.to_string().contains("mledit.break_range"), "{error}");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn mledit_refuses_a_selection_that_is_not_exactly_two_lines() {
    let (mut app, mut session) = app_with(vec![line(1, p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0))]);
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(MlEditMode::Tee, p3(2.0, 0.0, 0.0), None),
    )
    .expect_err("one line is not enough");
    assert!(error.to_string().contains("mledit.selection"), "{error}");
}
#[test]
pub(crate) fn mledit_refuses_a_stored_acdbmline_compound() {
    let mut compound = line(9, p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0));
    compound.object.type_key = "AcDbMline".into();
    compound.geometry = SemanticGeometry::Compound(vec![SemanticGeometry::Line {
        start: p3(0.0, 0.5, 0.0),
        end: p3(5.0, 0.5, 0.0),
    }]);
    let (mut app, mut session) = app_with(vec![
        compound,
        line(2, p3(2.0, -2.0, 0.0), p3(2.0, 2.0, 0.0)),
    ]);
    select(&mut session, &[9, 2]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MlEdit,
        mledit_payload(MlEditMode::Cross, p3(2.0, 0.0, 0.0), None),
    )
    .expect_err("the AcDbMline compound has no editable model");
    assert!(
        error.to_string().contains("mledit.acdbmline_model"),
        "{error}"
    );
}

// ---------------------------------------------------------------------------
// MLEADERALIGN
// ---------------------------------------------------------------------------
