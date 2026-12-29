//! Round-1 MEP equipment contracts: `MECHANICALEQUIPMENT`, `PLUMBINGFIXTURE`,
//! `ELECTRICALEQUIPMENT` and `LIGHTINGFIXTURE`.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these tests pin validation, the centred rectangle profile, extrude arguments,
//! one revision / one undo step, declared BIM identity and named refusals
//! independently of the kernel.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue, DrawingDatabaseBuilder, Layer};
use cad_domain::BrepCurve;

#[derive(Clone, Copy)]
enum K {
    Mechanical,
    Plumbing,
    Electrical,
    Lighting,
}

impl K {
    const ALL: [K; 4] = [K::Mechanical, K::Plumbing, K::Electrical, K::Lighting];

    fn id(self) -> CommandId {
        match self {
            K::Mechanical => CommandId::MechanicalEquipment,
            K::Plumbing => CommandId::PlumbingFixture,
            K::Electrical => CommandId::ElectricalEquipment,
            K::Lighting => CommandId::LightingFixture,
        }
    }

    fn payload(self, input: EquipmentInput) -> CommandPayload {
        let architecture = match self {
            K::Mechanical => ArchCommand::MechanicalEquipment(input),
            K::Plumbing => ArchCommand::PlumbingFixture(input),
            K::Electrical => ArchCommand::ElectricalEquipment(input),
            K::Lighting => ArchCommand::LightingFixture(input),
        };
        CommandPayload::Architecture(architecture)
    }

