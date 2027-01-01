//! `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]` contract tests: the
//! projected view is re-derived from the parent view's recorded source
//! entities in the new direction (never a 2D copy), the parent is resolved
//! from the selection or the sheet's only record, the view records its parent
//! layer, the band layout re-fits the existing views, and one undo step
//! removes the new view.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use super::*;

fn layer_entities(app: &Application, layer: LayerId) -> Vec<DbEntity> {
    drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect()
}

fn clip_points(clip: &[Point3]) -> Vec<(f64, f64)> {
    clip.iter().map(|point| (point.x, point.y)).collect()
}

/// Two exact sources: a horizontal model-X line and a vertical model-Z line at
/// the origin. FRONT projects them to one horizontal + one vertical row; RIGHT
/// collapses the X line and keeps the Z line vertical; TOP collapses the Z
/// line and keeps the X line horizontal.
fn cross_lines() -> Vec<DbEntity> {
    vec![
        entity(
            51,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            1,
        ),
        entity(
            52,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (0.0, 0.0, 10.0)),
            2,
        ),
    ]
}

fn assert_line(geometry: &SemanticGeometry, a: (f64, f64), b: (f64, f64), what: &str) {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                close(start.x, a.0) && close(start.y, a.1) && close(start.z, 0.0),
                "{what}: start ({}, {}, {}), expected {a:?}",
                start.x,
                start.y,
                start.z
            );
            assert!(
                close(end.x, b.0) && close(end.y, b.1) && close(end.z, 0.0),
                "{what}: end ({}, {}, {}), expected {b:?}",
                end.x,
                end.y,
                end.z
            );
        }
        other => panic!("{what}: expected a LINE, got {other:?}"),
    }
}

#[test]
fn viewproj_rederives_from_the_parent_sources_in_the_new_direction() {
    let (mut app, mut session) = sheet_app(cross_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    assert_eq!(layer_entities(&app, base_layer).len(), 2, "FRONT rows");
    clear_selection(&mut session);
    let outcome = run_viewproj(&mut app, &mut session, "RIGHT", 1.0, false)
        .expect("VIEWPROJ RIGHT with the sheet's only record");

    let proj_layer = layer_id(&app, "VIEW_PROJ_2");
    let rows = layer_entities(&app, proj_layer);
    assert_eq!(
        rows.len(),
        1,
        "RIGHT re-derivation collapses the X line and keeps only the Z line; \
         a 2D copy of the FRONT rows would keep two"
    );
    assert_line(&rows[0].geometry, (0.0, 0.0), (0.0, 10.0), "RIGHT Z line");
    assert_eq!(rows[0].draw_order, 1000);
    assert_eq!(rows[0].object.type_key, "AcDbLine");

    let proj_record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, proj_layer))
        .expect("projected view record")
        .clone();
    assert_eq!(proj_record.parent, Some(base_layer));
    assert_eq!(proj_record.direction, "RIGHT");
    assert_eq!(proj_record.sources, vec![EntityId(51), EntityId(52)]);
    assert_eq!(proj_record.scale, 1.0);
    assert!(!proj_record.hidden);
    let base_record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, base_layer))
        .expect("base view record")
        .clone();
    assert_eq!(base_record.parent, None);
    assert_eq!(base_record.direction, "FRONT");

    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(row.viewports.len(), 3);
    assert_eq!(
        clip_points(&row.viewports[1].clip),
        vec![
            (160.0, 129.0),
            (277.0, 129.0),
            (277.0, 190.0),
            (160.0, 190.0)
        ],
        "the base view re-fits into the right-top band"
    );
    assert_eq!(
        clip_points(&row.viewports[2].clip),
        vec![(160.0, 60.0), (277.0, 60.0), (277.0, 121.0), (160.0, 121.0)],
        "the projected view takes the right-bottom band"
    );
    assert_eq!(
        row.viewports[1].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 10.0,
                y: 10.0,
                z: 0.0
            },
            (160.0, 129.0),
            (277.0, 190.0),
            1.0
        )
        .matrix,
        "the existing base view keeps its recorded scale when re-fitted"
    );
    assert!(row.viewports[1].layer_overrides.contains_key(&proj_layer));
    assert!(!row.viewports[2].layer_overrides.contains_key(&proj_layer));
    assert!(row.viewports[2].layer_overrides.contains_key(&base_layer));

    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewproj.created")
        .expect("viewproj.created");
    assert!(
        created.message.contains("VIEW_PROJ_2"),
        "{}",
        created.message
    );
    assert!(
        created
            .message
            .contains(&format!("parent view layer {}", base_layer.0)),
        "{}",
        created.message
    );
}

