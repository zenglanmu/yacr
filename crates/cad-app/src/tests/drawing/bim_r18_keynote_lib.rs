//! Round-18 BIM keynote library: `KEYNOTEKEY ADD|DELETE|LIST` and the library
//! text hookup for `KEYNOTE`/`KEYNOTELEADER` (`tables/keynote-library.json`,
//! `.ymodel` minor 111).
//!
//! The contracts cover:
//! * `ADD` creates the table / upserts a row, updates changed text as one
//!   revision with no undo step, and treats identical content as a no-op;
//! * `DELETE` removes a row (clearing the slot when the last row goes), refuses
//!   an absent key with `keynotekey.not_found` and zero writes;
//! * `LIST` (and bare `KEYNOTEKEY`) reports sorted `key = text` rows without
//!   touching the table or revision;
//! * invalid payload/action/key/text leave revision, table, entities and undo
//!   history untouched;
//! * save/reopen carries the table through the host snapshot; and
//! * `KEYNOTE`/`KEYNOTELEADER` render the matched library text in the TEXT
//!   content and the pset `Text` field while keeping the `Key` pset, geometry
//!   and auto naming; a miss keeps the key, deleting the row restores the key,
//!   and undo of a keynote never clears the library.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod keynote_key;` in `app_arch.rs`, adds
//! `CommandId::KeynoteKey`, `ArchCommand::KeynoteKey(KeynoteKeyInput { action,
//! key, text })`, the crate-root re-export of `KeynoteKeyInput`, the command
//! table/dispatch entry calling `Application::keynote_key`, and the
//! `KEYNOTEKEY ADD <key> <text...>|DELETE <key>|LIST` text parser.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::{KeynoteInput, KeynoteKeyInput, KeynoteLeaderInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, KeynoteLibrary, Layer,
};
use std::sync::Arc;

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

fn add_payload(key: &str, text: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
        action: "ADD".into(),
        key: Some(key.to_string()),
        text: Some(text.to_string()),
    }))
}

fn delete_payload(key: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
        action: "DELETE".into(),
        key: Some(key.to_string()),
        text: None,
    }))
}

fn list_payload(action: &str, key: Option<&str>, text: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
        action: action.to_string(),
        key: key.map(str::to_string),
        text: text.map(str::to_string),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::KeynoteKey, request)
}

fn run_keynote(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::Keynote, request)
}

fn run_keynote_leader(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::KeynoteLeader, request)
}

fn step(app: &mut Application, session: &mut SessionState, id: CommandId) {
    execute(app, session, id, CommandPayload::None).expect("history step");
}

/// `(undo_depth, redo_depth)`.
fn depths(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

/// Revision, keynote library, entity count, BIM element count and undo depth.
fn state(app: &Application) -> (Revision, Option<KeynoteLibrary>, usize, usize, usize) {
    let drawing = drawing(app);
    (
        drawing.revision(),
        drawing.keynote_library(),
        drawing.entities().count(),
        drawing.bim_elements().len(),
        undo_depth(app),
    )
}

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
    marker: &str,
) {
    let before = state(app);
    let error = run(app, session, request).expect_err("KEYNOTEKEY must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        state(app),
        before,
        "refusal writes no revision/table/entity/BIM/undo"
    );
}

fn keynote_payload(x: f64, y: f64, key: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Keynote(KeynoteInput {
        x,
        y,
        key: key.to_string(),
    }))
}

fn keynote_leader_payload(x: f64, y: f64, dx: f64, dy: f64, key: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::KeynoteLeader(KeynoteLeaderInput {
        x,
        y,
        dx,
        dy,
        key: key.to_string(),
    }))
}

