//! Round-16 BIM room tag annotation: `ROOMTAG <x> <y> <name...>`.
//!
//! Every accepted command creates one static, selectable model-space `TEXT`
//! entity (`AcDbText`) whose content is the trimmed room name, anchored
//! left/bottom at `(x, y, 0)` with height `2.5`, on the session active layer
//! and with `draw_order = max model draw_order + 1`. No leader LINE and no
//! bubble/circle are written; the TEXT row is the marker.
//!
//! The contracts cover:
//! * one TEXT entity carrying a `room_tag` BIM element named by
//!   `auto_name(drawing, "room_tag", "Room Tag")`, with the single
//!   `Identity Data` pset (`Category`, `Name`, `Room`, `X`, `Y`), the exact
//!   diagnostic `roomtag.applied`, revision +1, one undo step whose undo
//!   removes the TEXT and its BIM block, and redo restoring both;
//! * auto names increment (`Room Tag 1`, `Room Tag 2`) and each call creates a
//!   new annotation with the next draw order (no update in place);
//! * the 64-character name boundary (including padded input), names containing
//!   spaces, punctuation and numeric names, and trimming of surrounding
//!   whitespace;
//! * every refusal (`roomtag.payload`, `roomtag.x`, `roomtag.y`,
//!   `roomtag.name`) — non-finite or out-of-range coordinates, empty/blank
//!   name, 65 characters, control characters, missing/wrong payload — leaves
//!   revision, entities, BIM rows and undo history untouched;
//! * coordinates at the inclusive `±1_000_000` magnitude bound;
//! * a snapshot save/reopen round trip through `HostController`.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod room_tag;` in `app_arch.rs`, adds
//! `CommandId::RoomTag`, `ArchCommand::RoomTag(RoomTagInput { x, y, name })`,
//! the crate-root re-export of `RoomTagInput`, the command table/dispatch
//! entry calling `Application::room_tag`, and the `ROOMTAG <x> <y> <name...>`
//! text argument parser. Missing name tokens (`ROOMTAG 1 2`) are refused by
//! that parser before a payload exists; at this command layer an empty name is
//! covered below as `roomtag.name` and a missing payload as
//! `CommandPayload::None` (`roomtag.payload`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::RoomTagInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

/// A pre-existing fixture LINE so the room tag `draw_order` has a non-zero base.
const FIXTURE_LINE: u128 = 7001;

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

/// Layers `0` and `3` (`ROOMS`), one fixture LINE at draw order `5`; the
/// session active layer is `LayerId(3)`.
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
            name: "ROOMS".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(db_line(FIXTURE_LINE, 5)).unwrap();
    let (app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    session.active_layer = LayerId(3);
    (app, session)
}

/// A document with only layer `0` and no entities (default active layer `0`).
fn app_plain() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn payload(x: f64, y: f64, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::RoomTag(RoomTagInput {
        x,
        y,
        name: name.to_string(),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::RoomTag, request)
}

fn step(app: &mut Application, session: &mut SessionState, id: CommandId) {
    execute(app, session, id, CommandPayload::None).expect("history step");
}

/// Revision, entity ids in order, BIM element count and undo depth.
fn snapshot(app: &Application) -> (Revision, Vec<EntityId>, usize, usize) {
    let drawing = drawing(app);
    (
        drawing.revision(),
        drawing.entities().map(|entity| entity.id).collect(),
        drawing.bim_elements().len(),
        undo_depth(app),
    )
}

/// `(undo_depth, redo_depth)`.
fn depths(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
    marker: &str,
) {
    let before = snapshot(app);
    let error = run(app, session, request).expect_err("ROOMTAG must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        snapshot(app),
        before,
        "refusal writes no revision/entity/BIM/undo"
    );
}

fn entity_ids(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

/// Pin the full TEXT row contract: type key, trimmed content, `(x, y, 0)`
/// anchor, height 2.5, zero rotation, left/bottom alignment, no font/wrap.
fn assert_text_entity(entity: &DbEntity, name: &str, x: f64, y: f64) {
    assert_eq!(entity.object.type_key, "AcDbText");
    match &entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            style,
            ..
        } => {
            assert_eq!(text, name, "TEXT content is the trimmed room name");
            assert_eq!(*position, p(x, y, 0.0), "TEXT anchor is (x, y, 0)");
            assert!((height - 2.5).abs() < 1e-12, "TEXT height is 2.5");
            assert_eq!(*rotation, 0.0, "no rotation");
            assert!(font.is_none(), "no font override");
            assert_eq!(*h_align, cad_domain::TextAlignH::Left);
            assert_eq!(*v_align, cad_domain::TextAlignV::Bottom);
            assert!(wrap_width.is_none(), "no wrap width");
            assert_eq!(*style, cad_domain::StyleId(0));
        }
        other => panic!("expected TEXT geometry, got {other:?}"),
    }
}