#[test]
fn viewproj_resolves_the_parent_from_a_selected_view_layer_entity() {
    let (mut app, mut session) = sheet_app(cross_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let base_copy = layer_entities(&app, base_layer)[0].id;
    select(&mut session, &[base_copy.0]);
    run_viewproj(&mut app, &mut session, "TOP", 1.0, false)
        .expect("VIEWPROJ TOP from the selected base-view entity");
    let proj_layer = layer_id(&app, "VIEW_PROJ_2");
    let rows = layer_entities(&app, proj_layer);
    assert_eq!(rows.len(), 1, "TOP keeps the X line only");
    assert_line(&rows[0].geometry, (0.0, 0.0), (10.0, 0.0), "TOP X line");
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, proj_layer))
        .expect("record")
        .clone();
    assert_eq!(record.parent, Some(base_layer));
    assert_eq!(record.direction, "TOP");

    // With two recorded views and no selection the parent is ambiguous.
    clear_selection(&mut session);
    let before = revision(&app);
    let error = run_viewproj(&mut app, &mut session, "LEFT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewproj.parent"), "{error}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_PROJ_3"));

    // A model source row is not a view-layer selection.
    select(&mut session, &[51]);
    let error = run_viewproj(&mut app, &mut session, "LEFT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewproj.parent"), "{error}");

    // Selecting entities on two different recorded view layers is ambiguous.
    let proj_copy = layer_entities(&app, proj_layer)[0].id;
    select(&mut session, &[base_copy.0, proj_copy.0]);
    let error = run_viewproj(&mut app, &mut session, "LEFT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewproj.parent"), "{error}");
    assert_eq!(revision(&app), before);
}

#[test]
fn viewproj_hidden_reuses_the_parent_sources_and_the_dashed_row() {
    let (mut app, mut session) = sheet_app(vec![cube_body(10)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[10]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, true).expect("VIEWBASE FRONT HIDDEN");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    clear_selection(&mut session);
    let outcome =
        run_viewproj(&mut app, &mut session, "RIGHT", 1.0, true).expect("VIEWPROJ RIGHT HIDDEN");
    let proj_layer = layer_id(&app, "VIEW_PROJ_2");
    let proj_hidden = layer_id(&app, "VIEW_PROJ_HIDDEN_2");
    let visible = layer_entities(&app, proj_layer);
    let hidden = layer_entities(&app, proj_hidden);
    assert_eq!(visible.len(), 4, "box RIGHT visible runs");
    assert_eq!(hidden.len(), 4, "box RIGHT hidden runs");
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name == "DASHED")
            .count(),
        1,
        "the second hidden view reuses the existing DASHED row"
    );
    assert_eq!(
        drawing(&app).layer_attributes(proj_hidden).linetype,
        "DASHED"
    );
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, proj_layer))
        .expect("record")
        .clone();
    assert!(record.hidden);
    assert_eq!(record.hidden_layer, Some(proj_hidden));
    assert_eq!(record.parent, Some(base_layer));
    assert_eq!(record.sources, vec![EntityId(10)]);
    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(row.viewports.len(), 3);
    assert!(!row.viewports[2].layer_overrides.contains_key(&proj_layer));
    assert!(!row.viewports[2].layer_overrides.contains_key(&proj_hidden));
    assert!(row.viewports[2].layer_overrides.contains_key(&base_layer));
    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewproj.created")
        .expect("viewproj.created");
    assert!(
        created.message.contains("VIEW_PROJ_2/VIEW_PROJ_HIDDEN_2"),
        "{}",
        created.message
    );
}

#[test]
fn viewproj_undo_removes_only_the_projected_view() {
    let (mut app, mut session) = sheet_app(cross_lines());
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[51, 52]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    let base_layer = layer_id(&app, "VIEW_BASE_1");
    let base_before = drawing(&app).layout(layout).unwrap().viewports.clone();
    clear_selection(&mut session);
    run_viewproj(&mut app, &mut session, "RIGHT", 1.0, false).expect("VIEWPROJ RIGHT");
    let _proj_layer = layer_id(&app, "VIEW_PROJ_2");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_PROJ_2"));
    assert!(
        layer_entities(&app, base_layer).len() == 2,
        "the base view is untouched"
    );
    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(row.viewports.len(), 2);
    assert_eq!(
        row.viewports[0].model_to_paper.matrix, base_before[0].model_to_paper.matrix,
        "the initial viewport transform survives the projected view's undo"
    );
    assert_eq!(row.viewports[1].clip, base_before[1].clip);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 3);
    assert_eq!(layer_entities(&app, layer_id(&app, "VIEW_PROJ_2")).len(), 1);
}
