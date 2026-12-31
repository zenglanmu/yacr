//! `VIEWUPDATE` contract tests (rebuild from changed source geometry in one
//! undo step, missing/non-exact/stale-layer skips, budget refusal) and the
//! snapshot/reinstall round trip of the persisted `VIEWBASE`/`VIEWPROJ`
//! records (`tables/drawing-view-records.json`, `.ymodel` minor 127).

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use super::*;

use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer, TableKind};

fn layer_entities(app: &Application, layer: LayerId) -> Vec<DbEntity> {
    drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect()
}

fn selection_ref(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn move_selected(app: &mut Application, session: &mut SessionState, id: u128, delta: Point3) {
    session.selection.replace(vec![selection_ref(id)]);
    run(
        app,
        session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![selection_ref(id)],
            delta,
        },
    )
    .expect("MOVE the source");
}

fn erase_selected(app: &mut Application, session: &mut SessionState, id: u128) {
    session.selection.replace(vec![selection_ref(id)]);
    run(app, session, CommandId::EraseEntities, CommandPayload::None).expect("ERASE the source");
}

fn assert_line(geometry: &SemanticGeometry, a: (f64, f64), b: (f64, f64), what: &str) {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                close(start.x, a.0) && close(start.y, a.1) && close(start.z, 0.0),
                "{what}: start ({}, {}), expected {a:?}",
                start.x,
                start.y
            );
            assert!(
                close(end.x, b.0) && close(end.y, b.1) && close(end.z, 0.0),
                "{what}: end ({}, {}), expected {b:?}",
                end.x,
                end.y
            );
        }
        other => panic!("{what}: expected a LINE, got {other:?}"),
    }
}

/// (0,0,0)-(10,20,30): FRONT projects to (0,0)-(10,30), RIGHT to (0,0)-(20,30).
fn diagonal_source() -> DbEntity {
    entity(
        50,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 20.0, 30.0)),
        1,
    )
}