fn entity_ids(outcome: &CommandOutcome) -> Vec<EntityId> {
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

/// The TEXT content, position, height and alignment of one entity.
fn assert_text_entity(entity: &DbEntity, text: &str, x: f64, y: f64) {
    assert_eq!(entity.object.type_key, "AcDbText");
    match &entity.geometry {
        SemanticGeometry::Text {
            text: entity_text,
            position,
            height,
            rotation,
            h_align,
            v_align,
            ..
        } => {
            assert_eq!(entity_text, text, "TEXT content");
            assert_eq!(*position, p(x, y, 0.0), "TEXT anchor");
            assert!((height - 2.5).abs() < 1e-12, "TEXT height is 2.5");
            assert_eq!(*rotation, 0.0, "no rotation");
            assert_eq!(*h_align, cad_domain::TextAlignH::Left);
            assert_eq!(*v_align, cad_domain::TextAlignV::Bottom);
        }
        other => panic!("expected TEXT geometry, got {other:?}"),
    }
}

fn assert_leader_line(entity: &DbEntity, start: cad_domain::Point3, end: cad_domain::Point3) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    match &entity.geometry {
        SemanticGeometry::Line {
            start: actual,
            end: actual_end,
        } => {
            assert_eq!(*actual, start);
            assert_eq!(*actual_end, end);
        }
        other => panic!("expected LINE geometry, got {other:?}"),
    }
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
fn keynote_key_add_creates_upserts_and_noops() {
    let (mut app, mut session) = app_plain();
    assert_eq!(state(&app).1, None);
    assert_eq!(depths(&app), (0, 0));

    let first = run(&mut app, &mut session, add_payload("A1", "Wall")).expect("ADD A1");
    assert_eq!(first.diagnostics[0].code, "keynotekey.added");
    assert!(first.diagnostics[0].message.contains("added"));
    assert!(first.diagnostics[0].message.contains("A1"));
    assert!(first.diagnostics[0].message.contains("Wall"));
    assert_eq!(drawing(&app).revision(), Revision(1));
    assert_eq!(
        depths(&app),
        (0, 0),
        "the library write records no undo step"
    );
    let library = drawing(&app).keynote_library().expect("library table");
    assert_eq!(library.entries.len(), 1);
    assert_eq!(library.get("A1").map(|e| e.text.as_str()), Some("Wall"));

    let second = run(&mut app, &mut session, add_payload("Zeta", "Last label")).expect("ADD Zeta");
    assert!(second.diagnostics[0].message.contains("added"));
    assert_eq!(drawing(&app).revision(), Revision(2));
    let library = drawing(&app).keynote_library().expect("library table");
    let keys: Vec<&str> = library.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, ["A1", "Zeta"], "entries are sorted by key");

    let updated =
        run(&mut app, &mut session, add_payload("A1", "Updated wall")).expect("ADD updates A1");
    assert_eq!(updated.diagnostics[0].code, "keynotekey.added");
    assert!(updated.diagnostics[0].message.contains("updated"));
    assert_eq!(drawing(&app).revision(), Revision(3));
    assert_eq!(
        drawing(&app)
            .keynote_library()
            .unwrap()
            .get("A1")
            .map(|e| e.text.clone()),
        Some("Updated wall".to_string())
    );
    assert_eq!(depths(&app), (0, 0));

    let unchanged = run(&mut app, &mut session, add_payload("A1", "Updated wall"))
        .expect("same content is a no-op");
    assert_eq!(unchanged.diagnostics[0].code, "keynotekey.added");
    assert!(
        unchanged.diagnostics[0]
            .message
            .contains("nothing was written"),
        "{:?}",
        unchanged.diagnostics[0].message
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(3),
        "no revision for a no-op"
    );
    assert_eq!(depths(&app), (0, 0));

    // Surrounding whitespace is trimmed before storing.
    let padded = run(
        &mut app,
        &mut session,
        add_payload("  B2  ", "  Fire Wall  "),
    )
    .expect("trimmed ADD");
    assert!(padded.diagnostics[0].message.contains("added"));
    assert_eq!(drawing(&app).revision(), Revision(4));
    let library = drawing(&app).keynote_library().expect("library table");
    assert_eq!(
        library.get("B2").map(|e| e.text.clone()),
        Some("Fire Wall".to_string())
    );
    let keys: Vec<&str> = library.entries.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, ["A1", "B2", "Zeta"]);
}

