//! Round-14 BIM scope box: `SCOPEBOX <x1> <y1> <x2> <y2> [name]`.
//!
//! A scope box is a static reference boundary made of ordinary model-space
//! wireframe rows (no solid modeler):
//!
//! * a closed, unfilled bottom `AcDbPolyline` at `z = 0` ordered
//!   `min/min -> max/min -> max/max -> min/max` with no bulges;
//! * four vertical `AcDbLine` rows at those corners from `z = 0` to
//!   `z = height`, where `height = |y2 - y1|`;
//! * a closed, unfilled top `AcDbPolyline` at `z = height` with the same XY
//!   vertices: 2 closed polylines + 4 lines = 6 entities total.
//!
//! The first row carries the `scope_box` BIM identity (`Dimensions` and
//! `Identity Data` psets); the six rows commit in one revision and one undo
//! step, and one undo removes all six rows plus the BIM block while redo
//! restores them. Omitted names use `auto_name(drawing, "scope_box",
//! "Scope Box")`, so a second box is `Scope Box 2`. Every refusal
//! (`scopebox.payload`, `scopebox.origin`, `scopebox.bounds`, `scopebox.name`)
//! happens before the transaction: zero revision, zero new entities and zero
//! undo steps.
//!
//! Wiring note: the registration change declares this module from
//! `tests/drawing/mod.rs`, declares `mod scope_box;` in `app_arch.rs`, adds
//! `CommandId::ScopeBox`, `ArchCommand::ScopeBox(ScopeBoxInput { x1, y1, x2,
//! y2, name })`, the crate-root re-export of `ScopeBoxInput`, the command
//! table/dispatch entry and the `SCOPEBOX` text argument parser. Missing
//! coordinate tokens (`SCOPEBOX 1 2 3`) are refused by that parser before a
//! payload exists; at this command layer a missing payload is
//! `CommandPayload::None`, covered below as `scopebox.payload`.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{
    assert_native_element, assert_real, assert_text, drawing, entity_count, execute, p, undo_depth,
};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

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
            name: "SCOPES".into(),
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