/// Pin the room-tag BIM element: category/name/source/evidence and the exact
/// single `Identity Data` property list.
fn assert_room_tag_element(element: &BimElement, name: &str, room: &str, x: f64, y: f64) {
    assert_native_element(element, "room_tag", name);
    assert_eq!(element.psets.len(), 1, "one Identity Data pset");
    let set = &element.psets[0];
    assert_eq!(set.name, "Identity Data");
    let names: Vec<&str> = set
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(names, ["Category", "Name", "Room", "X", "Y"]);
    assert_text(element, "Identity Data", "Category", "room_tag");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Room", room);
    assert_real(element, "Identity Data", "X", x);
    assert_real(element, "Identity Data", "Y", y);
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

#[test]
fn room_tag_creates_one_text_annotation_with_bim_and_one_undo_step() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    assert_eq!(
        before.1,
        vec![EntityId(FIXTURE_LINE)],
        "only the fixture LINE"
    );
    assert_eq!(depths(&app), (0, 0));

    let outcome = run(&mut app, &mut session, payload(1.25, -2.5, "Room 101")).expect("ROOMTAG");
    let ids = entity_ids(&outcome);
    assert_eq!(ids.len(), 1, "one TEXT entity per room tag");
    let id = ids[0];
    assert!(outcome.changes.is_some(), "one committed change set");
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(depths(&app), (before.3 + 1, 0));
    assert_eq!(entity_count(&app), before.1.len() + 1);
    assert_eq!(drawing(&app).bim_elements().len(), 1);

    let entity = drawing(&app).entity(id).expect("room tag TEXT");
    assert_eq!(entity.layer, LayerId(3), "session active layer");
    assert_eq!(entity.space, SpaceId::Model, "model space");
    assert_eq!(entity.draw_order, 6, "max model draw_order (5) + 1");
    assert_text_entity(entity, "Room 101", 1.25, -2.5);

    let element = drawing(&app).bim_element(id).expect("room tag BIM element");
    assert_room_tag_element(element, "Room Tag 1", "Room 101", 1.25, -2.5);

    // Exactly one applied diagnostic naming the element, room name, position,
    // entity id and created count.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "roomtag.applied");
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let id_token = format!("entity {}", id.0);
    for expected in [
        "Room Tag 1",
        "Room 101",
        "(1.25, -2.5)",
        id_token.as_str(),
        "1 entity",
    ] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }

    // One undo removes the TEXT and the BIM block; the fixture LINE survives.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(id).is_none(), "undo removes the TEXT");
    assert!(
        drawing(&app).bim_element(id).is_none(),
        "undo removes the BIM block"
    );
    assert_eq!(entity_count(&app), before.1.len());
    assert_eq!(drawing(&app).bim_elements().len(), 0);
    assert_eq!(depths(&app), (before.3, 1));
    assert_eq!(
        drawing(&app)
            .entities()
            .map(|entity| entity.id)
            .collect::<Vec<_>>(),
        vec![EntityId(FIXTURE_LINE)],
        "the fixture LINE is untouched by undo"
    );

    // Redo restores the same entity id, geometry, draw order and identity.
    step(&mut app, &mut session, CommandId::Redo);
    let restored = drawing(&app).entity(id).expect("redone room tag TEXT");
    assert_eq!(restored.layer, LayerId(3));
    assert_eq!(restored.space, SpaceId::Model);
    assert_eq!(restored.draw_order, 6);
    assert_text_entity(restored, "Room 101", 1.25, -2.5);
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redone room tag BIM element");
    assert_room_tag_element(restored_element, "Room Tag 1", "Room 101", 1.25, -2.5);
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (before.1.len() + 1, 1)
    );
    assert_eq!(depths(&app), (before.3 + 1, 0));
}

