#![allow(unused_imports, unused_macros)]
use super::*;

/// Build a drawing with layer 0 plus the given entities/blocks.
pub(crate) fn build(
    entities: Vec<DbEntity>,
    blocks: Vec<BlockDefinition>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for block in blocks {
        b.insert_block(block).unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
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
/// A model-space entity in the given space (block members use `SpaceId::Block`).
pub(crate) fn ent_in(id: u128, space: SpaceId, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: order,
    }
}
/// The two opposite corners of a crossing window, as the **canvas logical**
/// corners the payload expects, from the two world corners a test thinks in.
///
/// The viewport is `Viewport::new` (the default plan camera, scale 1), so this
/// uses the same `world_to_screen` the host uses when it builds the payload.
pub(crate) fn window(a: Point3, b: Point3) -> [[f64; 2]; 2] {
    let vp = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    let size = vp.logical_size;
    let to_logical = |world: Point3| {
        vp.camera
            .world_to_screen(world, size)
            .expect("finite world point")
    };
    [to_logical(a), to_logical(b)]
}
pub(crate) fn stretch(
    app: &mut Application,
    session: &mut SessionState,
    rect: [[f64; 2]; 2],
    base: Point3,
    delta: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: rect,
            base,
            delta,
        },
    )
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn geometry_of(app: &Application, id: u128) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .unwrap()
        .geometry
        .clone()
}
pub(crate) fn line_of(app: &Application, id: u128) -> (Point3, Point3) {
    match geometry_of(app, id) {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("expected a line, got {other:?}"),
    }
}
pub(crate) fn polyline_of(app: &Application, id: u128) -> (Vec<Point3>, Vec<f64>, bool) {
    match geometry_of(app, id) {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points, bulges, closed),
        other => panic!("expected a polyline, got {other:?}"),
    }
}
pub(crate) fn circle_of(app: &Application, id: u128) -> (Point3, f64) {
    match geometry_of(app, id) {
        SemanticGeometry::Circle { center, radius, .. } => (center, radius),
        other => panic!("expected a circle, got {other:?}"),
    }
}
pub(crate) fn arc_of(app: &Application, id: u128) -> (Point3, f64) {
    match geometry_of(app, id) {
        SemanticGeometry::Arc { center, radius, .. } => (center, radius),
        other => panic!("expected an arc, got {other:?}"),
    }
}
pub(crate) fn insert_transform(app: &Application, id: u128) -> Transform3 {
    match geometry_of(app, id) {
        SemanticGeometry::Insert { transform, .. } => transform,
        other => panic!("expected an insert, got {other:?}"),
    }
}
pub(crate) fn near(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}
pub(crate) fn line(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, order)
}
pub(crate) fn has_code(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|d| d.code == code)
}
#[test]
pub(crate) fn stretch_fully_enclosed_line_equals_move_result() {
    // A window that fully encloses the line: the whole entity is translated,
    // which must equal MOVE by the same displacement.
    let (mut app, mut session) = build(
        vec![line(1, point(0.0, 0.0), point(10.0, 0.0), 0)],
        Vec::new(),
    );
    let before = revision(&app);
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(11.0, 1.0)),
        point(0.0, 0.0),
        point(3.0, 4.0),
    )
    .unwrap();
    let stretched = line_of(&app, 1);
    assert!(near(stretched.0, point(3.0, 4.0)), "{:?}", stretched.0);
    assert!(near(stretched.1, point(13.0, 4.0)), "{:?}", stretched.1);
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    // MOVE the same entity by the same displacement gives identical coordinates.
    let (mut move_app, mut move_session) = build(
        vec![line(1, point(0.0, 0.0), point(10.0, 0.0), 0)],
        Vec::new(),
    );
    execute(
        &mut move_app,
        &mut move_session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(1)],
            delta: point(3.0, 4.0),
        },
    )
    .unwrap();
    assert_eq!(stretched, line_of(&move_app, 1));
}
#[test]
pub(crate) fn stretch_window_crossing_a_segment_with_no_endpoint_inside_changes_nothing_with_diagnostic(
) {
    // The window crosses the segment (x in [4, 6]) but neither endpoint is
    // inside: unchanged plus an explicit diagnostic, never silent.
    let (mut app, mut session) = build(
        vec![line(1, point(0.0, 0.0), point(10.0, 0.0), 0)],
        Vec::new(),
    );
    let before = revision(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.0, -1.0), point(6.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 5.0),
    )
    .unwrap();
    assert!(
        outcome.changes.is_none(),
        "no transaction when nothing changes"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 1);
    let (start, end) = line_of(&app, 1);
    assert!(near(start, point(0.0, 0.0)) && near(end, point(10.0, 0.0)));
    assert!(
        has_code(&outcome, "drawing.stretch.no_vertex"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_moves_only_the_line_endpoint_inside_the_window() {
    let (mut app, mut session) = build(
        vec![line(1, point(0.0, 0.0), point(10.0, 0.0), 0)],
        Vec::new(),
    );
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(2.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 5.0),
    )
    .unwrap();
    let (start, end) = line_of(&app, 1);
    assert!(near(start, point(0.0, 5.0)), "{start:?}");
    assert!(near(end, point(10.0, 0.0)), "{end:?}");
}
#[test]
pub(crate) fn stretch_moves_exactly_the_polyline_vertices_inside_the_window() {
    let (mut app, mut session) = build(
        vec![ent(
            1,
            SemanticGeometry::Polyline {
                points: vec![
                    point(0.0, 0.0),
                    point(1.0, 0.0),
                    point(2.0, 0.0),
                    point(5.0, 0.0),
                ],
                bulges: vec![0.0; 4],
                closed: false,
                width: 0.0,
            },
            0,
        )],
        Vec::new(),
    );
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(3.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 2.0),
    )
    .unwrap();
    let (points, bulges, closed) = polyline_of(&app, 1);
    assert_eq!(
        points,
        vec![
            point(0.0, 2.0),
            point(1.0, 2.0),
            point(2.0, 2.0),
            point(5.0, 0.0),
        ]
    );
    assert_eq!(bulges, vec![0.0; 4], "straight segments keep zero bulges");
    assert!(!closed);
}
#[test]
pub(crate) fn stretch_moves_a_bulge_polyline_vertex_and_preserves_the_bulge_value() {
    // UNVERIFIED rule (ADR 0016 decision E): a bulge-segment endpoint moves while
    // the stored bulge value is preserved. Pinned numerically.
    let (mut app, mut session) = build(
        vec![ent(
            1,
            SemanticGeometry::Polyline {
                points: vec![point(0.0, 0.0), point(4.0, 0.0), point(8.0, 0.0)],
                bulges: vec![0.5, 0.0, 0.0],
                closed: false,
                width: 0.0,
            },
            0,
        )],
        Vec::new(),
    );
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(5.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 3.0),
    )
    .unwrap();
    let (points, bulges, closed) = polyline_of(&app, 1);
    assert_eq!(
        points,
        vec![point(0.0, 3.0), point(4.0, 3.0), point(8.0, 0.0)]
    );
    assert_eq!(bulges, vec![0.5, 0.0, 0.0], "the bulge value is preserved");
    assert!(!closed);
}
/// The STRETCH "fully enclosed" rule is **two-way** (ADR 0016 decision E): a
/// straight LINE or a straight-segment LWPOLYLINE is fully enclosed iff every
/// vertex is inside the window, but a polyline **with a bulge segment** uses the
/// conservative world AABB (which includes the arc's sagitta). A bulge arc can
/// bow out of the window while both its endpoints are inside; that boundary case
/// is our declared (conservative) choice.
///
/// This test pins the observable consequence: a third vertex just outside the
/// window stays put when the entity is only partially enclosed (per-vertex
/// stretch) and moves when the entity is fully enclosed (whole-entity move).
///
/// **Observability note**: when *every* vertex is inside the window but the arc
/// bows outside, the conservative AABB classifies the entity as partial whereas
/// the straight-polyline vertex rule would call it fully enclosed — but because
/// every vertex is inside, per-vertex stretch and whole-entity move are
/// numerically identical for a translation, so that specific divergence is not
/// observable in the stored coordinates. The cases below therefore keep an
/// out-of-window vertex so partial vs full is visible.
#[test]
pub(crate) fn stretch_bulge_polyline_conservative_bounds_rule_pins_partial_and_full() {
    // Polyline (0,0)-(2,0)-(5,0) with bulge 1 on the first segment: the
    // (0,0)-(2,0) chord bulges to y = -1 (sagitta |1| * 2 / 2 = 1), so the
    // conservative AABB is x in [0, 5], y in [-1, 0].
    let polyline = || SemanticGeometry::Polyline {
        points: vec![point(0.0, 0.0), point(2.0, 0.0), point(5.0, 0.0)],
        bulges: vec![1.0, 0.0, 0.0],
        closed: false,
        width: 0.0,
    };

    // (a) Both bulge endpoints are inside the window, but the arc bows outside it
    // (and the third vertex is outside too): the conservative AABB is not
    // contained => **partial** => per-vertex. Only the two in-window vertices move;
    // the bulge value is preserved.
    let (mut app, mut session) = build(vec![ent(1, polyline(), 0)], Vec::new());
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-0.5, -0.1), point(3.0, 0.5)),
        point(0.0, 0.0),
        point(0.0, 3.0),
    )
    .unwrap();
    assert!(
        outcome.changes.is_some(),
        "a partial stretch still changes the polyline"
    );
    let (points, bulges, closed) = polyline_of(&app, 1);
    assert_eq!(
        points,
        vec![point(0.0, 3.0), point(2.0, 3.0), point(5.0, 0.0)],
        "partial: only the in-window vertices move; the outside vertex is put"
    );
    assert_eq!(bulges, vec![1.0, 0.0, 0.0], "the bulge value is preserved");
    assert!(!closed);

    // (b) The converse: the window contains every vertex AND the arc's bulge
    // (AABB y in [-1, 0]), so the entity is **fully enclosed** => whole move:
    // every vertex, including the one left put in (a), moves.
    let (mut app, mut session) = build(vec![ent(1, polyline(), 0)], Vec::new());
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -2.0), point(6.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 3.0),
    )
    .unwrap();
    let (points, bulges, _) = polyline_of(&app, 1);
    assert_eq!(
        points,
        vec![point(0.0, 3.0), point(2.0, 3.0), point(5.0, 3.0)],
        "fully enclosed: the whole entity is moved"
    );
    assert_eq!(bulges, vec![1.0, 0.0, 0.0], "the bulge value is preserved");
}
