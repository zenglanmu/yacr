//! `REBAR` and `REBARSET`: round bar sections and XY distribution sets.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin validation, circular profiles, extrude directions, bar
//! counts, one revision / one undo step and the declared BIM identity
//! independently of the kernel. Every refusal happens before any write: zero
//! revision, zero new entities and zero undo depth.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::BrepCurve;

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

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn refresh(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute(app, session, id, CommandPayload::None)
}

fn rebar_payload(start: Point3, end: Point3, diameter: f64, name: Option<&str>) -> CommandPayload {
    let name = name.map(str::to_string);
    CommandPayload::Architecture(ArchCommand::Rebar(RebarInput {
        start,
        end,
        diameter,
        name,
    }))
}

fn set_payload(
    start: Point3,
    end: Point3,
    bar_length: f64,
    diameter: f64,
    spacing: f64,
    name: Option<&str>,
) -> CommandPayload {
    let name = name.map(str::to_string);
    CommandPayload::Architecture(ArchCommand::RebarSet(RebarSetInput {
        start,
        end,
        bar_length,
        diameter,
        spacing,
        name,
    }))
}

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    let group = element.psets.iter().find(|candidate| candidate.name == set);
    let group = group.unwrap_or_else(|| panic!("missing pset `{set}`"));
    let property = group
        .properties
        .iter()
        .find(|property| property.name == name);
    &property
        .unwrap_or_else(|| panic!("missing property `{set}.{name}`"))
        .value
}

fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn int_in(element: &BimElement, set: &str, name: &str) -> i64 {
    match value_in(element, set, name) {
        BimValue::Integer(value) => *value,
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn text_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a str {
    match value_in(element, set, name) {
        BimValue::Text(value) => value.as_str(),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn has_pset(element: &BimElement, set: &str) -> bool {
    element.psets.iter().any(|candidate| candidate.name == set)
}

fn assert_native(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let state = |app: &Application| {
        let undo = app
            .history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0);
        (
            drawing(app).revision(),
            drawing(app).entities().count(),
            undo,
        )
    };
    let before = state(app);
    let text = execute(app, session, id, payload)
        .expect_err("must refuse")
        .to_string();
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        state(app),
        before,
        "refusal must leave revision, entity count and undo depth unchanged"
    );
}

fn assert_circle(curve: &BrepCurve, center: Point3, normal: Point3, radius: f64) {
    let BrepCurve::Circle {
        center: c,
        normal: n,
        u_dir,
        radius: r,
    } = curve
    else {
        panic!("expected a circle section, got {curve:?}");
    };
    for (actual, expected) in [
        (c.x, center.x),
        (c.y, center.y),
        (c.z, center.z),
        (n.x, normal.x),
        (n.y, normal.y),
        (n.z, normal.z),
        (*r, radius),
    ] {
        assert!((actual - expected).abs() < 1e-12);
    }
    let dot = u_dir.x * normal.x + u_dir.y * normal.y + u_dir.z * normal.z;
    let norm = (u_dir.x * u_dir.x + u_dir.y * u_dir.y + u_dir.z * u_dir.z).sqrt();
    assert!(dot.abs() < 1e-12, "u_dir is perpendicular to the normal");
    assert!((norm - 1.0).abs() < 1e-12, "u_dir is a unit vector");
}

fn assert_body(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

#[test]
fn rebar_creates_one_round_bar_with_identity_and_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Rebar,
        rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.2, Some("Bar A")),
    )
    .expect("REBAR");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].curves, 1, "one circular section");
        assert_eq!(calls[0].direction, p(1.0, 0.0, 0.0));
        assert!((calls[0].distance - 2.0).abs() < 1e-12);
        assert_circle(
            &calls[0].profile[0],
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            0.1,
        );
    }
    let element = drawing(&app).bim_element(id).expect("rebar identity");
    assert_native(element, "rebar", "Bar A");
    assert!((real_in(element, "Dimensions", "Length") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Diameter") - 0.2).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Radius") - 0.1).abs() < 1e-12);
    let volume = std::f64::consts::PI * 0.1 * 0.1 * 2.0;
    assert!((real_in(element, "Dimensions", "Volume") - volume).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "rebar");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Bar A");
    for (key, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("StartZ", 0.0),
        ("EndX", 2.0),
        ("EndY", 0.0),
        ("EndZ", 0.0),
    ] {
        assert!((real_in(element, "Identity Data", key) - expected).abs() < 1e-12);
    }
    assert!(!has_pset(element, "Level"));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "rebar.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));

    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert!(drawing(&app).entity(id).is_some());
    assert!(drawing(&app).bim_element(id).is_some());
}

