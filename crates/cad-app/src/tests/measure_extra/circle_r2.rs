#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const CIRCLE_R2: u128 = 1;
pub(crate) const ELLIPSE_3X1: u128 = 2;
pub(crate) const RECT_3X4: u128 = 3;
pub(crate) const BULGED_RECT: u128 = 4;
pub(crate) const OPEN_POLYLINE: u128 = 5;
pub(crate) const ARC: u128 = 6;
pub(crate) const CIRCLE_HIGH: u128 = 7;
pub(crate) const CIRCLE_R5: u128 = 8;
pub(crate) const NON_PLANAR_POLYLINE: u128 = 9;
// Region-extension fixtures (MASSPROP): a closed degree-1 spline that is exactly
// the 3x4 rectangle, its open twin, and three hatches.
pub(crate) const SPLINE_SQUARE: u128 = 10;
pub(crate) const SPLINE_OPEN: u128 = 11;
pub(crate) const HATCH_CIRCLE: u128 = 12;
pub(crate) const HATCH_ISLAND: u128 = 13;
pub(crate) const HATCH_SAMPLED: u128 = 14;
// Mass-property fixtures: a rectangle rotated 45 degrees about its own centroid
// (this one is not axis aligned, so its product of inertia is nonzero), and a
// circle whose area underflows to zero.
pub(crate) const ROTATED_RECT: u128 = 15;
pub(crate) const TINY_CIRCLE: u128 = 16;
pub(crate) fn entity(id: u128, geometry: SemanticGeometry) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: "AcDbTest".into(),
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
pub(crate) fn circle(id: u128, center: Point3, radius: f64) -> cad_db::DbEntity {
    entity(
        id,
        SemanticGeometry::Circle {
            center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
    )
}
pub(crate) fn polyline(
    id: u128,
    points: Vec<Point3>,
    bulges: Vec<f64>,
    closed: bool,
) -> cad_db::DbEntity {
    entity(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width: 0.0,
        },
    )
}
/// A clamped-uniform spline over `control_points` (`weights` empty = all 1).
pub(crate) fn spline(id: u128, control_points: Vec<Point3>, degree: u32) -> cad_db::DbEntity {
    entity(
        id,
        SemanticGeometry::Spline {
            degree,
            knots: cad_geometry::clamped_uniform_knots(control_points.len(), degree as usize),
            control_points,
            weights: Vec::new(),
            closed: false,
        },
    )
}
/// A solid hatch on the world XY plane (`z = 0`) with the given loops.
pub(crate) fn hatch_entity(id: u128, loops: Vec<HatchLoop>) -> cad_db::DbEntity {
    let hatch = HatchGeometry::new(
        loops,
        HatchPlane::new(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            0.0,
        ),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch must be valid");
    entity(id, SemanticGeometry::Hatch(Box::new(hatch)))
}
/// A radius-1 circle at `(5, 3)` in the hatch plane: four exact quarter arcs.
pub(crate) fn circle_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[6.0, 3.0], [5.0, 4.0], [4.0, 3.0], [5.0, 2.0]],
        vec![std::f64::consts::FRAC_PI_8.tan(); 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}
