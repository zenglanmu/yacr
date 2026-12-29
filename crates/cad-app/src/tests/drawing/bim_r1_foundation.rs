//! Round-1 BIM foundation contracts: `WALLFOUNDATION` and `PILEFOUNDATION`.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin validation, profile construction, extrusion arguments,
//! one revision / one undo step and the declared BIM identity independently of
//! the kernel. Every refusal happens before the transaction: zero revision,
//! zero new entities and zero undo steps.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::{BrepCurve, Registration};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn add_ground_level(app: &mut Application, session: &mut SessionState) {
    let payload = CommandPayload::Architecture(ArchCommand::Level(LevelInput {
        elevation: 0.0,
        name: Some("Ground".into()),
    }));
    execute(app, session, CommandId::Level, payload).expect("LEVEL");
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

fn wall_payload(
    start: Point3,
    end: Point3,
    width: f64,
    height: f64,
    name: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::WallFoundation(WallFoundationInput {
        start,
        end,
        width,
        height,
        name: name.map(str::to_string),
    }))
}

fn pile_payload(center: Point3, diameter: f64, depth: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PileFoundation(PileFoundationInput {
        center,
        diameter,
        depth,
        name: name.map(str::to_string),
    }))
}

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    &element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)
        .unwrap_or_else(|| panic!("missing pset `{set}`"))
        .properties
        .iter()
        .find(|property| property.name == name)
        .unwrap_or_else(|| panic!("missing property `{set}.{name}`"))
        .value
}

fn assert_real(element: &BimElement, set: &str, name: &str, expected: f64) {
    let actual = match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    };
    assert!(
        (actual - expected).abs() < 1e-9,
        "{set}.{name}: expected {expected}, got {actual}"
    );
}

fn assert_text(element: &BimElement, set: &str, name: &str, expected: &str) {
    match value_in(element, set, name) {
        BimValue::Text(value) => assert_eq!(value.as_str(), expected),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let (revision, entities, undo) = (drawing(app).revision(), entity_count(app), undo_depth(app));
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
}

fn same_point(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

/// Four straight lines `corners[i] -> corners[i + 1]` forming a closed loop.
fn assert_rectangle(profile: &[BrepCurve], corners: [Point3; 4]) {
    assert_eq!(profile.len(), 4);
    for (index, expected) in corners.iter().enumerate() {
        let BrepCurve::Line { start, end } = &profile[index] else {
            panic!("the strip profile must be four straight lines");
        };
        assert!(same_point(*start, *expected), "strip corner {index}");
        assert!(
            same_point(*end, corners[(index + 1) % 4]),
            "the strip profile must close"
        );
    }
}

fn assert_circle(profile: &[BrepCurve], center: Point3, radius: f64, normal: Point3) {
    assert_eq!(profile.len(), 1);
    let BrepCurve::Circle {
        center: actual_center,
        normal: actual_normal,
        u_dir,
        radius: actual_radius,
    } = &profile[0]
    else {
        panic!("the pile profile must be one circle");
    };
    assert!(same_point(*actual_center, center), "circle center");
    assert_eq!(*actual_normal, normal, "circle normal");
    assert!((*actual_radius - radius).abs() < 1e-9, "circle radius");
    let u_len = (u_dir.x * u_dir.x + u_dir.y * u_dir.y + u_dir.z * u_dir.z).sqrt();
    assert!((u_len - 1.0).abs() < 1e-9, "u_dir is a unit vector");
    let dot = u_dir.x * normal.x + u_dir.y * normal.y + u_dir.z * normal.z;
    assert!(dot.abs() < 1e-9, "u_dir is perpendicular to the normal");
}

#[test]
fn wall_foundation_builds_strips_names_them_and_undoes() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let undo_before = undo_depth(&app);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let first = execute(
        &mut app,
        &mut session,
        CommandId::WallFoundation,
        wall_payload(p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0), 0.6, 0.5, None),
    )
    .expect("angled WALLFOUNDATION");
    let second = execute(
        &mut app,
        &mut session,
        CommandId::WallFoundation,
        wall_payload(p(0.0, 0.0, 0.0), p(8.0, 0.0, 0.0), 0.6, 0.8, Some("条基 A")),
    )
    .expect("EXPLICIT WALLFOUNDATION");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(undo_depth(&app), undo_before + 2);
    assert_eq!(entity_count(&app), entities_before + 2);
    assert_eq!((first.objects.len(), second.objects.len()), (1, 1));
    let first_id = EntityId(first.objects[0].0);
    let second_id = EntityId(second.objects[0].0);
    assert_body_row(&app, first_id);
    assert_body_row(&app, second_id);
    assert_eq!(first.diagnostics[0].code, "wallfoundation.created");
    assert_eq!(second.diagnostics[0].code, "wallfoundation.created");
    assert_eq!(second.diagnostics[0].object, Some(second.objects[0]));
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        for call in calls.iter() {
            assert_eq!(call.direction, p(0.0, 0.0, 1.0));
            assert_eq!(call.curves, 4);
        }
        assert_eq!(calls[0].distance, 0.5);
        assert_rectangle(
            &calls[0].profile,
            [
                p(-0.24, 0.18, 0.0),
                p(2.76, 4.18, 0.0),
                p(3.24, 3.82, 0.0),
                p(0.24, -0.18, 0.0),
            ],
        );
        assert_eq!(calls[1].distance, 0.8);
        assert_rectangle(
            &calls[1].profile,
            [
                p(0.0, 0.3, 0.0),
                p(8.0, 0.3, 0.0),
                p(8.0, -0.3, 0.0),
                p(0.0, -0.3, 0.0),
            ],
        );
    }
    let first_element = drawing(&app).bim_element(first_id).expect("first strip");
    assert_native_element(first_element, "wall_foundation", "WallFoundation 1");
    for (name, expected) in [
        ("Length", 5.0),
        ("Width", 0.6),
        ("Height", 0.5),
        ("Area", 3.0),
        ("Volume", 1.5),
    ] {
        assert_real(first_element, "Dimensions", name, expected);
    }
    assert_text(
        first_element,
        "Identity Data",
        "Category",
        "wall_foundation",
    );
    assert_text(first_element, "Identity Data", "Name", "WallFoundation 1");
    assert_text(first_element, "Level", "Name", "Ground");
    assert_real(first_element, "Level", "BaseOffset", 0.0);
    let second_element = drawing(&app).bim_element(second_id).expect("second strip");
    assert_native_element(second_element, "wall_foundation", "条基 A");
    for (name, expected) in [
        ("Length", 8.0),
        ("Width", 0.6),
        ("Height", 0.8),
        ("Area", 4.8),
        ("Volume", 3.84),
    ] {
        assert_real(second_element, "Dimensions", name, expected);
    }
    assert_text(second_element, "Identity Data", "Name", "条基 A");
    for (name, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("EndX", 8.0),
        ("EndY", 0.0),
    ] {
        assert_real(second_element, "Identity Data", name, expected);
    }
    assert_text(second_element, "Level", "Name", "Ground");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(second_id).is_none());
    assert!(drawing(&app).bim_element(second_id).is_none());
    assert_eq!(undo_depth(&app), undo_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(drawing(&app).entity(second_id).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(second_id)
            .and_then(|element| element.name.as_deref()),
        Some("条基 A")
    );
}

