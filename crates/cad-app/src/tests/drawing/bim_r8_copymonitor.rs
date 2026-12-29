//! Round-8 BIM change monitoring: `COPYMONITOR` and `COORDINATIONREVIEW`.
//!
//! `COPYMONITOR <dx> <dy> <dz>` copies 1..=16 selected whole BIM elements by
//! a pure translation, gives each copy a fresh entity + BIM row, and records a
//! `Monitor Data` pset pointing at the selected source with a 64-bit FNV-1a
//! fingerprint. One revision, one transaction, one undo step; undo/redo
//! removes/restores both rows.
//!
//! `COORDINATIONREVIEW` is a read-only scan of every BIM row with a
//! `Monitor Data` pset: a missing source entity/BIM row reports
//! `coordinationreview.source_missing`, a recomputed fingerprint that differs
//! reports `coordinationreview.changed`, and a clean scan returns no
//! diagnostics. The review changes no entity, revision or undo depth and never
//! clears the marker.
//!
//! The fixtures create ordinary `LINE` entities with BIM identity directly in
//! `DrawingDatabaseBuilder` (no solid modeler needed). Every refusal is
//! checked for zero revision, entity, BIM and undo changes.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{entity_count, execute, p, same_point, undo_depth};
use super::*;
use crate::command_payload::CopyMonitorInput;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

// ---- fixture helpers --------------------------------------------------------

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn wall(name: &str) -> BimElement {
    BimElement {
        category: Some("wall".into()),
        name: Some(name.into()),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: vec![BimPropertySet {
            name: "Identity Data".into(),
            properties: vec![BimProperty {
                name: "Mark".into(),
                value: BimValue::Text("A-1".into()),
            }],
        }],
        evidence: BimEvidence::Declared,
    }
}

fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p(x0, y0, 0.0),
        end: p(x1, y1, 0.0),
    }
}

fn entity_typed(id: u128, geometry: SemanticGeometry, type_key: &str) -> DbEntity {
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

fn entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
    entity_typed(id, geometry, "AcDbLine")
}

fn fixture_rows(
    rows: Vec<(u128, SemanticGeometry, Option<BimElement>)>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, geometry, element) in rows {
        builder.insert_entity(entity(id, geometry)).unwrap();
        if let Some(element) = element {
            builder.set_entity_bim(EntityId(id), element).unwrap();
        }
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn fixture(rows: Vec<(u128, SemanticGeometry, BimElement)>) -> (Application, SessionState) {
    fixture_rows(
        rows.into_iter()
            .map(|(id, geometry, element)| (id, geometry, Some(element)))
            .collect(),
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

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection =
        SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
}

fn copy_monitor_payload(dx: f64, dy: f64, dz: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CopyMonitor(CopyMonitorInput { dx, dy, dz }))
}

fn copy_monitor(
    app: &mut Application,
    session: &mut SessionState,
    dx: f64,
    dy: f64,
    dz: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::CopyMonitor,
        copy_monitor_payload(dx, dy, dz),
    )
}

fn review(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::CoordinationReview,
        CommandPayload::Architecture(ArchCommand::CoordinationReview),
    )
}

fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let revision = drawing(app).revision();
    let entities = entity_count(app);
    let undo = undo_depth(app);
    let bim = drawing(app).bim_elements().len();
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        drawing(app).revision(),
        revision,
        "refusal keeps the revision"
    );
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
    assert_eq!(
        drawing(app).bim_elements().len(),
        bim,
        "refusal writes no BIM row"
    );
}

fn element_of(app: &Application, id: u128) -> BimElement {
    drawing(app)
        .bim_element(EntityId(id))
        .unwrap_or_else(|| panic!("missing BIM element {id}"))
        .clone()
}

fn monitor_pset(element: &BimElement) -> &BimPropertySet {
    element
        .psets
        .iter()
        .find(|set| set.name == "Monitor Data")
        .unwrap_or_else(|| panic!("missing Monitor Data pset: {:?}", element.psets))
}

