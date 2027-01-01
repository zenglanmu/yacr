//! Cross-cutting `VIEWDETAIL`/`VIEWSECTION` contract tests (Round 61):
//! `VIEWUPDATE` rebuilds, the `VIEWPROJ`-as-parent path, named refusals and the
//! record round-trip / legacy-row compatibility.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use super::viewdetail_viewsection_helpers::*;
use super::*;

use crate::app_drawing_viewbase::SourceViewKind;

#[test]
fn viewupdate_rebuilds_detail_and_section_views_from_changed_sources() {
    let (mut app, mut session) = sheet_app(two_horizontal_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let base_row = layer_entities(&app, base_layer)[0].id;
    select(&mut session, &[base_row.0]);
    run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 1.0, false).expect("VIEWDETAIL");
    let detail_layer = layer_id(&app, "VIEW_DETAIL_2");
    clear_selection(&mut session);
    run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .expect("VIEWSECTION");
    let section = section_layer(&app);
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 4);
    let detail_before = layer_entities(&app, detail_layer);
    let section_before = layer_entities(&app, section);
    assert_eq!(detail_before.len(), 3, "two clipped rows + border circle");
    assert_eq!(section_before.len(), 2);

    // Move source 51 from y = 6 to y = 7: the detail disc (centre (5,7) r 2)
    // now clips it to (3,7)-(7,7); the y = 8 line clips to x = 5 ± sqrt(3);
    // the section maps it to the vertical x' = 2 segment.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(51),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    run(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![SelectionRef {
                document: DocumentId(1),
                entity: EntityId(51),
                instance: InstancePath::default(),
                sub_element: None,
            }],
            delta: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        },
    )
    .expect("MOVE the source");
    clear_selection(&mut session);
    let before_revision = revision(&app);
    let outcome = run_viewupdate(&mut app, &mut session).expect("VIEWUPDATE");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "all recorded views rebuild in one transaction"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "viewupdate.rebuilt"));

    let detail_after = layer_entities(&app, detail_layer);
    assert_eq!(detail_after.len(), 3, "two clipped rows + border circle");
    let mut saw_moved = false;
    let mut saw_y8 = false;
    for entity in &detail_after {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                if close(start.y, 7.0) && close(end.y, 7.0) {
                    saw_moved = close(start.x, 3.0) && close(end.x, 7.0);
                }
                if close(start.y, 8.0) && close(end.y, 8.0) {
                    let width = 3.0_f64.sqrt();
                    saw_y8 = close(start.x, 5.0 - width) && close(end.x, 5.0 + width);
                }
            }
            SemanticGeometry::Circle { center, radius, .. } => {
                assert!(
                    close(center.x, 5.0) && close(center.y, 7.0) && close(*radius, 2.0),
                    "the border circle stays at the recorded centre"
                );
            }
            other => panic!("unexpected detail row {other:?}"),
        }
    }
    assert!(saw_moved, "the moved source y=7 clips to (3,7)-(7,7)");
    assert!(saw_y8, "the y=8 source clips to x = 5 ± sqrt(3)");

    let section_after = layer_entities(&app, section);
    assert_eq!(section_after.len(), 2);
    let xs: Vec<f64> = section_after
        .iter()
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, .. } => start.x,
            other => panic!("expected a LINE row, got {other:?}"),
        })
        .collect();
    assert!(
        xs.iter().any(|x| close(*x, 2.0)),
        "the moved y=7 source maps to x'=2 in the section view: {xs:?}"
    );
    assert!(xs.iter().any(|x| close(*x, 3.0)));

    // Layers, viewports and paper labels stay unchanged by the rebuild.
    assert_eq!(layer_id(&app, "VIEW_DETAIL_2"), detail_layer);
    assert_eq!(section_layer(&app), section);
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 4);
    assert!(paper_label(&app, layout, "DETAIL A").is_some());
    assert!(paper_label(&app, layout, "SECTION A-A").is_some());
    assert_eq!(
        detail_after
            .iter()
            .filter(|entity| entity.object.type_key == "AcDbCircle")
            .count(),
        1,
        "the rebuild re-adds exactly one border circle"
    );
}

