#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const GROUP_LINE_A: u128 = 901;
pub(crate) const GROUP_LINE_B: u128 = 902;
pub(crate) const GROUP_TEXT: u128 = 903;
pub(crate) const GROUP_HATCH: u128 = 904;
pub(crate) const GROUP_CIRCLE: u128 = 905;
pub(crate) const GROUP_RING: u128 = 906;
pub(crate) const GROUP_OPEN: u128 = 907;
pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn text(id: u128, text: &str, height: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Text {
            text: text.to_string(),
            position: point(0.0, 0.0),
            style: StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        0,
    )
}
pub(crate) fn square_ring(min: f64, max: f64) -> Vec<[f64; 2]> {
    vec![[min, min], [max, min], [max, max], [min, max]]
}
pub(crate) fn hatch(square: f64) -> SemanticGeometry {
    HatchGeometry::new(
        vec![HatchLoop::new(
            square_ring(0.0, square),
            vec![0.0; 4],
            HatchLoopFlags(HatchLoopFlags::POLYLINE),
        )],
        HatchPlane::new(p3(0.0, 0.0, 1.0), 0.0),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .map(|hatch| SemanticGeometry::Hatch(Box::new(hatch)))
    .expect("fixture hatch")
}
pub(crate) fn annot_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        GROUP_LINE_A,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        GROUP_LINE_B,
        SemanticGeometry::Line {
            start: point(0.0, 10.0),
            end: point(10.0, 10.0),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(text(GROUP_TEXT, "ABCD", 2.0)).unwrap();
    b.insert_entity(ent(GROUP_HATCH, hatch(10.0), 3)).unwrap();
    b.insert_entity(ent(
        GROUP_CIRCLE,
        SemanticGeometry::Circle {
            center: point(2.0, 2.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
        },
        4,
    ))
    .unwrap();
    b.insert_entity(ent(
        GROUP_RING,
        SemanticGeometry::Polyline {
            points: square_ring(6.0, 8.0)
                .into_iter()
                .map(|point| p3(point[0], point[1], 0.0))
                .collect(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        5,
    ))
    .unwrap();
    b.insert_entity(ent(
        GROUP_OPEN,
        SemanticGeometry::Polyline {
            points: vec![p3(20.0, 0.0, 0.0), p3(21.0, 0.0, 0.0), p3(21.0, 1.0, 0.0)],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        6,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().copied().map(ref_of));
}
pub(crate) fn annotation(payload: AnnotationBatchPayload) -> CommandPayload {
    CommandPayload::Annotation(Box::new(payload))
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn leader_payload(arrow: Point3, landing: Point3, text: &str) -> CommandPayload {
    annotation(AnnotationBatchPayload::Leader(LeaderCommand {
        arrow,
        landing,
        text: text.to_string(),
        content: None,
        arrowhead: None,
        max_points: None,
    }))
}
pub(crate) fn leader_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::MultiLeader(_)))
        .count()
}
#[test]
pub(crate) fn qleader_and_leader_create_one_multileader_in_one_undo_step() {
    let (mut app, mut session) = annot_app();
    let arrow = p3(0.0, 0.0, 0.0);
    let landing = p3(10.0, 2.0, 0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::QLeader,
        leader_payload(arrow, landing, "Note"),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1);
    assert_eq!(leader_count(&app), 1);
    assert_eq!(undo_depth(&app), 1);
    let created = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(out.objects[0].0))
        .unwrap();
    assert!(
        matches!(created.geometry, SemanticGeometry::MultiLeader(_)),
        "QLEADER must create a MULTILEADER"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(leader_count(&app), 0);
    assert_eq!(undo_depth(&app), 0);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::Leader,
        leader_payload(arrow, landing, "Second"),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1);
    assert_eq!(leader_count(&app), 1);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn textfit_changes_only_the_width_factor_under_the_estimate() {
    let (mut app, mut session) = annot_app();
    select(&mut session, &[GROUP_TEXT]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::TextFit,
        annotation(AnnotationBatchPayload::TextFit(TextFitCommand {
            target_width: 12.0,
        })),
    )
    .unwrap();
    assert_eq!(out.objects, vec![ObjectId(GROUP_TEXT)]);
    assert_eq!(undo_depth(&app), 1);
    let stored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(GROUP_TEXT))
        .unwrap();
    let SemanticGeometry::Text {
        height,
        width_factor,
        text,
        position,
        rotation,
        ..
    } = &stored.geometry
    else {
        panic!("expected text");
    };
    assert_eq!(*height, 2.0, "the glyph height is unchanged");
    assert_eq!(*width_factor, 1.5, "12 / (height 2 × 4 characters)");
    assert_eq!(text, "ABCD");
    assert_eq!(*position, point(0.0, 0.0));
    assert_eq!(*rotation, 0.0);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let restored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(GROUP_TEXT))
        .unwrap();
    let SemanticGeometry::Text {
        height,
        width_factor,
        ..
    } = &restored.geometry
    else {
        panic!("expected text");
    };
    assert_eq!(*height, 2.0);
    assert_eq!(*width_factor, 1.0, "undo restores the stored width factor");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn textfit_refuses_bad_width_empty_selection_and_non_text() {
    let (mut app, mut session) = annot_app();
    select(&mut session, &[GROUP_TEXT]);
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::TextFit,
            annotation(AnnotationBatchPayload::TextFit(TextFitCommand {
                target_width: width,
            })),
        )
        .unwrap_err();
        assert!(format!("{error}").contains("textfit.bad_width"), "{error}");
    }
    session.selection.clear();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextFit,
        annotation(AnnotationBatchPayload::TextFit(TextFitCommand {
            target_width: 12.0,
        })),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("textfit.selection"), "{error}");

    select(&mut session, &[GROUP_LINE_A]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextFit,
        annotation(AnnotationBatchPayload::TextFit(TextFitCommand {
            target_width: 12.0,
        })),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("textfit.not_text"), "{error}");
    assert_eq!(undo_depth(&app), 0);
}
pub(crate) fn hatch_loops(app: &Application) -> usize {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(GROUP_HATCH))
        .unwrap();
    match &entity.geometry {
        SemanticGeometry::Hatch(hatch) => hatch.loops().len(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}
#[test]
pub(crate) fn hatch_set_boundary_rebuilds_loops_in_one_transaction() {
    let (mut app, mut session) = annot_app();
    assert_eq!(hatch_loops(&app), 1);
    select(&mut session, &[GROUP_HATCH, GROUP_CIRCLE, GROUP_RING]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::HatchSetBoundary,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.objects, vec![ObjectId(GROUP_HATCH)]);
    assert_eq!(hatch_loops(&app), 2, "circle + closed polyline");
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(hatch_loops(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
