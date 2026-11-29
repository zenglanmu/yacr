#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn ent(id: u128, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}
/// A fresh application whose document holds exactly `entities` (layer 0).
pub(crate) fn app_with_entities(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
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
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn select(app: &mut Application, session: &mut SessionState, entities: &[u128]) {
    execute(
        app,
        session,
        CommandId::Select,
        CommandPayload::Selection(entities.iter().copied().map(ref_of).collect()),
    )
    .unwrap();
}
pub(crate) fn cloud_payload(options: RevisionCloudOptions) -> CommandPayload {
    CommandPayload::Annotation(Box::new(AnnotationBatchPayload::Utility(Box::new(
        UtilityPayload::RevisionCloud(options),
    ))))
}
pub(crate) fn object_payload() -> CommandPayload {
    cloud_payload(RevisionCloudOptions {
        mode: RevisionCloudMode::Object,
        arc_length: None,
    })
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
pub(crate) fn stored_polyline(app: &Application, entity: u128) -> (Vec<Point3>, Vec<f64>, bool) {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(entity))
        .unwrap_or_else(|| panic!("entity {entity} must exist"))
        .geometry
    {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points.clone(), bulges.clone(), *closed),
        other => panic!("expected an LWPOLYLINE, got {other:?}"),
    }
}
/// The message of a named refusal (`InvalidInput` or `Unsupported`).
pub(crate) fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}
pub(crate) fn state(app: &Application) -> (Revision, usize) {
    (revision(app), undo_depth(app))
}
pub(crate) fn assert_untouched(app: &Application, before: (Revision, usize)) {
    assert_eq!(revision(app), before.0, "a refusal bumps no revision");
    assert_eq!(undo_depth(app), before.1, "a refusal records no undo entry");
}
pub(crate) fn assert_chord(points: &[Point3], closed: bool, chord: f64) {
    let segments = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    for index in 0..segments {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let length = (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z);
        assert!(
            (length - chord).abs() <= chord * 1e-6 + 1e-9,
            "segment {index} has chord {length}, expected {chord}"
        );
    }
}
#[test]
pub(crate) fn revcloud_object_uses_the_explicit_chord_and_undo_restores_the_source() {
    let (mut app, mut session) = application_with_document();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .expect("RECTANG creates the fixture polyline");
    let entity = created.objects[0].0;
    select(&mut app, &mut session, &[entity]);
    let before = state(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Object,
            arc_length: Some(1.0),
        }),
    )
    .expect("REVCLOUD converts the closed rectangle");

    assert_eq!(outcome.objects, vec![ObjectId(entity)]);
    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 1);
    assert_eq!(revision(&app).0, before.0 .0 + 1);
    assert_eq!(undo_depth(&app), before.1 + 1);
    assert_eq!(outcome.diagnostics[0].code, "revcloud.applied");
    assert!(outcome.diagnostics[0].message.is_ascii());

    let (points, bulges, closed) = stored_polyline(&app, entity);
    assert!(closed, "the rectangle stays closed");
    assert_eq!(points.len(), 14, "perimeter 14 / chord 1 = 14 arcs");
    assert_chord(&points, true, 1.0);
    assert_eq!(bulges.len(), points.len());
    for bulge in &bulges {
        assert!((bulge.abs() - 0.5).abs() < 1e-12);
        assert!(*bulge > 0.0, "a CCW ring bulges outward: {bulge}");
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (restored, restored_bulges, restored_closed) = stored_polyline(&app, entity);
    assert!(restored_closed);
    assert_eq!(
        restored,
        vec![
            point(0.0, 0.0),
            point(4.0, 0.0),
            point(4.0, 3.0),
            point(0.0, 3.0),
        ]
    );
    assert_eq!(restored_bulges, vec![0.0; 4]);
}
#[test]
pub(crate) fn revcloud_default_arc_length_uses_the_session_revcloud_token() {
    // AutoCAD's precedence: no explicit `Arc Length` on the command, so the
    // stored `REVCLOUDPROPERTIES` token (default 15, set to 0.5 here so the
    // 4x3 rectangle resolves to 28 arcs) supplies the chord.
    let (mut app, mut session) = application_with_document();
    session.drafting_extras.set_revcloud_arc_length(0.5);
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        object_payload(),
    )
    .expect("the bare Object form reads the session arc-length token");
    let (points, _, closed) = stored_polyline(&app, created.objects[0].0);
    let chord: f64 = 0.5;
    assert!(closed);
    assert_eq!(points.len(), (14.0 / chord).ceil() as usize);
    assert_chord(&points, true, chord);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("session REVCLOUDPROPERTIES arc-length token"),
        "the diagnostic names the token as the chord source: {}",
        outcome.diagnostics[0].message
    );
}
#[test]
pub(crate) fn typed_revcloud_properties_set_changes_the_produced_arc_length() {
    // The typed `REVCLOUDPROPERTIES <length>` form writes the same session token
    // the bare Object form reads; this pins the consumer end to end: a typed set
    // of 1.0 makes the 4x3 rectangle resolve to 14 unit-chord arcs.
    let (mut app, mut session) = application_with_document();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::RevCloudProperties),
        CommandPayload::LayerWalk(vec!["1.0".into()]),
    )
    .expect("a positive REVCLOUDPROPERTIES value is admitted");
    assert_eq!(session.drafting_extras.revcloud_arc_length(), 1.0);

    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        object_payload(),
    )
    .expect("the bare Object form reads the typed session token");
    let (points, _, closed) = stored_polyline(&app, created.objects[0].0);
    assert!(closed);
    assert_eq!(points.len(), 14, "14-unit perimeter at a 1.0 chord");
    assert_chord(&points, true, 1.0);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("session REVCLOUDPROPERTIES arc-length token"),
        "the diagnostic names the token as the chord source: {}",
        outcome.diagnostics[0].message
    );
}
#[test]
pub(crate) fn revcloud_explicit_arc_length_overrides_the_session_token() {
    let (mut app, mut session) = application_with_document();
    session.drafting_extras.set_revcloud_arc_length(0.5);
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Object,
            arc_length: Some(1.0),
        }),
    )
    .expect("the payload Arc Length wins over the stored token");
    let (points, _, _) = stored_polyline(&app, created.objects[0].0);
    assert_chord(&points, true, 1.0);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("explicit Arc Length"),
        "the diagnostic names the payload as the chord source: {}",
        outcome.diagnostics[0].message
    );
}
#[test]
pub(crate) fn revcloud_unusable_session_token_falls_back_to_five_percent_of_the_diagonal() {
    // A zero token cannot name an arc length; the declared surrogate applies and
    // the diagnostic says so instead of silently using 0.
    let (mut app, mut session) = application_with_document();
    session.drafting_extras.set_revcloud_arc_length(0.0);
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        object_payload(),
    )
    .expect("an unusable token falls back to the path diagonal");
    let (points, _, closed) = stored_polyline(&app, created.objects[0].0);
    let diagonal: f64 = 5.0;
    let chord: f64 = diagonal * 0.05;
    assert!(closed);
    assert_eq!(points.len(), (14.0 / chord).ceil() as usize);
    assert_chord(&points, true, chord);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("5% of the path diagonal"),
        "the diagnostic names the surrogate: {}",
        outcome.diagnostics[0].message
    );
}
#[test]
pub(crate) fn revcloud_object_converts_a_circle_and_accepts_an_open_polyline() {
    let circle = ent(
        1,
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
        },
    );
    let open = ent(
        2,
        SemanticGeometry::Polyline {
            points: vec![point(10.0, 0.0), point(13.0, 0.0), point(13.0, 3.0)],
            bulges: vec![0.0; 3],
            closed: false,
            width: 0.0,
        },
    );
    let (mut app, mut session) = app_with_entities(vec![circle, open]);

    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Object,
            arc_length: Some(1.0),
        }),
    )
    .expect("a circle is converted");
    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(closed);
    assert_eq!(
        points.len(),
        (std::f64::consts::TAU * 2.0 / 1.0).ceil() as usize
    );
    assert!(bulges.iter().all(|bulge| *bulge > 0.0));

    select(&mut app, &mut session, &[2]);
    execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Object,
            arc_length: Some(1.0),
        }),
    )
    .expect("an open polyline becomes an open cloud");
    let (_, _, closed) = stored_polyline(&app, 2);
    assert!(!closed, "an open source path stays open");
}