fn payload(x1: f64, y1: f64, x2: f64, y2: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ScopeBox(ScopeBoxInput {
        x1,
        y1,
        x2,
        y2,
        name: name.map(str::to_string),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::ScopeBox, payload)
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
    let error = run(app, session, request).expect_err("SCOPEBOX must refuse");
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

#[test]
fn scopebox_creates_a_named_wireframe_box_with_bim_and_one_undo() {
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
        payload(-2.0, -1.0, 4.0, 3.0, Some("  Box A  ")),
    )
    .expect("SCOPEBOX");
    let ids = entity_ids(&outcome);
    assert_eq!(outcome.objects.len(), 6, "2 polylines + 4 vertical lines");
    assert_eq!(ids.len(), 6);
    assert_eq!(drawing(&app).revision(), Revision(before.0 .0 + 1));
    assert_eq!(undo_depth(&app), before.3 + 1);
    assert_eq!(entity_count(&app), before.1.len() + 6);

    // Bottom rectangle: closed, unfilled, no bulges, ordered min/min ->
    // max/min -> max/max -> min/max at z = 0.
    let bottom = drawing(&app).entity(ids[0]).expect("bottom polyline");
    assert_eq!(bottom.object.type_key, "AcDbPolyline");
    match &bottom.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &vec![
                    p(-2.0, -1.0, 0.0),
                    p(4.0, -1.0, 0.0),
                    p(4.0, 3.0, 0.0),
                    p(-2.0, 3.0, 0.0),
                ]
            );
            assert!(bulges.is_empty(), "no bulges on a straight rectangle");
            assert!(*closed, "the bottom rectangle is closed");
            assert_eq!(*width, 0.0, "no polyline width");
        }
        other => panic!("bottom row must be a Polyline, got {other:?}"),
    }

    // Four vertical lines at the same corners, z = 0 .. height = |3 - (-1)| = 4.
    let expected_corners = corners(-2.0, -1.0, 4.0, 3.0);
    for (index, (x, y)) in expected_corners.into_iter().enumerate() {
        let entity = drawing(&app).entity(ids[1 + index]).expect("vertical line");
        assert_eq!(entity.object.type_key, "AcDbLine");
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert_eq!(*start, p(x, y, 0.0), "vertical {index} start");
                assert_eq!(*end, p(x, y, 4.0), "vertical {index} end");
            }
            other => panic!("expected vertical LINE, got {other:?}"),
        }
    }

    // Top rectangle at z = 4.
    let top = drawing(&app).entity(ids[5]).expect("top polyline");
    assert_eq!(top.object.type_key, "AcDbPolyline");
    match &top.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &vec![
                    p(-2.0, -1.0, 4.0),
                    p(4.0, -1.0, 4.0),
                    p(4.0, 3.0, 4.0),
                    p(-2.0, 3.0, 4.0),
                ]
            );
            assert!(bulges.is_empty());
            assert!(*closed);
            assert_eq!(*width, 0.0);
        }
        other => panic!("top row must be a Polyline, got {other:?}"),
    }

    // Layer/space/draw order: the active layer 3, Model space, consecutive
    // draw_order starting one past the fixture LINE (5 -> 6..11).
    for (index, id) in ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("box row");
        assert_eq!(
            entity.layer,
            LayerId(3),
            "row {index} uses the active layer"
        );
        assert_eq!(
            entity.space,
            SpaceId::Model,
            "row {index} is in Model space"
        );
        assert_eq!(
            entity.draw_order,
            6 + index as i64,
            "row {index} increments draw_order"
        );
    }

    // BIM identity hangs off the first entity only.
    let element = drawing(&app)
        .bim_element(ids[0])
        .expect("scope-box identity");
    assert_eq!(element.psets.len(), 2, "Dimensions + Identity Data");
    assert_eq!(element.psets[0].name, "Dimensions");
    assert_eq!(
        element.psets[0].properties.len(),
        9,
        "MinX/MaxX/MinY/MaxY/Width/Height/Height3D/MinZ/MaxZ"
    );
    assert_eq!(element.psets[1].name, "Identity Data");
    assert_eq!(element.psets[1].properties.len(), 6);
    assert_native_element(element, "scope_box", "Box A");
    assert_real(element, "Dimensions", "MinX", -2.0);
    assert_real(element, "Dimensions", "MaxX", 4.0);
    assert_real(element, "Dimensions", "MinY", -1.0);
    assert_real(element, "Dimensions", "MaxY", 3.0);
    assert_real(element, "Dimensions", "Width", 6.0);
    assert_real(element, "Dimensions", "Height", 4.0);
    assert_real(element, "Dimensions", "Height3D", 4.0);
    assert_real(element, "Dimensions", "MinZ", 0.0);
    assert_real(element, "Dimensions", "MaxZ", 4.0);
    assert_text(element, "Identity Data", "Category", "scope_box");
    assert_text(element, "Identity Data", "Name", "Box A");
    assert_real(element, "Identity Data", "MinX", -2.0);
    assert_real(element, "Identity Data", "MaxX", 4.0);
    assert_real(element, "Identity Data", "MinY", -1.0);
    assert_real(element, "Identity Data", "MaxY", 3.0);
    for id in &ids[1..] {
        assert!(
            drawing(&app).bim_element(*id).is_none(),
            "only the first row carries the BIM identity"
        );
    }

    // One diagnostic names the box, bounds, size and every entity id.
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "scopebox.applied");
    assert_eq!(diagnostic.object, Some(outcome.objects[0]));
    let message = &diagnostic.message;
    assert!(message.contains("Box A"), "{message}");
    assert!(message.contains("min=(-2, -1)"), "{message}");
    assert!(message.contains("max=(4, 3)"), "{message}");
    assert!(message.contains("width=6"), "{message}");
    assert!(message.contains("height=4"), "{message}");
    assert!(message.contains("height3d=4"), "{message}");
    assert!(message.contains("6 entities"), "{message}");
    for id in &ids {
        assert!(
            message.contains(&id.0.to_string()),
            "diagnostic lists id {}: {message}",
            id.0
        );
    }

    // One undo removes all six rows and the BIM block; redo restores both.
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(entity_count(&app), before.1.len());
    for id in &ids {
        assert!(
            drawing(&app).entity(*id).is_none(),
            "undo removes row {}",
            id.0
        );
        assert!(
            drawing(&app).bim_element(*id).is_none(),
            "undo removes BIM for row {}",
            id.0
        );
    }
    assert_eq!(undo_depth(&app), before.3);

    step(&mut app, &mut session, CommandId::Redo);
    assert_eq!(entity_count(&app), before.1.len() + 6);
    for id in &ids {
        assert!(
            drawing(&app).entity(*id).is_some(),
            "redo restores row {}",
            id.0
        );
    }
    let restored = drawing(&app)
        .bim_element(ids[0])
        .expect("redo restores the scope-box identity");
    assert_native_element(restored, "scope_box", "Box A");
    assert_real(restored, "Dimensions", "Width", 6.0);
    assert_real(restored, "Dimensions", "Height3D", 4.0);
    assert_text(restored, "Identity Data", "Category", "scope_box");
    assert!(drawing(&app).bim_element(ids[1]).is_none());
}