#[test]
fn rebar_angled_and_vertical_baselines_follow_their_unit_direction() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let angled = execute(
        &mut app,
        &mut session,
        CommandId::Rebar,
        rebar_payload(p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0), 0.1, None),
    )
    .expect("angled REBAR");
    let vertical = execute(
        &mut app,
        &mut session,
        CommandId::Rebar,
        rebar_payload(p(1.0, 2.0, 3.0), p(1.0, 2.0, 7.0), 0.25, None),
    )
    .expect("vertical REBAR");
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].direction, p(0.6, 0.8, 0.0));
        assert!((calls[0].distance - 5.0).abs() < 1e-12);
        assert_eq!(calls[1].direction, p(0.0, 0.0, 1.0));
        assert!((calls[1].distance - 4.0).abs() < 1e-12);
        assert_circle(
            &calls[0].profile[0],
            p(0.0, 0.0, 0.0),
            p(0.6, 0.8, 0.0),
            0.05,
        );
        assert_circle(
            &calls[1].profile[0],
            p(1.0, 2.0, 3.0),
            p(0.0, 0.0, 1.0),
            0.125,
        );
    }
    let first = drawing(&app)
        .bim_element(EntityId(angled.objects[0].0))
        .expect("angled identity");
    assert_native(first, "rebar", "Rebar 1");
    let second = drawing(&app)
        .bim_element(EntityId(vertical.objects[0].0))
        .expect("vertical identity");
    assert_native(second, "rebar", "Rebar 2");
    assert!((real_in(second, "Identity Data", "StartZ") - 3.0).abs() < 1e-12);
    assert!((real_in(second, "Identity Data", "EndZ") - 7.0).abs() < 1e-12);
}

#[test]
fn rebar_refuses_invalid_geometry_before_any_write() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    for (payload, marker) in [
        (
            rebar_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 0.1, None),
            "rebar.length",
        ),
        (
            rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, None),
            "rebar.diameter",
        ),
        (
            rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), -0.1, None),
            "rebar.diameter",
        ),
        (
            rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), f64::NAN, None),
            "rebar.diameter",
        ),
        (
            rebar_payload(p(f64::NAN, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.1, None),
            "rebar.point",
        ),
        (
            rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.1, Some("  ")),
            "rebar.name",
        ),
        (CommandPayload::None, "rebar.payload"),
    ] {
        assert_refusal(&mut app, &mut session, CommandId::Rebar, payload, marker);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "no modeler call on refusal"
    );
}

#[test]
fn rebar_and_rebar_set_without_a_modeler_refuse_by_name() {
    let (mut app, mut session) = app();
    for payload in [
        rebar_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.2, None),
        set_payload(p(0.0, 0.0, 0.0), p(4.0, 0.0, 0.0), 2.0, 0.1, 1.0, None),
    ] {
        let id = if matches!(
            &payload,
            CommandPayload::Architecture(ArchCommand::Rebar(_))
        ) {
            CommandId::Rebar
        } else {
            CommandId::RebarSet
        };
        let error = execute(&mut app, &mut session, id, payload).expect_err("no modeler");
        assert!(
            error
                .to_string()
                .contains("unsupported-runtime: solid-modeler"),
            "{error}"
        );
    }
    assert_eq!(drawing(&app).revision(), Revision(0));
    assert_eq!(drawing(&app).entities().count(), 0);
    let undo = app
        .history
        .get(&DocumentId(1))
        .map(|h| h.undo_depth())
        .unwrap_or(0);
    assert_eq!(undo, 0);
}

