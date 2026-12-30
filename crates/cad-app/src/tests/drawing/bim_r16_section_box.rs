//! Round-16 BIM section box: `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`.
//!
//! A section box is a static 3D reference frame made of twelve ordinary
//! model-space `AcDbLine` rows (no solid modeler):
//!
//! * the bottom rectangle at `z = min_z`: four edges walking the corners
//!   `min/min -> max/min -> max/max -> min/max -> min/min`;
//! * the top rectangle at `z = max_z`: the same four-edge walk;
//! * four vertical edges, one per corner, from `z = min_z` to `z = max_z` in
//!   the corner order `(min_x, min_y)`, `(max_x, min_y)`, `(max_x, max_y)`,
//!   `(min_x, max_y)`: 4 + 4 + 4 = 12 entities total.
//!
//! The first bottom edge carries the `section_box` BIM identity (`Identity
//! Data` Category/Name and `Dimensions` MinX/MaxX/MinY/MaxY/MinZ/MaxZ/Width/
//! Height/Depth); the twelve rows commit in one revision and one undo step,
//! and one undo removes all twelve rows plus the BIM block while redo
//! restores them. Names always come from `auto_name(drawing, "section_box",
//! "Section Box")` (there is no name parameter), so a second box is
//! `Section Box 2`. Every refusal (`sectionbox.payload`, `sectionbox.origin`,
//! `sectionbox.bounds`) happens before the transaction: zero revision, zero
//! new entities and zero undo steps.
//!
//! Wiring note: the registration change declares `mod section_box;` in
//! `app_arch.rs` and this module in `tests/drawing/mod.rs`, adds
//! `CommandId::SectionBox`, `ArchCommand::SectionBox(SectionBoxInput { x1, y1,
//! z1, x2, y2, z2 })`, the crate-root re-export of `SectionBoxInput`, the
//! command table/dispatch entry and the `SECTIONBOX` text argument parser.
//! Missing coordinate tokens (`SECTIONBOX 1 2 3`) are refused by that parser
//! before a payload exists; at this command layer a missing payload is
//! `CommandPayload::None`, covered below as `sectionbox.payload`. The
//! save/reopen round trip intentionally does not assert `draw_order`: the
//! repository treats draw order as runtime state.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::host::HostController;
use crate::tests::inquiry::app_from_builder;
use crate::PersistenceState;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId,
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

/// Layers 0 and 3 plus one pre-existing model LINE at draw order 5, so the
/// incrementing draw order of a new box has a non-zero base.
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
            name: "SECTIONS".into(),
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

