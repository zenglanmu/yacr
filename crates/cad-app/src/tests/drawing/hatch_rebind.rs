//! HATCH boundary association S5 P0: automatic rebuild / degradation on
//! boundary edits through the shared transaction write path.
//!
//! Topology rules pinned here:
//!
//! * editing a boundary that still closes the loop (MOVE) rebuilds the stored
//!   loops, keeps the association and lands in the command's one transaction
//!   and one undo step (undo restores boundary and hatch together);
//! * a boundary that stops closing the loop, is deleted or is exploded clears
//!   only the association record, keeps the previously stored hatch geometry
//!   verbatim (no partial loop write) and reports `hatch.association_lost`;
//! * a hatch on a locked/frozen layer skips the update and keeps its
//!   association; a boundary on an off/frozen layer still rebuilds and keeps
//!   the association;
//! * shared boundaries update every associated hatch, a multi-loop hatch
//!   rebuilds only the changed loop, and a non-associative hatch is never
//!   touched.

#![allow(unused_imports, unused_macros)]
use super::hatch::{circle, entity_count, hatch_app, run, square, the_hatch, undo_depth};
use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, LayerAttributes};

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn stored_hatch(app: &Application, id: u128) -> HatchGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the hatch entity");
    match &entity.geometry {
        SemanticGeometry::Hatch(hatch) => (**hatch).clone(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity exists")
}

fn move_entities(
    app: &mut Application,
    session: &mut SessionState,
    ids: &[u128],
    delta: Point3,
) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: ids.iter().copied().map(ref_of).collect(),
            delta,
        },
    )
    .expect("MOVE succeeds")
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == code)
}

fn line_geometry(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(x0, y0, 0.0),
        end: p3(x1, y1, 0.0),
    }
}

fn entity_on(id: u128, geometry: SemanticGeometry, layer: LayerId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}

/// A work-mode application with layer `0` and layer `1` ("HATCH") plus the
/// given model-space entities.
fn app_with_two_layers(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "HATCH")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([4u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

/// Rewrite a layer's stored flags through the sanctioned layer-table write.
fn set_layer_flags(app: &mut Application, layer: LayerId, off: bool, frozen: bool, locked: bool) {
    let mut database = app.workspace.documents[&DocumentId(1)]
        .drawing
        .as_ref()
        .clone();
    let mut attributes: LayerAttributes = database.layer_attributes(layer);
    attributes.off = off;
    attributes.frozen = frozen;
    attributes.locked = locked;
    database
        .set_layer_attributes(layer, attributes, TransactionId(900), "layer state")
        .expect("a layer-table attribute write");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(database);
}

#[test]
fn move_of_a_closed_boundary_rebuilds_the_hatch_keeps_association_and_undo_restores_both() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some(), "creation records the association");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = move_entities(&mut app, &mut session, &[1], p3(5.0, 0.0, 0.0));

    assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
    assert_eq!(
        revision(&app).0,
        revision_before.0 + 1,
        "boundary + hatch update is one revision"
    );
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(
        changes.changes.len(),
        2,
        "the boundary and the dependent hatch are one transaction"
    );
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc(), "the association is kept");
    assert_eq!(after.loops().len(), 1);
    assert_eq!(after.loops()[0].points[0], [5.0, 0.0]);
    assert_eq!(after.loops()[0].points[2], [15.0, 10.0]);
    assert_eq!(after.fill(), before.fill(), "fill kept");
    assert_eq!(after.style(), before.style(), "style kept");
    assert_eq!(after.pattern_type(), before.pattern_type());
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(undo_depth(&app), undo_before);
    let restored = stored_hatch(&app, hatch_id);
    assert_eq!(
        restored, before,
        "one undo restores the boundary and the hatch together"
    );
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(points[0], p3(0.0, 0.0, 0.0));
            assert_eq!(points[2], p3(10.0, 10.0, 0.0));
        }
        other => panic!("expected the restored square polyline, got {other:?}"),
    }
}