#[test]
fn scopebox_auto_names_increment_and_each_create_is_its_own_undo_step() {
    let (mut app, mut session) = app_plain();
    let first =
        run(&mut app, &mut session, payload(0.0, 0.0, 2.0, 1.0, None)).expect("first SCOPEBOX");
    assert_eq!(first.objects.len(), 6);
    let first_ids = entity_ids(&first);
    let first_element = drawing(&app)
        .bim_element(first_ids[0])
        .expect("first identity");
    assert_native_element(first_element, "scope_box", "Scope Box 1");
    assert_real(first_element, "Dimensions", "Width", 2.0);
    assert_real(first_element, "Dimensions", "Height", 1.0);
    // Default active layer 0, Model space, draw_order 0..5 (empty document).
    for (index, id) in first_ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("first box row");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, index as i64);
    }

    let second = run(
        &mut app,
        &mut session,
        payload(10.0, 10.0, 13.0, 17.0, None),
    )
    .expect("second SCOPEBOX");
    assert_eq!(second.objects.len(), 6);
    let second_ids = entity_ids(&second);
    let second_element = drawing(&app)
        .bim_element(second_ids[0])
        .expect("second identity");
    assert_native_element(second_element, "scope_box", "Scope Box 2");
    assert_real(second_element, "Dimensions", "Width", 3.0);
    assert_real(second_element, "Dimensions", "Height", 7.0);
    assert_real(second_element, "Dimensions", "Height3D", 7.0);
    assert_eq!(entity_count(&app), 12);
    for (index, id) in second_ids.iter().enumerate() {
        let entity = drawing(&app).entity(*id).expect("second box row");
        assert_eq!(entity.draw_order, 6 + index as i64);
    }

    // A third anonymous box increments again, and an explicit name is used
    // verbatim (it does not rename earlier boxes).
    let third =
        run(&mut app, &mut session, payload(0.0, 0.0, 1.0, 1.0, None)).expect("third SCOPEBOX");
    assert_native_element(
        drawing(&app)
            .bim_element(EntityId(third.objects[0].0))
            .expect("third identity"),
        "scope_box",
        "Scope Box 3",
    );
    assert_eq!(entity_count(&app), 18);
    let fourth = run(
        &mut app,
        &mut session,
        payload(0.0, 0.0, 1.0, 1.0, Some("Custom Box")),
    )
    .expect("fourth SCOPEBOX");
    assert_native_element(
        drawing(&app)
            .bim_element(EntityId(fourth.objects[0].0))
            .expect("fourth identity"),
        "scope_box",
        "Custom Box",
    );
    assert_eq!(entity_count(&app), 24);

    // Each create is one undo step: undo removes only the last box.
    let depth = undo_depth(&app);
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(undo_depth(&app), depth - 1);
    assert_eq!(entity_count(&app), 18);
    for id in entity_ids(&fourth) {
        assert!(drawing(&app).entity(id).is_none());
    }
    assert!(drawing(&app).entity(EntityId(third.objects[0].0)).is_some());
    assert!(drawing(&app).bim_element(second_ids[0]).is_some());

    // Undo again removes the third auto box; the first two remain.
    step(&mut app, &mut session, CommandId::Undo);
    assert_eq!(entity_count(&app), 12);
    assert!(drawing(&app).entity(EntityId(third.objects[0].0)).is_none());
    assert!(drawing(&app).bim_element(second_ids[0]).is_some());
    assert!(drawing(&app).entity(first_ids[0]).is_some());
}

#[test]
fn scopebox_normalises_reversed_corners_and_accepts_a_64_character_name() {
    let (mut app, mut session) = app_plain();
    let name64 = format!("Scope Box {}", "X".repeat(54));
    assert_eq!(name64.chars().count(), 64);
    let padded = format!("  {name64}  ");
    let outcome = run(
        &mut app,
        &mut session,
        payload(10.0, 8.0, 2.0, 1.0, Some(padded.as_str())),
    )
    .expect("SCOPEBOX");
    let ids = entity_ids(&outcome);
    let element = drawing(&app).bim_element(ids[0]).expect("identity");
    assert_native_element(element, "scope_box", &name64);
    assert_text(element, "Identity Data", "Name", &name64);
    assert_text(element, "Identity Data", "Category", "scope_box");
    assert_real(element, "Dimensions", "MinX", 2.0);
    assert_real(element, "Dimensions", "MaxX", 10.0);
    assert_real(element, "Dimensions", "MinY", 1.0);
    assert_real(element, "Dimensions", "MaxY", 8.0);
    assert_real(element, "Dimensions", "Width", 8.0);
    assert_real(element, "Dimensions", "Height", 7.0);
    assert_real(element, "Dimensions", "Height3D", 7.0);
    assert_real(element, "Dimensions", "MinZ", 0.0);
    assert_real(element, "Dimensions", "MaxZ", 7.0);

    // Reversed input normalises to the same min/max rectangle order and the
    // vertical extent equals the plan Y span (7).
    let expected = corners(2.0, 1.0, 10.0, 8.0);
    let bottom = drawing(&app).entity(ids[0]).expect("bottom polyline");
    match &bottom.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(
                points,
                &expected
                    .iter()
                    .map(|(x, y)| p(*x, *y, 0.0))
                    .collect::<Vec<_>>()
            );
            assert!(bulges.is_empty());
            assert!(*closed);
            assert_eq!(*width, 0.0);
        }
        other => panic!("expected Polyline, got {other:?}"),
    }
    for (index, (x, y)) in expected.into_iter().enumerate() {
        let entity = drawing(&app).entity(ids[1 + index]).expect("vertical line");
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert_eq!(*start, p(x, y, 0.0));
                assert_eq!(*end, p(x, y, 7.0));
            }
            other => panic!("expected Line, got {other:?}"),
        }
    }
    let top = drawing(&app).entity(ids[5]).expect("top polyline");
    match &top.geometry {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert!(*closed);
            assert_eq!(
                points,
                &expected
                    .iter()
                    .map(|(x, y)| p(*x, *y, 7.0))
                    .collect::<Vec<_>>()
            );
        }
        other => panic!("expected Polyline, got {other:?}"),
    }
}