#[test]
fn keynote_key_delete_removes_rows_and_clears_the_slot() {
    let (mut app, mut session) = app_plain();
    run(&mut app, &mut session, add_payload("A1", "Wall")).unwrap();
    run(&mut app, &mut session, add_payload("B2", "Beam")).unwrap();
    assert_eq!(drawing(&app).revision(), Revision(2));

    let deleted = run(&mut app, &mut session, delete_payload("A1")).expect("DELETE A1");
    assert_eq!(deleted.diagnostics[0].code, "keynotekey.deleted");
    assert!(deleted.diagnostics[0].message.contains("A1"));
    assert!(deleted.diagnostics[0].message.contains("1 entry(s) remain"));
    assert_eq!(drawing(&app).revision(), Revision(3));
    let library = drawing(&app).keynote_library().expect("library table");
    assert_eq!(library.get("A1"), None);
    assert_eq!(library.get("B2").map(|e| e.text.as_str()), Some("Beam"));
    assert_eq!(depths(&app), (0, 0));

    // Deleting an absent key writes nothing.
    refuse(
        &mut app,
        &mut session,
        delete_payload("A1"),
        "keynotekey.not_found",
    );

    let cleared = run(&mut app, &mut session, delete_payload("B2")).expect("DELETE B2");
    assert!(cleared.diagnostics[0].message.contains("0 entry(s) remain"));
    assert_eq!(drawing(&app).revision(), Revision(4));
    assert_eq!(
        drawing(&app).keynote_library(),
        None,
        "deleting the last row removes the table slot"
    );
    // An absent table refuses DELETE with zero writes.
    refuse(
        &mut app,
        &mut session,
        delete_payload("B2"),
        "keynotekey.not_found",
    );
}

#[test]
fn keynote_key_list_is_read_only_and_sorted() {
    let (mut app, mut session) = app_plain();
    let empty = run(&mut app, &mut session, list_payload("LIST", None, None)).expect("LIST");
    assert_eq!(empty.diagnostics[0].code, "keynotekey.listed");
    assert!(empty.diagnostics[0]
        .message
        .contains("no keynote library entries"));
    assert_eq!(drawing(&app).revision(), Revision(0));
    let bare_empty = run(&mut app, &mut session, list_payload("", None, None)).expect("bare LIST");
    assert_eq!(bare_empty.diagnostics[0].code, "keynotekey.listed");
    assert_eq!(drawing(&app).revision(), Revision(0));

    run(&mut app, &mut session, add_payload("Zeta", "Last label")).unwrap();
    run(&mut app, &mut session, add_payload("A1", "Wall")).unwrap();
    let revision = drawing(&app).revision();
    let library = drawing(&app).keynote_library();

    let listed = run(&mut app, &mut session, list_payload("LIST", None, None)).expect("LIST");
    assert_eq!(listed.diagnostics[0].code, "keynotekey.listed");
    let message = &listed.diagnostics[0].message;
    let alpha = message.find("A1 = Wall").expect("A1 row");
    let zeta = message.find("Zeta = Last label").expect("Zeta row");
    assert!(alpha < zeta, "LIST reports rows sorted by key: {message}");
    assert_eq!(
        drawing(&app).revision(),
        revision,
        "LIST raises no revision"
    );
    assert_eq!(
        drawing(&app).keynote_library(),
        library,
        "LIST changes no table"
    );

    let bare = run(&mut app, &mut session, list_payload("", None, None)).expect("bare LIST");
    assert_eq!(bare.diagnostics[0].code, "keynotekey.listed");
    assert_eq!(drawing(&app).revision(), revision);
    assert_eq!(drawing(&app).keynote_library(), library);
}

