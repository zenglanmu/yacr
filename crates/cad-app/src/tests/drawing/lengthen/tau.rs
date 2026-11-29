#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const TAU: f64 = std::f64::consts::TAU;
/// LENGTHEN mode `Delta` on the typed channel.
pub(crate) const DELTA: f64 = 0.0;
/// LENGTHEN mode `Percent` on the typed channel.
pub(crate) const PERCENT: f64 = 1.0;
/// LENGTHEN mode `Total` on the typed channel.
pub(crate) const TOTAL: f64 = 2.0;
pub(crate) fn line_geometry(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(x0, y0),
        end: point(x1, y1),
    }
}
pub(crate) fn arc_geometry(
    center: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
        start,
        sweep,
    }
}
/// A work-mode app with layers 0/WALLS and the given model entities.
pub(crate) fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    build(entities, AppMode::Work)
}
pub(crate) fn viewer_app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    build(entities, AppMode::Viewer)
}
pub(crate) fn build(entities: Vec<DbEntity>, mode: AppMode) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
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
            identity: DocumentIdentity::Sha256([52u8; 32]),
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
pub(crate) fn curve_entity(
    id: u128,
    layer: LayerId,
    geometry: SemanticGeometry,
    type_key: &str,
    order: i64,
) -> DbEntity {
    part(id, geometry, layer, SpaceId::Model, type_key, order)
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
pub(crate) fn entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .unwrap_or_else(|| panic!("entity {id} should exist"))
}
pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn set_mode_value(session: &mut SessionState, mode: f64, value: f64) {
    session
        .set_tool_parameter(ToolParameter::LengthenMode, ToolValue::Number(mode))
        .unwrap_or_else(|error| panic!("lengthenMode {mode} refused: {error}"));
    session
        .set_tool_parameter(ToolParameter::LengthenValue, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("lengthenValue {value} refused: {error}"));
}
pub(crate) fn lengthen(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Lengthen,
        CommandPayload::Lengthen { refs },
    )
}
/// The length of a LINE/ARC geometry (chord length / radius · |sweep|).
pub(crate) fn geometry_length(geometry: &SemanticGeometry) -> f64 {
    match geometry {
        SemanticGeometry::Line { start, end } => (end.x - start.x)
            .hypot(end.y - start.y)
            .hypot(end.z - start.z),
        SemanticGeometry::Arc { radius, sweep, .. } => radius * sweep.abs(),
        other => panic!("expected a LINE or ARC, got {other:?}"),
    }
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
pub(crate) fn line_source() -> DbEntity {
    curve_entity(
        1,
        LayerId(7),
        line_geometry(0.0, 0.0, 5.0, 0.0),
        "AcDbLine",
        4,
    )
}
#[test]
pub(crate) fn delta_mode_moves_the_end_endpoint_and_preserves_the_entity() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 1.0);
    let before_revision = revision(&app);
    let before_count = entity_count(&app);

    let outcome = lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("the line lengthens");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(1)],
        "the SAME entity is updated"
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.lengthen");
    assert!(outcome.diagnostics[0].message.contains("Delta"));

    let after = entity(&app, 1);
    match &after.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                near(start.x, 0.0) && near(start.y, 0.0),
                "the START endpoint is kept: {start:?}"
            );
            assert!(
                near(end.x, 6.0) && near(end.y, 0.0),
                "the END endpoint moves to length 6: {end:?}"
            );
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    // Identity, draw order, layer, space and type key are preserved.
    assert_eq!(after.id, EntityId(1));
    assert_eq!(after.draw_order, 4);
    assert_eq!(after.layer, LayerId(7));
    assert_eq!(after.space, SpaceId::Model);
    assert_eq!(after.object.type_key, "AcDbLine");
    assert!(near(geometry_length(&after.geometry), 6.0));

    assert_eq!(entity_count(&app), before_count, "no entity added/removed");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "exactly one undo step");
}
#[test]
pub(crate) fn percent_mode_uses_a_percentage_of_the_old_length() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 4.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, PERCENT, 150.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("150% of length 4 is 6");
    assert!(near(geometry_length(&entity(&app, 1).geometry), 6.0));
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn total_mode_sets_the_absolute_length() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 3.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, TOTAL, 5.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("total length 5");
    assert!(near(geometry_length(&entity(&app, 1).geometry), 5.0));
}
#[test]
pub(crate) fn a_negative_delta_shortens_toward_the_kept_end() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, -2.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("length 5 - 2 = 3");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0) && near(start.y, 0.0), "start kept");
            assert!(near(end.x, 3.0), "end shortened to 3: {end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn arc_delta_grows_the_sweep_and_keeps_centre_radius_and_start() {
    let source = curve_entity(
        1,
        LayerId(7),
        arc_geometry(point(10.0, 5.0), 2.0, 0.0, 1.0),
        "AcDbArc",
        2,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, DELTA, 2.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("old 2 + 2 = 4");

    let after = entity(&app, 1);
    match &after.geometry {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            assert!(near(center.x, 10.0) && near(center.y, 5.0), "centre kept");
            assert!(near(*radius, 2.0), "radius kept");
            assert!(near(*start, 0.0), "start angle kept");
            assert!(
                near(*sweep, 2.0),
                "new sweep = new length / radius = 4 / 2: {sweep}"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
    assert!(near(geometry_length(&after.geometry), 4.0));
    assert_eq!(after.object.type_key, "AcDbArc", "ARC stays an ARC");
    assert_eq!(after.draw_order, 2);
    assert_eq!(after.layer, LayerId(7));
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn an_arc_sweep_of_exactly_one_turn_stays_an_arc() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 1.0, 0.0, 0.5),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, TOTAL, 360.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("one full turn is accepted");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Arc { sweep, .. } => assert!(near(*sweep, TAU), "{sweep}"),
        other => panic!("expected an ARC, got {other:?}"),
    }
    assert_eq!(entity(&app, 1).object.type_key, "AcDbArc");
}
#[test]
pub(crate) fn a_non_positive_new_length_is_refused_by_name() {
    for (label, mode, value) in [
        ("delta to exactly zero", DELTA, -5.0),
        ("delta below zero", DELTA, -6.0),
    ] {
        let (mut app, mut session) = app_with(vec![line_source()]);
        session.force_tool_parameter(ToolParameter::LengthenMode, ToolValue::Number(mode));
        session.force_tool_parameter(ToolParameter::LengthenValue, ToolValue::Number(value));
        let before_revision = revision(&app);
        let error = lengthen(&mut app, &mut session, vec![ref_of(1)])
            .expect_err("a non-positive new length is refused");
        assert_invalid(error, "lengthen.non_positive");
        assert_eq!(revision(&app), before_revision, "{label}: no revision bump");
        assert_eq!(undo_depth(&app), 0, "{label}: no transaction");
    }
}
#[test]
pub(crate) fn an_arc_beyond_one_full_turn_overflows_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 1.0, 0.0, 0.5),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // Total included angle 361° would sweep more than one full turn.
    set_mode_value(&mut session, TOTAL, 361.0);
    let before_revision = revision(&app);
    let error = lengthen(&mut app, &mut session, vec![ref_of(1)])
        .expect_err("more than one turn is refused");
    assert_invalid(error, "lengthen.sweep_overflow");
    assert_eq!(revision(&app), before_revision, "no revision bump");
    assert_eq!(undo_depth(&app), 0, "no transaction");
    assert!(matches!(
        entity(&app, 1).geometry,
        SemanticGeometry::Arc { sweep, .. } if near(sweep, 0.5)
    ));
}
#[test]
pub(crate) fn degenerate_line_and_arc_targets_are_refused() {
    let cases: Vec<(&str, SemanticGeometry, &str)> = vec![
        (
            "zero-length line",
            line_geometry(2.0, 2.0, 2.0, 2.0),
            "AcDbLine",
        ),
        (
            "zero-sweep arc",
            arc_geometry(point(0.0, 0.0), 2.0, 0.0, 0.0),
            "AcDbArc",
        ),
        (
            "zero-radius arc",
            arc_geometry(point(0.0, 0.0), 0.0, 0.0, 1.0),
            "AcDbArc",
        ),
    ];
    for (label, geometry, type_key) in cases {
        let (mut app, mut session) =
            app_with(vec![curve_entity(1, LayerId(0), geometry, type_key, 0)]);
        set_mode_value(&mut session, DELTA, 1.0);
        let error =
            lengthen(&mut app, &mut session, vec![ref_of(1)]).expect_err("degenerate is refused");
        assert_invalid(error, "lengthen.degenerate");
        assert_eq!(undo_depth(&app), 0, "{label}: no transaction");
    }
}
