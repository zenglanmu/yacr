//! `VIEWSECTION` contract tests (Round 61): recorded section view from a base
//! view (rigid cut remap + half-plane clip + `SECTION A-A` label + shared
//! `SECTION_` lettering + cut marker) and the `ANGLE` in-plane rotation.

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
fn viewsection_cuts_the_parent_projection_and_draws_the_cut_marker() {
    let (mut app, mut session) = sheet_app(two_horizontal_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    clear_selection(&mut session);
    let before_revision = revision(&app);
    let outcome = run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        0.0,
        1.0,
        false,
    )
    .expect("VIEWSECTION");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "layers, rows, cut marker, label and viewports commit in one revision"
    );
    let section = section_layer(&app);
    let marker_layer = layer_id(&app, &format!("CUTMARK_{}", section.0 + 1));
    assert_eq!(
        drawing(&app)
            .layers()
            .find(|l| l.id == section)
            .map(|l| l.name.clone()),
        Some(format!("SECTION_{}", section.0)),
        "the copy layer keeps the SECTION_<layer id> name the SECTIONVIEW rule owns"
    );
    let rows = layer_entities(&app, section);
    assert_eq!(rows.len(), 2, "two clipped parent rows, no border");
    let lines = line_x(&app, section);
    assert_eq!(
        lines.len(),
        2,
        "the section view holds only the two transformed LINE rows"
    );
    assert!(
        (close(lines[0].0, 1.0)
            && close(lines[0].2, 1.0)
            && close(lines[0].1, -10.0)
            && close(lines[0].3, 0.0))
            || (close(lines[0].0, 1.0)
                && close(lines[0].2, 1.0)
                && close(lines[0].1, 0.0)
                && close(lines[0].3, -10.0)),
        "y=6 maps to the vertical x'=1 segment, got {:?}",
        lines[0]
    );
    assert!(
        (close(lines[1].0, 3.0)
            && close(lines[1].2, 3.0)
            && close(lines[1].1, -10.0)
            && close(lines[1].3, 0.0))
            || (close(lines[1].0, 3.0)
                && close(lines[1].2, 3.0)
                && close(lines[1].1, 0.0)
                && close(lines[1].3, -10.0)),
        "y=8 maps to the vertical x'=3 segment, got {:?}",
        lines[1]
    );
    assert_eq!(rows[0].draw_order, 1000);
    assert_eq!(rows[1].draw_order, 1001);

    let label = paper_label(&app, layout, "SECTION A-A").expect("SECTION A-A paper label");
    assert_eq!(label.layer, LayerId(0));
    assert_eq!(label.draw_order, 7102, "VIEW_LABEL_ORDER + the view number");

    let marker_rows = layer_entities(&app, marker_layer);
    assert_eq!(
        marker_rows.len(),
        5,
        "the parent cut marker is the cut line plus two V arrowheads"
    );
    assert!(marker_rows
        .iter()
        .all(|entity| entity.object.type_key == "AcDbLine"));
    assert_line(
        &marker_rows[0].geometry,
        (0.0, 5.0),
        (10.0, 5.0),
        "cut line A -> B",
    );
    let letter_labels: Vec<DbEntity> = drawing(&app)
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(layout)
                && matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "A")
        })
        .cloned()
        .collect();
    assert_eq!(letter_labels.len(), 2, "one A at each cut-line end");

    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(row.viewports.len(), 3);
    assert_eq!(
        clip_points(&row.viewports[2].clip),
        vec![(160.0, 60.0), (277.0, 60.0), (277.0, 121.0), (160.0, 121.0)],
        "the section view takes the right-bottom band"
    );
    assert_eq!(
        row.viewports[2].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            Point3 {
                x: 1.0,
                y: -10.0,
                z: 0.0
            },
            Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0
            },
            (160.0, 60.0),
            (277.0, 121.0),
            1.0
        )
        .matrix,
        "the section viewport fits the derived rows"
    );
    assert_eq!(
        row.viewports[1].layer_overrides.get(&marker_layer),
        None,
        "the parent viewport shows the cut marker"
    );
    assert_eq!(
        row.viewports[2].layer_overrides.get(&marker_layer),
        Some(&true),
        "the section viewport freezes the cut marker"
    );
    assert_eq!(
        row.viewports[0].layer_overrides.get(&marker_layer),
        Some(&true)
    );
    assert_eq!(row.viewports[1].layer_overrides.get(&section), Some(&true));
    assert!(!row.viewports[2].layer_overrides.contains_key(&section));

    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, section))
        .expect("recorded section view")
        .clone();
    assert_eq!(record.parent, Some(base_layer));
    assert_eq!(record.direction, "TOP");
    assert_eq!(record.sources, vec![EntityId(51), EntityId(52)]);
    assert_eq!(record.scale, 1.0);
    assert!(!record.hidden);
    assert_eq!(
        record.kind,
        SourceViewKind::Section {
            start: [0.0, 5.0],
            end: [10.0, 5.0],
            angle: 0.0,
            letter: 'A',
        }
    );
    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewsection.created")
        .expect("viewsection.created");
    assert!(created.message.contains("SECTION_"), "{}", created.message);

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != format!("SECTION_{}", section.0)));
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != format!("CUTMARK_{}", section.0 + 1)));
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 2);
    assert!(paper_label(&app, layout, "SECTION A-A").is_none());
}

#[test]
fn viewsection_angle_rotates_the_section_rows() {
    let (mut app, mut session) = sheet_app(two_horizontal_lines());
    make_sheet(&mut app, &mut session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "TOP", 1.0, false).expect("VIEWBASE TOP");
    clear_selection(&mut session);
    run_viewsection(
        &mut app,
        &mut session,
        [0.0, 5.0],
        [10.0, 5.0],
        90.0,
        1.0,
        false,
    )
    .expect("VIEWSECTION ANGLE 90");

    // ANGLE 90 maps p' = (x, y - 5): the two rows stay horizontal at y' = 1
    // (source y = 6) and y' = 3 (source y = 8), x' = 0..10, and all stay on the
    // kept side x' >= 0.
    let section = section_layer(&app);
    let rows = layer_entities(&app, section);
    assert_eq!(rows.len(), 2);
    let mut endpoints = Vec::new();
    for row in &rows {
        match &row.geometry {
            SemanticGeometry::Line { start, end } => {
                let pair = {
                    let a = (start.x, start.y);
                    let b = (end.x, end.y);
                    if a <= b {
                        (a, b)
                    } else {
                        (b, a)
                    }
                };
                endpoints.push(pair);
            }
            other => panic!("expected a LINE row, got {other:?}"),
        }
    }
    endpoints.sort_by(|a, b| a.0 .1.partial_cmp(&b.0 .1).unwrap());
    assert!(
        close(endpoints[0].0 .0, 0.0)
            && close(endpoints[0].0 .1, 1.0)
            && close(endpoints[0].1 .0, 10.0)
            && close(endpoints[0].1 .1, 1.0),
        "source y=6 row: {:?}",
        endpoints[0]
    );
    assert!(
        close(endpoints[1].0 .0, 0.0)
            && close(endpoints[1].0 .1, 3.0)
            && close(endpoints[1].1 .0, 10.0)
            && close(endpoints[1].1 .1, 3.0),
        "source y=8 row: {:?}",
        endpoints[1]
    );
    let layout = active_layout(&session);
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, section))
        .expect("recorded section view")
        .clone();
    assert_eq!(
        record.kind,
        SourceViewKind::Section {
            start: [0.0, 5.0],
            end: [10.0, 5.0],
            angle: 90.0,
            letter: 'A',
        }
    );
}
