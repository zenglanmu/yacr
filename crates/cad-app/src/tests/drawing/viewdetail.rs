//! `VIEWDETAIL` contract tests (Round 61): recorded detail view from a base
//! view (clipped rows + border circle + viewport + `DETAIL A` label + parent
//! marker) and the `HIDDEN` HLR hidden layer.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use crate::app_drawing_viewbase::SourceViewKind;
use super::viewdetail_viewsection_helpers::*;
use super::*;

#[test]
fn viewdetail_creates_a_recorded_detail_view_from_a_base_view() {
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let viewports_after_base = drawing(&app).layout(layout).unwrap().viewports.len();
    // Select an entity on the recorded base view layer as the parent.
    let base_row = layer_entities(&app, base_layer)[0].id;
    select(&mut session, &[base_row.0]);
    let before_revision = revision(&app);
    let outcome =
        run_viewdetail(&mut app, &mut session, [5.0, 0.0], 3.0, 1.0, false).expect("VIEWDETAIL");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "layers, rows, marker, label and viewports commit in one revision"
    );
    let detail_layer = layer_id(&app, "VIEW_DETAIL_2");
    let marker_layer = layer_id(&app, "VIEW_DETAILMARK_2");
    assert!(
        drawing(&app)
            .layers()
            .all(|layer| layer.name != "VIEW_DETAIL_HIDDEN_2"),
        "no hidden layer without HIDDEN"
    );
    let rows = layer_entities(&app, detail_layer);
    assert_eq!(
        rows.len(),
        2,
        "one clipped line copy plus the circle border"
    );
    assert_line(
        &rows[0].geometry,
        (2.0, 0.0),
        (8.0, 0.0),
        "clipped detail line",
    );
    assert_eq!(rows[0].draw_order, 1000);
    match &rows[1].geometry {
        SemanticGeometry::Circle {
            center,
            radius,
            normal,
        } => {
            assert!(
                close(center.x, 5.0)
                    && close(center.y, 0.0)
                    && close(center.z, 0.0)
                    && close(*radius, 3.0)
                    && close(normal.z, 1.0),
                "border circle at (5,0) radius 3, got {center:?} r {radius}"
            );
        }
        other => panic!("expected the border CIRCLE, got {other:?}"),
    }
    assert_eq!(rows[1].object.type_key, "AcDbCircle");

    let label = paper_label(&app, layout, "DETAIL A").expect("DETAIL A paper label");
    assert_eq!(label.layer, LayerId(0));
    assert_eq!(label.draw_order, 7102, "VIEW_LABEL_ORDER + the view number");
    let marker_rows = layer_entities(&app, marker_layer);
    assert_eq!(
        marker_rows.len(),
        1,
        "the parent marker is one boundary circle"
    );
    assert_eq!(marker_rows[0].object.type_key, "AcDbCircle");
    match &marker_rows[0].geometry {
        SemanticGeometry::Circle { center, radius, .. } => {
            assert!(close(center.x, 5.0) && close(center.y, 0.0) && close(*radius, 3.0));
        }
        other => panic!("expected the marker circle, got {other:?}"),
    }
    let marker_label = paper_label(&app, layout, "A").expect("parent marker letter A");
    assert_eq!(marker_label.layer, LayerId(0));

    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(
        row.viewports.len(),
        viewports_after_base + 1,
        "the detail view appends one paper viewport"
    );
    assert_eq!(
        clip_points(&row.viewports[2].clip),
        vec![(160.0, 60.0), (277.0, 60.0), (277.0, 121.0), (160.0, 121.0)],
        "the detail view takes the right-bottom band"
    );
    assert_eq!(
        row.viewports[2].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            Point3 {
                x: 2.0,
                y: -3.0,
                z: 0.0
            },
            Point3 {
                x: 8.0,
                y: 3.0,
                z: 0.0
            },
            (160.0, 60.0),
            (277.0, 121.0),
            1.0
        )
        .matrix,
        "the detail viewport fits the full disc (clipped line + border circle)"
    );
    assert_eq!(
        row.viewports[0].layer_overrides.get(&detail_layer),
        Some(&true)
    );
    assert_eq!(
        row.viewports[1].layer_overrides.get(&detail_layer),
        Some(&true)
    );
    assert!(
        !row.viewports[2].layer_overrides.contains_key(&detail_layer),
        "the detail viewport leaves its own copy layer unfrozen"
    );
    assert_eq!(
        row.viewports[1].layer_overrides.get(&marker_layer),
        None,
        "the parent viewport shows the detail marker"
    );
    assert_eq!(
        row.viewports[2].layer_overrides.get(&marker_layer),
        Some(&true),
        "the detail viewport freezes the parent marker"
    );
    assert_eq!(
        row.viewports[0].layer_overrides.get(&marker_layer),
        Some(&true),
        "the initial viewport freezes the parent marker"
    );

    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, detail_layer))
        .expect("recorded detail view")
        .clone();
    assert_eq!(record.parent, Some(base_layer));
    assert_eq!(record.direction, "TOP");
    assert_eq!(record.sources, vec![EntityId(50)]);
    assert_eq!(record.scale, 1.0);
    assert!(!record.hidden);
    assert_eq!(record.hidden_layer, None);
    assert_eq!(
        record.kind,
        SourceViewKind::Detail {
            center: [5.0, 0.0],
            radius: 3.0,
            letter: 'A',
        }
    );

    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewdetail.created")
        .expect("viewdetail.created");
    assert!(
        created.message.contains("VIEW_DETAIL_2"),
        "{}",
        created.message
    );
    assert!(
        created.message.contains("parent view layer"),
        "{}",
        created.message
    );

    // One undo removes the detail layer, marker layer, label and viewport.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_DETAIL_2" && layer.name != "VIEW_DETAILMARK_2"));
    assert_eq!(
        drawing(&app).layout(layout).unwrap().viewports.len(),
        viewports_after_base
    );
    assert!(paper_label(&app, layout, "DETAIL A").is_none());
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(layer_entities(&app, detail_layer).len(), 2);
}

#[test]
fn viewdetail_hidden_reuses_the_hlr_hidden_layer() {
    let (mut app, mut session) = sheet_app(vec![cube_body(80)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[80]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    clear_selection(&mut session);
    run_viewdetail(&mut app, &mut session, [5.0, 5.0], 10.0, 1.0, true).expect("VIEWDETAIL HIDDEN");

    let detail_layer = layer_id(&app, "VIEW_DETAIL_2");
    let hidden_layer = layer_id(&app, "VIEW_DETAIL_HIDDEN_2");
    let visible = layer_entities(&app, detail_layer);
    assert!(
        visible
            .iter()
            .any(|entity| entity.object.type_key == "AcDbCircle"),
        "the detail border circle is always written"
    );
    let hidden = layer_entities(&app, hidden_layer);
    assert!(
        !hidden.is_empty(),
        "the TOP HLR pass hides the bottom cube edges behind the top face"
    );
    assert!(hidden
        .iter()
        .all(|entity| entity.object.type_key == "AcDbLine"));
    assert!(
        drawing(&app)
            .linetypes()
            .any(|linetype| linetype.name == "DASHED"),
        "HIDDEN creates the DASHED linetype row"
    );
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, detail_layer))
        .expect("recorded hidden detail view")
        .clone();
    assert!(record.hidden);
    assert_eq!(record.hidden_layer, Some(hidden_layer));
    assert_eq!(record.parent, Some(layer_id(&app, "VIEW_BASE_1")));
}
