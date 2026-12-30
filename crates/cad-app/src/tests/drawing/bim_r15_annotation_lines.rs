//! Round-15 BIM annotation lines: `ROOMSEPARATOR`, `AREABOUNDARY` and
//! `PROPERTYLINE`.
//!
//! `ROOMSEPARATOR`/`AREABOUNDARY` create one model-space `AcDbLine` at `z = 0`
//! from `(x1, y1)` to `(x2, y2)` (endpoint order preserved, auto-named per
//! category); `PROPERTYLINE` creates one closed, unfilled `AcDbPolyline` with
//! vertices `(x,y) -> (x+w,y) -> (x+w,y+h) -> (x,y+h)`. Each accepted command
//! commits geometry + BIM identity in one revision/undo step; refusals write
//! nothing. Wiring: registration adds `mod annotation_lines;` in `app_arch.rs`
//! and this module in `tests/drawing/mod.rs`, the `CommandId`/`ArchCommand`
//! variants with `LineInput`/`RectInput` re-exports, dispatch/table entries
//! and text parsers; a missing payload here is `CommandPayload::None`.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::{LineInput, RectInput};
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
};
use std::sync::Arc;

const FIXTURE_LINE: u128 = 4001;

fn db_line(id: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        draw_order: order,
    }
}

/// Layers 0 and 3 plus one pre-existing model LINE at draw order 5, so a new
/// command's draw order has a non-zero base.
fn app_with_seed() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(3),
            name: "ANNOT".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(db_line(FIXTURE_LINE, 5)).unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

/// A document with only layer 0 and no entities (default active layer 0).
fn app_plain() -> (Application, SessionState) {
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

fn room_payload(x1: f64, y1: f64, x2: f64, y2: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::RoomSeparator(LineInput { x1, y1, x2, y2 }))
}

fn area_payload(x1: f64, y1: f64, x2: f64, y2: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::AreaBoundary(LineInput { x1, y1, x2, y2 }))
}

fn property_payload(x: f64, y: f64, width: f64, height: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::PropertyLine(RectInput {
        x,
        y,
        width,
        height,
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, id, payload)
}

fn step(app: &mut Application, session: &mut SessionState, id: CommandId) {
    execute(app, session, id, CommandPayload::None).expect("history step");
}

#[derive(Debug, Clone, PartialEq)]
struct State {
    revision: Revision,
    entities: Vec<EntityId>,
    bims: Vec<EntityId>,
    undo: usize,
    redo: usize,
}

fn state(app: &Application) -> State {
    let db = drawing(app);
    let (undo, redo) = app
        .history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0));
    State {
        revision: db.revision(),
        entities: db.entities().map(|entity| entity.id).collect(),
        bims: db.bim_elements().keys().copied().collect(),
        undo,
        redo,
    }
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    request: CommandPayload,
    marker: &str,
) {
    let before = state(app);
    let error = run(app, session, id, request).expect_err("command must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        state(app),
        before,
        "refusal writes no revision/entity/BIM/undo/redo"
    );
}

fn outcome_id(outcome: &CommandOutcome) -> EntityId {
    assert_eq!(outcome.objects.len(), 1, "one created entity");
    EntityId(outcome.objects[0].0)
}

/// One diagnostic, its code, its object link and its message text.
fn applied_message<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a str {
    assert_eq!(outcome.diagnostics.len(), 1, "one success diagnostic");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, code);
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    diagnostic.message.as_str()
}

fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

fn category_ids(db: &DrawingDatabase, category: &str) -> Vec<EntityId> {
    db.bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(category))
        .map(|(id, _)| *id)
        .collect()
}

