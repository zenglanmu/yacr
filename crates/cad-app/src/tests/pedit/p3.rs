#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn ent(id: u128, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(7),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn build(entities: Vec<DbEntity>, mode: AppMode) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    // The paper-space refusal fixture needs a real layout row to attach to.
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(2),
            name: "Paper".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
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
    (app, SessionState::new(DocumentId(1), mode))
}
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(session: &mut SessionState, entities: &[u128]) {
    session
        .selection
        .replace(entities.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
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
pub(crate) fn entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity must exist")
}
pub(crate) fn geometry(app: &Application, id: u128) -> SemanticGeometry {
    entity(app, id).geometry
}
pub(crate) fn pedit(
    app: &mut Application,
    session: &mut SessionState,
    option: PeditOption,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Pedit, CommandPayload::PeditOption(option)),
    )
}
pub(crate) fn pedit_edit(
    app: &mut Application,
    session: &mut SessionState,
    option: PeditEditOption,
) -> CadResult<CommandOutcome> {
    pedit_edit_with(app, session, option, false)
}
pub(crate) fn pedit_edit_with(
    app: &mut Application,
    session: &mut SessionState,
    option: PeditEditOption,
    convert: bool,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Pedit,
            CommandPayload::PeditEdit(PeditEditCommand { option, convert }),
        ),
    )
}
/// One straight segment piece: `[start, end]` with a zero bulge.
pub(crate) fn straight_piece(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![start, end],
        bulges: vec![0.0],
        closed: false,
        width: 0.0,
    }
}
/// Rotate a planar direction by `angle` (radians).
pub(crate) fn rotate(direction: (f64, f64), angle: f64) -> (f64, f64) {
    (
        direction.0 * angle.cos() - direction.1 * angle.sin(),
        direction.0 * angle.sin() + direction.1 * angle.cos(),
    )
}
pub(crate) fn chord_direction(a: Point3, b: Point3) -> (f64, f64) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = dx.hypot(dy);
    (dx / len, dy / len)
}
/// Three vertices, two bulged segments; the per-vertex storage shape includes
/// the trailing bulge that describes no segment.
pub(crate) fn open_bulged() -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(4.0, 4.0, 0.0)],
        bulges: vec![0.75, -0.5, 0.25],
        closed: false,
        width: 0.0,
    }
}
pub(crate) fn closed_bulged() -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![
            p3(0.0, 0.0, 0.0),
            p3(4.0, 0.0, 0.0),
            p3(4.0, 4.0, 0.0),
            p3(0.0, 4.0, 0.0),
        ],
        bulges: vec![0.5, -0.25, 0.75, -0.125],
        closed: true,
        width: 0.0,
    }
}
pub(crate) fn open_two_vertices() -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)],
        bulges: vec![0.0, 0.0],
        closed: false,
        width: 0.0,
    }
}
pub(crate) fn line() -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(0.0, 0.0, 0.0),
        end: p3(10.0, 0.0, 0.0),
    }
}
/// The arc midpoint of every real segment of a bulged polyline.
pub(crate) fn segment_midpoints(geometry: &SemanticGeometry) -> Vec<Point3> {
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = geometry
    else {
        panic!("expected a polyline");
    };
    let n = points.len();
    let segments = if *closed { n } else { n - 1 };
    (0..segments)
        .map(|i| {
            let a = points[i];
            let b = points[(i + 1) % n];
            let arc = bulge_arc_geometry(a, b, bulges[i], p3(0.0, 0.0, 1.0))
                .expect("bulged segment must produce an arc");
            let SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } = arc
            else {
                panic!("expected an arc");
            };
            let (ax, ay, _) = arbitrary_axis(normal);
            let angle = start + sweep * 0.5;
            Point3 {
                x: center.x + ax.x * radius * angle.cos() + ay.x * radius * angle.sin(),
                y: center.y + ax.y * radius * angle.cos() + ay.y * radius * angle.sin(),
                z: center.z + ax.z * radius * angle.cos() + ay.z * radius * angle.sin(),
            }
        })
        .collect()
}
pub(crate) fn assert_point_close(actual: Point3, expected: Point3, context: &str) {
    let drift = ((actual.x - expected.x).powi(2)
        + (actual.y - expected.y).powi(2)
        + (actual.z - expected.z).powi(2))
    .sqrt();
    assert!(drift <= 1e-9, "{context}: {actual:?} vs {expected:?}");
}
pub(crate) fn assert_invalid(error: CadError, code: &str) {
    match error {
        CadError::InvalidInput(message) => assert!(
            message.starts_with(code),
            "expected refusal starting with {code}, got {message}"
        ),
        other => panic!("expected InvalidInput {code}, got {other:?}"),
    }
}
pub(crate) fn assert_unsupported(error: CadError, code: &str) {
    match error {
        CadError::Unsupported(message) => assert!(
            message.starts_with(code),
            "expected Unsupported starting with {code}, got {message}"
        ),
        other => panic!("expected Unsupported {code}, got {other:?}"),
    }
}
/// Every refusal must leave the drawing and its history untouched.
pub(crate) fn assert_wrote_nothing(app: &Application, before_revision: Revision) {
    assert_eq!(
        revision(app),
        before_revision,
        "a refusal bumped the revision"
    );
    assert_eq!(undo_depth(app), 0, "a refusal recorded an undo entry");
}