#[test]
fn erase_of_a_boundary_drops_association_keeps_the_hatch_geometry_and_reports_diagnostic() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    let revision_before = revision(&app);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE");

    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        revision(&app).0,
        revision_before.0 + 1,
        "boundary delete + hatch degrade is one revision"
    );
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(
        changes.changes.len(),
        2,
        "the delete and the degraded hatch are one transaction"
    );
    let after = stored_hatch(&app, hatch_id);
    assert!(after.assoc().is_none(), "the association is dropped");
    assert_eq!(
        after.loops(),
        before.loops(),
        "the old hatch geometry is kept verbatim"
    );
    assert_eq!(after.plane(), before.plane());
    assert_eq!(after.fill(), before.fill());
    assert_eq!(after.style(), before.style());
    assert_eq!(after.pattern_type(), before.pattern_type());
    assert_eq!(
        after.display(),
        before.display(),
        "the derived display is not half-written"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_some(),
        "undo restores the deleted boundary"
    );
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "undo restores the hatch association and geometry"
    );
}

#[test]
fn explode_of_a_closed_boundary_drops_association_and_keeps_the_old_hatch() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ExplodeEntities,
        CommandPayload::None,
    )
    .expect("EXPLODE");

    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "the closed polyline source is replaced by segments"
    );
    assert!(entity_count(&app) > 1, "the exploded segments exist");
    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "exploding the boundary drops association"
    );
    assert_eq!(after.loops(), before.loops(), "the old hatch is kept");
    assert_eq!(after.plane(), before.plane());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "one undo restores the source boundary and the hatch association"
    );
}

#[test]
fn trim_that_opens_a_closed_boundary_drops_association_without_partial_loops() {
    let (mut app, mut session) = hatch_app(vec![
        square(1, 0.0, 10.0, 0.0),
        (2, line_geometry(5.0, -5.0, 5.0, 15.0)),
    ]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(1),
            boundary: vec![ref_of(2)],
            pick_point: p3(2.0, 0.0, 0.0),
        },
    )
    .expect("TRIM succeeds");

    match &stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { closed, .. } => {
            assert!(!*closed, "the trimmed closed polyline becomes open");
        }
        other => panic!("expected a trimmed polyline, got {other:?}"),
    }
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "an open boundary drops association"
    );
    assert_eq!(
        after.loops(),
        before.loops(),
        "no partial write: the old hatch loops are kept whole"
    );
}

#[test]
fn moving_one_stitched_edge_out_of_place_drops_the_association_and_keeps_the_old_hatch() {
    let (mut app, mut session) = hatch_app(vec![
        (10, line_geometry(0.0, 0.0, 10.0, 0.0)),
        (11, line_geometry(10.0, 0.0, 10.0, 10.0)),
        (12, line_geometry(10.0, 10.0, 0.0, 10.0)),
        (13, line_geometry(0.0, 10.0, 0.0, 0.0)),
    ]);
    let hatch_id = run(&mut app, &mut session, &[10, 11, 12, 13])
        .expect("HATCH from stitched lines")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());
    assert_eq!(before.loops().len(), 1);

    let outcome = move_entities(&mut app, &mut session, &[10], p3(0.0, 2.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "the stitched chain is open after one edge moved"
    );
    assert_eq!(after.loops(), before.loops(), "old hatch kept whole");
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
}

#[test]
fn moving_a_shared_boundary_rebuilds_every_associated_hatch() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let first = run(&mut app, &mut session, &[1])
        .expect("first HATCH")
        .objects[0]
        .0;
    let second = run(&mut app, &mut session, &[1])
        .expect("second HATCH")
        .objects[0]
        .0;
    assert_ne!(first, second);
    let first_before = stored_hatch(&app, first);
    let second_before = stored_hatch(&app, second);

    move_entities(&mut app, &mut session, &[1], p3(2.0, 0.0, 0.0));

    for (id, before) in [(first, first_before), (second, second_before)] {
        let after = stored_hatch(&app, id);
        assert_eq!(after.assoc(), before.assoc(), "association kept for both");
        assert_eq!(after.loops()[0].points[0], [2.0, 0.0]);
        assert_eq!(after.loops()[0].points[2], [12.0, 10.0]);
    }
}

#[test]
fn moving_a_stitched_line_loop_rebuilds_the_hatch_and_keeps_the_association() {
    let (mut app, mut session) = hatch_app(vec![
        (10, line_geometry(0.0, 0.0, 10.0, 0.0)),
        (11, line_geometry(10.0, 0.0, 10.0, 10.0)),
        (12, line_geometry(10.0, 10.0, 0.0, 10.0)),
        (13, line_geometry(0.0, 10.0, 0.0, 0.0)),
    ]);
    let hatch_id = run(&mut app, &mut session, &[10, 11, 12, 13])
        .expect("HATCH from stitched lines")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());
    assert_eq!(before.loops().len(), 1);

    let outcome = move_entities(&mut app, &mut session, &[10, 11, 12, 13], p3(5.0, 0.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the stitched association is kept"
    );
    assert_eq!(after.loops()[0].points[0], [5.0, 0.0]);
    assert_eq!(after.loops()[0].points[2], [15.0, 10.0]);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
}