fn monitor_value<'a>(element: &'a BimElement, name: &str) -> &'a str {
    match &monitor_pset(element)
        .properties
        .iter()
        .find(|property| property.name == name)
        .unwrap_or_else(|| panic!("missing Monitor Data.{name}"))
        .value
    {
        BimValue::Text(text) => text.as_str(),
        other => panic!("Monitor Data.{name} is not text: {other:?}"),
    }
}

fn message_of<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
        .message
        .as_str()
}

fn line_endpoints(app: &Application, id: u128) -> (Point3, Point3) {
    match &drawing(app).entity(EntityId(id)).expect("entity").geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("entity {id} is not a LINE: {other:?}"),
    }
}

// ---- COPYMONITOR ------------------------------------------------------------

#[test]
fn copymonitor_copies_one_element_with_monitor_data_and_one_undo_step() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);

    select(&mut session, &[1]);
    let outcome = copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("COPYMONITOR");
    assert_eq!(outcome.objects, vec![ObjectId(2)]);
    assert!(outcome.changes.is_some());
    let message = message_of(&outcome, "copymonitor.applied");
    assert!(message.contains("copied 1 element"), "{message}");
    assert!(message.contains("(5, 0, 0)"), "{message}");
    assert!(message.contains("1 -> 2"), "{message}");

    assert_eq!(entity_count(&app), 2);
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);

    let source = drawing(&app).entity(EntityId(1)).expect("source").clone();
    let copy = drawing(&app).entity(EntityId(2)).expect("copy").clone();
    assert_eq!(copy.layer, source.layer);
    assert_eq!(copy.space, source.space);
    assert_eq!(copy.object.type_key, source.object.type_key);
    assert_eq!(copy.draw_order, source.draw_order, "display order is kept");
    assert_eq!(copy.object.source_handle, None);
    let (start, end) = line_endpoints(&app, 2);
    assert!(same_point(start, p(5.0, 0.0, 0.0)));
    assert!(same_point(end, p(6.0, 0.0, 0.0)));
    let (source_start, source_end) = line_endpoints(&app, 1);
    assert!(same_point(source_start, p(0.0, 0.0, 0.0)));
    assert!(same_point(source_end, p(1.0, 0.0, 0.0)));

    let copy_element = element_of(&app, 2);
    assert_eq!(copy_element.name.as_deref(), Some("Wall 1 (Monitored)"));
    assert_eq!(copy_element.category.as_deref(), Some("wall"));
    assert_eq!(
        copy_element
            .psets
            .iter()
            .filter(|set| set.name == "Monitor Data")
            .count(),
        1
    );
    assert_eq!(monitor_value(&copy_element, "SourceEntityId"), "1");
    assert_eq!(monitor_value(&copy_element, "SourceName"), "Wall 1");
    assert_eq!(monitor_value(&copy_element, "SourceCategory"), "wall");
    assert_eq!(monitor_value(&copy_element, "MonitorId"), "monitor:1:2");
    let fingerprint = monitor_value(&copy_element, "SourceFingerprint");
    assert_eq!(fingerprint.len(), 16, "{fingerprint}");
    assert!(
        fingerprint
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch)),
        "lowercase hex expected: {fingerprint}"
    );
    assert!(copy_element
        .psets
        .iter()
        .any(|set| set.name == "Identity Data"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), 1);
    assert_eq!(drawing(&app).bim_elements().len(), 1);
    assert!(drawing(&app).entity(EntityId(2)).is_none());
    assert!(drawing(&app).bim_element(EntityId(2)).is_none());
    assert_eq!(undo_depth(&app), before_undo);
    assert!(drawing(&app).entity(EntityId(1)).is_some());

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(entity_count(&app), 2);
    assert_eq!(
        monitor_value(&element_of(&app, 2), "MonitorId"),
        "monitor:1:2"
    );
}