// --- CLOSE -------------------------------------------------------------------
#[test]
pub(crate) fn close_flips_an_open_polyline_in_one_undo_and_preserves_everything_else() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 42)], AppMode::Work);
    select(&mut session, &[1]);
    let before = entity(&app, 1);
    let rev = revision(&app);

    let outcome = pedit(&mut app, &mut session, PeditOption::Close).expect("CLOSE must succeed");
    assert_eq!(outcome.diagnostics[0].code, "pedit.applied");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);

    let after = entity(&app, 1);
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = &after.geometry
    else {
        panic!("the entity must stay a polyline");
    };
    assert!(*closed, "CLOSE must set closed = true");
    assert_eq!(
        points,
        &match &before.geometry {
            SemanticGeometry::Polyline { points, .. } => points.clone(),
            _ => unreachable!(),
        }
    );
    assert_eq!(bulges, &vec![0.75, -0.5, 0.25]);
    // The entity keeps its id, layer, space and draw order.
    assert_eq!(after.id, before.id);
    assert_eq!(after.layer, before.layer);
    assert_eq!(after.space, before.space);
    assert_eq!(after.draw_order, before.draw_order);
    assert_ne!(revision(&app), rev, "CLOSE must bump the revision");
    assert_eq!(undo_depth(&app), 1, "CLOSE is one undo step");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(
        geometry(&app, 1),
        before.geometry,
        "UNDO restores the open ring"
    );
}
#[test]
pub(crate) fn close_on_an_already_closed_polyline_is_a_named_noop() {
    let (mut app, mut session) = build(vec![ent(1, closed_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let outcome =
        pedit(&mut app, &mut session, PeditOption::Close).expect("already closed is not an error");
    assert_eq!(outcome.diagnostics[0].code, "pedit.already_closed");
    assert!(outcome.changes.is_none(), "a no-op publishes no ChangeSet");
    assert!(outcome.objects.is_empty());
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0, "a no-op opens no transaction");
}
#[test]
pub(crate) fn close_refuses_an_open_polyline_with_fewer_than_three_vertices() {
    let (mut app, mut session) = build(vec![ent(1, open_two_vertices(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let error = pedit(&mut app, &mut session, PeditOption::Close).unwrap_err();
    assert_invalid(error, "pedit.too_few_vertices");
    assert_wrote_nothing(&app, rev);
    assert_eq!(geometry(&app, 1), open_two_vertices());
}

// --- OPEN --------------------------------------------------------------------
#[test]
pub(crate) fn open_flips_a_closed_polyline_in_one_undo_and_preserves_everything_else() {
    let (mut app, mut session) = build(vec![ent(1, closed_bulged(), 7)], AppMode::Work);
    select(&mut session, &[1]);
    let before = entity(&app, 1);
    let rev = revision(&app);

    pedit(&mut app, &mut session, PeditOption::Open).expect("OPEN must succeed");
    let after = entity(&app, 1);
    let SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        ..
    } = &after.geometry
    else {
        panic!("the entity must stay a polyline");
    };
    assert!(!*closed, "OPEN must set closed = false");
    assert_eq!(points.len(), 4);
    assert_eq!(bulges, &vec![0.5, -0.25, 0.75, -0.125]);
    assert_eq!(after.layer, LayerId(7));
    assert_eq!(after.space, SpaceId::Model);
    assert_eq!(after.draw_order, 7);
    assert_ne!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 1);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(
        geometry(&app, 1),
        before.geometry,
        "UNDO restores the closed ring"
    );
}
#[test]
pub(crate) fn open_on_an_already_open_polyline_is_a_named_noop() {
    let (mut app, mut session) = build(vec![ent(1, open_bulged(), 0)], AppMode::Work);
    select(&mut session, &[1]);
    let rev = revision(&app);

    let outcome =
        pedit(&mut app, &mut session, PeditOption::Open).expect("already open is not an error");
    assert_eq!(outcome.diagnostics[0].code, "pedit.already_open");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}

// --- REVERSE -----------------------------------------------------------------
