//! Round-2 BIM contracts: `BIMZONE`, `HVACZONE` and `MASSINSITU`.
//!
//! Zones share the region path with `ROOM`/`BIMAREA`/`BIMSPACE`, so their
//! boundaries, psets, names, diagnostics and undo follow the same rules. Mass
//! uses the shared fake extrude modeler, pinning profile validation, extrude
//! arguments, one revision / one undo step and the declared BIM identity.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};
use cad_domain::{BrepCurve, Registration};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn row(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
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

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    row(id, "AcDbLine", SemanticGeometry::Line { start, end })
}

fn circle(id: u128) -> DbEntity {
    row(
        id,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 1.0,
        },
    )
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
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

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn add_rows(app: &mut Application, rows: Vec<DbEntity>) {
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .unwrap()
            .drawing,
    );
    let mut staged = drawing
        .begin_drawing_transaction("fixture", crate::app_drawing::next_transaction_id())
        .expect("fixture transaction");
    for entity in rows {
        staged.insert_entity(entity).expect("fixture row");
    }
    staged.commit().expect("fixture commit");
}

/// Insert a closed axis-aligned rectangle as four LINE rows starting at `first`.
fn add_closed_rect(app: &mut Application, first: u128, width: f64, depth: f64, z: f64) {
    add_rows(
        app,
        vec![
            line(first, p(0.0, 0.0, z), p(width, 0.0, z)),
            line(first + 1, p(width, 0.0, z), p(width, depth, z)),
            line(first + 2, p(width, depth, z), p(0.0, depth, z)),
            line(first + 3, p(0.0, depth, z), p(0.0, 0.0, z)),
        ],
    );
}

fn select_rect(session: &mut SessionState, first: u128) {
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(first + index)));
}

fn add_ground_level(app: &mut Application, session: &mut SessionState) {
    let payload = CommandPayload::Architecture(ArchCommand::Level(LevelInput {
        elevation: 0.0,
        name: Some("Ground".into()),
    }));
    execute(app, session, CommandId::Level, payload).expect("LEVEL");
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

fn same_point(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before = drawing(app).revision();
    let entities = entity_count(app);
    let undo = undo_depth(app);
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), before, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal adds no entity");
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
}

fn body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

fn assert_zone(
    id: CommandId,
    payload: fn(&str) -> CommandPayload,
    explicit: &str,
    auto_name: &str,
    category: &str,
    pset_name: &str,
    marker: &str,
) {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 1101, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1101);
    let before = drawing(&app).revision();
    let outcome = execute(&mut app, &mut session, id, payload(explicit)).expect("zone");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 2, "boundary + area label");
    assert_eq!(outcome.diagnostics[0].code, format!("{marker}.created"));
    let zone_id = EntityId(outcome.objects[0].0);
    assert!(matches!(
        &drawing(&app).entity(zone_id).expect("boundary").geometry,
        SemanticGeometry::Polyline { closed: true, points, .. } if points.len() == 4
    ));
    let element = drawing(&app).bim_element(zone_id).expect("zone identity");
    assert_native_element(element, category, explicit);
    assert_eq!(text_in(element, pset_name, "Name"), explicit);
    assert_eq!(text_in(element, pset_name, "Category"), category);
    assert!((real_in(element, pset_name, "Area") - 12.0).abs() < 1e-12);
    assert!((real_in(element, pset_name, "Perimeter") - 14.0).abs() < 1e-12);
    assert!(drawing(&app).entities().any(|entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text.starts_with(explicit)
        )
    }));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(zone_id).is_none());
    assert!(drawing(&app).bim_element(zone_id).is_none());
    assert_eq!(undo_depth(&app), 0);
    let auto = execute(&mut app, &mut session, id, CommandPayload::None).expect("auto");
    assert_eq!(auto.diagnostics[0].code, format!("{marker}.created"));
    let auto_element = drawing(&app)
        .bim_element(EntityId(auto.objects[0].0))
        .expect("auto identity");
    assert_native_element(auto_element, category, auto_name);
    assert_eq!(text_in(auto_element, pset_name, "Category"), category);
    assert_eq!(undo_depth(&app), 1);
}

