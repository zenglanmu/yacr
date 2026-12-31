//! `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]` contract tests: one
//! recorded base view of the selected exact model sources on the active paper
//! sheet (`VIEW_BASE_<n>` copy rows + optional dashed hidden layer + paper
//! viewport + `VIEWBASE <dir>` label), one revision/undo step, band layout,
//! and the named refusals (non-exact body, unsupported source, missing
//! selection, wrong sheet, copy-layer source, budgets).

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, drawview, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use super::*;

use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layout};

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

fn paper_label(app: &Application, layout: LayoutId, text: &str) -> Option<DbEntity> {
    drawing(app)
        .entities()
        .find(|entity| {
            entity.space == SpaceId::Paper(layout)
                && matches!(&entity.geometry, SemanticGeometry::Text { text: value, .. } if value == text)
        })
        .cloned()
}

fn horizontal_line(id: u128) -> DbEntity {
    entity(
        id,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        1,
    )
}

#[test]
fn viewbase_creates_a_base_view_from_a_selected_line() {
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50]);
    let before_revision = revision(&app);
    let outcome =
        run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("VIEWBASE FRONT");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "layer, rows, label and viewports commit in one revision"
    );

    let visible_layer = layer_id(&app, "VIEW_BASE_1");
    assert!(
        drawing(&app)
            .layers()
            .all(|layer| layer.name != "VIEW_BASE_HIDDEN_1"),
        "no hidden layer without HIDDEN"
    );
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| linetype.name != "DASHED"),
        "a plain VIEWBASE never creates a linetype row"
    );
    let rows = layer_entities(&app, visible_layer);
    assert_eq!(rows.len(), 1, "one projected row for the one source line");
    assert_eq!(rows[0].object.type_key, "AcDbLine");
    assert_eq!(rows[0].draw_order, 1000);
    assert_eq!(rows[0].space, SpaceId::Model);
    match &rows[0].geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(close(start.x, 0.0) && close(start.y, 0.0) && close(start.z, 0.0));
            assert!(close(end.x, 10.0) && close(end.y, 0.0) && close(end.z, 0.0));
        }
        other => panic!("expected a projected LINE, got {other:?}"),
    }

    let label = paper_label(&app, layout, "VIEWBASE FRONT").expect("VIEWBASE FRONT paper label");
    assert_eq!(label.layer, LayerId(0));
    assert_eq!(
        label.draw_order, 7101,
        "VIEW_LABEL_ORDER + the first view number"
    );
    assert!(matches!(label.geometry, SemanticGeometry::Text { .. }));

    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert_eq!(row.viewports.len(), 2, "the sheet view plus the base view");
    assert_eq!(
        clip_points(&row.viewports[0].clip),
        vec![(30.0, 60.0), (150.0, 60.0), (150.0, 190.0), (30.0, 190.0)],
        "the initial sheet viewport moves to the left band"
    );
    assert_eq!(
        clip_points(&row.viewports[1].clip),
        vec![(160.0, 60.0), (277.0, 60.0), (277.0, 190.0), (160.0, 190.0)],
        "the base view takes the right band of the A4 sheet"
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
                y: 0.0,
                z: 0.0
            },
            (160.0, 60.0),
            (277.0, 190.0),
            1.0
        )
        .matrix,
        "the base viewport fits the derived rows at the default scale"
    );
    assert_eq!(
        row.viewports[0].layer_overrides.get(&visible_layer),
        Some(&true),
        "the initial viewport freezes the base-view copy layer"
    );
    for layer in drawing(&app).layers() {
        if layer.id != visible_layer {
            assert_eq!(
                row.viewports[1].layer_overrides.get(&layer.id),
                Some(&true),
                "the new viewport freezes layer {}",
                layer.name
            );
        }
    }
    assert!(
        !row.viewports[1]
            .layer_overrides
            .contains_key(&visible_layer),
        "its own copy layer stays unfrozen"
    );

    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, visible_layer))
        .expect("recorded base view")
        .clone();
    assert_eq!(record.direction, "FRONT");
    assert_eq!(record.scale, 1.0);
    assert!(!record.hidden);
    assert_eq!(record.hidden_layer, None);
    assert_eq!(record.sources, vec![EntityId(50)]);
    assert_eq!(record.parent, None);

    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewbase.created")
        .expect("viewbase.created");
    assert!(
        created.message.contains("VIEW_BASE_1"),
        "{}",
        created.message
    );
    assert!(
        created.message.contains("1 source entity"),
        "{}",
        created.message
    );

    // One undo removes the layer, rows, label and viewport; redo restores them.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 1);
    assert!(paper_label(&app, layout, "VIEWBASE FRONT").is_none());
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let visible_layer = layer_id(&app, "VIEW_BASE_1");
    assert_eq!(layer_entities(&app, visible_layer).len(), 1);
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 2);
    assert!(paper_label(&app, layout, "VIEWBASE FRONT").is_some());
}