#[test]
fn room_separator_creates_a_model_line_with_bim_and_one_undo() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = state(&app);
    assert_eq!(before.entities, vec![EntityId(FIXTURE_LINE)]);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(-2.0, -1.0, 4.0, 3.0),
    )
    .expect("ROOMSEPARATOR");
    let id = outcome_id(&outcome);
    assert_ne!(id, EntityId(FIXTURE_LINE), "each run creates a new entity");

    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!(after.entities.len(), before.entities.len() + 1);
    assert_eq!(after.bims.len(), before.bims.len() + 1);
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));
    assert_eq!(undo_depth(&app), before.undo + 1);

    let entity = drawing(&app).entity(id).expect("room separator row");
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(3), "active layer");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 6, "model max 5 + 1");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(-2.0, -1.0, 0.0));
            assert_eq!(*end, p(4.0, 3.0, 0.0));
        }
        other => panic!("expected a LINE, got {other:?}"),
    }

    let element = drawing(&app)
        .bim_element(id)
        .expect("room separator identity");
    assert_eq!(element.psets.len(), 2, "Identity Data + Dimensions");
    assert_eq!(element.psets[0].name, "Identity Data");
    assert_eq!(element.psets[1].name, "Dimensions");
    assert_native_element(element, "room_separator", "Room Separator 1");
    assert_text(element, "Identity Data", "Category", "room_separator");
    assert_text(element, "Identity Data", "Name", "Room Separator 1");
    assert_real(element, "Dimensions", "StartX", -2.0);
    assert_real(element, "Dimensions", "StartY", -1.0);
    assert_real(element, "Dimensions", "EndX", 4.0);
    assert_real(element, "Dimensions", "EndY", 3.0);
    assert_real(element, "Dimensions", "Length", 52.0_f64.sqrt());

    let message = applied_message(&outcome, "roomseparator.applied");
    assert!(message.contains("Room Separator 1"), "{message}");
    assert!(message.contains("length=7.211"), "{message}");
    assert!(message.contains(&id.0.to_string()), "{message}");

    // One undo removes the row and its BIM identity; redo restores both.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(id).is_none(), "undo removes the LINE");
    assert!(
        drawing(&app).bim_element(id).is_none(),
        "undo removes the BIM identity"
    );
    assert_eq!(undo_depth(&app), before.undo);
    assert_eq!(drawing(&app).entities().count(), before.entities.len());

    step(&mut app, &mut session, CommandId::Redo);
    let restored = drawing(&app).entity(id).expect("redo restores the LINE");
    assert_eq!(restored.layer, LayerId(3));
    assert_eq!(restored.draw_order, 6);
    match &restored.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(-2.0, -1.0, 0.0));
            assert_eq!(*end, p(4.0, 3.0, 0.0));
        }
        other => panic!("expected a LINE after redo, got {other:?}"),
    }
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redo restores the BIM identity");
    assert_native_element(restored_element, "room_separator", "Room Separator 1");
    assert_real(restored_element, "Dimensions", "Length", 52.0_f64.sqrt());
}

#[test]
fn area_boundary_creates_a_model_line_with_bim_and_one_undo() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = state(&app);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(0.0, 0.0, 3.0, 4.0),
    )
    .expect("AREABOUNDARY");
    let id = outcome_id(&outcome);
    assert_ne!(id, EntityId(FIXTURE_LINE));

    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!(after.entities.len(), before.entities.len() + 1);
    assert_eq!(after.bims.len(), before.bims.len() + 1);
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));

    let entity = drawing(&app).entity(id).expect("area boundary row");
    assert_eq!(entity.object.type_key, "AcDbLine");
    assert_eq!(entity.layer, LayerId(3));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 6);
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(0.0, 0.0, 0.0));
            assert_eq!(*end, p(3.0, 4.0, 0.0));
        }
        other => panic!("expected a LINE, got {other:?}"),
    }

    let element = drawing(&app)
        .bim_element(id)
        .expect("area boundary identity");
    assert_native_element(element, "area_boundary", "Area Boundary 1");
    assert_text(element, "Identity Data", "Category", "area_boundary");
    assert_text(element, "Identity Data", "Name", "Area Boundary 1");
    assert_real(element, "Dimensions", "StartX", 0.0);
    assert_real(element, "Dimensions", "StartY", 0.0);
    assert_real(element, "Dimensions", "EndX", 3.0);
    assert_real(element, "Dimensions", "EndY", 4.0);
    assert_real(element, "Dimensions", "Length", 5.0);

    let message = applied_message(&outcome, "areaboundary.applied");
    assert!(message.contains("Area Boundary 1"), "{message}");
    assert!(message.contains("length=5"), "{message}");
    assert!(message.contains(&id.0.to_string()), "{message}");

    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), before.undo);

    step(&mut app, &mut session, CommandId::Redo);
    let restored = drawing(&app).entity(id).expect("redo restores the LINE");
    assert_eq!(restored.object.type_key, "AcDbLine");
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redo restores the BIM identity");
    assert_native_element(restored_element, "area_boundary", "Area Boundary 1");
    assert_real(restored_element, "Dimensions", "Length", 5.0);
}