#[test]
fn viewupdate_rebuilds_recorded_views_from_changed_sources_in_one_step() {
    let (mut app, mut session) = sheet_app(vec![diagonal_source()]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    clear_selection(&mut session);
    run_viewproj(&mut app, &mut session, "RIGHT", 1.0, false).expect("VIEWPROJ RIGHT");
    let proj_layer = layer_id(&app, "VIEW_PROJ_2");
    let base_rows = layer_entities(&app, base_layer);
    let proj_rows = layer_entities(&app, proj_layer);
    assert_eq!(base_rows.len(), 1);
    assert_eq!(proj_rows.len(), 1);
    assert_line(
        &base_rows[0].geometry,
        (0.0, 0.0),
        (10.0, 30.0),
        "FRONT before",
    );
    assert_line(
        &proj_rows[0].geometry,
        (0.0, 0.0),
        (20.0, 30.0),
        "RIGHT before",
    );

    let label_before = drawing(&app)
        .entities()
        .find(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "VIEWBASE FRONT")
        })
        .cloned()
        .expect("base label");
    let viewports_before = drawing(&app)
        .layout(layout)
        .expect("layout")
        .viewports
        .clone();
    let base_old_id = base_rows[0].id;
    let proj_old_id = proj_rows[0].id;

    move_selected(
        &mut app,
        &mut session,
        50,
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
    );
    let before_revision = revision(&app);
    let outcome = run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "both rebuilt views commit in one revision"
    );
    let base_rows = layer_entities(&app, base_layer);
    let proj_rows = layer_entities(&app, proj_layer);
    assert_eq!(base_rows.len(), 1);
    assert_eq!(proj_rows.len(), 1);
    assert_ne!(
        base_rows[0].id, base_old_id,
        "the base rows are freshly allocated"
    );
    assert_ne!(
        proj_rows[0].id, proj_old_id,
        "the projected rows are freshly allocated"
    );
    assert!(
        drawing(&app).entity(base_old_id).is_none() && drawing(&app).entity(proj_old_id).is_none(),
        "the previous derived rows are replaced"
    );
    assert!(
        drawing(&app).entity(label_before.id).is_some(),
        "the paper labels are untouched"
    );
    assert_eq!(
        drawing(&app)
            .entity(label_before.id)
            .expect("label")
            .geometry,
        label_before.geometry,
        "the label text/position is untouched"
    );
    assert_eq!(
        drawing(&app).layout(layout).expect("layout").viewports,
        viewports_before,
        "viewports and the layout are untouched"
    );
    // Moved source (1,2,3)-(11,22,33): FRONT paper x=x, y=z; RIGHT x=y, y=z.
    assert_line(
        &base_rows[0].geometry,
        (1.0, 3.0),
        (11.0, 33.0),
        "FRONT after",
    );
    assert_line(
        &proj_rows[0].geometry,
        (2.0, 3.0),
        (22.0, 33.0),
        "RIGHT after",
    );
    assert_eq!(base_rows[0].draw_order, 1000);
    assert_eq!(proj_rows[0].draw_order, 1000);
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, base_layer))
        .expect("base record")
        .clone();
    assert_eq!(
        record.sources,
        vec![EntityId(50)],
        "the record keeps the source id"
    );
    assert_eq!(record.direction, "FRONT");
    let proj_record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, proj_layer))
        .expect("proj record")
        .clone();
    assert_eq!(proj_record.parent, Some(base_layer));
    assert_eq!(proj_record.direction, "RIGHT");

    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(codes.contains(&"viewupdate.rebuilt"), "{codes:?}");
    assert_eq!(
        codes
            .iter()
            .filter(|code| **code == "viewupdate.updated")
            .count(),
        2,
        "one updated diagnostic per rebuilt view: {codes:?}"
    );

    // One undo restores the previous derived rows on both layers.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let base_restored = layer_entities(&app, base_layer);
    let proj_restored = layer_entities(&app, proj_layer);
    assert_line(
        &base_restored[0].geometry,
        (0.0, 0.0),
        (10.0, 30.0),
        "FRONT restored by undo",
    );
    assert_line(
        &proj_restored[0].geometry,
        (0.0, 0.0),
        (20.0, 30.0),
        "RIGHT restored by undo",
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_line(
        &layer_entities(&app, base_layer)[0].geometry,
        (1.0, 3.0),
        (11.0, 33.0),
        "FRONT after redo",
    );
    assert_line(
        &layer_entities(&app, proj_layer)[0].geometry,
        (2.0, 3.0),
        (22.0, 33.0),
        "RIGHT after redo",
    );
}

#[test]
fn viewupdate_skips_missing_and_erased_sources_and_leaves_the_view_unchanged() {
    let (mut app, mut session) = sheet_app(vec![
        diagonal_source(),
        entity(
            53,
            "AcDbLine",
            line_geometry((0.0, 5.0, 0.0), (10.0, 5.0, 0.0)),
            2,
        ),
    ]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50, 53]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    assert_eq!(layer_entities(&app, base_layer).len(), 2);

    // Erase one of the two recorded sources: the view rebuilds from the other
    // one and reports the missing source by name.
    erase_selected(&mut app, &mut session, 53);
    let before_revision = revision(&app);
    let outcome =
        run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE with one missing source");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let rows = layer_entities(&app, base_layer);
    assert_eq!(rows.len(), 1, "only the remaining source is projected");
    assert_line(
        &rows[0].geometry,
        (0.0, 0.0),
        (10.0, 30.0),
        "remaining source",
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "viewupdate.source_missing"
                && diagnostic.message.contains("53")),
        "{:?}",
        outcome.diagnostics
    );

    // Erase the remaining source too: the view is left unchanged with a named
    // skip and nothing is written.
    erase_selected(&mut app, &mut session, 50);
    let before_revision = revision(&app);
    let rows_before = layer_entities(&app, base_layer);
    let outcome = run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE with no usable source");
    assert_eq!(
        revision(&app),
        before_revision,
        "a skipped view writes nothing"
    );
    assert!(outcome.changes.is_none());
    assert_eq!(layer_entities(&app, base_layer)[0].id, rows_before[0].id);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "viewupdate.source_missing"
                && diagnostic.message.contains("50")),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "viewupdate.skipped"),
        "{:?}",
        outcome.diagnostics
    );
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, base_layer))
        .expect("record")
        .clone();
    assert_eq!(record.sources, vec![EntityId(50), EntityId(53)]);
}

