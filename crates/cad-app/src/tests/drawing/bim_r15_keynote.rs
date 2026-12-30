//! Round-15 BIM keynote annotation: `KEYNOTE <x> <y> <key>`.
//!
//! Every accepted command creates one static, selectable model-space `TEXT`
//! entity (`AcDbText`) whose content is the trimmed key, anchored left/bottom
//! at `(x, y, 0)` with height `2.5`, on the session active layer and with
//! `draw_order = max model draw_order + 1`. No leader LINE is written.
//!
//! The contracts cover:
//! * one TEXT entity carrying a `keynote` BIM element named by
//!   `auto_name(drawing, "keynote", "Keynote")`, with the single
//!   `Identity Data` pset (`Category`, `Name`, `Key`, `Text`, `X`, `Y`),
//!   the exact diagnostic `keynote.applied`, revision +1, one undo step
//!   whose undo removes the TEXT and its BIM block, and redo restoring both;
//! * auto names increment (`Keynote 1`, `Keynote 2`) and each call creates a
//!   new annotation with the next draw order (no update in place);
//! * the 64-character key boundary (including padded input), punctuation and
//!   numeric keys, and trimming of surrounding whitespace;
//! * every refusal (`keynote.payload`, `keynote.x`, `keynote.y`,
//!   `keynote.key`) — non-finite or out-of-range coordinates, empty/blank key,
//!   65 characters, control characters, internal whitespace, missing/wrong
//!   payload — leaves revision, entities, BIM rows and undo history untouched;
//! * coordinates at the inclusive `±1_000_000` magnitude bound;
//! * a snapshot save/reopen round trip through `HostController`.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod keynote;` in `app_arch.rs`, adds
//! `CommandId::Keynote`, `ArchCommand::Keynote(KeynoteInput { x, y, key })`,
//! the crate-root re-export of `KeynoteInput`, the command table/dispatch
//! entry calling `Application::keynote`, and the `KEYNOTE <x> <y> <key>` text
//! argument parser. Missing key tokens (`KEYNOTE 1 2`) are refused by that
//! parser before a payload exists; at this command layer an empty key is
//! covered below as `keynote.key` and a missing payload as
//! `CommandPayload::None` (`keynote.payload`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::KeynoteInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

/// A pre-existing fixture LINE so the keynote `draw_order` has a non-zero base.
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

/// Layers `0` and `3` (`NOTES`), one fixture LINE at draw order `5`; the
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
            name: "NOTES".into(),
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