#[test]
fn line_commands_preserve_reversed_endpoints_and_compute_lengths() {
    let (mut app, mut session) = app_plain();

    // Reversed diagonal: start keeps the first input point, end the second.
    let room = run(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(10.0, 8.0, 2.0, 1.0),
    )
    .expect("reversed ROOMSEPARATOR");
    let room_id = outcome_id(&room);
    let room_entity = drawing(&app).entity(room_id).expect("room row");
    match &room_entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(10.0, 8.0, 0.0), "start order preserved");
            assert_eq!(*end, p(2.0, 1.0, 0.0), "end order preserved");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    let room_element = drawing(&app).bim_element(room_id).expect("room identity");
    assert_real(room_element, "Dimensions", "StartX", 10.0);
    assert_real(room_element, "Dimensions", "StartY", 8.0);
    assert_real(room_element, "Dimensions", "EndX", 2.0);
    assert_real(room_element, "Dimensions", "EndY", 1.0);
    assert_real(room_element, "Dimensions", "Length", 113.0_f64.sqrt());
    let room_message = applied_message(&room, "roomseparator.applied");
    assert!(room_message.contains("length=10.630"), "{room_message}");

    // Reversed horizontal: y1 == y2 but x1 != x2 is valid; length is positive.
    let area = run(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(5.0, -2.0, -1.0, -2.0),
    )
    .expect("reversed AREABOUNDARY");
    let area_id = outcome_id(&area);
    let area_entity = drawing(&app).entity(area_id).expect("area row");
    match &area_entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(5.0, -2.0, 0.0));
            assert_eq!(*end, p(-1.0, -2.0, 0.0));
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    let area_element = drawing(&app).bim_element(area_id).expect("area identity");
    assert_real(area_element, "Dimensions", "StartX", 5.0);
    assert_real(area_element, "Dimensions", "StartY", -2.0);
    assert_real(area_element, "Dimensions", "EndX", -1.0);
    assert_real(area_element, "Dimensions", "EndY", -2.0);
    assert_real(area_element, "Dimensions", "Length", 6.0);
    assert_ne!(room_id, area_id, "each command creates a new entity");
    assert_eq!(drawing(&app).entities().count(), 2);
}