#[test]
fn viewdetail_and_viewsection_accept_a_projected_parent() {
    // Two perpendicular model lines: TOP keeps both rows, FRONT keeps only the
    // X line. The detail view takes the projected view as its parent.
    let (mut app, mut session) = sheet_app(vec![
        entity(
            51,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            1,
        ),
        entity(
            52,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (0.0, 10.0, 0.0)),
            2,
        ),
    ]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    clear_selection(&mut session);
    run_viewproj(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWPROJ FRONT");
    let proj_layer = layer_id(&app, "VIEW_PROJ_2");
    assert_eq!(
        layer_entities(&app, proj_layer).len(),
        1,
        "FRONT collapses the Y line and keeps only the X line"
    );
    let proj_row = layer_entities(&app, proj_layer)[0].id;
    select(&mut session, &[proj_row.0]);
    run_viewdetail(&mut app, &mut session, [5.0, 0.0], 2.0, 1.0, false)
        .expect("VIEWDETAIL from the projected view");
    let detail_layer = layer_id(&app, "VIEW_DETAIL_3");
    let rows = layer_entities(&app, detail_layer);
    assert_eq!(rows.len(), 2);
    assert_line(
        &rows[0].geometry,
        (3.0, 0.0),
        (7.0, 0.0),
        "the detail clips the projected row, not the 2D base copy",
    );
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, detail_layer))
        .expect("recorded detail view")
        .clone();
    assert_eq!(record.parent, Some(proj_layer));
    assert_eq!(record.direction, "FRONT");
    assert_eq!(record.sources, vec![EntityId(51), EntityId(52)]);
    assert_eq!(
        record.kind,
        SourceViewKind::Detail {
            center: [5.0, 0.0],
            radius: 2.0,
            letter: 'A',
        }
    );
}