#[test]
fn bimzone_binds_selected_boundary_and_undoes() {
    assert_zone(
        CommandId::BimZone,
        |name| CommandPayload::Architecture(ArchCommand::BimZone(RoomInput { name: name.into() })),
        "Zone A",
        "Zone 1",
        "zone",
        "Zone Data",
        "bimzone",
    );
}

#[test]
fn hvaczone_binds_selected_boundary_and_undoes() {
    assert_zone(
        CommandId::HvacZone,
        |name| CommandPayload::Architecture(ArchCommand::HvacZone(RoomInput { name: name.into() })),
        "HVAC A",
        "HvacZone 1",
        "hvac_zone",
        "HVAC Zone Data",
        "hvaczone",
    );
}

#[test]
fn region_commands_refuse_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    macro_rules! refuse {
        ($id:expr, $payload:expr, $marker:expr) => {
            assert_refusal(&mut app, &mut session, $id, $payload, $marker)
        };
    }
    let zone = |name: &str| {
        CommandPayload::Architecture(ArchCommand::BimZone(RoomInput { name: name.into() }))
    };
    let hvac = |name: &str| {
        CommandPayload::Architecture(ArchCommand::HvacZone(RoomInput { name: name.into() }))
    };
    refuse!(
        CommandId::BimZone,
        zone("Zone A"),
        "bimzone.selection_empty"
    );
    refuse!(
        CommandId::HvacZone,
        hvac("HVAC A"),
        "hvaczone.selection_empty"
    );
    refuse!(CommandId::BimZone, zone("   "), "bimzone.name");
    refuse!(CommandId::HvacZone, hvac(""), "hvaczone.name");
    refuse!(CommandId::BimZone, hvac("Zone A"), "bimzone.payload");
    refuse!(CommandId::HvacZone, zone("HVAC A"), "hvaczone.payload");
    add_closed_rect(&mut app, 1101, 4.0, 3.0, 0.0);
    session.selection = SelectionSet::from_refs((0..3u128).map(|index| ref_of(1101 + index)));
    refuse!(
        CommandId::BimZone,
        zone("Zone A"),
        "extrude.profile_not_closed"
    );
    refuse!(
        CommandId::HvacZone,
        hvac("HVAC A"),
        "extrude.profile_not_closed"
    );
}

#[test]
fn room_region_behavior_is_unchanged() {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 1301, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1301);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Room,
        CommandPayload::None,
    )
    .expect("ROOM");
    assert_eq!(outcome.objects.len(), 2, "boundary + area label");
    assert_eq!(outcome.diagnostics[0].code, "room.created");
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("room identity");
    assert_native_element(element, "room", "Room 1");
    assert_eq!(text_in(element, "Room Data", "Category"), "room");
    assert!((real_in(element, "Room Data", "Area") - 12.0).abs() < 1e-12);
    assert!((real_in(element, "Room Data", "Perimeter") - 14.0).abs() < 1e-12);
    assert_eq!(undo_depth(&app), 1);
}