#[test]
fn copymonitor_multi_select_processes_sources_in_ascending_id_order() {
    let (mut app, mut session) = fixture(vec![
        (1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1")),
        (2, line(10.0, 0.0, 11.0, 0.0), wall("Wall 2")),
    ]);
    select(&mut session, &[2, 1]);
    let outcome = copy_monitor(&mut app, &mut session, 0.0, 3.0, 0.0).expect("COPYMONITOR");
    assert_eq!(outcome.objects, vec![ObjectId(3), ObjectId(4)]);
    let message = message_of(&outcome, "copymonitor.applied");
    assert!(message.contains("copied 2 element"), "{message}");
    assert!(message.contains("(0, 3, 0)"), "{message}");
    assert!(message.contains("1 -> 3, 2 -> 4"), "{message}");
    assert_eq!(entity_count(&app), 4);

    let (start3, end3) = line_endpoints(&app, 3);
    assert!(same_point(start3, p(0.0, 3.0, 0.0)));
    assert!(same_point(end3, p(1.0, 3.0, 0.0)));
    let (start4, end4) = line_endpoints(&app, 4);
    assert!(same_point(start4, p(10.0, 3.0, 0.0)));
    assert!(same_point(end4, p(11.0, 3.0, 0.0)));

    let copy3 = element_of(&app, 3);
    let copy4 = element_of(&app, 4);
    assert_eq!(monitor_value(&copy3, "MonitorId"), "monitor:1:3");
    assert_eq!(monitor_value(&copy4, "MonitorId"), "monitor:2:4");
    assert_eq!(monitor_value(&copy3, "SourceName"), "Wall 1");
    assert_eq!(monitor_value(&copy4, "SourceName"), "Wall 2");
    assert_eq!(undo_depth(&app), 1);
}

#[test]
fn copymonitor_repeated_and_chained_copies_keep_unique_monitor_ids() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("first copy");
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 0.0, 5.0, 0.0).expect("second copy");
    assert_eq!(entity_count(&app), 3);

    let second = element_of(&app, 2);
    let third = element_of(&app, 3);
    assert_eq!(monitor_value(&second, "MonitorId"), "monitor:1:2");
    assert_eq!(monitor_value(&third, "MonitorId"), "monitor:1:3");
    assert_eq!(
        monitor_value(&second, "SourceFingerprint"),
        monitor_value(&third, "SourceFingerprint"),
        "an unchanged source produces a deterministic fingerprint"
    );

    // Copying a monitored copy points at the selected copy itself and replaces
    // its own Monitor Data pset instead of appending a second one.
    select(&mut session, &[2]);
    copy_monitor(&mut app, &mut session, 0.0, 0.0, 5.0).expect("chained copy");
    assert_eq!(entity_count(&app), 4);
    let chained = element_of(&app, 4);
    assert_eq!(monitor_value(&chained, "SourceEntityId"), "2");
    assert_eq!(monitor_value(&chained, "SourceName"), "Wall 1 (Monitored)");
    assert_eq!(monitor_value(&chained, "MonitorId"), "monitor:2:4");
    assert_eq!(
        chained.name.as_deref(),
        Some("Wall 1 (Monitored) (Monitored)")
    );
    assert_eq!(
        chained
            .psets
            .iter()
            .filter(|set| set.name == "Monitor Data")
            .count(),
        1
    );
    // The predecessor's own monitor record is untouched.
    let second = element_of(&app, 2);
    assert_eq!(monitor_value(&second, "SourceEntityId"), "1");
    assert_eq!(monitor_value(&second, "MonitorId"), "monitor:1:2");

    let outcome = review(&mut app, &mut session).expect("review");
    assert!(
        outcome.diagnostics.is_empty(),
        "a chain of unchanged copies is clean: {:?}",
        outcome.diagnostics
    );
}