#[test]
fn room_tag_auto_names_increment_and_each_call_creates_a_new_annotation() {
    let (mut app, mut session) = app_with_seed();

    let first = run(&mut app, &mut session, payload(0.0, 0.0, "Lobby")).expect("first ROOMTAG");
    let first_id = entity_ids(&first)[0];
    let second = run(
        &mut app,
        &mut session,
        payload(10.0, 20.0, "Conference Room A"),
    )
    .expect("second ROOMTAG");
    let second_id = entity_ids(&second)[0];
    assert_ne!(first_id, second_id, "each call creates a new annotation");
    assert_eq!(entity_count(&app), 3, "fixture LINE + two TEXT rows");
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(drawing(&app).entity(first_id).unwrap().draw_order, 6);
    assert_eq!(drawing(&app).entity(second_id).unwrap().draw_order, 7);
    assert_eq!(drawing(&app).entity(second_id).unwrap().layer, LayerId(3));
    assert_eq!(
        drawing(&app).entity(second_id).unwrap().space,
        SpaceId::Model
    );

    assert_room_tag_element(
        drawing(&app).bim_element(first_id).expect("first identity"),
        "Room Tag 1",
        "Lobby",
        0.0,
        0.0,
    );
    assert_room_tag_element(
        drawing(&app)
            .bim_element(second_id)
            .expect("second identity"),
        "Room Tag 2",
        "Conference Room A",
        10.0,
        20.0,
    );
    assert_text_entity(
        drawing(&app).entity(first_id).expect("first TEXT"),
        "Lobby",
        0.0,
        0.0,
    );
    assert_text_entity(
        drawing(&app).entity(second_id).expect("second TEXT"),
        "Conference Room A",
        10.0,
        20.0,
    );
    assert!(first.diagnostics[0].message.contains("Room Tag 1"));
    assert!(second.diagnostics[0].message.contains("Room Tag 2"));

    // Each call is its own undo step: undo removes only the second annotation.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(second_id).is_none());
    assert!(drawing(&app).bim_element(second_id).is_none());
    assert!(drawing(&app).entity(first_id).is_some());
    assert!(drawing(&app).bim_element(first_id).is_some());
    assert_eq!(entity_count(&app), 2);
    assert_eq!(drawing(&app).bim_elements().len(), 1);
    assert_eq!(depths(&app), (1, 1));

    step(&mut app, &mut session, CommandId::Redo);
    assert!(drawing(&app).entity(second_id).is_some());
    assert!(drawing(&app).bim_element(second_id).is_some());
    assert_eq!(entity_count(&app), 3);
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(depths(&app), (2, 0));
}