    fn command(self) -> &'static str {
        match self {
            K::Mechanical => "MECHANICALEQUIPMENT",
            K::Plumbing => "PLUMBINGFIXTURE",
            K::Electrical => "ELECTRICALEQUIPMENT",
            K::Lighting => "LIGHTINGFIXTURE",
        }
    }

    fn category(self) -> &'static str {
        match self {
            K::Mechanical => "mechanical_equipment",
            K::Plumbing => "plumbing_fixture",
            K::Electrical => "electrical_equipment",
            K::Lighting => "lighting_fixture",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            K::Mechanical => "MechanicalEquipment",
            K::Plumbing => "PlumbingFixture",
            K::Electrical => "ElectricalEquipment",
            K::Lighting => "LightingFixture",
        }
    }

    fn marker(self) -> &'static str {
        match self {
            K::Mechanical => "mechanicalequipment",
            K::Plumbing => "plumbingfixture",
            K::Electrical => "electricalequipment",
            K::Lighting => "lightingfixture",
        }
    }
}

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn input(
    cx: f64,
    cy: f64,
    width: f64,
    depth: f64,
    height: f64,
    name: Option<&str>,
) -> EquipmentInput {
    EquipmentInput {
        center: p(cx, cy, 0.0),
        width,
        depth,
        height,
        name: name.map(str::to_string),
    }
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

fn run(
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

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    entities: usize,
    elements: usize,
    revision: Revision,
    undo: usize,
}

fn snapshot(app: &Application) -> Snapshot {
    Snapshot {
        entities: drawing(app).entities().count(),
        elements: drawing(app).bim_elements().len(),
        revision: drawing(app).revision(),
        undo: undo_depth(app),
    }
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) -> String {
    let before = snapshot(app);
    let error = run(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(&snapshot(app), &before, "a refusal writes nothing");
    text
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

fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn text_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a str {
    match value_in(element, set, name) {
        BimValue::Text(value) => value.as_str(),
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

fn assert_equipment_element(
    element: &BimElement,
    kind: K,
    name: &str,
    cx: f64,
    cy: f64,
    width: f64,
    depth: f64,
    height: f64,
) {
    assert_native_element(element, kind.category(), name);
    assert_eq!(element.psets.len(), 2);
    assert_eq!(element.psets[0].name, "Dimensions");
    assert_eq!(element.psets[1].name, "Identity Data");
    for (key, expected) in [
        ("Width", width),
        ("Depth", depth),
        ("Height", height),
        ("Area", width * depth),
        ("Volume", width * depth * height),
    ] {
        let actual = real_in(element, "Dimensions", key);
        assert!(
            (actual - expected).abs() < 1e-12,
            "Dimensions.{key}: {actual} != {expected}"
        );
    }
    assert_eq!(
        text_in(element, "Identity Data", "Category"),
        kind.category()
    );
    assert_eq!(text_in(element, "Identity Data", "Name"), name);
    for (key, expected) in [("CenterX", cx), ("CenterY", cy), ("CenterZ", 0.0)] {
        let actual = real_in(element, "Identity Data", key);
        assert!(
            (actual - expected).abs() < 1e-12,
            "Identity Data.{key}: {actual} != {expected}"
        );
    }
}

fn assert_box_profile(call: &ExtrudeCall, cx: f64, cy: f64, width: f64, depth: f64, height: f64) {
    assert_eq!(call.curves, 4);
    assert_eq!(call.direction, p(0.0, 0.0, 1.0));
    assert!((call.distance - height).abs() < 1e-12);
    assert_eq!(call.profile.len(), 4);
    let corners = [
        p(cx - width * 0.5, cy - depth * 0.5, 0.0),
        p(cx + width * 0.5, cy - depth * 0.5, 0.0),
        p(cx + width * 0.5, cy + depth * 0.5, 0.0),
        p(cx - width * 0.5, cy + depth * 0.5, 0.0),
    ];
    let mut seen: Vec<Point3> = Vec::new();
    for (index, curve) in call.profile.iter().enumerate() {
        let BrepCurve::Line { start, end } = curve else {
            panic!("an equipment profile is four LINE segments");
        };
        assert!(
            start.z.abs() < 1e-12 && end.z.abs() < 1e-12,
            "footprint z = 0"
        );
        let BrepCurve::Line {
            start: next_start, ..
        } = &call.profile[(index + 1) % 4]
        else {
            panic!("an equipment profile is four LINE segments");
        };
        assert_eq!(end, next_start, "the four lines close the rectangle");
        for point in [start, end] {
            if !seen.contains(point) {
                seen.push(*point);
            }
        }
    }
    assert_eq!(seen.len(), 4, "four distinct corners");
    for corner in corners {
        assert!(seen.contains(&corner), "missing corner {corner:?}");
    }
}

#[test]
fn equipment_commands_create_box_bodies_with_psets_and_diagnostics() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let calls = with_modeler(&mut app);
        let before = snapshot(&app);
        let outcome = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(1.5, -2.0, 2.0, 1.0, 0.5, None)),
        )
        .unwrap_or_else(|error| panic!("{}: {error:?}", kind.command()));
        assert_eq!(outcome.objects.len(), 1);
        let after = snapshot(&app);
        assert_eq!(after.entities, before.entities + 1);
        assert_eq!(after.elements, before.elements + 1);
        assert_eq!(after.revision, Revision(before.revision.0 + 1));
        assert_eq!(after.undo, before.undo + 1);

        let id = EntityId(outcome.objects[0].0);
        assert_body_row(&app, id);
        {
            let calls = calls.lock().unwrap();
            assert_eq!(calls.len(), 1, "{}: one extrusion", kind.command());
            assert_box_profile(&calls[0], 1.5, -2.0, 2.0, 1.0, 0.5);
        }
        let name = format!("{} 1", kind.prefix());
        let element = drawing(&app).bim_element(id).expect("equipment identity");
        assert_equipment_element(element, kind, &name, 1.5, -2.0, 2.0, 1.0, 0.5);
        assert_eq!(outcome.diagnostics.len(), 1);
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!(diagnostic.object, outcome.objects.first().copied());
        assert_eq!(diagnostic.code, format!("{}.created", kind.marker()));
        assert_eq!(
            diagnostic.message,
            format!("{}: created `{name}` (2 x 1 x 0.5)", kind.command())
        );
    }
}

#[test]
fn equipment_names_explicit_and_counted_auto() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let _calls = with_modeler(&mut app);
        let first = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(0.0, 0.0, 2.0, 2.0, 1.0, Some("Unit A"))),
        )
        .expect("explicit name");
        let second = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(3.0, 0.0, 2.0, 2.0, 1.0, None)),
        )
        .expect("auto name");
        let first_id = EntityId(first.objects[0].0);
        let second_id = EntityId(second.objects[0].0);
        let first_element = drawing(&app).bim_element(first_id).expect("first identity");
        assert_eq!(first_element.name.as_deref(), Some("Unit A"));
        assert_eq!(text_in(first_element, "Identity Data", "Name"), "Unit A");
        let second_name = format!("{} 2", kind.prefix());
        let second_element = drawing(&app)
            .bim_element(second_id)
            .expect("second identity");
        assert_eq!(second_element.name.as_deref(), Some(second_name.as_str()));
        assert_eq!(
            text_in(second_element, "Identity Data", "Name"),
            second_name.as_str()
        );
        assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    }
}