fn payload(x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::SectionBox(SectionBoxInput {
        x1,
        y1,
        z1,
        x2,
        y2,
        z2,
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::SectionBox, payload)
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

fn refuse(
    app: &mut Application,
    session: &mut SessionState,
    request: CommandPayload,
    marker: &str,
) {
    let before = snapshot(app);
    let error = run(app, session, request).expect_err("SECTIONBOX must refuse");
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

/// Four expected corners in the documented order.
fn corners(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> [(f64, f64); 4] {
    [
        (min_x, min_y),
        (max_x, min_y),
        (max_x, max_y),
        (min_x, max_y),
    ]
}

/// The twelve expected edges `(start, end)` in creation order.
fn expected_edges(
    min_x: f64,
    min_y: f64,
    min_z: f64,
    max_x: f64,
    max_y: f64,
    max_z: f64,
) -> Vec<(Point3, Point3)> {
    let corners = corners(min_x, min_y, max_x, max_y);
    let mut edges = Vec::with_capacity(12);
    for index in 0..4 {
        let (sx, sy) = corners[index];
        let (ex, ey) = corners[(index + 1) % 4];
        edges.push((p(sx, sy, min_z), p(ex, ey, min_z)));
    }
    for index in 0..4 {
        let (sx, sy) = corners[index];
        let (ex, ey) = corners[(index + 1) % 4];
        edges.push((p(sx, sy, max_z), p(ex, ey, max_z)));
    }
    for (x, y) in corners {
        edges.push((p(x, y, min_z), p(x, y, max_z)));
    }
    edges
}

/// Assert one entity is a model-space `AcDbLine` on `layer` with the given
/// endpoints.
fn assert_edge(
    app: &Application,
    id: EntityId,
    layer: LayerId,
    expected: (Point3, Point3),
    label: &str,
) {
    let entity = drawing(app).entity(id).expect("section-box edge");
    assert_eq!(entity.object.type_key, "AcDbLine", "{label} type");
    assert_eq!(entity.layer, layer, "{label} layer");
    assert_eq!(entity.space, SpaceId::Model, "{label} space");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, expected.0, "{label} start");
            assert_eq!(*end, expected.1, "{label} end");
        }
        other => panic!("{label} must be a Line, got {other:?}"),
    }
}

#[test]
fn sectionbox_creates_twelve_edge_wireframe_with_bim_and_one_undo() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = snapshot(&app);
    assert_eq!(
        before.1,
        vec![EntityId(FIXTURE_LINE)],
        "only the fixture LINE"
    );

    let outcome = run(
        &mut app,
        &mut session,
        payload(-2.0, -1.0, -3.0, 4.0, 3.0, 5.0),
    )
    .expect("SECTIONBOX");
    let ids = entity_ids(&outcome);
    assert_eq!(outcome.objects.len(), 12, "4 bottom + 4 top + 4 vertical");
    assert_eq!(ids.len(), 12);
    let mut sorted = ids.clone();
    sorted.sort_by_key(|id| id.0);
    assert_eq!(ids, sorted, "objects are in ascending/creation order");
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(undo_depth(&app), before.3 + 1);
    assert_eq!(entity_count(&app), before.1.len() + 12);

    // All twelve edges: AcDbLine, active layer 3, Model space, consecutive
    // draw_order starting one past the fixture LINE (5 -> 6..17).
    let expected = expected_edges(-2.0, -1.0, -3.0, 4.0, 3.0, 5.0);
    for (index, id) in ids.iter().enumerate() {
        assert_edge(
            &app,
            *id,
            LayerId(3),
            expected[index],
            &format!("edge {index}"),
        );
        let entity = drawing(&app).entity(*id).expect("box edge");
        assert_eq!(
            entity.draw_order,
            6 + index as i64,
            "edge {index} increments draw_order"
        );
    }

    // BIM identity hangs off the first bottom edge only.
    let element = drawing(&app)
        .bim_element(ids[0])
        .expect("section-box identity");
    assert_eq!(element.psets.len(), 2, "Identity Data + Dimensions");
    assert_eq!(element.psets[0].name, "Identity Data");
    assert_eq!(element.psets[0].properties.len(), 2);
    assert_eq!(element.psets[1].name, "Dimensions");
    assert_eq!(
        element.psets[1].properties.len(),
        9,
        "MinX/MaxX/MinY/MaxY/MinZ/MaxZ/Width/Height/Depth"
    );
    assert_native_element(element, "section_box", "Section Box 1");
    assert_text(element, "Identity Data", "Category", "section_box");
    assert_text(element, "Identity Data", "Name", "Section Box 1");
    assert_real(element, "Dimensions", "MinX", -2.0);
    assert_real(element, "Dimensions", "MaxX", 4.0);
    assert_real(element, "Dimensions", "MinY", -1.0);
    assert_real(element, "Dimensions", "MaxY", 3.0);
    assert_real(element, "Dimensions", "MinZ", -3.0);
    assert_real(element, "Dimensions", "MaxZ", 5.0);
    assert_real(element, "Dimensions", "Width", 6.0);
    assert_real(element, "Dimensions", "Height", 4.0);
    assert_real(element, "Dimensions", "Depth", 8.0);
    for id in &ids[1..] {
        assert!(
            drawing(&app).bim_element(*id).is_none(),
            "only the first edge carries the BIM identity"
        );
    }

    // One diagnostic names the box, bounds, size and every entity id, and
    // states that the frame does not clip.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "sectionbox.applied");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    let message = &diagnostic.message;
    assert!(message.contains("Section Box 1"), "{message}");
    assert!(message.contains("min=(-2, -1, -3)"), "{message}");
    assert!(message.contains("max=(4, 3, 5)"), "{message}");
    assert!(message.contains("width=6"), "{message}");
    assert!(message.contains("height=4"), "{message}");
    assert!(message.contains("depth=8"), "{message}");
    assert!(message.contains("12 entities"), "{message}");
    assert!(message.contains("static reference frame"), "{message}");
    assert!(message.contains("NOT IMPLEMENTED"), "{message}");
    for id in &ids {
        assert!(
            message.contains(&id.0.to_string()),
            "diagnostic lists id {}: {message}",
            id.0
        );
    }

    // One undo removes all twelve edges and the BIM block; redo restores both.
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(entity_count(&app), before.1.len());
    for id in &ids {
        assert!(
            drawing(&app).entity(*id).is_none(),
            "undo removes edge {}",
            id.0
        );
        assert!(
            drawing(&app).bim_element(*id).is_none(),
            "undo removes BIM for edge {}",
            id.0
        );
    }
    assert_eq!(undo_depth(&app), before.3);

    step(&mut app, &mut session, CommandId::Redo);
    assert_eq!(entity_count(&app), before.1.len() + 12);
    for id in &ids {
        assert!(
            drawing(&app).entity(*id).is_some(),
            "redo restores edge {}",
            id.0
        );
    }
    let restored = drawing(&app)
        .bim_element(ids[0])
        .expect("redo restores the section-box identity");
    assert_native_element(restored, "section_box", "Section Box 1");
    assert_real(restored, "Dimensions", "Width", 6.0);
    assert_real(restored, "Dimensions", "Height", 4.0);
    assert_real(restored, "Dimensions", "Depth", 8.0);
    assert_text(restored, "Identity Data", "Category", "section_box");
    assert!(drawing(&app).bim_element(ids[1]).is_none());
}