#[test]
fn rebar_set_creates_five_bars_with_identity_on_the_first() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(
            p(0.0, 0.0, 0.0),
            p(4.0, 0.0, 0.0),
            2.0,
            0.1,
            1.0,
            Some("Set A"),
        ),
    )
    .expect("REBARSET");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 5);
    assert_eq!(drawing(&app).entities().count(), 5);
    for (index, object) in outcome.objects.iter().enumerate() {
        let id = EntityId(object.0);
        assert_body(&app, id);
        assert_eq!(
            drawing(&app).bim_element(id).is_some(),
            index == 0,
            "only the first bar carries the set identity"
        );
    }
    let id = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(id).expect("set identity");
    assert_native(element, "rebar_set", "Set A");
    assert_eq!(int_in(element, "Dimensions", "Count"), 5);
    assert!((real_in(element, "Dimensions", "BarLength") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Diameter") - 0.1).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Radius") - 0.05).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Spacing") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "DistributionLength") - 4.0).abs() < 1e-12);
    let volume = 5.0 * std::f64::consts::PI * 0.05 * 0.05 * 2.0;
    assert!((real_in(element, "Dimensions", "Volume") - volume).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "rebar_set");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Set A");
    for (key, expected) in [
        ("StartX", 0.0),
        ("StartY", 0.0),
        ("EndX", 4.0),
        ("EndY", 0.0),
    ] {
        assert!((real_in(element, "Identity Data", key) - expected).abs() < 1e-12);
    }
    assert!(!has_pset(element, "Level"));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "rebarset.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("5 bars, spacing 1, diameter 0.1"),
        "{message}"
    );

    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 5);
        for (index, call) in calls.iter().enumerate() {
            assert_eq!(call.curves, 1, "one circular section per bar");
            assert_eq!(call.direction, p(0.0, 1.0, 0.0), "horizontal left normal");
            assert!((call.distance - 2.0).abs() < 1e-12);
            assert_circle(
                &call.profile[0],
                p(index as f64, 0.0, 0.0),
                p(0.0, 1.0, 0.0),
                0.05,
            );
        }
    }

    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(drawing(&app).entities().count(), 0);
    assert!(drawing(&app).bim_element(id).is_none());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert_eq!(drawing(&app).entities().count(), 5);
    assert!(drawing(&app).bim_element(id).is_some());
}

#[test]
fn rebar_set_rounds_the_count_down_and_uses_the_left_normal() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    // D = 3.5, spacing 1 -> floor(3.5) + 1 = 4 bars.
    let first = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(3.5, 0.0, 0.0), 1.0, 0.2, 1.0, None),
    )
    .expect("REBARSET");
    assert_eq!(first.objects.len(), 4);
    // D = 0.3, spacing 0.1 -> 4 bars; the epsilon absorbs 0.3 / 0.1 < 3.
    let second = execute(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(0.0, 0.3, 0.0), 1.0, 0.2, 0.1, None),
    )
    .expect("REBARSET");
    assert_eq!(second.objects.len(), 4);
    assert_eq!(drawing(&app).revision(), Revision(2));
    assert_eq!(drawing(&app).entities().count(), 8);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 8);
        // Distribution along +Y -> horizontal left normal (-1, 0, 0).
        assert_eq!(calls[4].direction, p(-1.0, 0.0, 0.0));
        assert_circle(
            &calls[4].profile[0],
            p(0.0, 0.0, 0.0),
            p(-1.0, 0.0, 0.0),
            0.1,
        );
        assert_circle(
            &calls[5].profile[0],
            p(0.0, 0.1, 0.0),
            p(-1.0, 0.0, 0.0),
            0.1,
        );
    }
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(first.objects[0].0))
            .and_then(|element| element.name.as_deref()),
        Some("RebarSet 1")
    );
    assert_eq!(
        drawing(&app)
            .bim_element(EntityId(second.objects[0].0))
            .and_then(|element| element.name.as_deref()),
        Some("RebarSet 2")
    );
}

#[test]
fn rebar_set_refuses_more_than_the_bar_cap_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    // D = 512, spacing 1 -> 513 bars, one more than the supported maximum.
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RebarSet,
        set_payload(p(0.0, 0.0, 0.0), p(512.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
        "rebarset.count",
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        0,
        "cap refusal calls no modeler"
    );
    assert_eq!(drawing(&app).revision(), Revision(0));
    assert_eq!(drawing(&app).entities().count(), 0);
}

#[test]
fn rebar_set_refuses_invalid_parameters_and_payload_before_any_write() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    for (payload, marker) in [
        (
            set_payload(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
            "rebarset.length",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 0.0, 0.1, 1.0, None),
            "rebarset.bar_length",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.0, 1.0, None),
            "rebarset.diameter",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 0.0, None),
            "rebarset.spacing",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, f64::NAN, None),
            "rebarset.spacing",
        ),
        (
            set_payload(p(f64::NAN, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 1.0, None),
            "rebarset.point",
        ),
        (
            set_payload(p(0.0, 0.0, 1.0), p(2.0, 0.0, 1.0), 1.0, 0.1, 1.0, None),
            "rebarset.plane",
        ),
        (
            set_payload(p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), 1.0, 0.1, 1.0, Some(" ")),
            "rebarset.name",
        ),
        (CommandPayload::None, "rebarset.payload"),
    ] {
        assert_refusal(&mut app, &mut session, CommandId::RebarSet, payload, marker);
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "no modeler call on refusal"
    );
}
