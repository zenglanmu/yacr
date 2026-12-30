//! Round-17 BIM keynote with leader: `KEYNOTELEADER <x> <y> <dx> <dy> <key>`.
//!
//! Every accepted command creates exactly two static, selectable model-space
//! entities in one revision and one undo step:
//!
//! * one `TEXT` entity (`AcDbText`) whose content is the trimmed key,
//!   left/bottom aligned at the label position `(x + dx, y + dy, 0)` with
//!   height `2.5`; this row carries the `keynote` BIM element named by
//!   `auto_name(drawing, "keynote", "Keynote")` with the single
//!   `Identity Data` pset (`Category`, `Name`, `Key`, `Text`, `X`, `Y`,
//!   `LeaderX`, `LeaderY`);
//! * one leader `LINE` (`AcDbLine`) from the anchor `(x, y, 0)` to the label
//!   position; the LINE has no BIM row.
//!
//! Both rows are on the session active layer in Model space. The order is
//! fixed: TEXT first (`draw_order = max model draw_order + 1`), LINE second
//! (`+ 2`), and `outcome.objects` reports `[TEXT, LINE]`.
//!
//! The contracts cover:
//! * the full created-pair contract (types, content, endpoints, alignment,
//!   layer, space, draw order, BIM category/auto name/psets, diagnostic,
//!   revision +1, one undo step removing TEXT + LINE + BIM, redo restoring
//!   all three);
//! * auto names increment and each call creates a new annotation pair;
//! * positive and negative offsets, and boundary coordinates where the label
//!   reaches `±2_000_000`;
//! * the 64-character key boundary (including padded input), punctuation and
//!   numeric keys, and trimming of surrounding whitespace;
//! * every refusal (`keynoteleader.payload`, `keynoteleader.x`,
//!   `keynoteleader.y`, `keynoteleader.dx`, `keynoteleader.dy`,
//!   `keynoteleader.key`, `keynoteleader.offset` for a zero offset) leaves
//!   revision, entities, BIM rows and undo history untouched;
//! * a snapshot save/reopen round trip through `HostController` (draw order is
//!   runtime state and is not asserted after reopen).
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod keynote_leader;` in `app_arch.rs`,
//! adds `CommandId::KeynoteLeader`,
//! `ArchCommand::KeynoteLeader(KeynoteLeaderInput { x, y, dx, dy, key })`, the
//! crate-root re-export of `KeynoteLeaderInput`, the command table/dispatch
//! entry calling `Application::keynote_leader`, and the
//! `KEYNOTELEADER <x> <y> <dx> <dy> <key>` text argument parser. Missing /
//! extra tokens are refused by that parser before a payload exists; at this
//! command layer an empty key is covered below as `keynoteleader.key` and a
//! missing payload as `CommandPayload::None` (`keynoteleader.payload`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::{KeynoteInput, KeynoteLeaderInput};
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

/// A pre-existing fixture LINE so the leader `draw_order` has a non-zero base.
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

fn payload(x: f64, y: f64, dx: f64, dy: f64, key: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::KeynoteLeader(KeynoteLeaderInput {
        x,
        y,
        dx,
        dy,
        key: key.to_string(),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::KeynoteLeader, request)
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
    let error = run(app, session, request).expect_err("KEYNOTELEADER must refuse");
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
/// label anchor, height 2.5, zero rotation, left/bottom alignment, no
/// font/wrap.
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

/// Pin the leader LINE row contract: type key and exact anchor -> label
/// endpoints on `z = 0`.
fn assert_leader_line(entity: &DbEntity, start: Point3, end: Point3) {
    assert_eq!(entity.object.type_key, "AcDbLine");
    match &entity.geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => {
            assert_eq!(*actual_start, start, "leader starts at the anchor");
            assert_eq!(*actual_end, end, "leader ends at the label");
        }
        other => panic!("expected LINE geometry, got {other:?}"),
    }
}

/// Pin the keynote-leader BIM element: category/name/source/evidence and the
/// exact single `Identity Data` property list.
fn assert_keynote_leader_element(
    element: &BimElement,
    name: &str,
    key: &str,
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
) {
    assert_native_element(element, "keynote", name);
    assert_eq!(element.psets.len(), 1, "one Identity Data pset");
    let set = &element.psets[0];
    assert_eq!(set.name, "Identity Data");
    let names: Vec<&str> = set
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["Category", "Name", "Key", "Text", "X", "Y", "LeaderX", "LeaderY"]
    );
    assert_text(element, "Identity Data", "Category", "keynote");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Key", key);
    assert_text(element, "Identity Data", "Text", key);
    assert_real(element, "Identity Data", "X", x);
    assert_real(element, "Identity Data", "Y", y);
    assert_real(element, "Identity Data", "LeaderX", dx);
    assert_real(element, "Identity Data", "LeaderY", dy);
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
fn keynote_leader_creates_text_and_leader_with_bim_and_one_undo_step() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    assert_eq!(
        before.1,
        vec![EntityId(FIXTURE_LINE)],
        "only the fixture LINE"
    );
    assert_eq!(depths(&app), (0, 0));

    let outcome = run(
        &mut app,
        &mut session,
        payload(1.25, -2.5, 4.0, 3.0, "EW-1"),
    )
    .expect("KEYNOTELEADER");
    let ids = entity_ids(&outcome);
    assert_eq!(ids.len(), 2, "one TEXT + one leader LINE per keynote");
    assert_eq!(
        ids,
        outcome
            .objects
            .iter()
            .map(|id| EntityId(id.0))
            .collect::<Vec<_>>(),
        "objects reports [TEXT, LINE]"
    );
    let (text_id, leader_id) = (ids[0], ids[1]);
    assert!(outcome.changes.is_some(), "one committed change set");
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(depths(&app), (before.3 + 1, 0));
    assert_eq!(entity_count(&app), before.1.len() + 2);
    assert_eq!(drawing(&app).bim_elements().len(), 1);

    // TEXT first: label position (x + dx, y + dy, 0), active layer, Model,
    // draw_order = max model draw_order (5) + 1.
    let text = drawing(&app).entity(text_id).expect("keynote-leader TEXT");
    assert_eq!(text.layer, LayerId(3), "session active layer");
    assert_eq!(text.space, SpaceId::Model, "model space");
    assert_eq!(text.draw_order, 6, "max model draw_order (5) + 1");
    assert_text_entity(text, "EW-1", 5.25, 0.5);

    // LINE second: anchor (x, y, 0) -> label (x + dx, y + dy, 0), same layer
    // and space, next draw_order; no BIM row.
    let leader = drawing(&app)
        .entity(leader_id)
        .expect("keynote-leader LINE");
    assert_eq!(leader.layer, LayerId(3), "session active layer");
    assert_eq!(leader.space, SpaceId::Model, "model space");
    assert_eq!(leader.draw_order, 7, "text draw_order + 1");
    assert_leader_line(leader, p(1.25, -2.5, 0.0), p(5.25, 0.5, 0.0));
    assert!(
        drawing(&app).bim_element(leader_id).is_none(),
        "the leader LINE carries no BIM identity"
    );

    // BIM identity hangs on the TEXT: category keynote, auto name, exact psets.
    let element = drawing(&app)
        .bim_element(text_id)
        .expect("keynote-leader BIM element");
    assert_keynote_leader_element(element, "Keynote 1", "EW-1", 1.25, -2.5, 4.0, 3.0);

    // Exactly one applied diagnostic naming the element, key, anchor, label,
    // both entity ids and the created count.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "keynoteleader.applied");
    assert_eq!(diagnostic.object, Some(ObjectId(text_id.0)));
    let text_token = format!("entity {}", text_id.0);
    let leader_token = format!("entity {}", leader_id.0);
    for expected in [
        "Keynote 1",
        "EW-1",
        "(1.25, -2.5)",
        "(5.25, 0.5)",
        text_token.as_str(),
        leader_token.as_str(),
        "2 entities",
    ] {
        assert!(
            diagnostic.message.contains(expected),
            "missing {expected:?} in {:?}",
            diagnostic.message
        );
    }

    // One undo removes the TEXT, the LINE and the BIM block; the fixture LINE
    // survives.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(
        drawing(&app).entity(text_id).is_none(),
        "undo removes the TEXT"
    );
    assert!(
        drawing(&app).entity(leader_id).is_none(),
        "undo removes the leader LINE"
    );
    assert!(
        drawing(&app).bim_element(text_id).is_none(),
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

    // Redo restores the same entity ids, geometry, draw order and identity.
    step(&mut app, &mut session, CommandId::Redo);
    let restored_text = drawing(&app).entity(text_id).expect("redone TEXT");
    assert_eq!(restored_text.layer, LayerId(3));
    assert_eq!(restored_text.space, SpaceId::Model);
    assert_eq!(restored_text.draw_order, 6);
    assert_text_entity(restored_text, "EW-1", 5.25, 0.5);
    let restored_leader = drawing(&app).entity(leader_id).expect("redone LINE");
    assert_eq!(restored_leader.layer, LayerId(3));
    assert_eq!(restored_leader.space, SpaceId::Model);
    assert_eq!(restored_leader.draw_order, 7);
    assert_leader_line(restored_leader, p(1.25, -2.5, 0.0), p(5.25, 0.5, 0.0));
    let restored_element = drawing(&app)
        .bim_element(text_id)
        .expect("redone keynote-leader BIM element");
    assert_keynote_leader_element(restored_element, "Keynote 1", "EW-1", 1.25, -2.5, 4.0, 3.0);
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (before.1.len() + 2, 1)
    );
    assert_eq!(depths(&app), (before.3 + 1, 0));
}

#[test]
fn keynote_leader_auto_names_increment_and_each_call_creates_new_pair() {
    let (mut app, mut session) = app_with_seed();

    let first = run(&mut app, &mut session, payload(0.0, 0.0, 2.0, 1.0, "A1"))
        .expect("first KEYNOTELEADER");
    let first_ids = entity_ids(&first);
    let second = run(
        &mut app,
        &mut session,
        payload(10.0, 20.0, -1.0, 5.0, "1.2"),
    )
    .expect("second KEYNOTELEADER");
    let second_ids = entity_ids(&second);
    assert_eq!(first_ids.len(), 2);
    assert_eq!(second_ids.len(), 2);
    assert_ne!(first_ids[0], second_ids[0], "each call creates a new TEXT");
    assert_ne!(first_ids[1], second_ids[1], "each call creates a new LINE");
    assert_eq!(
        drawing(&app).entities().count(),
        5,
        "fixture LINE + two TEXT/LINE pairs"
    );
    assert_eq!(drawing(&app).bim_elements().len(), 2);

    // Fixed order and draw orders: first pair 6/7, second pair 8/9.
    assert_eq!(drawing(&app).entity(first_ids[0]).unwrap().draw_order, 6);
    assert_eq!(drawing(&app).entity(first_ids[1]).unwrap().draw_order, 7);
    assert_eq!(drawing(&app).entity(second_ids[0]).unwrap().draw_order, 8);
    assert_eq!(drawing(&app).entity(second_ids[1]).unwrap().draw_order, 9);
    for id in first_ids.iter().chain(second_ids.iter()) {
        let entity = drawing(&app).entity(*id).expect("entity");
        assert_eq!(entity.layer, LayerId(3));
        assert_eq!(entity.space, SpaceId::Model);
    }
    assert_text_entity(
        drawing(&app).entity(first_ids[0]).expect("first TEXT"),
        "A1",
        2.0,
        1.0,
    );
    assert_leader_line(
        drawing(&app).entity(first_ids[1]).expect("first LINE"),
        p(0.0, 0.0, 0.0),
        p(2.0, 1.0, 0.0),
    );
    assert_text_entity(
        drawing(&app).entity(second_ids[0]).expect("second TEXT"),
        "1.2",
        9.0,
        25.0,
    );
    assert_leader_line(
        drawing(&app).entity(second_ids[1]).expect("second LINE"),
        p(10.0, 20.0, 0.0),
        p(9.0, 25.0, 0.0),
    );

    assert_keynote_leader_element(
        drawing(&app)
            .bim_element(first_ids[0])
            .expect("first identity"),
        "Keynote 1",
        "A1",
        0.0,
        0.0,
        2.0,
        1.0,
    );
    assert_keynote_leader_element(
        drawing(&app)
            .bim_element(second_ids[0])
            .expect("second identity"),
        "Keynote 2",
        "1.2",
        10.0,
        20.0,
        -1.0,
        5.0,
    );
    assert!(drawing(&app).bim_element(first_ids[1]).is_none());
    assert!(drawing(&app).bim_element(second_ids[1]).is_none());
    assert!(first.diagnostics[0].message.contains("Keynote 1"));
    assert!(second.diagnostics[0].message.contains("Keynote 2"));

    // Each call is its own undo step: undo removes only the second pair.
    step(&mut app, &mut session, CommandId::Undo);
    assert!(drawing(&app).entity(second_ids[0]).is_none());
    assert!(drawing(&app).entity(second_ids[1]).is_none());
    assert!(drawing(&app).bim_element(second_ids[0]).is_none());
    assert!(drawing(&app).entity(first_ids[0]).is_some());
    assert!(drawing(&app).entity(first_ids[1]).is_some());
    assert!(drawing(&app).bim_element(first_ids[0]).is_some());
    assert_eq!(entity_count(&app), 3);
    assert_eq!(drawing(&app).bim_elements().len(), 1);
    assert_eq!(depths(&app), (1, 1));

    step(&mut app, &mut session, CommandId::Redo);
    assert!(drawing(&app).entity(second_ids[0]).is_some());
    assert!(drawing(&app).entity(second_ids[1]).is_some());
    assert!(drawing(&app).bim_element(second_ids[0]).is_some());
    assert_eq!(entity_count(&app), 5);
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(depths(&app), (2, 0));
}

#[test]
fn keynote_leader_accepts_positive_negative_and_boundary_offsets() {
    let (mut app, mut session) = app_plain();

    // Negative dx/dy: the label lies left/below the anchor; the leader still
    // runs anchor -> label.
    let first = run(
        &mut app,
        &mut session,
        payload(10.0, 20.0, -3.0, -4.0, "A1"),
    )
    .expect("negative offset");
    let first_ids = entity_ids(&first);
    assert_text_entity(
        drawing(&app).entity(first_ids[0]).expect("negative TEXT"),
        "A1",
        7.0,
        16.0,
    );
    assert_leader_line(
        drawing(&app).entity(first_ids[1]).expect("negative LINE"),
        p(10.0, 20.0, 0.0),
        p(7.0, 16.0, 0.0),
    );

    // Zero offset is refused before any write: a zero-length leader LINE is
    // invalid geometry. Zero write: no revision, entity, BIM row or undo step.
    for zero_offset in [
        payload(2.0, 3.0, 0.0, 0.0, "ZERO"),
        payload(2.0, 3.0, -0.0, 0.0, "ZERO"),
        payload(2.0, 3.0, 0.0, -0.0, "ZERO"),
    ] {
        let before = snapshot(&app);
        let error = run(&mut app, &mut session, zero_offset)
            .expect_err("zero offset must be refused");
        let text = format!("{error:?}");
        assert!(
            text.contains("keynoteleader.offset"),
            "expected `keynoteleader.offset` in {text}"
        );
        assert_eq!(
            snapshot(&app),
            before,
            "zero-offset refusal writes no revision/entity/BIM/undo"
        );
    }

    // Boundary anchor ±1e6 with boundary offsets ±1e6: the label reaches
    // ±2e6 and is still accepted (only finiteness of the label is required).
    let bound = run(
        &mut app,
        &mut session,
        payload(
            1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            -1_000_000.0,
            "BOUND",
        ),
    )
    .expect("label position up to ±2e6 is accepted");
    let bound_ids = entity_ids(&bound);
    assert_text_entity(
        drawing(&app).entity(bound_ids[0]).expect("bound TEXT"),
        "BOUND",
        2_000_000.0,
        -2_000_000.0,
    );
    assert_leader_line(
        drawing(&app).entity(bound_ids[1]).expect("bound LINE"),
        p(1_000_000.0, -1_000_000.0, 0.0),
        p(2_000_000.0, -2_000_000.0, 0.0),
    );
    assert_keynote_leader_element(
        drawing(&app)
            .bim_element(bound_ids[0])
            .expect("bound identity"),
        "Keynote 2",
        "BOUND",
        1_000_000.0,
        -1_000_000.0,
        1_000_000.0,
        -1_000_000.0,
    );

    assert_eq!(entity_count(&app), 4, "two TEXT/LINE pairs");
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_eq!(depths(&app), (2, 0));
}

#[test]
fn keynote_leader_accepts_64_character_punctuated_and_trimmed_keys() {
    let (mut app, mut session) = app_plain();

    // 64 characters is accepted and kept verbatim.
    let key64 = "K".repeat(64);
    let first =
        run(&mut app, &mut session, payload(1.0, 2.0, 3.0, 4.0, &key64)).expect("64-char key");
    let first_ids = entity_ids(&first);
    assert_text_entity(
        drawing(&app).entity(first_ids[0]).expect("64-char TEXT"),
        &key64,
        4.0,
        6.0,
    );
    let first_element = drawing(&app)
        .bim_element(first_ids[0])
        .expect("64-char identity");
    assert_keynote_leader_element(first_element, "Keynote 1", &key64, 1.0, 2.0, 3.0, 4.0);
    assert_eq!(
        first_element.pset_text("Identity Data", "Key"),
        Some(key64.as_str()),
        "the full 64-character key is stored"
    );

    // Punctuation, digits and surrounding whitespace: trimmed, case preserved.
    let padded = "  EW-1.2/A_9:#  ";
    let second = run(
        &mut app,
        &mut session,
        payload(-3.5, 4.25, -1.0, 0.5, padded),
    )
    .expect("trimmed punctuated key");
    let second_ids = entity_ids(&second);
    assert_text_entity(
        drawing(&app)
            .entity(second_ids[0])
            .expect("punctuated TEXT"),
        "EW-1.2/A_9:#",
        -4.5,
        4.75,
    );
    assert_leader_line(
        drawing(&app)
            .entity(second_ids[1])
            .expect("punctuated LINE"),
        p(-3.5, 4.25, 0.0),
        p(-4.5, 4.75, 0.0),
    );
    assert_keynote_leader_element(
        drawing(&app)
            .bim_element(second_ids[0])
            .expect("punctuated identity"),
        "Keynote 2",
        "EW-1.2/A_9:#",
        -3.5,
        4.25,
        -1.0,
        0.5,
    );

    // Padding around a 64-character key trims down to exactly 64 characters.
    let padded64 = format!("  {}  ", "A".repeat(64));
    let third = run(
        &mut app,
        &mut session,
        payload(0.5, -0.5, 1.0, 1.0, &padded64),
    )
    .expect("padded 64-char key");
    let third_ids = entity_ids(&third);
    let trimmed64 = "A".repeat(64);
    assert_text_entity(
        drawing(&app)
            .entity(third_ids[0])
            .expect("padded 64-char TEXT"),
        &trimmed64,
        1.5,
        0.5,
    );
    assert_keynote_leader_element(
        drawing(&app)
            .bim_element(third_ids[0])
            .expect("padded 64-char identity"),
        "Keynote 3",
        &trimmed64,
        0.5,
        -0.5,
        1.0,
        1.0,
    );

    // A decimal-looking key and a hyphenated key are ordinary tokens.
    let fourth =
        run(&mut app, &mut session, payload(2.0, 3.0, 2.0, 2.0, "1.2")).expect("numeric key");
    let fourth_ids = entity_ids(&fourth);
    assert_text_entity(
        drawing(&app).entity(fourth_ids[0]).expect("numeric TEXT"),
        "1.2",
        4.0,
        5.0,
    );
    assert_eq!(entity_count(&app), 8, "four TEXT/LINE pairs");
    assert_eq!(drawing(&app).bim_elements().len(), 4);
}

#[test]
fn keynote_leader_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    let long_key = "A".repeat(65);
    let padded_long_key = format!(" {long_key} ");
    let cases = [
        // Non-finite coordinates and offsets (axis-named markers).
        (payload(f64::NAN, 0.0, 0.0, 0.0, "A1"), "keynoteleader.x"),
        (payload(0.0, f64::NAN, 0.0, 0.0, "A1"), "keynoteleader.y"),
        (payload(0.0, 0.0, f64::NAN, 0.0, "A1"), "keynoteleader.dx"),
        (payload(0.0, 0.0, 0.0, f64::NAN, "A1"), "keynoteleader.dy"),
        (
            payload(f64::INFINITY, 0.0, 0.0, 0.0, "A1"),
            "keynoteleader.x",
        ),
        (
            payload(0.0, f64::NEG_INFINITY, 0.0, 0.0, "A1"),
            "keynoteleader.y",
        ),
        (
            payload(0.0, 0.0, f64::INFINITY, 0.0, "A1"),
            "keynoteleader.dx",
        ),
        (
            payload(0.0, 0.0, 0.0, f64::NEG_INFINITY, "A1"),
            "keynoteleader.dy",
        ),
        // Values beyond the ±1_000_000 extent.
        (payload(1_000_000.5, 0.0, 0.0, 0.0, "A1"), "keynoteleader.x"),
        (
            payload(0.0, -1_000_000.5, 0.0, 0.0, "A1"),
            "keynoteleader.y",
        ),
        (
            payload(0.0, 0.0, 1_000_000.5, 0.0, "A1"),
            "keynoteleader.dx",
        ),
        (
            payload(0.0, 0.0, 0.0, -1_000_000.5, "A1"),
            "keynoteleader.dy",
        ),
        (payload(f64::MAX, 0.0, 0.0, 0.0, "A1"), "keynoteleader.x"),
        (payload(0.0, -f64::MAX, 0.0, 0.0, "A1"), "keynoteleader.y"),
        (payload(0.0, 0.0, f64::MAX, 0.0, "A1"), "keynoteleader.dx"),
        (payload(0.0, 0.0, 0.0, -f64::MAX, "A1"), "keynoteleader.dy"),
        // Empty/blank key (missing key at the command layer).
        (payload(0.0, 0.0, 1.0, 1.0, ""), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "   "), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "\t\n "), "keynoteleader.key"),
        // 65 characters, with and without surrounding whitespace.
        (payload(0.0, 0.0, 1.0, 1.0, &long_key), "keynoteleader.key"),
        (
            payload(0.0, 0.0, 1.0, 1.0, &padded_long_key),
            "keynoteleader.key",
        ),
        // Control characters: NUL, tab, newline, DEL and a C1 control.
        (payload(0.0, 0.0, 1.0, 1.0, "A\u{0}B"), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "A\tB"), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "A\nB"), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "A\u{7f}B"), "keynoteleader.key"),
        (payload(0.0, 0.0, 1.0, 1.0, "A\u{85}B"), "keynoteleader.key"),
        // Internal whitespace: the key must be a single non-blank token.
        (payload(0.0, 0.0, 1.0, 1.0, "A B"), "keynoteleader.key"),
        // Zero leader offset (including negative zero): refused before writing.
        (payload(0.0, 0.0, 0.0, 0.0, "A1"), "keynoteleader.offset"),
        (payload(5.0, -7.0, -0.0, 0.0, "A1"), "keynoteleader.offset"),
        (payload(5.0, -7.0, 0.0, -0.0, "A1"), "keynoteleader.offset"),
        // Missing or wrong payloads.
        (CommandPayload::None, "keynoteleader.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Keynote(KeynoteInput {
                x: 0.0,
                y: 0.0,
                key: "A1".into(),
            })),
            "keynoteleader.payload",
        ),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "keynoteleader.payload",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
    assert_eq!(drawing(&app).bim_elements().len(), 0);
}

#[test]
fn keynote_leader_round_trips_through_snapshot_and_reopen() {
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
                CommandId::KeynoteLeader,
                payload(12.5, -3.25, 4.0, -2.0, "EW-1"),
            ),
        )
        .expect("KEYNOTELEADER 1");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::KeynoteLeader,
                payload(-4.0, 9.5, -1.5, 2.25, "1.2"),
            ),
        )
        .expect("KEYNOTELEADER 2");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("keynoteleader.ymodel".into()),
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
            ("Keynote 1", "EW-1", 12.5, -3.25, 4.0, -2.0, 16.5, -5.25),
            ("Keynote 2", "1.2", -4.0, 9.5, -1.5, 2.25, -5.5, 11.75),
        ];
        for (index, (name, key, x, y, dx, dy, label_x, label_y)) in expected.into_iter().enumerate()
        {
            let (id, element) = rows[index];
            assert_keynote_leader_element(element, name, key, x, y, dx, dy);
            let entity = db.entity(id).expect("persisted keynote-leader TEXT");
            assert_eq!(entity.space, SpaceId::Model);
            assert_eq!(entity.layer, LayerId(0));
            assert_text_entity(entity, key, label_x, label_y);
        }

        // Both leader LINE rows survive with their anchor -> label endpoints;
        // neither carries a BIM row.
        let mut lines: Vec<&DbEntity> = db
            .entities()
            .filter(|entity| entity.object.type_key == "AcDbLine")
            .collect();
        assert_eq!(lines.len(), 2, "two persisted leader LINE rows");
        lines.sort_by_key(|entity| entity.id.0);
        let expected_lines = [
            (p(12.5, -3.25, 0.0), p(16.5, -5.25, 0.0)),
            (p(-4.0, 9.5, 0.0), p(-5.5, 11.75, 0.0)),
        ];
        for (line, (start, end)) in lines.iter().zip(expected_lines) {
            assert_eq!(line.space, SpaceId::Model);
            assert_eq!(line.layer, LayerId(0));
            assert_leader_line(line, start, end);
            assert!(
                db.bim_element(line.id).is_none(),
                "no BIM row is persisted for the leader LINE"
            );
        }
        assert_eq!(db.entities().count(), 4, "two TEXT + two LINE rows");

        db.entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .unwrap_or(0)
    };

    // The reopened document is still replayable: another KEYNOTELEADER creates
    // a new pair whose draw order follows the reopened model maximum and whose
    // auto name continues from the persisted keynote identities.
    let third = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::KeynoteLeader,
                payload(1.0, 2.0, 3.0, 4.0, "AFTER"),
            ),
        )
        .expect("KEYNOTELEADER after reopen");
    assert_eq!(third.objects.len(), 2, "one TEXT + one LINE after reopen");
    let third_text = EntityId(third.objects[0].0);
    let third_line = EntityId(third.objects[1].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let third_text_entity = db.entity(third_text).expect("new TEXT after reopen");
    assert_eq!(third_text_entity.layer, LayerId(0));
    assert_eq!(third_text_entity.space, SpaceId::Model);
    assert_eq!(
        third_text_entity.draw_order,
        max_existing_order + 1,
        "the new TEXT follows the current model maximum draw_order"
    );
    assert_text_entity(third_text_entity, "AFTER", 4.0, 6.0);
    let third_line_entity = db.entity(third_line).expect("new LINE after reopen");
    assert_eq!(third_line_entity.layer, LayerId(0));
    assert_eq!(third_line_entity.space, SpaceId::Model);
    assert_eq!(
        third_line_entity.draw_order,
        max_existing_order + 2,
        "the new LINE follows the new TEXT"
    );
    assert_leader_line(third_line_entity, p(1.0, 2.0, 0.0), p(4.0, 6.0, 0.0));
    let third_element = db
        .bim_element(third_text)
        .expect("new keynote-leader identity after reopen");
    assert_keynote_leader_element(third_element, "Keynote 3", "AFTER", 1.0, 2.0, 3.0, 4.0);
    assert!(
        db.bim_element(third_line).is_none(),
        "the new leader LINE carries no BIM row"
    );
    assert_eq!(
        db.bim_elements().len(),
        3,
        "two persisted + one new identity"
    );
    assert_eq!(db.entities().count(), 6, "three TEXT/LINE pairs");
}