#[test]
fn sectionbox_normalises_reversed_corners() {
    let (mut app, mut session) = app_plain();
    // Every axis reversed: (10, 8, 6) -> (2, 1, -2).
    let outcome = run(
        &mut app,
        &mut session,
        payload(10.0, 8.0, 6.0, 2.0, 1.0, -2.0),
    )
    .expect("SECTIONBOX with reversed corners");
    let ids = entity_ids(&outcome);
    let expected = expected_edges(2.0, 1.0, -2.0, 10.0, 8.0, 6.0);
    for (index, id) in ids.iter().enumerate() {
        assert_edge(
            &app,
            *id,
            LayerId(0),
            expected[index],
            &format!("reversed edge {index}"),
        );
    }
    let element = drawing(&app).bim_element(ids[0]).expect("identity");
    assert_native_element(element, "section_box", "Section Box 1");
    assert_real(element, "Dimensions", "MinX", 2.0);
    assert_real(element, "Dimensions", "MaxX", 10.0);
    assert_real(element, "Dimensions", "MinY", 1.0);
    assert_real(element, "Dimensions", "MaxY", 8.0);
    assert_real(element, "Dimensions", "MinZ", -2.0);
    assert_real(element, "Dimensions", "MaxZ", 6.0);
    assert_real(element, "Dimensions", "Width", 8.0);
    assert_real(element, "Dimensions", "Height", 7.0);
    assert_real(element, "Dimensions", "Depth", 8.0);
}

#[test]
fn sectionbox_accepts_coordinates_at_the_magnitude_bound() {
    let (mut app, mut session) = app_plain();
    let outcome = run(
        &mut app,
        &mut session,
        payload(
            -1_000_000.0,
            -1_000_000.0,
            -1_000_000.0,
            1_000_000.0,
            1_000_000.0,
            1_000_000.0,
        ),
    )
    .expect("boundary coordinates are accepted");
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("boundary identity");
    assert_native_element(element, "section_box", "Section Box 1");
    assert_real(element, "Dimensions", "MinX", -1_000_000.0);
    assert_real(element, "Dimensions", "MaxX", 1_000_000.0);
    assert_real(element, "Dimensions", "MinY", -1_000_000.0);
    assert_real(element, "Dimensions", "MaxY", 1_000_000.0);
    assert_real(element, "Dimensions", "MinZ", -1_000_000.0);
    assert_real(element, "Dimensions", "MaxZ", 1_000_000.0);
    assert_real(element, "Dimensions", "Width", 2_000_000.0);
    assert_real(element, "Dimensions", "Height", 2_000_000.0);
    assert_real(element, "Dimensions", "Depth", 2_000_000.0);
}

