//! Round-18 BIM spot-coordinate annotation: `SPOTCOORDINATE <x> <y>`.
//!
//! Every accepted command creates one static, selectable model-space `TEXT`
//! entity (`AcDbText`) whose content is the formatted point coordinates
//! `X: {x:.2}, Y: {y:.2}` (two decimals per axis, negative zero normalised to
//! `0.00`, no leading `+`), anchored left/bottom at `(x, y, 0)` with height
//! `2.5`, on the session active layer and with `draw_order = max model
//! draw_order + 1`. No leader LINE is written; the same formatted string is
//! stored on the entity and in the change set.
//!
//! The contracts cover:
//! * one TEXT entity carrying a `spot_coordinate` BIM element named by
//!   `auto_name(drawing, "spot_coordinate", "Spot Coordinate")`, with the
//!   single `Identity Data` pset (`Category`, `Name`, `Text`, `X`, `Y`), the
//!   exact diagnostic `spotcoordinate.applied`, revision +1, one undo step whose
//!   undo removes the TEXT and its BIM block, and redo restoring both;
//! * coordinate formatting: positive and negative values, decimals (including
//!   round-to-two-digits), `-0.0` on either axis normalised to `0.00`, and the
//!   inclusive `±1_000_000` magnitude bound;
//! * auto names increment (`Spot Coordinate 1`, `Spot Coordinate 2`) and each
//!   call creates a new annotation with the next draw order and its own undo
//!   step (no update in place);
//! * every refusal (`spotcoordinate.payload`, `spotcoordinate.x`,
//!   `spotcoordinate.y`) — missing/wrong payload, non-finite or out-of-range
//!   coordinates — leaves revision, entities, BIM rows and undo history
//!   untouched;
//! * a snapshot save/reopen round trip through `HostController` (no
//!   `draw_order` assertion: the reopened snapshot hydrates `0` and display
//!   order is rebuilt from id order).
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod spot_coordinate;` in `app_arch.rs`,
//! adds `CommandId::SpotCoordinate`, `ArchCommand::SpotCoordinate(
//! SpotCoordinateInput { x, y })`, the crate-root re-export of
//! `SpotCoordinateInput`, the command table/dispatch entry calling
//! `Application::spot_coordinate`, and the `SPOTCOORDINATE <x> <y>` text
//! argument parser. Missing/extra tokens are refused by that parser before a
//! payload exists; at this command layer a missing payload is covered below as
//! `CommandPayload::None` (`spotcoordinate.payload`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::command_payload::SpotCoordinateInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{BimElement, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use std::sync::Arc;

/// A pre-existing fixture LINE so the annotation `draw_order` has a non-zero
/// base.
const FIXTURE_LINE: u128 = 8001;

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

fn payload(x: f64, y: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::SpotCoordinate(SpotCoordinateInput { x, y }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::SpotCoordinate, request)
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
    let error = run(app, session, request).expect_err("SPOTCOORDINATE must refuse");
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

/// Pin the full TEXT row contract: type key, formatted content, `(x, y, 0)`
/// anchor, height 2.5, zero rotation, left/bottom alignment, no font/wrap.
fn assert_text_entity(entity: &DbEntity, text: &str, x: f64, y: f64) {
    assert_eq!(entity.object.type_key, "AcDbText");
    match &entity.geometry {
        SemanticGeometry::Text {
            text: stored,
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
            assert_eq!(stored, text, "TEXT content is the formatted coordinates");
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

/// Pin the spot-coordinate BIM element: category/name/source/evidence and the
/// exact single `Identity Data` property list.
fn assert_spot_coordinate_element(
    element: &BimElement,
    name: &str,
    text: &str,
    x: f64,
    y: f64,
) {
    assert_native_element(element, "spot_coordinate", name);
    assert_eq!(element.psets.len(), 1, "one Identity Data pset");
    let set = &element.psets[0];
    assert_eq!(set.name, "Identity Data");
    let names: Vec<&str> = set
        .properties
        .iter()
        .map(|prop| prop.name.as_str())
        .collect();
    assert_eq!(names, ["Category", "Name", "Text", "X", "Y"]);
    assert_text(element, "Identity Data", "Category", "spot_coordinate");
    assert_text(element, "Identity Data", "Name", name);
    assert_text(element, "Identity Data", "Text", text);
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
fn spot_coordinate_creates_one_text_annotation_with_bim_and_one_undo_step() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    assert_eq!(
        before.1,
        vec![EntityId(FIXTURE_LINE)],
        "only the fixture LINE"
    );
    assert_eq!(depths(&app), (0, 0));

    let outcome = run(&mut app, &mut session, payload(1.25, -2.5)).expect("SPOTCOORDINATE");
    let ids = entity_ids(&outcome);
    assert_eq!(ids.len(), 1, "one TEXT entity per spot coordinate");
    let id = ids[0];
    assert!(outcome.changes.is_some(), "one committed change set");
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(depths(&app), (before.3 + 1, 0));
    assert_eq!(entity_count(&app), before.1.len() + 1);
    assert_eq!(drawing(&app).bim_elements().len(), 1);

    let entity = drawing(&app).entity(id).expect("spot-coordinate TEXT");
    assert_eq!(entity.layer, LayerId(3), "session active layer");
    assert_eq!(entity.space, SpaceId::Model, "model space");
    assert_eq!(entity.draw_order, 6, "max model draw_order (5) + 1");
    assert_text_entity(entity, "X: 1.25, Y: -2.50", 1.25, -2.5);

    let element = drawing(&app)
        .bim_element(id)
        .expect("spot-coordinate BIM element");
    assert_spot_coordinate_element(
        element,
        "Spot Coordinate 1",
        "X: 1.25, Y: -2.50",
        1.25,
        -2.5,
    );
    assert_eq!(
        element.pset_text("Identity Data", "Text"),
        Some("X: 1.25, Y: -2.50"),
        "the formatted text is stored as a Text property"
    );

    // Exactly one applied diagnostic naming the element, text, insertion
    // point, entity id and created count.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "spotcoordinate.applied");
    assert_eq!(diagnostic.object, Some(ObjectId(id.0)));
    let id_token = format!("entity {}", id.0);
    for expected in [
        "Spot Coordinate 1",
        "text `X: 1.25, Y: -2.50`",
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
    let restored = drawing(&app)
        .entity(id)
        .expect("redone spot-coordinate TEXT");
    assert_eq!(restored.layer, LayerId(3));
    assert_eq!(restored.space, SpaceId::Model);
    assert_eq!(restored.draw_order, 6);
    assert_text_entity(restored, "X: 1.25, Y: -2.50", 1.25, -2.5);
    let restored_element = drawing(&app)
        .bim_element(id)
        .expect("redone spot-coordinate BIM element");
    assert_spot_coordinate_element(
        restored_element,
        "Spot Coordinate 1",
        "X: 1.25, Y: -2.50",
        1.25,
        -2.5,
    );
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
fn spot_coordinate_formats_two_decimals_and_normalises_negative_zero() {
    let (mut app, mut session) = app_plain();
    let cases = [
        (0.0, 0.0, "X: 0.00, Y: 0.00"),
        (-0.0, -0.0, "X: 0.00, Y: 0.00"),
        (-0.0, 5.0, "X: 0.00, Y: 5.00"),
        (5.0, -0.0, "X: 5.00, Y: 0.00"),
        (3.5, 2.0, "X: 3.50, Y: 2.00"),
        (-1.25, 4.75, "X: -1.25, Y: 4.75"),
        (3.4567, -3.4567, "X: 3.46, Y: -3.46"),
        (0.1, 100.0, "X: 0.10, Y: 100.00"),
        (
            -1_000_000.0,
            1_000_000.0,
            "X: -1000000.00, Y: 1000000.00",
        ),
    ];
    for (index, (x, y, text)) in cases.into_iter().enumerate() {
        let outcome = run(&mut app, &mut session, payload(x, y)).expect("SPOTCOORDINATE");
        let id = entity_ids(&outcome)[0];
        assert_text_entity(
            drawing(&app).entity(id).expect("formatted TEXT"),
            text,
            x,
            y,
        );
        assert_spot_coordinate_element(
            drawing(&app)
                .bim_element(id)
                .expect("formatted identity"),
            &format!("Spot Coordinate {}", index + 1),
            text,
            x,
            y,
        );
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("text `{text}`")),
            "diagnostic carries the formatted text {text:?}"
        );
    }
    // Every coordinate text is free of a leading `+`.
    let texts: Vec<String> = drawing(&app)
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), cases.len());
    assert!(
        texts.iter().all(|text| !text.contains('+')),
        "no coordinate is rendered with a leading +: {texts:?}"
    );
    assert_eq!(entity_count(&app), cases.len());
    assert_eq!(drawing(&app).bim_elements().len(), cases.len());
}

#[test]
fn spot_coordinate_auto_names_increment_and_each_call_creates_a_new_annotation() {
    let (mut app, mut session) = app_with_seed();

    let first = run(&mut app, &mut session, payload(0.0, 0.0)).expect("first SPOTCOORDINATE");
    let first_id = entity_ids(&first)[0];
    let second =
        run(&mut app, &mut session, payload(10.0, -20.5)).expect("second SPOTCOORDINATE");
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

    assert_spot_coordinate_element(
        drawing(&app).bim_element(first_id).expect("first identity"),
        "Spot Coordinate 1",
        "X: 0.00, Y: 0.00",
        0.0,
        0.0,
    );
    assert_spot_coordinate_element(
        drawing(&app)
            .bim_element(second_id)
            .expect("second identity"),
        "Spot Coordinate 2",
        "X: 10.00, Y: -20.50",
        10.0,
        -20.5,
    );
    assert_text_entity(
        drawing(&app).entity(first_id).expect("first TEXT"),
        "X: 0.00, Y: 0.00",
        0.0,
        0.0,
    );
    assert_text_entity(
        drawing(&app).entity(second_id).expect("second TEXT"),
        "X: 10.00, Y: -20.50",
        10.0,
        -20.5,
    );
    assert!(first.diagnostics[0].message.contains("Spot Coordinate 1"));
    assert!(second.diagnostics[0].message.contains("Spot Coordinate 2"));

    // The first annotation stays static after the second call.
    assert_text_entity(
        drawing(&app).entity(first_id).expect("first TEXT stays"),
        "X: 0.00, Y: 0.00",
        0.0,
        0.0,
    );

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
fn spot_coordinate_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    let before = snapshot(&app);
    let cases = [
        // Non-finite coordinates (axis-named markers).
        (payload(f64::NAN, 0.0), "spotcoordinate.x"),
        (payload(0.0, f64::NAN), "spotcoordinate.y"),
        (payload(f64::INFINITY, 0.0), "spotcoordinate.x"),
        (payload(0.0, f64::NEG_INFINITY), "spotcoordinate.y"),
        // Coordinates beyond the ±1_000_000 extent.
        (payload(1_000_000.5, 0.0), "spotcoordinate.x"),
        (payload(0.0, -1_000_000.5), "spotcoordinate.y"),
        (payload(f64::MAX, 0.0), "spotcoordinate.x"),
        (payload(0.0, -f64::MAX), "spotcoordinate.y"),
        // Missing or wrong payloads.
        (CommandPayload::None, "spotcoordinate.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "spotcoordinate.payload",
        ),
    ];
    for (request, marker) in cases {
        refuse(&mut app, &mut session, request, marker);
    }
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
    assert_eq!(depths(&app), (0, 0));
}

#[test]
fn spot_coordinate_accepts_coordinates_at_the_magnitude_bound() {
    let (mut app, mut session) = app_plain();
    let outcome = run(&mut app, &mut session, payload(-1_000_000.0, 1_000_000.0))
        .expect("boundary coordinates are accepted");
    let id = entity_ids(&outcome)[0];
    assert_text_entity(
        drawing(&app).entity(id).expect("boundary TEXT"),
        "X: -1000000.00, Y: 1000000.00",
        -1_000_000.0,
        1_000_000.0,
    );
    let element = drawing(&app).bim_element(id).expect("boundary identity");
    assert_spot_coordinate_element(
        element,
        "Spot Coordinate 1",
        "X: -1000000.00, Y: 1000000.00",
        -1_000_000.0,
        1_000_000.0,
    );
    assert_eq!(depths(&app), (1, 0));
}

#[test]
fn spot_coordinate_round_trips_through_snapshot_and_reopen() {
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
                CommandId::SpotCoordinate,
                payload(12.5, -3.25),
            ),
        )
        .expect("SPOTCOORDINATE 1");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::SpotCoordinate,
                payload(-4.0, 9.5),
            ),
        )
        .expect("SPOTCOORDINATE 2");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("spotcoordinate.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    // `draw_order` is runtime state: the snapshot decoder hydrates 0 for it and
    // display order is rebuilt from id order, so the reopened rows are compared
    // on identity, layer, space, geometry and psets, never on the live draw
    // order.
    {
        let db: &DrawingDatabase =
            &reopened.application.workspace.documents[&reopened_document].drawing;
        let mut rows: Vec<(EntityId, &BimElement)> = db
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("spot_coordinate"))
            .map(|(id, element)| (*id, element))
            .collect();
        rows.sort_by_key(|(id, _)| id.0);
        assert_eq!(rows.len(), 2, "two persisted spot-coordinate identities");

        let expected = [
            ("Spot Coordinate 1", "X: 12.50, Y: -3.25", 12.5, -3.25),
            ("Spot Coordinate 2", "X: -4.00, Y: 9.50", -4.0, 9.5),
        ];
        for (index, (name, text, x, y)) in expected.into_iter().enumerate() {
            let (id, element) = rows[index];
            assert_spot_coordinate_element(element, name, text, x, y);
            let entity = db.entity(id).expect("persisted spot-coordinate TEXT");
            assert_eq!(entity.space, SpaceId::Model);
            assert_eq!(entity.layer, LayerId(0));
            assert_text_entity(entity, text, x, y);
        }
    }

    // The reopened document is still replayable: another SPOTCOORDINATE creates
    // a new annotation whose auto name continues from the persisted identities.
    let third = reopened
        .application
        .execute(
            &mut reopened.session,
            host_command(
                reopened_document,
                reopened.viewport_id,
                CommandId::SpotCoordinate,
                payload(1.0, 2.0),
            ),
        )
        .expect("SPOTCOORDINATE after reopen");
    assert_eq!(third.objects.len(), 1, "one new TEXT after reopen");
    let third_id = EntityId(third.objects[0].0);
    let db: &DrawingDatabase =
        &reopened.application.workspace.documents[&reopened_document].drawing;
    let third_entity = db
        .entity(third_id)
        .expect("new spot-coordinate TEXT after reopen");
    assert_eq!(third_entity.layer, LayerId(0));
    assert_eq!(third_entity.space, SpaceId::Model);
    assert_text_entity(third_entity, "X: 1.00, Y: 2.00", 1.0, 2.0);
    let third_element = db
        .bim_element(third_id)
        .expect("new spot-coordinate identity after reopen");
    assert_spot_coordinate_element(
        third_element,
        "Spot Coordinate 3",
        "X: 1.00, Y: 2.00",
        1.0,
        2.0,
    );
    assert_eq!(
        db.bim_elements().len(),
        3,
        "two persisted + one new identity"
    );
}