#[test]
fn equipment_refuses_invalid_dimensions_points_and_names_without_writing() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let _calls = with_modeler(&mut app);
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for field in 0..3 {
                let mut bad = input(1.0, 2.0, 2.0, 1.0, 0.5, None);
                let field_name = match field {
                    0 => {
                        bad.width = value;
                        "width"
                    }
                    1 => {
                        bad.depth = value;
                        "depth"
                    }
                    _ => {
                        bad.height = value;
                        "height"
                    }
                };
                let marker = format!("{}.{}", kind.marker(), field_name);
                assert_refusal(
                    &mut app,
                    &mut session,
                    kind.id(),
                    kind.payload(bad),
                    &marker,
                );
            }
        }
        for center in [
            p(f64::NAN, 0.0, 0.0),
            p(0.0, f64::INFINITY, 0.0),
            p(0.0, 0.0, f64::NEG_INFINITY),
        ] {
            let mut bad = input(1.0, 2.0, 2.0, 1.0, 0.5, None);
            bad.center = center;
            let marker = format!("{}.point", kind.marker());
            let text = assert_refusal(
                &mut app,
                &mut session,
                kind.id(),
                kind.payload(bad),
                &marker,
            );
            assert!(text.contains("center"), "{text}");
        }
        let long_name = "x".repeat(65);
        for name in ["", "   ", long_name.as_str(), "bad\nname"] {
            let bad = input(1.0, 2.0, 2.0, 1.0, 0.5, Some(name));
            let marker = format!("{}.name", kind.marker());
            assert_refusal(
                &mut app,
                &mut session,
                kind.id(),
                kind.payload(bad),
                &marker,
            );
        }
    }
}

#[test]
fn equipment_refuses_other_payload_variants_by_name() {
    for (index, kind) in K::ALL.into_iter().enumerate() {
        let (mut app, mut session) = app();
        let _calls = with_modeler(&mut app);
        let other = K::ALL[(index + 1) % K::ALL.len()];
        let marker = format!("{}.payload", kind.marker());
        let text = assert_refusal(
            &mut app,
            &mut session,
            kind.id(),
            other.payload(input(1.0, 2.0, 2.0, 1.0, 0.5, None)),
            &marker,
        );
        assert!(
            text.contains("takes <x> <y> <width> <depth> <height> [name]"),
            "{text}"
        );
        assert_refusal(
            &mut app,
            &mut session,
            kind.id(),
            CommandPayload::None,
            &marker,
        );
    }
}

#[test]
fn equipment_without_a_modeler_is_refused_with_the_stable_marker() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let before = snapshot(&app);
        let error = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(1.0, 2.0, 2.0, 1.0, 0.5, None)),
        )
        .expect_err("must refuse without a modeler");
        let text = format!("{error:?}");
        assert!(
            text.contains("unsupported-runtime: solid-modeler"),
            "{}: {text}",
            kind.command()
        );
        assert_eq!(&snapshot(&app), &before, "a refusal writes nothing");
    }
}

#[test]
fn equipment_is_one_undo_step_and_round_trips_through_undo_redo() {
    for kind in K::ALL {
        let (mut app, mut session) = app();
        let _calls = with_modeler(&mut app);
        let before = snapshot(&app);
        let outcome = run(
            &mut app,
            &mut session,
            kind.id(),
            kind.payload(input(0.0, 0.0, 2.0, 1.0, 1.0, None)),
        )
        .expect("create");
        let id = EntityId(outcome.objects[0].0);
        assert!(drawing(&app).entity(id).is_some());
        assert!(drawing(&app).bim_element(id).is_some());
        assert_eq!(undo_depth(&app), before.undo + 1);

        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert!(drawing(&app).entity(id).is_none());
        assert!(drawing(&app).bim_element(id).is_none());
        assert_eq!(drawing(&app).entities().count(), before.entities);
        assert_eq!(drawing(&app).bim_elements().len(), before.elements);
        assert_eq!(undo_depth(&app), before.undo);

        run(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo");
        assert!(drawing(&app).entity(id).is_some());
        assert_bim_restored(&app, id, kind);
    }
}

fn assert_bim_restored(app: &Application, id: EntityId, kind: K) {
    let element = drawing(app).bim_element(id).expect("redone identity");
    let name = format!("{} 1", kind.prefix());
    assert_equipment_element(element, kind, &name, 0.0, 0.0, 2.0, 1.0, 1.0);
}