#[test]
fn sectionbox_auto_names_increment_and_each_create_is_its_own_undo_step() {
    let (mut app, mut session) = app_plain();
    let first = run(
        &mut app,
        &mut session,
        payload(0.0, 0.0, 0.0, 2.0, 1.0, 3.0),
    )
    .expect("first SECTIONBOX");
    assert_eq!(first.objects.len(), 12);
    let first_ids = entity_ids(&first);
    let first_element = drawing(&app)
        .bim_element(first_ids[0])
        .expect("first identity");
    assert_native_element(first_element, "section_box", "Section Box 1");
    assert_real(first_element, "Dimensions", "Width", 2.0);
    assert_real(first_element, "Dimensions", "Height", 1.0);
    assert_real(first_element, "Dimensions", "Depth", 3.0);
    // Default active layer 0, Model space, draw_order 0..11 (empty document).
    for (index, id) in first_ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("first box edge");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, index as i64);
    }

    // The same coordinates create a second, independent box: there is no
    // name parameter and no existing-box reuse, only auto-named creation.
    let second = run(
        &mut app,
        &mut session,
        payload(0.0, 0.0, 0.0, 2.0, 1.0, 3.0),
    )
    .expect("second SECTIONBOX");
    assert_eq!(second.objects.len(), 12);
    let second_ids = entity_ids(&second);
    let second_element = drawing(&app)
        .bim_element(second_ids[0])
        .expect("second identity");
    assert_native_element(second_element, "section_box", "Section Box 2");
    assert_eq!(entity_count(&app), 24);
    for (index, id) in second_ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("second box edge");
        assert_eq!(entity.draw_order, 12 + index as i64);
    }

    let third = run(
        &mut app,
        &mut session,
        payload(10.0, 10.0, 10.0, 13.0, 17.0, 20.0),
    )
    .expect("third SECTIONBOX");
    let third_ids = entity_ids(&third);
    assert_native_element(
        drawing(&app)
            .bim_element(third_ids[0])
            .expect("third identity"),
        "section_box",
        "Section Box 3",
    );
    assert_real(
        drawing(&app).bim_element(third_ids[0]).expect("identity"),
        "Dimensions",
        "Depth",
        10.0,
    );
    assert_eq!(entity_count(&app), 36);

    // Each create is one undo step: undo removes only the last box.
    let depth = undo_depth(&app);
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(undo_depth(&app), depth - 1);
    assert_eq!(entity_count(&app), 24);
    for id in &third_ids {
        assert!(drawing(&app).entity(*id).is_none());
    }
    assert!(drawing(&app).entity(first_ids[0]).is_some());
    assert!(drawing(&app).bim_element(second_ids[0]).is_some());

    // Undo again removes the second auto box; the first remains.
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(entity_count(&app), 12);
    for id in &second_ids {
        assert!(drawing(&app).entity(*id).is_none());
    }
    assert!(drawing(&app).bim_element(first_ids[0]).is_some());
}

#[test]
fn sectionbox_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = snapshot(&app);
    let requests = [
        // Missing payload and wrong ArchCommand variant.
        (CommandPayload::None, "sectionbox.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "sectionbox.payload",
        ),
        // Non-finite coordinates on every axis.
        (
            payload(f64::NAN, 0.0, 0.0, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, f64::NAN, 0.0, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, f64::NAN, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, f64::INFINITY, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, 1.0, f64::NEG_INFINITY, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, 1.0, 1.0, f64::INFINITY),
            "sectionbox.origin",
        ),
        // Coordinates beyond ±1e6 on each argument.
        (
            payload(1_000_001.0, 0.0, 0.0, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, -1_000_001.0, 0.0, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 1_000_001.0, 1.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, 1_000_001.0, 1.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, 1.0, -1_000_001.0, 1.0),
            "sectionbox.origin",
        ),
        (
            payload(0.0, 0.0, 0.0, 1.0, 1.0, 1_000_001.0),
            "sectionbox.origin",
        ),
        // Zero thickness on each axis.
        (
            payload(1.0, 0.0, 0.0, 1.0, 5.0, 5.0),
            "sectionbox.bounds",
        ),
        (
            payload(0.0, 2.0, 0.0, 5.0, 2.0, 5.0),
            "sectionbox.bounds",
        ),
        (
            payload(0.0, 0.0, 3.0, 5.0, 5.0, 3.0),
            "sectionbox.bounds",
        ),
    ];
    for (request, marker) in requests {
        refuse(&mut app, &mut session, request, marker);
    }
    // Across every refusal the document stayed exactly as it started.
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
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