#[test]
fn keynote_key_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_plain();
    run(&mut app, &mut session, add_payload("A1", "Wall")).unwrap();
    let long_key = "K".repeat(65);
    let long_text = "T".repeat(129);
    let cases = [
        (CommandPayload::None, "keynotekey.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Keynote(KeynoteInput {
                x: 0.0,
                y: 0.0,
                key: "A1".into(),
            })),
            "keynotekey.payload",
        ),
        (
            CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "ADD".into(),
                key: None,
                text: Some("Wall".into()),
            })),
            "keynotekey.payload",
        ),
        (
            CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "ADD".into(),
                key: Some("A1".into()),
                text: None,
            })),
            "keynotekey.payload",
        ),
        (add_payload("", "Wall"), "keynotekey.key"),
        (add_payload("   ", "Wall"), "keynotekey.key"),
        (add_payload(&long_key, "Wall"), "keynotekey.key"),
        (add_payload("A 1", "Wall"), "keynotekey.key"),
        (add_payload("A\tB", "Wall"), "keynotekey.key"),
        (add_payload("A\u{7f}B", "Wall"), "keynotekey.key"),
        (add_payload("A1", ""), "keynotekey.text"),
        (add_payload("A1", "   "), "keynotekey.text"),
        (add_payload("A1", &long_text), "keynotekey.text"),
        (add_payload("A1", "Wall\nOther"), "keynotekey.text"),
        (add_payload("A1", "Wall\u{0007}"), "keynotekey.text"),
        (add_payload("A1", "Wall\u{0085}Other"), "keynotekey.text"),
        (
            CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "DELETE".into(),
                key: Some("A1".into()),
                text: Some("Wall".into()),
            })),
            "keynotekey.payload",
        ),
        (
            CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "DELETE".into(),
                key: None,
                text: None,
            })),
            "keynotekey.payload",
        ),
        (delete_payload(""), "keynotekey.key"),
        (list_payload("LIST", Some("A1"), None), "keynotekey.payload"),
        (
            list_payload("LIST", None, Some("Wall")),
            "keynotekey.payload",
        ),
        (list_payload("", Some("A1"), None), "keynotekey.payload"),
        (
            CommandPayload::Architecture(ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "RENAME".into(),
                key: Some("A1".into()),
                text: Some("Wall".into()),
            })),
            "keynotekey.action",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    assert_eq!(entity_count(&app), 0);
    assert_eq!(drawing(&app).bim_elements().len(), 0);
}

#[test]
fn keynote_library_round_trips_through_snapshot_and_reopen() {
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
                CommandId::KeynoteKey,
                add_payload("Zeta", "Last label"),
            ),
        )
        .expect("KEYNOTEKEY ADD Zeta");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::KeynoteKey,
                add_payload("A1", "Wall"),
            ),
        )
        .expect("KEYNOTEKEY ADD A1");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("keynotelib.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let library = db.keynote_library().expect("persisted keynote library");
    assert_eq!(
        library.listed_rows(),
        vec!["A1 = Wall".to_string(), "Zeta = Last label".to_string()],
        "the reopened table keeps its sorted rows"
    );

    // The reopened library still drives KEYNOTE text.
    let outcome = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::Keynote,
                keynote_payload(1.0, 2.0, "A1"),
            ),
        )
        .expect("KEYNOTE after reopen");
    let text_id = EntityId(outcome.objects[0].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let entity = db.entity(text_id).expect("reopened keynote TEXT");
    assert_text_entity(entity, "Wall", 1.0, 2.0);
    let element = db.bim_element(text_id).expect("reopened keynote identity");
    assert_text(element, "Identity Data", "Key", "A1");
    assert_text(element, "Identity Data", "Text", "Wall");
}