#[test]
fn viewdetail_and_viewsection_refuse_bad_parents_and_inputs_by_name() {
    let (mut app, mut session) = sheet_app(two_horizontal_lines());
    make_sheet(&mut app, &mut session);
    let _layers_before = drawing(&app).layers().count();

    // No recorded view at all.
    let before = revision(&app);
    let error = run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.parent"), "{error}");
    assert_eq!(revision(&app), before);
    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.parent"), "{error}");
    assert_eq!(revision(&app), before);

    // A plain model row is not on a recorded view layer.
    select(&mut session, &[51]);
    let error = run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.parent"), "{error}");
    assert_eq!(revision(&app), before);

    // Base view present; no selection -> the sheet's only base/projected view.
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let base_row = layer_entities(&app, base_layer)[0].id;
    clear_selection(&mut session);
    let after_base = revision(&app);
    let after_base_layers = drawing(&app).layers().count();

    // Invalid centre / radius / scale (host validation before any write).
    let error =
        run_viewdetail(&mut app, &mut session, [f64::NAN, 7.0], 2.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.center"), "{error}");
    let error = run_viewdetail(&mut app, &mut session, [5.0, 7.0], 0.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.radius"), "{error}");
    let error =
        run_viewdetail(&mut app, &mut session, [5.0, 7.0], 10_001.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.radius"), "{error}");
    let error = run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 0.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.scale"), "{error}");
    // Empty disc.
    let error =
        run_viewdetail(&mut app, &mut session, [100.0, 100.0], 1.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.empty"), "{error}");
    assert_eq!(revision(&app), after_base);
    assert_eq!(drawing(&app).layers().count(), after_base_layers);

    // Section input refusals.
    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [0.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.cut"), "{error}");
    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        f64::NAN,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("viewsection.argument"),
        "{error}"
    );
    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1000.5,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.scale"), "{error}");
    // The reversed cut keeps y <= 5: the y = 6/8 rows are all on the removed
    // side, so nothing is drawn and the command refuses.
    let error = run_viewsection(
        &mut app,
        &mut session,
        [10.0, 5.0],
        [0.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.empty"), "{error}");
    assert_eq!(revision(&app), after_base);
    assert_eq!(drawing(&app).layers().count(), after_base_layers);

    // Create one real detail view (letter A), then:
    select(&mut session, &[base_row.0]);
    run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 1.0, false).expect("VIEWDETAIL A");
    let detail_layer = layer_id(&app, "VIEW_DETAIL_2");
    // A detail view cannot be the parent of another detail/section view.
    let detail_row = layer_entities(&app, detail_layer)[0].id;
    select(&mut session, &[detail_row.0]);
    let error = run_viewdetail(&mut app, &mut session, [5.0, 7.0], 1.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.parent"), "{error}");
    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.parent"), "{error}");
    // A second detail picks the next letter (B).
    select(&mut session, &[base_row.0]);
    run_viewdetail(&mut app, &mut session, [5.0, 7.0], 1.5, 1.0, false).expect("VIEWDETAIL B");
    assert_eq!(layer_id(&app, "VIEW_DETAIL_3"), {
        drawing(&app)
            .layers()
            .find(|layer| layer.name == "VIEW_DETAIL_3")
            .map(|layer| layer.id)
            .expect("second detail layer")
    });
    let layout = active_layout(&session);
    assert!(paper_label(&app, layout, "DETAIL B").is_some());
    // A section view then takes the next shared section letter (A).
    clear_selection(&mut session);
    run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .expect("VIEWSECTION A");
    assert!(paper_label(&app, layout, "SECTION A-A").is_some());
}

#[test]
fn view_detail_section_records_round_trip_and_legacy_rows_stay_readable() {
    let (mut app, mut session) = sheet_app(two_horizontal_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let base_row = layer_entities(&app, base_layer)[0].id;
    select(&mut session, &[base_row.0]);
    run_viewdetail(&mut app, &mut session, [5.0, 7.0], 2.0, 1.0, false).expect("VIEWDETAIL");
    let detail_layer = layer_id(&app, "VIEW_DETAIL_2");
    clear_selection(&mut session);
    run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .expect("VIEWSECTION");
    let section = section_layer(&app);

    let rows = crate::app_drawing_viewbase::rows_to_json(&app, DocumentId(1))
        .expect("encode view records");
    assert_eq!(rows.len(), 3, "base + detail + section rows");
    assert!(
        rows.iter().any(|row| row.get("kind").is_none()
            && row.get("parent").is_some_and(|parent| parent.is_null())),
        "the base row keeps the pre-129 keys"
    );
    assert!(rows
        .iter()
        .any(|row| row.get("kind") == Some(&serde_json::json!("detail"))));
    assert!(rows
        .iter()
        .any(|row| row.get("kind") == Some(&serde_json::json!("section"))));

    let decoded = crate::app_drawing_viewbase::rows_from_json(&rows).expect("decode view records");
    assert_eq!(decoded.len(), 3);
    let (_, _, base) = decoded
        .iter()
        .find(|(_, layer, _)| *layer == base_layer)
        .expect("base record");
    assert_eq!(base.kind, SourceViewKind::Base);
    assert_eq!(base.parent, None);
    let (decoded_layout, _, detail) = decoded
        .iter()
        .find(|(_, layer, _)| *layer == detail_layer)
        .expect("detail record");
    assert_eq!(*decoded_layout, layout);
    assert_eq!(
        detail.kind,
        SourceViewKind::Detail {
            center: [5.0, 7.0],
            radius: 2.0,
            letter: 'A',
        }
    );
    assert_eq!(detail.parent, Some(base_layer));
    assert_eq!(detail.direction, "TOP");
    assert_eq!(detail.sources, vec![EntityId(51), EntityId(52)]);
    let (_, _, section_record) = decoded
        .iter()
        .find(|(_, layer, _)| *layer == section)
        .expect("section record");
    assert_eq!(
        section_record.kind,
        SourceViewKind::Section {
            start: [0.0, 5.0],
            end: [10.0, 5.0],
            angle: 0.0,
            letter: 'A',
        }
    );

    // A legacy minor-128 row without `kind` decodes as Base (no parent) or
    // Projected (with a parent).
    let legacy_base = vec![serde_json::json!({
        "layout": 1,
        "layer": 7,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": false,
        "sources": [50],
        "parent": null
    })];
    let decoded = crate::app_drawing_viewbase::rows_from_json(&legacy_base).expect("legacy base");
    assert_eq!(decoded[0].2.kind, SourceViewKind::Base);
    let legacy_proj = vec![serde_json::json!({
        "layout": 1,
        "layer": 9,
        "hidden_layer": null,
        "direction": "RIGHT",
        "scale": 2.0,
        "hidden": false,
        "sources": [50],
        "parent": 7
    })];
    let decoded = crate::app_drawing_viewbase::rows_from_json(&legacy_proj).expect("legacy proj");
    assert_eq!(decoded[0].2.kind, SourceViewKind::Projected);
    assert_eq!(decoded[0].2.parent, Some(LayerId(7)));

    // Unknown kinds / keys and a detail object without a kind are refused.
    let unknown_kind = vec![serde_json::json!({
        "layout": 1,
        "layer": 7,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": false,
        "sources": [50],
        "parent": 5,
        "kind": "bogus"
    })];
    assert!(crate::app_drawing_viewbase::rows_from_json(&unknown_kind).is_err());
    let detached_detail = vec![serde_json::json!({
        "layout": 1,
        "layer": 7,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": false,
        "sources": [50],
        "parent": null,
        "kind": "detail",
        "detail": { "center": [0.0, 0.0], "radius": 2.0, "letter": "A" }
    })];
    assert!(crate::app_drawing_viewbase::rows_from_json(&detached_detail).is_err());
    let detail_without_object = vec![serde_json::json!({
        "layout": 1,
        "layer": 7,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": false,
        "sources": [50],
        "parent": 5,
        "kind": "detail"
    })];
    assert!(crate::app_drawing_viewbase::rows_from_json(&detail_without_object).is_err());
}

#[test]
fn viewdetail_and_viewsection_refuse_over_budget_rows_without_writing() {
    // 4999 body edges + one CIRCLE fill the TOP base view's 5000-row budget
    // exactly. The detail border circle and the sampled circle crossing the
    // section cut both push the derived rows over the same limit.
    let circle = entity(
        60,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center: Point3 {
                x: 0.5,
                y: 5.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 1.0,
        },
        2,
    );
    let (mut app, mut session) = sheet_app(vec![line_edges_body(80, 4999), circle]);
    make_sheet(&mut app, &mut session);
    select(&mut session, &[80, 60]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false)
        .expect("VIEWBASE TOP at the row budget");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    assert_eq!(layer_entities(&app, base_layer).len(), 5000);
    clear_selection(&mut session);
    let before = revision(&app);
    let layers = drawing(&app).layers().count();

    let error =
        run_viewdetail(&mut app, &mut session, [0.0, 5000.0], 10_000.0, 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewdetail.budget"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(drawing(&app).layers().count(), layers);
    assert!(drawing(&app)
        .layers()
        .all(|layer| !layer.name.starts_with("VIEW_DETAIL_")));
    assert_eq!(app.drawing_view_records.len(), 1);

    let error = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 10.0],
        [0.0, 0.0],
        0.0,
        1.0,
        false,
    )
    .unwrap_err();
    assert!(format!("{error}").contains("viewsection.budget"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(drawing(&app).layers().count(), layers);
    assert!(drawing(&app)
        .layers()
        .all(|layer| !layer.name.starts_with("SECTION_")));
    assert_eq!(app.drawing_view_records.len(), 1);
}