fn category_ids(db: &cad_db::DrawingDatabase, category: &str) -> Vec<EntityId> {
    db.bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(category))
        .map(|(id, _)| *id)
        .collect()
}

#[test]
fn sectionbox_round_trips_through_snapshot_and_reopen() {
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
            name: "SECTIONS".into(),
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
                CommandId::SectionBox,
                payload(-4.0, -3.0, -2.0, 6.0, 5.0, 9.0),
            ),
        )
        .expect("SECTIONBOX");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("section-box.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    assert_eq!(db.entities().count(), 12, "all twelve edges persist");
    assert_eq!(db.bim_elements().len(), 1, "one BIM identity persists");

    let section_ids = category_ids(db, "section_box");
    assert_eq!(section_ids.len(), 1, "one persisted section box");
    let first_id = section_ids[0];
    let element = db.bim_element(first_id).expect("section-box identity");
    assert_native_element(element, "section_box", "Section Box 1");
    assert_text(element, "Identity Data", "Category", "section_box");
    assert_text(element, "Identity Data", "Name", "Section Box 1");
    assert_real(element, "Dimensions", "MinX", -4.0);
    assert_real(element, "Dimensions", "MaxX", 6.0);
    assert_real(element, "Dimensions", "MinY", -3.0);
    assert_real(element, "Dimensions", "MaxY", 5.0);
    assert_real(element, "Dimensions", "MinZ", -2.0);
    assert_real(element, "Dimensions", "MaxZ", 9.0);
    assert_real(element, "Dimensions", "Width", 10.0);
    assert_real(element, "Dimensions", "Height", 8.0);
    assert_real(element, "Dimensions", "Depth", 11.0);

    // Geometry endpoints survive verbatim; draw_order is runtime state and
    // is deliberately not asserted after reopen.
    let expected = expected_edges(-4.0, -3.0, -2.0, 6.0, 5.0, 9.0);
    let first_entity = db.entity(first_id).expect("first edge entity");
    assert_eq!(first_entity.object.type_key, "AcDbLine");
    assert_eq!(first_entity.layer, LayerId(7));
    assert_eq!(first_entity.space, SpaceId::Model);
    match &first_entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, expected[0].0);
            assert_eq!(*end, expected[0].1);
        }
        other => panic!("expected first edge Line, got {other:?}"),
    }
    let mut reopened_edges = db
        .entities()
        .filter_map(|entity| {
            if entity.object.type_key != "AcDbLine" || entity.layer != LayerId(7) {
                return None;
            }
            match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    assert_eq!(entity.space, SpaceId::Model);
                    Some((*start, *end))
                }
                _ => None,
            }
        })
        .collect::<Vec<_>>();
    let mut expected_sorted = expected.clone();
    let sort_key = |pair: &(Point3, Point3)| {
        (
            pair.0.x as i64,
            pair.0.y as i64,
            pair.0.z as i64,
            pair.1.x as i64,
            pair.1.y as i64,
            pair.1.z as i64,
        )
    };
    reopened_edges.sort_by_key(sort_key);
    expected_sorted.sort_by_key(sort_key);
    assert_eq!(reopened_edges.len(), 12, "twelve AcDbLine edges reopen");
    assert_eq!(
        reopened_edges, expected_sorted,
        "every reopened edge matches the created wireframe"
    );
}