/// A loop whose stored `source_edges` names an arc: the import path samples such
/// an edge into vertices, so the measurement must call itself approximate.
pub(crate) fn sampled_loop() -> HatchLoop {
    let mut loop_ = HatchLoop::new(
        vec![[8.0, 0.0], [10.0, 0.0], [10.0, 2.0], [8.0, 2.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![BoundaryEdge::CircularArc {
        center: [9.0, 1.0],
        radius: 1.0,
        start_angle: 0.0,
        end_angle: std::f64::consts::TAU,
        ccw: true,
    }]);
    loop_
}
pub(crate) fn app_with_objects() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(circle(CIRCLE_R2, point(0.0, 0.0), 2.0))
        .unwrap();
    b.insert_entity(circle(CIRCLE_R5, point(0.0, 0.0), 5.0))
        .unwrap();
    b.insert_entity(entity(
        ELLIPSE_3X1,
        SemanticGeometry::Ellipse {
            center: point(10.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
            ratio: 1.0 / 3.0,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
    ))
    .unwrap();
    b.insert_entity(polyline(
        RECT_3X4,
        vec![
            point(0.0, 0.0),
            point(3.0, 0.0),
            point(3.0, 4.0),
            point(0.0, 4.0),
        ],
        vec![0.0; 4],
        true,
    ))
    .unwrap();
    // A 3x4 rectangle whose bottom edge is replaced by a semicircular cap of
    // radius 1.5 bowing **outside** (bulge +1 is right of the chord).
    b.insert_entity(polyline(
        BULGED_RECT,
        vec![
            point(0.0, 0.0),
            point(3.0, 0.0),
            point(3.0, 4.0),
            point(0.0, 4.0),
        ],
        vec![1.0, 0.0, 0.0, 0.0],
        true,
    ))
    .unwrap();
    b.insert_entity(polyline(
        OPEN_POLYLINE,
        vec![point(0.0, 0.0), point(1.0, 0.0), point(1.0, 1.0)],
        vec![0.0; 3],
        false,
    ))
    .unwrap();
    b.insert_entity(entity(
        ARC,
        SemanticGeometry::Arc {
            center: point(20.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 4.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
    ))
    .unwrap();
    b.insert_entity(polyline(
        NON_PLANAR_POLYLINE,
        vec![
            point(0.0, 0.0),
            point(3.0, 0.0),
            Point3 {
                x: 3.0,
                y: 4.0,
                z: 1.0,
            },
            point(0.0, 4.0),
        ],
        vec![0.0; 4],
        true,
    ))
    .unwrap();
    b.insert_entity(circle(
        CIRCLE_HIGH,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
        },
        1.0,
    ))
    .unwrap();
    // A degree-1 clamped spline whose control net closes on itself: the sampled
    // curve is exactly the 3x4 rectangle (a good exactness control for the
    // sampled-region path), and its open twin is the refusal fixture.
    b.insert_entity(spline(
        SPLINE_SQUARE,
        vec![
            point(0.0, 0.0),
            point(3.0, 0.0),
            point(3.0, 4.0),
            point(0.0, 4.0),
            point(0.0, 0.0),
        ],
        1,
    ))
    .unwrap();
    b.insert_entity(spline(
        SPLINE_OPEN,
        vec![point(0.0, 0.0), point(3.0, 0.0), point(3.0, 4.0)],
        1,
    ))
    .unwrap();
    // HATCH: a circle of radius 1 at (5, 3) as four exact quarter-arc bulges.
    b.insert_entity(hatch_entity(HATCH_CIRCLE, vec![circle_loop()]))
        .unwrap();
    // HATCH: the 3x4 rectangle with a 2x2 island, both written counter-clockwise
    // (nesting parity, not the stored winding, decides which one subtracts).
    b.insert_entity(hatch_entity(
        HATCH_ISLAND,
        vec![
            HatchLoop::new(
                vec![[0.0, 0.0], [3.0, 0.0], [3.0, 4.0], [0.0, 4.0]],
                vec![0.0; 4],
                HatchLoopFlags(HatchLoopFlags::POLYLINE | HatchLoopFlags::EXTERNAL),
            ),
            HatchLoop::new(
                vec![[1.0, 1.0], [2.0, 1.0], [2.0, 3.0], [1.0, 3.0]],
                vec![0.0; 4],
                HatchLoopFlags(HatchLoopFlags::POLYLINE),
            ),
        ],
    ))
    .unwrap();
    // HATCH: an imported loop whose analytic source edge is an arc, i.e. a
    // boundary the importer sampled into vertices (reported as approximate).
    b.insert_entity(hatch_entity(HATCH_SAMPLED, vec![sampled_loop()]))
        .unwrap();
    // The 3x4 rectangle rotated by 45 degrees about its centroid (30, 0). Its
    // second moments are Ix = Iy = (9 + 16)/2 and Ixy = (9 - 16)/2.
    let cos = std::f64::consts::FRAC_1_SQRT_2;
    let sin = std::f64::consts::FRAC_1_SQRT_2;
    let rotated: Vec<Point3> = [(-1.5, -2.0), (1.5, -2.0), (1.5, 2.0), (-1.5, 2.0)]
        .iter()
        .map(|(x, y)| point(30.0 + x * cos - y * sin, x * sin + y * cos))
        .collect();
    b.insert_entity(polyline(ROTATED_RECT, rotated, vec![0.0; 4], true))
        .unwrap();
    // A radius whose square underflows to zero: a named zero-area refusal, never
    // a NaN moment.
    b.insert_entity(circle(
        TINY_CIRCLE,
        Point3 {
            x: 40.0,
            y: 0.0,
            z: 0.0,
        },
        1e-300,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([71u8; 32]),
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
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn select(
    app: &mut Application,
    session: &mut SessionState,
    entities: &[u128],
) -> CadResult<CommandOutcome> {
    let refs: Vec<SelectionRef> = entities
        .iter()
        .map(|id| SelectionRef {
            document: DocumentId(1),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    execute(
        app,
        session,
        CommandId::Select,
        CommandPayload::Selection(refs),
    )
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn assert_no_write(app: &Application, session: &SessionState, before: Revision) {
    let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(after, before, "no revision bump");
    assert!(
        !app.can_undo(&session.document),
        "no undo entry may be recorded"
    );
}
pub(crate) fn diagnostic_text(outcome: &CommandOutcome, code: &str) -> String {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
        .message
        .clone()
}