#[test]
fn room_tag_accepts_64_character_spaced_and_trimmed_names() {
    let (mut app, mut session) = app_plain();

    // 64 characters is accepted and kept verbatim, including spaces.
    let name64 = format!("{} {}", "A".repeat(31), "B".repeat(32));
    assert_eq!(name64.chars().count(), 64);
    let first = run(&mut app, &mut session, payload(1.0, 2.0, &name64)).expect("64-char name");
    let first_id = entity_ids(&first)[0];
    assert_text_entity(
        drawing(&app).entity(first_id).expect("64-char TEXT"),
        &name64,
        1.0,
        2.0,
    );
    let first_element = drawing(&app)
        .bim_element(first_id)
        .expect("64-char identity");
    assert_room_tag_element(first_element, "Room Tag 1", &name64, 1.0, 2.0);
    assert_eq!(
        first_element.pset_text("Identity Data", "Room"),
        Some(name64.as_str()),
        "the full 64-character room name is stored"
    );

    // Surrounding whitespace is trimmed; internal spaces are preserved.
    let padded = "  Conference Room A  ";
    let second =
        run(&mut app, &mut session, payload(-3.5, 4.25, padded)).expect("trimmed spaced name");
    let second_id = entity_ids(&second)[0];
    assert_text_entity(
        drawing(&app).entity(second_id).expect("trimmed TEXT"),
        "Conference Room A",
        -3.5,
        4.25,
    );
    assert_room_tag_element(
        drawing(&app)
            .bim_element(second_id)
            .expect("trimmed identity"),
        "Room Tag 2",
        "Conference Room A",
        -3.5,
        4.25,
    );

    // Padding around a 64-character name trims down to exactly 64 characters.
    let padded64 = format!("  {name64}  ");
    let third =
        run(&mut app, &mut session, payload(0.5, -0.5, &padded64)).expect("padded 64-char name");
    let third_id = entity_ids(&third)[0];
    assert_text_entity(
        drawing(&app).entity(third_id).expect("padded 64-char TEXT"),
        &name64,
        0.5,
        -0.5,
    );
    assert_room_tag_element(
        drawing(&app)
            .bim_element(third_id)
            .expect("padded 64-char identity"),
        "Room Tag 3",
        &name64,
        0.5,
        -0.5,
    );

    // Punctuation, digits and a hyphenated room number are ordinary names.
    let fourth =
        run(&mut app, &mut session, payload(2.0, 3.0, "RM-1.2/A_9:#")).expect("punctuated name");
    let fourth_id = entity_ids(&fourth)[0];
    assert_text_entity(
        drawing(&app).entity(fourth_id).expect("punctuated TEXT"),
        "RM-1.2/A_9:#",
        2.0,
        3.0,
    );
    assert_eq!(entity_count(&app), 4);
    assert_eq!(drawing(&app).bim_elements().len(), 4);
}