#[test]
fn property_line_creates_a_closed_rectangle_with_bim_and_one_undo() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = state(&app);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        property_payload(1.5, -2.0, 3.0, 4.0),
    )
    .expect("PROPERTYLINE");
    let id = outcome_id(&outcome);
    assert_ne!(id, EntityId(FIXTURE_LINE));

    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!(after.entities.len(), before.entities.len() + 1);
    assert_eq!(after.bims.len(), before.bims.len() + 1);
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));

    let entity = drawing(&app).entity(id).expect("property line row");
    assert_eq!(entity.object.type_key, "AcDbPolyline");
    assert_eq!(entity.layer, LayerId(3));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 6);
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &vec![
                    p(1.5, -2.0, 0.0),
                    p(4.5, -2.0, 0.0),
                    p(4.5, 2.0, 0.0),
                    p(1.5, 2.0, 0.0),
                ],
                "four vertices in min/min -> max/min -> max/max -> min/max order"
            );
            assert!(bulges.is_empty(), "no bulges");
            assert!(*closed, "the property line is a closed loop");
            assert_eq!(*width, 0.0, "unfilled hairline polyline");
        }
        other => panic!("expected a closed Polyline, got {other:?}"),
    }

    let element = drawing(&app).bim_element(id).expect("property identity");
    assert_eq!(element.psets.len(), 2, "Identity Data + Dimensions");
    assert_eq!(element.psets[0].name, "Identity Data");
    assert_eq!(element.psets[1].name, "Dimensions");
    assert_native_element(element, "property_line", "Property Line 1");
    assert_text(element, "Identity Data", "Category", "property_line");
    assert_text(element, "Identity Data", "Name", "Property Line 1");
    assert_real(element, "Dimensions", "MinX", 1.5);
    assert_real(element, "Dimensions", "MaxX", 4.5);
    assert_real(element, "Dimensions", "MinY", -2.0);
    assert_real(element, "Dimensions", "MaxY", 2.0);
    assert_real(element, "Dimensions", "Width", 3.0);
    assert_real(element, "Dimensions", "Height", 4.0);

    let message = applied_message(&outcome, "propertyline.applied");
    assert!(message.contains("Property Line 1"), "{message}");
    assert!(message.contains("width=3"), "{message}");
    assert!(message.contains("height=4"), "{message}");
    assert!(message.contains("1 entity"), "{message}");
    assert!(message.contains(&id.0.to_string()), "{message}");

    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(undo_depth(&app), before.undo);

    step(&mut app, &mut session, CommandId::Redo);
    let restored = drawing(&app)
        .entity(id)
        .expect("redo restores the polyline");
    assert_eq!(restored.object.type_key, "AcDbPolyline");
    match &restored.geometry {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert_eq!(points.len(), 4);
            assert!(*closed);
        }
        other => panic!("expected a Polyline after redo, got {other:?}"),
    }
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redo restores the BIM identity");
    assert_native_element(restored_element, "property_line", "Property Line 1");
    assert_real(restored_element, "Dimensions", "Width", 3.0);
    assert_real(restored_element, "Dimensions", "Height", 4.0);
}

#[test]
fn auto_names_increment_per_category_and_each_create_is_its_own_entity_and_undo_step() {
    let (mut app, mut session) = app_plain();

    let room1 = run(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(0.0, 0.0, 2.0, 0.0),
    )
    .expect("room 1");
    let room2 = run(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(0.0, 1.0, 2.0, 1.0),
    )
    .expect("room 2");
    let area1 = run(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(0.0, 0.0, 0.0, 2.0),
    )
    .expect("area 1");
    let area2 = run(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(1.0, 0.0, 1.0, 2.0),
    )
    .expect("area 2");
    let property1 = run(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        property_payload(0.0, 0.0, 2.0, 1.0),
    )
    .expect("property 1");
    let property2 = run(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        property_payload(3.0, 3.0, 4.0, 5.0),
    )
    .expect("property 2");

    let ids = [
        outcome_id(&room1),
        outcome_id(&room2),
        outcome_id(&area1),
        outcome_id(&area2),
        outcome_id(&property1),
        outcome_id(&property2),
    ];
    for (index, id) in ids.iter().enumerate() {
        assert!(!ids[..index].contains(id), "entity {id:?} is new");
        let entity = drawing(&app).entity(*id).expect("created entity");
        assert_eq!(entity.layer, LayerId(0), "default active layer");
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, index as i64, "incrementing draw order");
    }

    let names = [
        (ids[0], "room_separator", "Room Separator 1"),
        (ids[1], "room_separator", "Room Separator 2"),
        (ids[2], "area_boundary", "Area Boundary 1"),
        (ids[3], "area_boundary", "Area Boundary 2"),
        (ids[4], "property_line", "Property Line 1"),
        (ids[5], "property_line", "Property Line 2"),
    ];
    for (id, category, name) in names {
        let element = drawing(&app).bim_element(id).expect("created BIM identity");
        assert_native_element(element, category, name);
        assert_text(element, "Identity Data", "Category", category);
        assert_text(element, "Identity Data", "Name", name);
    }

    assert_eq!(drawing(&app).entities().count(), 6);
    assert_eq!(drawing(&app).bim_elements().len(), 6);
    assert_eq!(undo_depth(&app), 6);

    // Each create is one undo step: the last property line goes first, then
    // the first one, leaving all line commands intact.
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(undo_depth(&app), 5);
    assert!(drawing(&app).entity(ids[5]).is_none());
    assert!(drawing(&app).bim_element(ids[5]).is_none());
    assert!(drawing(&app).entity(ids[4]).is_some());
    assert!(drawing(&app).bim_element(ids[4]).is_some());

    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(undo_depth(&app), 4);
    assert!(drawing(&app).entity(ids[4]).is_none());
    assert!(drawing(&app).bim_element(ids[4]).is_none());
    assert!(drawing(&app).entity(ids[3]).is_some());
    assert!(drawing(&app).bim_element(ids[0]).is_some());

    step(&mut app, &mut session, CommandId::Redo);
    step(&mut app, &mut session, CommandId::Redo);
    assert!(drawing(&app).entity(ids[4]).is_some());
    assert!(drawing(&app).entity(ids[5]).is_some());
    assert_eq!(undo_depth(&app), 6);
}

