//! Round-2 BIM contracts: `BIMZONE`, `HVACZONE` and `MASSINSITU`.
//!
//! Zones share the region path with `ROOM`/`BIMAREA`/`BIMSPACE`, so their
//! boundaries, psets, names, diagnostics and undo follow the same rules. Mass
//! uses the shared fake extrude modeler, pinning profile validation, extrude
//! arguments, one revision / one undo step and the declared BIM identity.
//!
//! The `MASSINSITU` tests live in `bim_r2_zone_mass.rs` (file-size limit);
//! they import the shared zone fixture helpers from here.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimValue};

pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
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

pub(crate) fn circle(id: u128) -> DbEntity {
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

pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

pub(crate) fn app() -> (Application, SessionState) {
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

pub(crate) fn execute(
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

pub(crate) fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

pub(crate) fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

pub(crate) fn add_rows(app: &mut Application, rows: Vec<DbEntity>) {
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
pub(crate) fn add_closed_rect(
    app: &mut Application,
    first: u128,
    width: f64,
    depth: f64,
    z: f64,
) {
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

pub(crate) fn select_rect(session: &mut SessionState, first: u128) {
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(first + index)));
}

pub(crate) fn add_ground_level(app: &mut Application, session: &mut SessionState) {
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

pub(crate) fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

pub(crate) fn text_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a str {
    match value_in(element, set, name) {
        BimValue::Text(value) => value.as_str(),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

pub(crate) fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

pub(crate) fn same_point(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

pub(crate) fn assert_refusal(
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