#[test]
fn copymonitor_limits_the_copied_name_to_the_64_char_budget() {
    let long = "W".repeat(80);
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall(&long))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");
    let copy = element_of(&app, 2);
    let name = copy.name.expect("named copy");
    assert!(
        name.chars().count() <= 64,
        "{} chars: {name}",
        name.chars().count()
    );
    assert!(name.ends_with(" (Monitored)"), "{name}");
    assert_eq!(name, format!("{} (Monitored)", "W".repeat(52)));
    assert_eq!(element_of(&app, 1).name.as_deref(), Some(long.as_str()));
}

#[test]
fn copymonitor_refuses_invalid_offsets_and_payloads_with_zero_writes() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    for (dx, dy, dz) in [
        (f64::NAN, 0.0, 0.0),
        (0.0, f64::INFINITY, 0.0),
        (0.0, 0.0, f64::NEG_INFINITY),
        (1_000_001.0, 0.0, 0.0),
        (0.0, -1_000_001.0, 0.0),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            CommandId::CopyMonitor,
            copy_monitor_payload(dx, dy, dz),
            "copymonitor.offset",
        );
    }
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        CommandPayload::None,
        "copymonitor.payload",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        CommandPayload::Architecture(ArchCommand::CoordinationReview),
        "copymonitor.payload",
    );
}

#[test]
fn copymonitor_refuses_empty_oversized_and_invalid_selections_with_zero_writes() {
    let mut rows: Vec<(u128, SemanticGeometry, Option<BimElement>)> = (1..=17)
        .map(|id| {
            (
                id,
                line(id as f64, 0.0, id as f64 + 1.0, 0.0),
                Some(wall(&format!("Wall {id}"))),
            )
        })
        .collect();
    rows.push((100, line(0.0, 0.0, 1.0, 0.0), None));
    let (mut app, mut session) = fixture_rows(rows);

    // Empty selection.
    session.selection.clear();
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
    // More than sixteen whole entities.
    select(&mut session, &(1..=17).collect::<Vec<u128>>());
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
    // Another document.
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(2),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
    // A sub-element reference.
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "mesh:face:0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
    // A block-instance path reference.
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(2)]),
        sub_element: None,
    }]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
    // A whole entity without BIM identity.
    select(&mut session, &[100]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "copymonitor.selection",
    );
}

#[test]
fn copymonitor_refuses_untranslatable_geometry_with_zero_writes() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(entity_typed(
            1,
            SemanticGeometry::Opaque {
                type_key: "TEST_CUSTOM".into(),
                version: 1,
                payload: vec![1, 2, 3],
            },
            "TEST_CUSTOM",
        ))
        .unwrap();
    builder
        .set_entity_bim(EntityId(1), wall("Proxy 1"))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    select(&mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CopyMonitor,
        copy_monitor_payload(5.0, 0.0, 0.0),
        "copymonitor.unsupported",
    );
}

// ---- COORDINATIONREVIEW -----------------------------------------------------

#[test]
fn coordinationreview_without_monitors_is_an_empty_read_only_success() {
    let (mut app, mut session) = fixture(vec![]);
    let outcome = review(&mut app, &mut session).expect("empty document review");
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());

    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let outcome = review(&mut app, &mut session).expect("unmonitored element review");
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(drawing(&app).bim_elements().len(), 1);
}

#[test]
fn coordinationreview_is_clean_after_a_copy_and_writes_nothing() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");

    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let before_bim = drawing(&app).bim_elements().len();
    let outcome = review(&mut app, &mut session).expect("review");
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bim);
    // The scan did not clear the marker.
    assert_eq!(
        monitor_value(&element_of(&app, 2), "MonitorId"),
        "monitor:1:2"
    );
}