#[test]
fn viewbase_scale_only_changes_the_new_viewport_fit() {
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "FRONT", 2.0, false).expect("VIEWBASE FRONT SCALE 2");
    let row = drawing(&app).layout(layout).expect("layout").clone();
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
                y: 0.0,
                z: 0.0
            },
            (160.0, 60.0),
            (277.0, 190.0),
            2.0
        )
        .matrix
    );
    assert_eq!(
        row.viewports[0].model_to_paper.matrix,
        crate::app_drawing_view::fit_transform_scaled(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0
            },
            (30.0, 60.0),
            (150.0, 190.0),
            1.0
        )
        .matrix,
        "the initial sheet viewport re-fits at the unscaled default"
    );
    let record = app
        .drawing_view_records
        .values()
        .next()
        .expect("record")
        .clone();
    assert_eq!(record.scale, 2.0);
}

#[test]
fn viewbase_hidden_writes_the_dashed_hidden_layer() {
    let (mut app, mut session) = sheet_app(vec![cube_body(10)]);
    make_sheet(&mut app, &mut session);
    let layout = active_layout(&session);
    select(&mut session, &[10]);
    let outcome =
        run_viewbase(&mut app, &mut session, "FRONT", 1.0, true).expect("VIEWBASE FRONT HIDDEN");
    let visible_layer = layer_id(&app, "VIEW_BASE_1");
    let hidden_layer = layer_id(&app, "VIEW_BASE_HIDDEN_1");
    let visible = layer_entities(&app, visible_layer);
    let hidden = layer_entities(&app, hidden_layer);
    assert_eq!(visible.len(), 4, "box FRONT visible runs");
    assert_eq!(hidden.len(), 4, "box FRONT hidden runs");
    assert_eq!(
        visible.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        vec![1000, 1001, 1002, 1003]
    );
    assert_eq!(
        hidden.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        vec![900, 901, 902, 903]
    );
    for row in visible.iter().chain(hidden.iter()) {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        match &row.geometry {
            SemanticGeometry::Line { start, end } => {
                assert!(close(start.z, 0.0) && close(end.z, 0.0));
            }
            other => panic!("HLR rows are paper-plane LINEs, got {other:?}"),
        }
    }
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "DASHED",
        "the hidden layer references the DASHED row"
    );
    assert_eq!(
        drawing(&app).layer_attributes(visible_layer).linetype,
        "Continuous"
    );
    let dashed: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name == "DASHED")
        .collect();
    assert_eq!(dashed.len(), 1, "exactly one deterministic DASHED row");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);

    let row = drawing(&app).layout(layout).expect("layout").clone();
    assert!(!row.viewports[1]
        .layer_overrides
        .contains_key(&visible_layer));
    assert!(!row.viewports[1].layer_overrides.contains_key(&hidden_layer));
    let record = app
        .drawing_view_records
        .get(&(DocumentId(1), layout, visible_layer))
        .expect("record")
        .clone();
    assert!(record.hidden);
    assert_eq!(record.hidden_layer, Some(hidden_layer));
    assert_eq!(record.direction, "FRONT");
    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "viewbase.created")
        .expect("viewbase.created");
    assert!(
        created.message.contains("VIEW_BASE_1/VIEW_BASE_HIDDEN_1"),
        "{}",
        created.message
    );
    assert!(
        created.message.contains("4 visible + 4 hidden rows"),
        "{}",
        created.message
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| linetype.name != "DASHED"),
        "undo removes the DASHED row created with the hidden view"
    );
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1" && layer.name != "VIEW_BASE_HIDDEN_1"));
    assert_eq!(drawing(&app).layout(layout).unwrap().viewports.len(), 1);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name == "DASHED")
            .count(),
        1
    );
    assert_eq!(
        layer_entities(&app, layer_id(&app, "VIEW_BASE_HIDDEN_1")).len(),
        4
    );
}