#[test]
fn wall_foundation_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let origin = p(0.0, 0.0, 0.0);
    let east = p(4.0, 0.0, 0.0);
    let strip = |width: f64, height: f64| wall_payload(origin, east, width, height, None);
    let seg = |start: Point3, end: Point3| wall_payload(start, end, 0.6, 0.8, None);
    for (payload, marker) in [
        (
            seg(p(1.0, 1.0, 0.0), p(1.0, 1.0, 0.0)),
            "wallfoundation.length",
        ),
        (strip(0.0, 0.8), "wallfoundation.width"),
        (strip(-2.0, 0.8), "wallfoundation.width"),
        (strip(0.6, 0.0), "wallfoundation.height"),
        (strip(0.6, f64::NAN), "wallfoundation.height"),
        (
            wall_payload(p(f64::NAN, 0.0, 0.0), east, 0.6, 0.8, None),
            "wallfoundation.point",
        ),
        (
            wall_payload(origin, p(f64::INFINITY, 0.0, 0.0), 0.6, 0.8, None),
            "wallfoundation.point",
        ),
        (
            seg(p(0.0, 0.0, 1.0), p(4.0, 0.0, 1.0)),
            "wallfoundation.point",
        ),
        (
            wall_payload(origin, east, 0.6, 0.8, Some("   ")),
            "wallfoundation.name",
        ),
        (CommandPayload::None, "wallfoundation.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallFoundation,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");
}

#[test]
fn foundations_without_a_modeler_refuse_by_name_and_write_nothing() {
    let (mut app, mut session) = app();
    for (id, payload) in [
        (
            CommandId::WallFoundation,
            wall_payload(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 0.6, 0.8, None),
        ),
        (
            CommandId::PileFoundation,
            pile_payload(p(0.0, 0.0, 0.0), 0.8, 4.0, None),
        ),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            id,
            payload,
            "unsupported-runtime: solid-modeler",
        );
    }
}