#[test]
fn room_tag_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    let long_name = "A".repeat(65);
    let padded_long_name = format!(" {long_name} ");
    let cases = [
        // Non-finite coordinates (axis-named markers).
        (payload(f64::NAN, 0.0, "Room 101"), "roomtag.x"),
        (payload(0.0, f64::NAN, "Room 101"), "roomtag.y"),
        (payload(f64::INFINITY, 0.0, "Room 101"), "roomtag.x"),
        (payload(0.0, f64::NEG_INFINITY, "Room 101"), "roomtag.y"),
        // Coordinates beyond the ±1_000_000 extent.
        (payload(1_000_000.5, 0.0, "Room 101"), "roomtag.x"),
        (payload(0.0, -1_000_000.5, "Room 101"), "roomtag.y"),
        (payload(f64::MAX, 0.0, "Room 101"), "roomtag.x"),
        (payload(0.0, -f64::MAX, "Room 101"), "roomtag.y"),
        // Empty/blank name (missing name at the command layer).
        (payload(0.0, 0.0, ""), "roomtag.name"),
        (payload(0.0, 0.0, "   "), "roomtag.name"),
        (payload(0.0, 0.0, "\t\n "), "roomtag.name"),
        // 65 characters, with and without surrounding whitespace.
        (payload(0.0, 0.0, &long_name), "roomtag.name"),
        (payload(0.0, 0.0, &padded_long_name), "roomtag.name"),
        // Control characters: NUL, tab, newline, DEL and C1 controls.
        (payload(0.0, 0.0, "Room\u{0}101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\t101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\n101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\u{1f}101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\u{7f}101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\u{85}101"), "roomtag.name"),
        (payload(0.0, 0.0, "Room\u{9f}101"), "roomtag.name"),
        // Missing or wrong payloads.
        (CommandPayload::None, "roomtag.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "roomtag.payload",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
}

#[test]
fn room_tag_accepts_coordinates_at_the_magnitude_bound() {
    let (mut app, mut session) = app_plain();
    let outcome = run(
        &mut app,
        &mut session,
        payload(-1_000_000.0, 1_000_000.0, "Corner Room"),
    )
    .expect("boundary coordinates are accepted");
    let id = entity_ids(&outcome)[0];
    assert_text_entity(
        drawing(&app).entity(id).expect("boundary TEXT"),
        "Corner Room",
        -1_000_000.0,
        1_000_000.0,
    );
    let element = drawing(&app).bim_element(id).expect("boundary identity");
    assert_room_tag_element(
        element,
        "Room Tag 1",
        "Corner Room",
        -1_000_000.0,
        1_000_000.0,
    );
    assert_eq!(depths(&app), (1, 0));
}

#[test]
fn room_tag_round_trips_through_snapshot_and_reopen() {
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
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::RoomTag,
                payload(12.5, -3.25, "Lobby"),
            ),
        )
        .expect("ROOMTAG 1");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::RoomTag,
                payload(-4.0, 9.5, "Room 101"),
            ),
        )
        .expect("ROOMTAG 2");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("roomtag.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    // `draw_order` is runtime state: the snapshot decoder hydrates 0 for it and
    // display order is rebuilt from id order (see cad-db `snapshot/elements.rs`
    // and the existing `hidden_view_rotation_records` round-trip contract), so
    // the reopened rows are compared on identity, layer, space, geometry and
    // psets, never on the live draw order.
    let max_existing_order = {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        let mut rows: Vec<(EntityId, &BimElement)> = db
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("room_tag"))
            .map(|(id, element)| (*id, element))
            .collect();
        rows.sort_by_key(|(id, _)| id.0);
        assert_eq!(rows.len(), 2, "two persisted room-tag identities");

        let expected = [
            ("Room Tag 1", "Lobby", 12.5, -3.25),
            ("Room Tag 2", "Room 101", -4.0, 9.5),
        ];
        for (index, (name, room, x, y)) in expected.into_iter().enumerate() {
            let (id, element) = rows[index];
            assert_room_tag_element(element, name, room, x, y);
            let entity = db.entity(id).expect("persisted room-tag TEXT");
            assert_eq!(entity.space, SpaceId::Model);
            assert_eq!(entity.layer, LayerId(0));
            assert_text_entity(entity, room, x, y);
        }
        db.entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .unwrap_or(0)
    };

    // The reopened document is still replayable: another ROOMTAG creates a new
    // annotation whose draw_order follows the reopened model maximum + 1 and
    // whose auto name continues from the persisted room-tag identities.
    let third = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::RoomTag,
                payload(1.0, 2.0, "Conference Room B"),
            ),
        )
        .expect("ROOMTAG after reopen");
    assert_eq!(third.objects.len(), 1, "one new TEXT after reopen");
    let third_id = EntityId(third.objects[0].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let third_entity = db.entity(third_id).expect("new room-tag TEXT after reopen");
    assert_eq!(third_entity.layer, LayerId(0));
    assert_eq!(third_entity.space, SpaceId::Model);
    assert_eq!(
        third_entity.draw_order,
        max_existing_order + 1,
        "the new room tag follows the current model maximum draw_order"
    );
    assert_text_entity(third_entity, "Conference Room B", 1.0, 2.0);
    let third_element = db
        .bim_element(third_id)
        .expect("new room-tag identity after reopen");
    assert_room_tag_element(third_element, "Room Tag 3", "Conference Room B", 1.0, 2.0);
    assert_eq!(
        db.bim_elements().len(),
        3,
        "two persisted + one new identity"
    );
}