#[test]
fn viewbase_refuses_non_exact_and_unsupported_sources_without_writing() {
    let unavailable = entity(
        60,
        "AcDb3dSolid",
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "no brep".into(),
            },
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Unknown,
                completeness: Completeness::Missing(Vec::new()),
            },
        })),
        1,
    );
    let mesh = entity(70, "AcDbEntity", SemanticGeometry::Mesh(box_mesh()), 2);
    let (mut app, mut session) = sheet_app(vec![unavailable, mesh, horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    let before = revision(&app);
    let viewports = drawing(&app)
        .layout(active_layout(&session))
        .unwrap()
        .viewports
        .len();

    select(&mut session, &[60]);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.not_exact"), "{error}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));

    select(&mut session, &[70]);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(
        format!("{error}").contains("viewbase.unsupported_source"),
        "{error}"
    );
    assert_eq!(revision(&app), before);

    clear_selection(&mut session);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.selection"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(
        drawing(&app)
            .layout(active_layout(&session))
            .unwrap()
            .viewports
            .len(),
        viewports
    );
    assert!(app.drawing_view_records.is_empty());
}

#[test]
fn viewbase_refuses_bad_directions_and_scales_by_name() {
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    select(&mut session, &[50]);
    let before = revision(&app);
    let error = run_viewbase(&mut app, &mut session, "SIDE", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.argument"), "{error}");
    let error = run_viewbase(&mut app, &mut session, "FRONT", 0.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.scale"), "{error}");
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1000.5, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.scale"), "{error}");
    assert_eq!(revision(&app), before);
}

fn app_with_empty_sheet(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

#[test]
fn viewbase_refuses_model_space_an_empty_sheet_and_a_foreign_layout() {
    // Model space active: DRAWVIEW's own sheet gate.
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    select(&mut session, &[50]);
    session.active_space = SpaceId::Model;
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");

    // Paper layout with no viewport (no MAKEDRAWING view to keep).
    let (mut app, mut session) = app_with_empty_sheet(vec![horizontal_line(50)]);
    select(&mut session, &[50]);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("drawing.no_view"), "{error}");
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));

    // A DRAWVIEW sheet layout is not a source-view layout: refused, not
    // rearranged.
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    select(&mut session, &[50]);
    let before = revision(&app);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.layout"), "{error}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));
}

#[test]
fn viewbase_refuses_copy_layer_sources_and_over_budget_inputs_without_writing() {
    // A copy-layer row is not a model source.
    let (mut app, mut session) = sheet_app(vec![horizontal_line(50)]);
    make_sheet(&mut app, &mut session);
    select(&mut session, &[50]);
    run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).expect("first VIEWBASE");
    let copy = layer_entities(&app, layer_id(&app, "VIEW_BASE_1"))[0].id;
    select(&mut session, &[copy.0]);
    let error = run_viewbase(&mut app, &mut session, "TOP", 1.0, false).unwrap_err();
    assert!(
        format!("{error}").contains("viewbase.not_addressable"),
        "{error}"
    );
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_2"));

    // 65 selected sources exceed the 64-source budget.
    let many: Vec<DbEntity> = (100..165)
        .map(|id| {
            entity(
                id,
                "AcDbLine",
                line_geometry((id as f64, 0.0, 0.0), (id as f64 + 1.0, 0.0, 0.0)),
                id as i64,
            )
        })
        .collect();
    let (mut app, mut session) = sheet_app(many);
    make_sheet(&mut app, &mut session);
    select(&mut session, &(100..165).collect::<Vec<u128>>());
    let before = revision(&app);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.budget"), "{error}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));

    // One exact body with 5001 projected edges exceeds the derived-row budget.
    let (mut app, mut session) = sheet_app(vec![huge_edges_body(80)]);
    make_sheet(&mut app, &mut session);
    select(&mut session, &[80]);
    let before = revision(&app);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, false).unwrap_err();
    assert!(format!("{error}").contains("viewbase.budget"), "{error}");
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1"));
    assert!(app.drawing_view_records.is_empty());

    // A display mesh above the HLR candidate-edge budget refuses by name.
    let (mut app, mut session) = sheet_app(vec![dense_body(90)]);
    make_sheet(&mut app, &mut session);
    select(&mut session, &[90]);
    let before = revision(&app);
    let error = run_viewbase(&mut app, &mut session, "FRONT", 1.0, true).unwrap_err();
    assert!(
        format!("{error}").contains("drawing.view_hlr_budget"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| layer.name != "VIEW_BASE_1" && layer.name != "VIEW_BASE_HIDDEN_1"));
    assert!(drawing(&app)
        .linetypes()
        .all(|linetype| linetype.name != "DASHED"));
    assert!(app.drawing_view_records.is_empty());
}