#[test]
fn all_refusals_write_nothing() {
    let (mut app, mut session) = app_plain();

    // Missing payload (`CommandPayload::None`) and payloads belonging to a
    // different command.
    refuse(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        CommandPayload::None,
        "roomseparator.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        CommandPayload::None,
        "areaboundary.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        CommandPayload::None,
        "propertyline.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        area_payload(0.0, 0.0, 1.0, 1.0),
        "roomseparator.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        room_payload(0.0, 0.0, 1.0, 1.0),
        "areaboundary.payload",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        room_payload(0.0, 0.0, 1.0, 1.0),
        "propertyline.payload",
    );

    // Non-finite coordinates name the failing axis.
    for (x1, y1, x2, y2, marker) in [
        (f64::NAN, 0.0, 1.0, 1.0, "roomseparator.x1"),
        (0.0, f64::INFINITY, 1.0, 1.0, "roomseparator.y1"),
        (0.0, 0.0, f64::NEG_INFINITY, 1.0, "roomseparator.x2"),
        (0.0, 0.0, 1.0, f64::NAN, "roomseparator.y2"),
    ] {
        refuse(
            &mut app,
            &mut session,
            CommandId::RoomSeparator,
            room_payload(x1, y1, x2, y2),
            marker,
        );
    }
    for (x1, y1, x2, y2, marker) in [
        (f64::NAN, 0.0, 1.0, 1.0, "areaboundary.x1"),
        (0.0, f64::INFINITY, 1.0, 1.0, "areaboundary.y1"),
        (0.0, 0.0, f64::INFINITY, 1.0, "areaboundary.x2"),
        (0.0, 0.0, 1.0, f64::NEG_INFINITY, "areaboundary.y2"),
    ] {
        refuse(
            &mut app,
            &mut session,
            CommandId::AreaBoundary,
            area_payload(x1, y1, x2, y2),
            marker,
        );
    }

    // Coordinates beyond the inclusive ±1_000_000 bound.
    for (x1, y1, x2, y2, marker) in [
        (1_000_000.000_001, 0.0, 1.0, 1.0, "roomseparator.x1"),
        (0.0, -1_000_000.5, 1.0, 1.0, "roomseparator.y1"),
        (0.0, 0.0, 1_000_000.5, 1.0, "roomseparator.x2"),
        (0.0, 0.0, 1.0, -1_000_000.5, "roomseparator.y2"),
        (-1_000_000.5, 0.0, 1.0, 1.0, "areaboundary.x1"),
        (0.0, 1_000_000.5, 1.0, 1.0, "areaboundary.y1"),
        (0.0, 0.0, -1_000_000.5, 1.0, "areaboundary.x2"),
        (0.0, 0.0, 1.0, 1_000_000.5, "areaboundary.y2"),
    ] {
        let id = if marker.starts_with("room") {
            CommandId::RoomSeparator
        } else {
            CommandId::AreaBoundary
        };
        let payload = if marker.starts_with("room") {
            room_payload(x1, y1, x2, y2)
        } else {
            area_payload(x1, y1, x2, y2)
        };
        refuse(&mut app, &mut session, id, payload, marker);
    }

    // Zero-length lines: equal endpoints are refused with `<marker>.length`.
    refuse(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(2.5, -3.25, 2.5, -3.25),
        "roomseparator.length",
    );
    refuse(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(-7.0, 4.0, -7.0, 4.0),
        "areaboundary.length",
    );

    // Property line origin: non-finite or out of bound.
    for (x, y, marker) in [
        (f64::NAN, 0.0, "propertyline.origin"),
        (0.0, f64::INFINITY, "propertyline.origin"),
        (0.0, f64::NEG_INFINITY, "propertyline.origin"),
        (1_000_000.5, 0.0, "propertyline.origin"),
        (0.0, -1_000_000.5, "propertyline.origin"),
    ] {
        refuse(
            &mut app,
            &mut session,
            CommandId::PropertyLine,
            property_payload(x, y, 1.0, 1.0),
            marker,
        );
    }

    // Property line sizes: zero, negative, non-finite and over the bound are
    // all refused (negative sizes are not normalised).
    for (width, height) in [
        (0.0, 1.0),
        (-1.0, 1.0),
        (1.0, 0.0),
        (1.0, -1.0),
        (f64::NAN, 1.0),
        (1.0, f64::INFINITY),
        (1_000_000.5, 1.0),
        (1.0, 1_000_000.5),
    ] {
        refuse(
            &mut app,
            &mut session,
            CommandId::PropertyLine,
            property_payload(0.0, 0.0, width, height),
            "propertyline.size",
        );
    }

    // Every refusal above left the empty document untouched.
    assert_eq!(drawing(&app).entities().count(), 0);
    assert_eq!(drawing(&app).bim_elements().len(), 0);
    assert_eq!(drawing(&app).revision(), Revision(0));
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn coordinate_and_size_limits_are_inclusive() {
    let (mut app, mut session) = app_plain();

    let room = run(
        &mut app,
        &mut session,
        CommandId::RoomSeparator,
        room_payload(-1_000_000.0, -1_000_000.0, 1_000_000.0, 1_000_000.0),
    )
    .expect("ROOMSEPARATOR at the inclusive bound");
    let room_id = outcome_id(&room);
    let room_element = drawing(&app).bim_element(room_id).expect("room identity");
    assert_real(room_element, "Dimensions", "StartX", -1_000_000.0);
    assert_real(room_element, "Dimensions", "StartY", -1_000_000.0);
    assert_real(room_element, "Dimensions", "EndX", 1_000_000.0);
    assert_real(room_element, "Dimensions", "EndY", 1_000_000.0);
    assert_real(
        room_element,
        "Dimensions",
        "Length",
        2_000_000.0_f64.hypot(2_000_000.0),
    );

    let area = run(
        &mut app,
        &mut session,
        CommandId::AreaBoundary,
        area_payload(1_000_000.0, 1_000_000.0, -1_000_000.0, -1_000_000.0),
    )
    .expect("AREABOUNDARY at the inclusive bound");
    let area_id = outcome_id(&area);
    let area_element = drawing(&app).bim_element(area_id).expect("area identity");
    assert_real(area_element, "Dimensions", "StartX", 1_000_000.0);
    assert_real(area_element, "Dimensions", "StartY", 1_000_000.0);
    assert_real(area_element, "Dimensions", "EndX", -1_000_000.0);
    assert_real(area_element, "Dimensions", "EndY", -1_000_000.0);
    assert_real(
        area_element,
        "Dimensions",
        "Length",
        2_000_000.0_f64.hypot(2_000_000.0),
    );

    let property = run(
        &mut app,
        &mut session,
        CommandId::PropertyLine,
        property_payload(-1_000_000.0, -1_000_000.0, 1_000_000.0, 1_000_000.0),
    )
    .expect("PROPERTYLINE at the inclusive bound");
    let property_id = outcome_id(&property);
    let property_element = drawing(&app)
        .bim_element(property_id)
        .expect("property identity");
    assert_real(property_element, "Dimensions", "MinX", -1_000_000.0);
    assert_real(property_element, "Dimensions", "MaxX", 0.0);
    assert_real(property_element, "Dimensions", "MinY", -1_000_000.0);
    assert_real(property_element, "Dimensions", "MaxY", 0.0);
    assert_real(property_element, "Dimensions", "Width", 1_000_000.0);
    assert_real(property_element, "Dimensions", "Height", 1_000_000.0);
    assert_eq!(drawing(&app).entities().count(), 3);
}

#[test]
fn annotation_lines_round_trip_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(7),
            name: "ANNOT".into(),
            visible: true,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.session.active_layer = LayerId(7);
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::RoomSeparator,
                room_payload(-4.0, -2.0, 6.0, 3.0),
            ),
        )
        .expect("ROOMSEPARATOR");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::AreaBoundary,
                area_payload(0.0, 0.0, 2.0, 0.0),
            ),
        )
        .expect("AREABOUNDARY");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::PropertyLine,
                property_payload(1.0, 2.0, 3.0, 4.0),
            ),
        )
        .expect("PROPERTYLINE");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("annotation-lines.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_eq!(db.entities().count(), 3);
    assert_eq!(db.bim_elements().len(), 3);

    let room_ids = category_ids(db, "room_separator");
    let area_ids = category_ids(db, "area_boundary");
    let property_ids = category_ids(db, "property_line");
    assert_eq!(room_ids.len(), 1, "one persisted room separator");
    assert_eq!(area_ids.len(), 1, "one persisted area boundary");
    assert_eq!(property_ids.len(), 1, "one persisted property line");

    let room_entity = db.entity(room_ids[0]).expect("room entity");
    assert_eq!(room_entity.object.type_key, "AcDbLine");
    assert_eq!(room_entity.layer, LayerId(7));
    assert_eq!(room_entity.space, SpaceId::Model);
    match &room_entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(-4.0, -2.0, 0.0));
            assert_eq!(*end, p(6.0, 3.0, 0.0));
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    let room_element = db.bim_element(room_ids[0]).expect("room BIM identity");
    assert_native_element(room_element, "room_separator", "Room Separator 1");
    assert_text(room_element, "Identity Data", "Category", "room_separator");
    assert_text(room_element, "Identity Data", "Name", "Room Separator 1");
    assert_real(room_element, "Dimensions", "StartX", -4.0);
    assert_real(room_element, "Dimensions", "StartY", -2.0);
    assert_real(room_element, "Dimensions", "EndX", 6.0);
    assert_real(room_element, "Dimensions", "EndY", 3.0);
    assert_real(room_element, "Dimensions", "Length", 125.0_f64.sqrt());

    let area_entity = db.entity(area_ids[0]).expect("area entity");
    assert_eq!(area_entity.object.type_key, "AcDbLine");
    assert_eq!(area_entity.layer, LayerId(7));
    match &area_entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, p(0.0, 0.0, 0.0));
            assert_eq!(*end, p(2.0, 0.0, 0.0));
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    let area_element = db.bim_element(area_ids[0]).expect("area BIM identity");
    assert_native_element(area_element, "area_boundary", "Area Boundary 1");
    assert_text(area_element, "Identity Data", "Category", "area_boundary");
    assert_text(area_element, "Identity Data", "Name", "Area Boundary 1");
    assert_real(area_element, "Dimensions", "Length", 2.0);

    let property_entity = db.entity(property_ids[0]).expect("property entity");
    assert_eq!(property_entity.object.type_key, "AcDbPolyline");
    assert_eq!(property_entity.layer, LayerId(7));
    match &property_entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &vec![
                    p(1.0, 2.0, 0.0),
                    p(4.0, 2.0, 0.0),
                    p(4.0, 6.0, 0.0),
                    p(1.0, 6.0, 0.0),
                ]
            );
            assert!(bulges.is_empty());
            assert!(*closed);
            assert_eq!(*width, 0.0);
        }
        other => panic!("expected a Polyline, got {other:?}"),
    }
    let property_element = db
        .bim_element(property_ids[0])
        .expect("property BIM identity");
    assert_native_element(property_element, "property_line", "Property Line 1");
    assert_text(
        property_element,
        "Identity Data",
        "Category",
        "property_line",
    );
    assert_text(property_element, "Identity Data", "Name", "Property Line 1");
    assert_real(property_element, "Dimensions", "MinX", 1.0);
    assert_real(property_element, "Dimensions", "MaxX", 4.0);
    assert_real(property_element, "Dimensions", "MinY", 2.0);
    assert_real(property_element, "Dimensions", "MaxY", 6.0);
    assert_real(property_element, "Dimensions", "Width", 3.0);
    assert_real(property_element, "Dimensions", "Height", 4.0);
}