fn payload(x: f64, y: f64, key: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Keynote(KeynoteInput {
        x,
        y,
        key: key.to_string(),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::Keynote, request)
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
    let error = run(app, session, request).expect_err("KEYNOTE must refuse");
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
fn assert_text_entity(entity: &DbEntity, key: &str, x: f64, y: f64) {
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
            assert_eq!(text, key, "TEXT content is the trimmed key");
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

/// Pin the keynote BIM element: category/name/source/evidence and the exact
/// single `Identity Data` property list.
fn assert_keynote_element(element: &BimElement, name: &str, key: &str, x: f64, y: f64) {
    assert_native_element(element, "keynote", name);
    assert_eq!(element.psets.len(), 1, "one Identity Data pset");
    let set = &element.psets[0];
    assert_eq!(set.name, "Identity Data");
    let names: Vec<&str> = set
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(names, ["Category", "Name", "Key", "Text", "X", "Y"]);
    assert_text(element, "Identity Data", "Category", "keynote");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Key", key);
    assert_text(element, "Identity Data", "Text", key);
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
fn keynote_creates_one_text_annotation_with_bim_and_one_undo_step() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    assert_eq!(
        before.1,
        vec![EntityId(FIXTURE_LINE)],
        "only the fixture LINE"
    );
    assert_eq!(depths(&app), (0, 0));

    let outcome = run(&mut app, &mut session, payload(1.25, -2.5, "EW-1")).expect("KEYNOTE");
    let ids = entity_ids(&outcome);
    assert_eq!(ids.len(), 1, "one TEXT entity per keynote");
    let id = ids[0];
    assert!(outcome.changes.is_some(), "one committed change set");
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(depths(&app), (before.3 + 1, 0));
    assert_eq!(entity_count(&app), before.1.len() + 1);
    assert_eq!(drawing(&app).bim_elements().len(), 1);

    let entity = drawing(&app).entity(id).expect("keynote TEXT");
    assert_eq!(entity.layer, LayerId(3), "session active layer");
    assert_eq!(entity.space, SpaceId::Model, "model space");
    assert_eq!(entity.draw_order, 6, "max model draw_order (5) + 1");
    assert_text_entity(entity, "EW-1", 1.25, -2.5);

    let element = drawing(&app).bim_element(id).expect("keynote BIM element");
    assert_keynote_element(element, "Keynote 1", "EW-1", 1.25, -2.5);

    // Exactly one applied diagnostic naming the element, key, position,
    // entity id and created count.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "keynote.applied");
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let id_token = format!("entity {}", id.0);
    for expected in [
        "Keynote 1",
        "EW-1",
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
    let restored = drawing(&app).entity(id).expect("redone keynote TEXT");
    assert_eq!(restored.layer, LayerId(3));
    assert_eq!(restored.space, SpaceId::Model);
    assert_eq!(restored.draw_order, 6);
    assert_text_entity(restored, "EW-1", 1.25, -2.5);
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redone keynote BIM element");
    assert_keynote_element(restored_element, "Keynote 1", "EW-1", 1.25, -2.5);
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
fn keynote_auto_names_increment_and_each_call_creates_a_new_annotation() {
    let (mut app, mut session) = app_with_seed();

    let first = run(&mut app, &mut session, payload(0.0, 0.0, "A1")).expect("first KEYNOTE");
    let first_id = entity_ids(&first)[0];
    let second = run(&mut app, &mut session, payload(10.0, 20.0, "1.2")).expect("second KEYNOTE");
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

    assert_keynote_element(
        drawing(&app).bim_element(first_id).expect("first identity"),
        "Keynote 1",
        "A1",
        0.0,
        0.0,
    );
    assert_keynote_element(
        drawing(&app)
            .bim_element(second_id)
            .expect("second identity"),
        "Keynote 2",
        "1.2",
        10.0,
        20.0,
    );
    assert_text_entity(
        drawing(&app).entity(first_id).expect("first TEXT"),
        "A1",
        0.0,
        0.0,
    );
    assert_text_entity(
        drawing(&app).entity(second_id).expect("second TEXT"),
        "1.2",
        10.0,
        20.0,
    );
    assert!(first.diagnostics[0].message.contains("Keynote 1"));
    assert!(second.diagnostics[0].message.contains("Keynote 2"));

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
fn keynote_accepts_64_character_punctuated_and_trimmed_keys() {
    let (mut app, mut session) = app_plain();

    // 64 characters is accepted and kept verbatim.
    let key64 = "K".repeat(64);
    let first = run(&mut app, &mut session, payload(1.0, 2.0, &key64)).expect("64-char key");
    let first_id = entity_ids(&first)[0];
    assert_text_entity(
        drawing(&app).entity(first_id).expect("64-char TEXT"),
        &key64,
        1.0,
        2.0,
    );
    let first_element = drawing(&app)
        .bim_element(first_id)
        .expect("64-char identity");
    assert_keynote_element(first_element, "Keynote 1", &key64, 1.0, 2.0);
    assert_eq!(
        first_element.pset_text("Identity Data", "Key"),
        Some(key64.as_str()),
        "the full 64-character key is stored"
    );

    // Punctuation, digits and surrounding whitespace: trimmed, case preserved.
    let padded = "  EW-1.2/A_9:#  ";
    let second =
        run(&mut app, &mut session, payload(-3.5, 4.25, padded)).expect("trimmed punctuated key");
    let second_id = entity_ids(&second)[0];
    assert_text_entity(
        drawing(&app).entity(second_id).expect("punctuated TEXT"),
        "EW-1.2/A_9:#",
        -3.5,
        4.25,
    );
    assert_keynote_element(
        drawing(&app)
            .bim_element(second_id)
            .expect("punctuated identity"),
        "Keynote 2",
        "EW-1.2/A_9:#",
        -3.5,
        4.25,
    );

    // Padding around a 64-character key trims down to exactly 64 characters.
    let padded64 = format!("  {}  ", "A".repeat(64));
    let third =
        run(&mut app, &mut session, payload(0.5, -0.5, &padded64)).expect("padded 64-char key");
    let third_id = entity_ids(&third)[0];
    let trimmed64 = "A".repeat(64);
    assert_text_entity(
        drawing(&app).entity(third_id).expect("padded 64-char TEXT"),
        &trimmed64,
        0.5,
        -0.5,
    );
    assert_keynote_element(
        drawing(&app)
            .bim_element(third_id)
            .expect("padded 64-char identity"),
        "Keynote 3",
        &trimmed64,
        0.5,
        -0.5,
    );

    // A decimal-looking key and a hyphenated key are ordinary tokens.
    let fourth = run(&mut app, &mut session, payload(2.0, 3.0, "1.2")).expect("numeric key");
    let fourth_id = entity_ids(&fourth)[0];
    assert_text_entity(
        drawing(&app).entity(fourth_id).expect("numeric TEXT"),
        "1.2",
        2.0,
        3.0,
    );
    assert_eq!(entity_count(&app), 4);
    assert_eq!(drawing(&app).bim_elements().len(), 4);
}

#[test]
fn keynote_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    let long_key = "A".repeat(65);
    let padded_long_key = format!(" {long_key} ");
    let cases = [
        // Non-finite coordinates (axis-named markers).
        (payload(f64::NAN, 0.0, "A1"), "keynote.x"),
        (payload(0.0, f64::NAN, "A1"), "keynote.y"),
        (payload(f64::INFINITY, 0.0, "A1"), "keynote.x"),
        (payload(0.0, f64::NEG_INFINITY, "A1"), "keynote.y"),
        // Coordinates beyond the ±1_000_000 extent.
        (payload(1_000_000.5, 0.0, "A1"), "keynote.x"),
        (payload(0.0, -1_000_000.5, "A1"), "keynote.y"),
        (payload(f64::MAX, 0.0, "A1"), "keynote.x"),
        (payload(0.0, -f64::MAX, "A1"), "keynote.y"),
        // Empty/blank key (missing key at the command layer).
        (payload(0.0, 0.0, ""), "keynote.key"),
        (payload(0.0, 0.0, "   "), "keynote.key"),
        (payload(0.0, 0.0, "\t\n "), "keynote.key"),
        // 65 characters, with and without surrounding whitespace.
        (payload(0.0, 0.0, &long_key), "keynote.key"),
        (payload(0.0, 0.0, &padded_long_key), "keynote.key"),
        // Control characters: NUL, tab, newline, DEL and a C1 control.
        (payload(0.0, 0.0, "A\u{0}B"), "keynote.key"),
        (payload(0.0, 0.0, "A\tB"), "keynote.key"),
        (payload(0.0, 0.0, "A\nB"), "keynote.key"),
        (payload(0.0, 0.0, "A\u{7f}B"), "keynote.key"),
        (payload(0.0, 0.0, "A\u{85}B"), "keynote.key"),
        // Internal whitespace: the key must be a single non-blank token.
        (payload(0.0, 0.0, "A B"), "keynote.key"),
        // Missing or wrong payloads.
        (CommandPayload::None, "keynote.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "keynote.payload",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
}

#[test]
fn keynote_accepts_coordinates_at_the_magnitude_bound() {
    let (mut app, mut session) = app_plain();
    let outcome = run(
        &mut app,
        &mut session,
        payload(-1_000_000.0, 1_000_000.0, "BOUND"),
    )
    .expect("boundary coordinates are accepted");
    let id = entity_ids(&outcome)[0];
    assert_text_entity(
        drawing(&app).entity(id).expect("boundary TEXT"),
        "BOUND",
        -1_000_000.0,
        1_000_000.0,
    );
    let element = drawing(&app).bim_element(id).expect("boundary identity");
    assert_keynote_element(element, "Keynote 1", "BOUND", -1_000_000.0, 1_000_000.0);
    assert_eq!(depths(&app), (1, 0));
}

#[test]
fn keynote_round_trips_through_snapshot_and_reopen() {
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
                CommandId::Keynote,
                payload(12.5, -3.25, "EW-1"),
            ),
        )
        .expect("KEYNOTE 1");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::Keynote,
                payload(-4.0, 9.5, "1.2"),
            ),
        )
        .expect("KEYNOTE 2");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("keynote.ymodel".into()),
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
            .filter(|(_, element)| element.category.as_deref() == Some("keynote"))
            .map(|(id, element)| (*id, element))
            .collect();
        rows.sort_by_key(|(id, _)| id.0);
        assert_eq!(rows.len(), 2, "two persisted keynote identities");

        let expected = [
            ("Keynote 1", "EW-1", 12.5, -3.25),
            ("Keynote 2", "1.2", -4.0, 9.5),
        ];
        for (index, (name, key, x, y)) in expected.into_iter().enumerate() {
            let (id, element) = rows[index];
            assert_keynote_element(element, name, key, x, y);
            let entity = db.entity(id).expect("persisted keynote TEXT");
            assert_eq!(entity.space, SpaceId::Model);
            assert_eq!(entity.layer, LayerId(0));
            assert_text_entity(entity, key, x, y);
        }
        db.entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .unwrap_or(0)
    };

    // The reopened document is still replayable: another KEYNOTE creates a new
    // annotation whose draw_order follows the reopened model maximum + 1 and
    // whose auto name continues from the persisted keynote identities.
    let third = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::Keynote,
                payload(1.0, 2.0, "AFTER"),
            ),
        )
        .expect("KEYNOTE after reopen");
    assert_eq!(third.objects.len(), 1, "one new TEXT after reopen");
    let third_id = EntityId(third.objects[0].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let third_entity = db.entity(third_id).expect("new keynote TEXT after reopen");
    assert_eq!(third_entity.layer, LayerId(0));
    assert_eq!(third_entity.space, SpaceId::Model);
    assert_eq!(
        third_entity.draw_order,
        max_existing_order + 1,
        "the new keynote follows the current model maximum draw_order"
    );
    assert_text_entity(third_entity, "AFTER", 1.0, 2.0);
    let third_element = db
        .bim_element(third_id)
        .expect("new keynote identity after reopen");
    assert_keynote_element(third_element, "Keynote 3", "AFTER", 1.0, 2.0);
    assert_eq!(
        db.bim_elements().len(),
        3,
        "two persisted + one new identity"
    );
}