#[test]
fn scopebox_accepts_coordinates_at_the_magnitude_bound() {
    let (mut app, mut session) = app_plain();
    let outcome = run(
        &mut app,
        &mut session,
        payload(-1_000_000.0, -1_000_000.0, 1_000_000.0, 1_000_000.0, None),
    )
    .expect("boundary coordinates are accepted");
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("boundary identity");
    assert_native_element(element, "scope_box", "Scope Box 1");
    assert_real(element, "Dimensions", "MinX", -1_000_000.0);
    assert_real(element, "Dimensions", "MaxX", 1_000_000.0);
    assert_real(element, "Dimensions", "MinY", -1_000_000.0);
    assert_real(element, "Dimensions", "MaxY", 1_000_000.0);
    assert_real(element, "Dimensions", "Width", 2_000_000.0);
    assert_real(element, "Dimensions", "Height", 2_000_000.0);
    assert_real(element, "Dimensions", "Height3D", 2_000_000.0);
}

#[test]
fn scopebox_refuses_invalid_input_without_writing() {
    let (mut app, mut session) = app_with_seed();
    session.active_layer = LayerId(3);
    let before = snapshot(&app);
    let long_name = "A".repeat(65);
    let requests = [
        // Non-finite coordinates.
        (payload(f64::NAN, 0.0, 1.0, 1.0, None), "scopebox.origin"),
        (payload(0.0, f64::NAN, 1.0, 1.0, None), "scopebox.origin"),
        (
            payload(0.0, 0.0, f64::INFINITY, 1.0, None),
            "scopebox.origin",
        ),
        (
            payload(0.0, 0.0, 1.0, f64::NEG_INFINITY, None),
            "scopebox.origin",
        ),
        // Coordinates beyond ±1e6.
        (payload(1_000_001.0, 0.0, 1.0, 1.0, None), "scopebox.origin"),
        (
            payload(0.0, 0.0, 1.0, -1_000_001.0, None),
            "scopebox.origin",
        ),
        (
            payload(0.0, 0.0, -1_000_001.0, 1.0, None),
            "scopebox.origin",
        ),
        (payload(0.0, 0.0, 1.0, 1_000_001.0, None), "scopebox.origin"),
        // Zero width / zero height.
        (payload(1.0, 0.0, 1.0, 5.0, None), "scopebox.bounds"),
        (payload(0.0, 2.0, 5.0, 2.0, None), "scopebox.bounds"),
        // Empty/blank/control/too-long names.
        (payload(0.0, 0.0, 1.0, 1.0, Some("")), "scopebox.name"),
        (payload(0.0, 0.0, 1.0, 1.0, Some("   ")), "scopebox.name"),
        (payload(0.0, 0.0, 1.0, 1.0, Some("Box\nA")), "scopebox.name"),
        (payload(0.0, 0.0, 1.0, 1.0, Some("Box\tA")), "scopebox.name"),
        (
            payload(0.0, 0.0, 1.0, 1.0, Some(long_name.as_str())),
            "scopebox.name",
        ),
        // Missing or wrong payload (including a missing coordinate payload).
        (CommandPayload::None, "scopebox.payload"),
        (
            CommandPayload::Architecture(ArchCommand::Level(LevelInput {
                elevation: 0.0,
                name: None,
            })),
            "scopebox.payload",
        ),
    ];
    for (request, marker) in requests {
        refuse(&mut app, &mut session, request, marker);
    }
    // Across every refusal the document stayed exactly as it started.
    assert_eq!(snapshot(&app), before);
    assert_eq!(entity_count(&app), 1, "only the fixture LINE remains");
}