#[test]
fn coordinationreview_reports_a_changed_source_after_a_geometry_move() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");
    let stored_before = monitor_value(&element_of(&app, 2), "SourceFingerprint").to_string();

    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(1)],
            delta: p(1.0, 0.0, 0.0),
        },
    )
    .expect("MOVE the source");

    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let before_bim = drawing(&app).bim_elements().len();
    let outcome = review(&mut app, &mut session).expect("review");
    assert_eq!(outcome.diagnostics.len(), 1, "{:?}", outcome.diagnostics);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "coordinationreview.changed");
    assert_eq!(diagnostic.object, Some(ObjectId(2)));
    assert!(
        diagnostic.message.contains("monitored element 2"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("Wall 1 (Monitored)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("source entity 1"),
        "{}",
        diagnostic.message
    );
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bim);
    assert_eq!(
        monitor_value(&element_of(&app, 2), "SourceFingerprint"),
        stored_before,
        "review must not rewrite the stored fingerprint"
    );
}

#[test]
fn coordinationreview_reports_a_changed_source_after_a_pset_edit() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");

    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: "bim.pset.0.0".into(),
            value: "B-2".into(),
        },
    )
    .expect("edit the source pset");

    let outcome = review(&mut app, &mut session).expect("review");
    assert_eq!(outcome.diagnostics.len(), 1, "{:?}", outcome.diagnostics);
    assert_eq!(outcome.diagnostics[0].code, "coordinationreview.changed");
    assert_eq!(outcome.diagnostics[0].object, Some(ObjectId(2)));
    assert!(outcome.diagnostics[0].message.contains("source entity 1"));
}

#[test]
fn coordinationreview_reports_a_missing_source_after_the_source_is_erased() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");

    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("erase the source");
    assert!(drawing(&app).entity(EntityId(1)).is_none());

    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let before_entities = entity_count(&app);
    let before_bim = drawing(&app).bim_elements().len();
    let outcome = review(&mut app, &mut session).expect("review");
    assert_eq!(outcome.diagnostics.len(), 1, "{:?}", outcome.diagnostics);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "coordinationreview.source_missing");
    assert_eq!(diagnostic.object, Some(ObjectId(2)));
    assert!(
        diagnostic.message.contains("monitored element 2"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("Wall 1 (Monitored)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("source entity 1"),
        "{}",
        diagnostic.message
    );
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bim);
}

#[test]
fn coordinationreview_orders_multiple_problems_by_monitored_entity_id() {
    let (mut app, mut session) = fixture(vec![
        (1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1")),
        (2, line(10.0, 0.0, 11.0, 0.0), wall("Wall 2")),
    ]);
    select(&mut session, &[1, 2]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");

    // Monitored entity 3 tracks source 1; move source 1 -> changed.
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(1)],
            delta: p(1.0, 0.0, 0.0),
        },
    )
    .expect("move source 1");
    // Monitored entity 4 tracks source 2; erase source 2 -> source_missing.
    select(&mut session, &[2]);
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("erase source 2");

    let outcome = review(&mut app, &mut session).expect("review");
    let codes: Vec<(&str, Option<ObjectId>)> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.code.as_str(), diagnostic.object))
        .collect();
    assert_eq!(
        codes,
        vec![
            ("coordinationreview.changed", Some(ObjectId(3))),
            ("coordinationreview.source_missing", Some(ObjectId(4))),
        ]
    );
}

#[test]
fn coordinationreview_refuses_a_payload_other_than_the_bare_command() {
    let (mut app, mut session) = fixture(vec![(1, line(0.0, 0.0, 1.0, 0.0), wall("Wall 1"))]);
    select(&mut session, &[1]);
    copy_monitor(&mut app, &mut session, 5.0, 0.0, 0.0).expect("copy");
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CoordinationReview,
        CommandPayload::None,
        "coordinationreview.payload",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::CoordinationReview,
        copy_monitor_payload(1.0, 0.0, 0.0),
        "coordinationreview.payload",
    );
    let outcome = review(&mut app, &mut session).expect("bare review still succeeds");
    assert!(outcome.diagnostics.is_empty());
}