#[test]
fn mass_insitu_extrudes_profile_and_undoes() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_ground_level(&mut app, &mut session);
    add_closed_rect(&mut app, 1201, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1201);
    let undo_before = undo_depth(&app);
    let before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: Some("Mass A".into()),
        })),
    )
    .expect("MASSINSITU");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_eq!(entity_count(&app), entities_before + 1, "one new entity");
    assert_eq!(outcome.objects.len(), 1, "one mass body");
    assert_eq!(outcome.diagnostics[0].code, "mass.created");
    let mass_id = EntityId(outcome.objects[0].0);
    body_row(&app, mass_id);
    let element = drawing(&app).bim_element(mass_id).expect("mass identity");
    assert_native_element(element, "mass", "Mass A");
    for (name, expected) in [("Height", 2.0), ("Area", 12.0), ("Volume", 24.0)] {
        let actual = real_in(element, "Dimensions", name);
        assert!((actual - expected).abs() < 1e-12, "{name}: {actual}");
    }
    assert_eq!(text_in(element, "Identity Data", "Category"), "mass");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Mass A");
    assert_eq!(text_in(element, "Level", "Name"), "Ground");
    assert!(real_in(element, "Level", "BaseOffset").abs() < 1e-12);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        let call = &calls[0];
        assert_eq!(call.curves, 4);
        assert!((call.distance - 2.0).abs() < 1e-12);
        assert!(same_point(call.direction, p(0.0, 0.0, 1.0)));
        assert_eq!(call.profile.len(), 4);
        for (index, curve) in call.profile.iter().enumerate() {
            let BrepCurve::Line { start, end } = curve else {
                panic!("the mass profile must be straight");
            };
            let BrepCurve::Line { start: next, .. } = &call.profile[(index + 1) % 4] else {
                panic!("the mass profile must be straight");
            };
            assert!(same_point(*end, *next), "the mass profile must close");
            assert!(start.z.abs() < 1e-12 && end.z.abs() < 1e-12);
        }
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(mass_id).is_none());
    assert!(drawing(&app).bim_element(mass_id).is_none());
    assert_eq!(undo_depth(&app), undo_before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(drawing(&app).entity(mass_id).is_some());
    assert_eq!(undo_depth(&app), undo_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let auto = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: None,
        })),
    )
    .expect("MASSINSITU auto");
    assert_eq!(auto.diagnostics[0].code, "mass.created");
    let auto_element = drawing(&app)
        .bim_element(EntityId(auto.objects[0].0))
        .expect("auto mass identity");
    assert_native_element(auto_element, "mass", "Mass 1");
    assert!((real_in(auto_element, "Dimensions", "Volume") - 24.0).abs() < 1e-12);
}

#[test]
fn mass_insitu_refuses_invalid_inputs_without_writing() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    macro_rules! refuse {
        ($payload:expr, $marker:expr) => {
            assert_refusal(&mut app, &mut session, CommandId::Mass, $payload, $marker)
        };
    }
    add_closed_rect(&mut app, 1401, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1401);
    let mass = |height: f64, name: Option<&str>| {
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height,
            name: name.map(str::to_string),
        }))
    };
    for height in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        refuse!(mass(height, Some("Mass A")), "mass.height");
    }
    refuse!(CommandPayload::None, "mass.payload");
    let wrong = CommandPayload::Architecture(ArchCommand::BimZone(RoomInput {
        name: "Zone".into(),
    }));
    refuse!(wrong, "mass.payload");
    refuse!(mass(2.0, Some("   ")), "mass.name");
    session.selection = SelectionSet::from_refs(Vec::<SelectionRef>::new());
    refuse!(mass(2.0, Some("Mass A")), "mass.selection");
    session.selection = SelectionSet::from_refs((0..3u128).map(|index| ref_of(1401 + index)));
    refuse!(mass(2.0, Some("Mass A")), "mass.profile");
    add_rows(&mut app, vec![circle(1450)]);
    session.selection = SelectionSet::from_refs(std::iter::once(ref_of(1450)));
    refuse!(mass(2.0, Some("Mass A")), "mass.profile");
    assert!(
        calls.lock().unwrap().is_empty(),
        "refusals never reach the modeler"
    );
}

#[test]
fn mass_insitu_refuses_without_a_solid_modeler() {
    let (mut app, mut session) = app();
    add_closed_rect(&mut app, 1501, 4.0, 3.0, 0.0);
    select_rect(&mut session, 1501);
    let before = drawing(&app).revision();
    let entities = entity_count(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Mass,
        CommandPayload::Architecture(ArchCommand::Mass(MassInput {
            height: 2.0,
            name: Some("Mass A".into()),
        })),
    )
    .expect_err("no modeler");
    let text = match error {
        CadError::Unsupported(text) => text,
        other => panic!("expected Unsupported, got {other:?}"),
    };
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), 0);
}