#[test]
fn a_multi_loop_hatch_rebuilds_only_the_changed_loop() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 20.0, 30.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1, 2]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    assert_eq!(before.loops().len(), 2);

    move_entities(&mut app, &mut session, &[1], p3(2.0, 0.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc());
    assert_eq!(
        after.loops()[0].points[0],
        [2.0, 0.0],
        "the moved loop follows its boundary"
    );
    assert_eq!(
        after.loops()[1],
        before.loops()[1],
        "the untouched loop is kept"
    );
}

#[test]
fn a_missing_boundary_clears_the_association_and_keeps_every_old_loop() {
    let (mut app, mut session) =
        hatch_app(vec![square(1, 0.0, 10.0, 0.0), square(2, 20.0, 30.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1, 2]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE");

    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    let after = stored_hatch(&app, hatch_id);
    assert!(after.assoc().is_none());
    assert_eq!(
        after.loops(),
        before.loops(),
        "no partial loop update: both old loops are kept"
    );
}

#[test]
fn a_non_associative_hatch_is_not_rebuilt_by_a_boundary_move() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = run(&mut app, &mut session, &[1])
        .expect("HATCH with HPASSOC 0")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_none(), "HPASSOC 0 records no association");

    let outcome = move_entities(&mut app, &mut session, &[1], p3(4.0, 0.0, 0.0));

    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "a non-associative hatch is not rebuilt"
    );
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
}

#[test]
fn a_hatch_on_a_locked_or_frozen_layer_skips_the_rebuild_and_keeps_its_association() {
    for (locked, frozen) in [(true, false), (false, true)] {
        let (_, geometry) = square(1, 0.0, 10.0, 0.0);
        let (mut app, mut session) =
            app_with_two_layers(vec![entity_on(1, geometry, LayerId(0), 0)]);
        session.active_layer = LayerId(1);
        let hatch_id = run(&mut app, &mut session, &[1])
            .expect("HATCH on layer 1")
            .objects[0]
            .0;
        assert_eq!(
            stored_entity(&app, hatch_id).layer,
            LayerId(1),
            "the hatch lives on its own layer"
        );
        let before = stored_hatch(&app, hatch_id);
        set_layer_flags(&mut app, LayerId(1), false, frozen, locked);
        let undo_before = undo_depth(&app);

        let outcome = move_entities(&mut app, &mut session, &[1], p3(2.0, 0.0, 0.0));

        assert_eq!(
            stored_hatch(&app, hatch_id),
            before,
            "locked/frozen hatch layer skips the update and keeps the association"
        );
        assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
        assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
        assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
        match stored_entity(&app, 1).geometry {
            SemanticGeometry::Polyline { points, .. } => {
                assert_eq!(points[0], p3(2.0, 0.0, 0.0), "the boundary still moved");
            }
            other => panic!("expected the moved square, got {other:?}"),
        }
    }
}

#[test]
fn an_off_or_frozen_boundary_layer_keeps_the_association_and_rebuilds() {
    for (off, frozen) in [(true, false), (false, true)] {
        let (_, geometry) = square(1, 0.0, 10.0, 0.0);
        let (mut app, mut session) =
            app_with_two_layers(vec![entity_on(1, geometry, LayerId(1), 0)]);
        let hatch_id = run(&mut app, &mut session, &[1])
            .expect("HATCH on layer 0")
            .objects[0]
            .0;
        assert_eq!(stored_entity(&app, hatch_id).layer, LayerId(0));
        let before = stored_hatch(&app, hatch_id);
        set_layer_flags(&mut app, LayerId(1), off, frozen, false);
        let undo_before = undo_depth(&app);

        let outcome = move_entities(&mut app, &mut session, &[1], p3(3.0, 0.0, 0.0));

        let after = stored_hatch(&app, hatch_id);
        assert_eq!(
            after.assoc(),
            before.assoc(),
            "an off/frozen boundary layer keeps the association"
        );
        assert_eq!(after.loops()[0].points[0], [3.0, 0.0]);
        assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
        assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    }
}