#[test]
fn keynote_and_keynote_leader_use_library_text_and_survive_undo_and_delete() {
    let (mut app, mut session) = app_plain();
    run(&mut app, &mut session, add_payload("A1", "Wall")).unwrap();
    run(
        &mut app,
        &mut session,
        add_payload("A2", "Load Bearing Wall"),
    )
    .unwrap();
    let library_after_adds = drawing(&app).keynote_library().expect("library");
    assert_eq!(
        library_after_adds.listed_rows(),
        vec![
            "A1 = Wall".to_string(),
            "A2 = Load Bearing Wall".to_string()
        ]
    );
    assert_eq!(depths(&app), (0, 0));

    // KEYNOTE with a matching key renders the library text; the Key pset keeps
    // the key, and the diagnostic appends `text=...`.
    let keynote =
        run_keynote(&mut app, &mut session, keynote_payload(1.0, 2.0, "A1")).expect("KEYNOTE A1");
    let keynote_id = entity_ids(&keynote)[0];
    assert_eq!(depths(&app), (1, 0));
    let entity = drawing(&app).entity(keynote_id).expect("keynote TEXT");
    assert_text_entity(entity, "Wall", 1.0, 2.0);
    let element = drawing(&app).bim_element(keynote_id).expect("keynote BIM");
    assert_native_element(element, "keynote", "Keynote 1");
    assert_text(element, "Identity Data", "Key", "A1");
    assert_text(element, "Identity Data", "Text", "Wall");
    assert_real(element, "Identity Data", "X", 1.0);
    assert_real(element, "Identity Data", "Y", 2.0);
    assert!(
        keynote.diagnostics[0].message.contains("text=Wall"),
        "{:?}",
        keynote.diagnostics[0].message
    );

    // A key not in the library keeps the key as text and the old diagnostic.
    let miss =
        run_keynote(&mut app, &mut session, keynote_payload(3.0, 4.0, "B9")).expect("KEYNOTE miss");
    let miss_id = entity_ids(&miss)[0];
    assert_text_entity(
        drawing(&app).entity(miss_id).expect("miss TEXT"),
        "B9",
        3.0,
        4.0,
    );
    let miss_element = drawing(&app).bim_element(miss_id).expect("miss BIM");
    assert_text(miss_element, "Identity Data", "Key", "B9");
    assert_text(miss_element, "Identity Data", "Text", "B9");
    assert!(
        !miss.diagnostics[0].message.contains("text="),
        "a miss keeps the old diagnostic: {:?}",
        miss.diagnostics[0].message
    );

    // KEYNOTELEADER with a matching key: library text on the TEXT, geometry
    // and leader LINE unchanged.
    let leader = run_keynote_leader(
        &mut app,
        &mut session,
        keynote_leader_payload(5.0, 6.0, 2.0, 1.0, "A2"),
    )
    .expect("KEYNOTELEADER A2");
    let ids = entity_ids(&leader);
    assert_eq!(ids.len(), 2);
    let (text_id, line_id) = (ids[0], ids[1]);
    assert_text_entity(
        drawing(&app).entity(text_id).expect("leader TEXT"),
        "Load Bearing Wall",
        7.0,
        7.0,
    );
    assert_leader_line(
        drawing(&app).entity(line_id).expect("leader LINE"),
        p(5.0, 6.0, 0.0),
        p(7.0, 7.0, 0.0),
    );
    let leader_element = drawing(&app).bim_element(text_id).expect("leader BIM");
    assert_native_element(leader_element, "keynote", "Keynote 3");
    assert_text(leader_element, "Identity Data", "Key", "A2");
    assert_text(leader_element, "Identity Data", "Text", "Load Bearing Wall");
    assert!(
        leader.diagnostics[0]
            .message
            .contains("text=Load Bearing Wall"),
        "{:?}",
        leader.diagnostics[0].message
    );

    // One undo removes the KEYNOTELEADER TEXT + LINE + BIM and never clears
    // the library table.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(text_id).is_none());
    assert!(drawing(&app).entity(line_id).is_none());
    assert!(drawing(&app).bim_element(text_id).is_none());
    assert_eq!(
        drawing(&app).keynote_library(),
        Some(library_after_adds.clone()),
        "undo of a keynote does not clear the library"
    );
    assert_eq!(depths(&app), (2, 1));

    // Redo restores the same pair with the library text still applied.
    step(&mut app, &mut session, CommandId::Redo);
    assert_text_entity(
        drawing(&app).entity(text_id).expect("redone leader TEXT"),
        "Load Bearing Wall",
        7.0,
        7.0,
    );
    assert_eq!(drawing(&app).keynote_library(), Some(library_after_adds));

    // Deleting the row restores the key for a new annotation.
    run(&mut app, &mut session, delete_payload("A1")).expect("DELETE A1");
    let after_delete = run_keynote(&mut app, &mut session, keynote_payload(8.0, 9.0, "A1"))
        .expect("KEYNOTE after delete");
    let after_id = entity_ids(&after_delete)[0];
    assert_text_entity(
        drawing(&app).entity(after_id).expect("after-delete TEXT"),
        "A1",
        8.0,
        9.0,
    );
    let after_element = drawing(&app)
        .bim_element(after_id)
        .expect("after-delete BIM");
    assert_text(after_element, "Identity Data", "Key", "A1");
    assert_text(after_element, "Identity Data", "Text", "A1");
    assert!(
        !after_delete.diagnostics[0].message.contains("text="),
        "a deleted library row restores the key and old diagnostic: {:?}",
        after_delete.diagnostics[0].message
    );
}