#[test]
fn pile_foundation_builds_piles_names_them_and_associates_level() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    let undo_before = undo_depth(&app);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let first = execute(
        &mut app,
        &mut session,
        CommandId::PileFoundation,
        pile_payload(p(1.5, -2.0, 0.0), 0.8, 6.0, None),
    )
    .expect("first PILEFOUNDATION");
    let second = execute(
        &mut app,
        &mut session,
        CommandId::PileFoundation,
        pile_payload(p(2.0, 2.0, 0.0), 0.5, 1.5, Some("Pile A")),
    )
    .expect("named PILEFOUNDATION");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(undo_depth(&app), undo_before + 2);
    assert_eq!(entity_count(&app), entities_before + 2);
    assert_eq!((first.objects.len(), second.objects.len()), (1, 1));
    let first_id = EntityId(first.objects[0].0);
    let second_id = EntityId(second.objects[0].0);
    assert_body_row(&app, first_id);
    assert_body_row(&app, second_id);
    assert_eq!(first.diagnostics[0].code, "pilefoundation.created");
    assert_eq!(second.diagnostics[0].code, "pilefoundation.created");
    assert_eq!(second.diagnostics[0].object, Some(second.objects[0]));
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        for call in calls.iter() {
            assert_eq!(call.direction, p(0.0, 0.0, -1.0));
            assert_eq!(call.curves, 1);
        }
        assert_eq!(calls[0].distance, 6.0);
        assert_circle(&calls[0].profile, p(1.5, -2.0, 0.0), 0.4, p(0.0, 0.0, -1.0));
        assert_eq!(calls[1].distance, 1.5);
        assert_circle(&calls[1].profile, p(2.0, 2.0, 0.0), 0.25, p(0.0, 0.0, -1.0));
    }
    let first_element = drawing(&app).bim_element(first_id).expect("first pile");
    assert_native_element(first_element, "pile_foundation", "PileFoundation 1");
    let first_volume = std::f64::consts::PI * 0.4 * 0.4 * 6.0;
    for (name, expected) in [
        ("Diameter", 0.8),
        ("Radius", 0.4),
        ("Depth", 6.0),
        ("Volume", first_volume),
    ] {
        assert_real(first_element, "Dimensions", name, expected);
    }
    assert_text(
        first_element,
        "Identity Data",
        "Category",
        "pile_foundation",
    );
    assert_text(first_element, "Identity Data", "Name", "PileFoundation 1");
    for (name, expected) in [
        ("CenterX", 1.5),
        ("CenterY", -2.0),
        ("BaseZ", 0.0),
        ("TipZ", -6.0),
        ("TopX", 1.5),
        ("TopY", -2.0),
        ("TopZ", 0.0),
        ("BottomX", 1.5),
        ("BottomY", -2.0),
        ("BottomZ", -6.0),
    ] {
        assert_real(first_element, "Identity Data", name, expected);
    }
    assert_text(first_element, "Level", "Name", "Ground");
    assert_real(first_element, "Level", "BaseOffset", 0.0);
    let second_element = drawing(&app).bim_element(second_id).expect("named pile");
    assert_native_element(second_element, "pile_foundation", "Pile A");
    assert_real(second_element, "Dimensions", "Diameter", 0.5);
    assert_real(second_element, "Dimensions", "Radius", 0.25);
    assert_real(second_element, "Dimensions", "Depth", 1.5);
    let second_volume = std::f64::consts::PI * 0.25 * 0.25 * 1.5;
    assert_real(second_element, "Dimensions", "Volume", second_volume);
    assert_text(second_element, "Identity Data", "Name", "Pile A");
    assert_real(second_element, "Identity Data", "CenterX", 2.0);
    assert_real(second_element, "Identity Data", "CenterY", 2.0);
    assert_text(second_element, "Level", "Name", "Ground");
}

#[test]
fn pile_foundation_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let origin = p(0.0, 0.0, 0.0);
    let pile = |diameter: f64, depth: f64| pile_payload(origin, diameter, depth, None);
    for (payload, marker) in [
        (pile(0.0, 4.0), "pilefoundation.diameter"),
        (pile(-0.5, 4.0), "pilefoundation.diameter"),
        (pile(0.8, 0.0), "pilefoundation.depth"),
        (pile(0.8, f64::NAN), "pilefoundation.depth"),
        (
            pile_payload(p(0.0, f64::NAN, 0.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(p(f64::INFINITY, 0.0, 0.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(p(0.0, 0.0, 2.0), 0.8, 4.0, None),
            "pilefoundation.point",
        ),
        (
            pile_payload(origin, 0.8, 4.0, Some("  ")),
            "pilefoundation.name",
        ),
        (CommandPayload::None, "pilefoundation.payload"),
    ] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::PileFoundation,
            payload,
            marker,
        );
    }
    assert!(calls.lock().unwrap().is_empty(), "no modeler call is made");
}