#[test]
fn viewupdate_reports_stale_layers_and_an_empty_record_set_by_name() {
    // No recorded views: named no-op report, no revision.
    let (mut app, mut session) = sheet_app(vec![diagonal_source()]);
    make_sheet(&mut app, &mut session);
    let before = revision(&app);
    let outcome = run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE with no records");
    assert_eq!(revision(&app), before);
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "viewupdate.no_views"));

    // Undo the VIEWBASE that created the view: the layer is gone but the
    // session record is stale; VIEWUPDATE skips it without recreating it.
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo VIEWBASE");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));
    let before = revision(&app);
    let outcome = run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE with a stale record");
    assert_eq!(revision(&app), before);
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "viewupdate.layer_missing"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));
}

#[test]
fn viewupdate_refuses_over_budget_rebuilds_without_writing() {
    // Exact-edge row budget: rewrite the recorded source to a 5001-edge body.
    let (mut app, mut session) = sheet_app(vec![diagonal_source(), huge_edges_body(80)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let key = (DocumentId(1), layout, base_layer);
    app.drawing_view_records
        .get_mut(&key)
        .expect("record")
        .sources = vec![EntityId(80)];
    let before = revision(&app);
    let rows_before = layer_entities(&app, base_layer);
    let error = run_viewupdate(&mut app, &mut session).unwrap_err();
    assert!(format!("{error}").contains("viewbase.budget"), "{error}");
    assert_eq!(
        revision(&app),
        before,
        "an over-budget rebuild writes nothing"
    );
    let rows_after = layer_entities(&app, base_layer);
    assert_eq!(rows_after.len(), rows_before.len());
    assert_eq!(rows_after[0].id, rows_before[0].id);
    assert_eq!(rows_after[0].geometry, rows_before[0].geometry);
    assert_eq!(
        app.drawing_view_records.get(&key).expect("record").sources,
        vec![EntityId(80)],
        "the record itself is unchanged by a refused rebuild"
    );

    // HLR budget: a HIDDEN record whose source display mesh exceeds the
    // 4000-triangle HLR budget refuses by the existing HLR budget code, zero
    // writes.
    let (mut app, mut session) = sheet_app(vec![cube_body(10), dense_body(90)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[10]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, true).expect("VIEWBASE FRONT HIDDEN");
    let visible_layer = layer_id(&app, "VIEW_BASE_1");
    let key = (DocumentId(1), layout, visible_layer);
    app.drawing_view_records
        .get_mut(&key)
        .expect("record")
        .sources = vec![EntityId(90)];
    let before = revision(&app);
    let rows_before = layer_entities(&app, visible_layer);
    let error = run_viewupdate(&mut app, &mut session).unwrap_err();
    assert!(
        format!("{error}").contains("drawing.view_hlr_budget"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    let rows_after = layer_entities(&app, visible_layer);
    assert_eq!(rows_after.len(), rows_before.len());
    assert_eq!(rows_after[0].id, rows_before[0].id);
    assert_eq!(rows_after[0].geometry, rows_before[0].geometry);
}

fn host_select(controller: &mut HostController, ids: &[u128]) {
    let document = controller.document_id;
    controller.session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document,
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<SelectionRef>>(),
    );
}

fn host_execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CommandOutcome {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn host_with_source() -> HostController {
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
        .insert_entity(entity(
            50,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            1,
        ))
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().unwrap());
    host
}

#[test]
fn view_records_survive_snapshot_reinstall_and_drive_viewupdate() {
    let mut source = host_with_source();
    host_execute(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    host_select(&mut source, &[50]);
    host_execute(
        &mut source,
        CommandId::ViewBase,
        viewbase_input("FRONT", 1.0, false),
    );
    let layout = match source.session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a sheet, got {other:?}"),
    };
    let document = source.document_id;
    let visible_layer = source
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .drawing
        .layers()
        .find(|layer| layer.name == "VIEW_BASE_1")
        .expect("VIEW_BASE_1")
        .id;
    let record = source
        .application
        .drawing_view_records
        .get(&(document, layout, visible_layer))
        .expect("live record")
        .clone();
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_drawing_view_records());
    let rows = snapshot
        .tables
        .get(TableKind::DrawingViewRecords)
        .expect("view record rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["layout"], serde_json::json!(layout.0 as u64));
    assert_eq!(rows[0]["layer"], serde_json::json!(visible_layer.0 as u64));
    assert_eq!(rows[0]["hidden_layer"], serde_json::Value::Null);
    assert_eq!(rows[0]["direction"], serde_json::json!("FRONT"));
    assert_eq!(rows[0]["scale"].as_f64(), Some(1.0));
    assert_eq!(rows[0]["hidden"], serde_json::json!(false));
    assert_eq!(rows[0]["sources"], serde_json::json!([50]));
    assert_eq!(rows[0]["parent"], serde_json::Value::Null);

    let source_drawing = source
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .drawing
        .clone();
    let source_rows = layer_entities_in(&source_drawing, visible_layer);
    let source_viewports = source_drawing
        .layout(layout)
        .expect("layout")
        .viewports
        .clone();

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank reopened");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewbase.ymodel".into()),
        )
        .expect("install");
    let reopened_document = reopened.document_id;
    let reopened_record = reopened
        .application
        .drawing_view_records
        .get(&(reopened_document, layout, visible_layer))
        .expect("installed record")
        .clone();
    assert_eq!(reopened_record, record, "the record round-trips unchanged");
    let reopened_drawing = reopened.drawing().expect("drawing").clone();
    let reopened_rows = layer_entities_in(&reopened_drawing, visible_layer);
    assert_eq!(reopened_rows.len(), source_rows.len());
    for (before, after) in source_rows.iter().zip(reopened_rows.iter()) {
        assert_eq!(after.id, before.id);
        assert_eq!(after.layer, before.layer);
        assert_eq!(after.geometry, before.geometry);
    }
    let reopened_viewports = reopened_drawing
        .layout(layout)
        .expect("layout")
        .viewports
        .clone();
    assert_eq!(reopened_viewports.len(), source_viewports.len());
    for (before, after) in source_viewports.iter().zip(reopened_viewports.iter()) {
        assert_eq!(after.clip, before.clip);
        assert_eq!(after.model_to_paper.matrix, before.model_to_paper.matrix);
    }

    // The reopened record drives VIEWUPDATE after the source moves.
    host_select(&mut reopened, &[50]);
    let delta = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    host_execute(
        &mut reopened,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![SelectionRef {
                document: reopened_document,
                entity: EntityId(50),
                instance: InstancePath::default(),
                sub_element: None,
            }],
            delta,
        },
    );
    let outcome = host_execute(&mut reopened, CommandId::ViewUpdate, CommandPayload::None);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "viewupdate.rebuilt"));
    let rebuilt = layer_entities_in(
        &reopened.application.workspace.documents[&reopened_document]
            .drawing
            .clone(),
        visible_layer,
    );
    assert_eq!(rebuilt.len(), 1);
    match &rebuilt[0].geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(close(start.x, 1.0) && close(start.y, 0.0) && close(start.z, 0.0));
            assert!(close(end.x, 11.0) && close(end.y, 0.0) && close(end.z, 0.0));
        }
        other => panic!("expected the moved FRONT projection, got {other:?}"),
    }
}

fn layer_entities_in(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect()
}
