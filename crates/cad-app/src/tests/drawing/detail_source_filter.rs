//! `DETAILVIEW` copies only top model geometry: model-space entities on the
//! drawing-copy layers written by earlier `DRAWVIEW` (`VIEW_*`), `SECTIONVIEW`
//! (`SECTION_*`, `CUTMARK_*`) and `DETAILVIEW` (`DETAIL_*`, `DETAILMARK_*`)
//! runs are excluded (ASCII case-insensitive prefix), so view/section/detail
//! copies are never re-copied into a later detail view. Ordinary user layers
//! (`0`, custom names, `DATUM_*`) stay eligible.

use super::view_curves_helpers::*;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};

fn model_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    entity(
        id,
        "AcDbLine",
        line_geometry((a.0, a.1, 0.0), (b.0, b.1, 0.0)),
        id as i64,
    )
}

fn model_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    entity(
        id,
        "AcDbCircle",
        circle_geometry((cx, cy, 0.0), (0.0, 0.0, 1.0), radius),
        id as i64,
    )
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius,
            scale: None,
        }),
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Rect {
            min: [x1, y1],
            max: [x2, y2],
            scale: None,
        }),
    )
}

/// The `DETAIL_<n>` copy layers only (`DETAILMARK_<n>` does not match).
fn detail_layers(drawing: &DrawingDatabase) -> Vec<LayerId> {
    drawing
        .layers()
        .filter(|layer| {
            layer.name.starts_with("DETAIL_") && layer.name[7..].parse::<u128>().is_ok()
        })
        .map(|layer| layer.id)
        .collect()
}

fn latest_detail_layer(drawing: &DrawingDatabase) -> LayerId {
    drawing
        .layers()
        .filter(|layer| {
            layer.name.starts_with("DETAIL_") && layer.name[7..].parse::<u128>().is_ok()
        })
        .max_by_key(|layer| layer.id.0)
        .expect("detail layer")
        .id
}

/// One detail layer's rows without ids: `(type_key, draw_order, geometry)`.
/// Two runs with the same source geometry must produce identical rows even
/// when earlier commands allocated different entity ids.
fn detail_rows(drawing: &DrawingDatabase, layer: LayerId) -> Vec<(String, i64, String)> {
    let mut rows: Vec<(String, i64, String)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .map(|entity| {
            (
                entity.object.type_key.clone(),
                entity.draw_order,
                format!("{:?}", entity.geometry),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn line_span(entity: &DbEntity) -> Option<(f64, f64, f64, f64)> {
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => Some((start.x, start.y, end.x, end.y)),
        _ => None,
    }
}

fn has_line(lines: &[(f64, f64, f64, f64)], a: (f64, f64), b: (f64, f64)) -> bool {
    lines.iter().any(|(x1, y1, x2, y2)| {
        ((*x1 - a.0).abs() < 1e-9
            && (*y1 - a.1).abs() < 1e-9
            && (*x2 - b.0).abs() < 1e-9
            && (*y2 - b.1).abs() < 1e-9)
            || ((*x1 - b.0).abs() < 1e-9
                && (*y1 - b.1).abs() < 1e-9
                && (*x2 - a.0).abs() < 1e-9
                && (*y2 - a.1).abs() < 1e-9)
    })
}

fn circles_on(drawing: &DrawingDatabase, layer: LayerId) -> Vec<(f64, f64, f64)> {
    let mut circles: Vec<(f64, f64, f64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((center.x, center.y, *radius)),
            _ => None,
        })
        .collect();
    circles.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then(left.1.total_cmp(&right.1))
            .then(left.2.total_cmp(&right.2))
    });
    circles
}

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

/// A model line and circle on layer 0, with a sheet already made.
fn line_and_circle_doc() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (-10.0, 0.0), (10.0, 0.0)),
        model_circle(2, 0.0, 0.0, 5.0),
    ]);
    make_sheet(&mut app, &mut session);
    (app, session)
}

#[test]
fn detail_after_drawview_matches_the_control_without_view_copies() {
    let (mut control, mut control_session) = line_and_circle_doc();
    detail_circle(&mut control, &mut control_session, 0.0, 0.0, 8.0).expect("control detail");
    let control_drawing = drawing(&control).clone();
    let control_rows = detail_rows(&control_drawing, latest_detail_layer(&control_drawing));

    let (mut app, mut session) = line_and_circle_doc();
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let with_views = drawing(&app).clone();
    assert_eq!(
        layer_entities(&with_views, "VIEW_TOP").len(),
        2,
        "VIEW_TOP holds the line and the exact circle copy"
    );
    assert_eq!(
        layer_entities(&with_views, "VIEW_FRONT").len(),
        2,
        "VIEW_FRONT holds the edge-on circle line and the projected line"
    );
    detail_circle(&mut app, &mut session, 0.0, 0.0, 8.0).expect("detail");
    let after = drawing(&app).clone();
    assert_eq!(
        detail_layers(&after).len(),
        1,
        "one DETAIL_<n> copy layer is written"
    );
    let layer = latest_detail_layer(&after);
    assert_eq!(
        detail_rows(&after, layer),
        control_rows,
        "detail rows must equal the control without DRAWVIEW copies"
    );

    let detail: Vec<&DbEntity> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    let lines: Vec<(f64, f64, f64, f64)> = detail.iter().copied().filter_map(line_span).collect();
    assert_eq!(
        lines.len(),
        1,
        "only the original model line is copied once"
    );
    assert!(has_line(&lines, (-8.0, 0.0), (8.0, 0.0)));
    assert_eq!(
        circles_on(&after, layer),
        vec![(0.0, 0.0, 5.0), (0.0, 0.0, 8.0)],
        "one exact model circle copy plus the r=8 boundary circle"
    );
    assert_eq!(
        detail.len(),
        3,
        "line copy + exact circle + boundary circle"
    );
}

#[test]
fn detail_after_sectionview_ignores_section_and_cutmark_layers() {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (45.0, 34.0), (55.0, 34.0)),
        box_body(10),
    ]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
    .expect("SECTIONVIEW");
    let with_section = drawing(&app).clone();
    let section_layer = with_section
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer")
        .id;
    let cutmark_layer = with_section
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cutmark layer")
        .id;
    let section_rows: Vec<String> = with_section
        .entities()
        .filter(|entity| entity.layer == section_layer)
        .map(|entity| format!("{:?}", entity.geometry))
        .collect();
    let cutmark_model_rows: Vec<String> = with_section
        .entities()
        .filter(|entity| entity.layer == cutmark_layer && entity.space == SpaceId::Model)
        .map(|entity| format!("{:?}", entity.geometry))
        .collect();
    assert!(
        section_rows.len() >= 8,
        "section outline + hatch written, got {}",
        section_rows.len()
    );
    assert_eq!(
        cutmark_model_rows.len(),
        5,
        "cut line + four arrow legs in model space"
    );

    detail_circle(&mut app, &mut session, 50.0, 30.0, 10.0).expect("detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    let detail: Vec<&DbEntity> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    assert_eq!(
        detail.len(),
        2,
        "only the model line copy plus the boundary circle"
    );
    let lines: Vec<(f64, f64, f64, f64)> = detail.iter().copied().filter_map(line_span).collect();
    assert_eq!(lines.len(), 1, "the model line is copied once");
    assert!(has_line(&lines, (45.0, 34.0), (55.0, 34.0)));
    assert_eq!(
        circles_on(&after, layer),
        vec![(50.0, 30.0, 10.0)],
        "no section or cut-marker circle enters the detail layer"
    );
    for entity in &detail {
        let geometry = format!("{:?}", entity.geometry);
        assert!(
            !section_rows.contains(&geometry),
            "detail copied a SECTION_ row: {geometry}"
        );
        assert!(
            !cutmark_model_rows.contains(&geometry),
            "detail copied a CUTMARK_ row: {geometry}"
        );
    }
    assert!(
        after.entities().any(|entity| entity.id == EntityId(1)),
        "the original model LINE is still present"
    );
}

#[test]
fn a_later_detail_does_not_copy_an_earlier_detail_or_its_marker() {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (-8.0, 0.0), (8.0, 0.0)),
        model_circle(2, 0.0, 0.0, 4.0),
    ]);
    make_sheet(&mut app, &mut session);
    detail_circle(&mut app, &mut session, 0.0, 0.0, 12.0).expect("detail A");
    let after_a = drawing(&app).clone();
    let layer_a = latest_detail_layer(&after_a);
    let rows_a = detail_rows(&after_a, layer_a);
    let marker_a = after_a
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker A layer")
        .id;
    let marker_a_rows: Vec<String> = after_a
        .entities()
        .filter(|entity| entity.layer == marker_a && entity.space == SpaceId::Model)
        .map(|entity| format!("{:?}", entity.geometry))
        .collect();
    assert_eq!(rows_a.len(), 3, "line copy + exact circle + r=12 border");
    assert_eq!(marker_a_rows.len(), 1, "the marker boundary circle");

    detail_circle(&mut app, &mut session, 1.0, 0.0, 8.0).expect("detail B");
    let after_b = drawing(&app).clone();
    let layer_b = latest_detail_layer(&after_b);
    assert_ne!(layer_a, layer_b, "each detail view gets its own copy layer");
    assert_eq!(
        detail_rows(&after_b, layer_a),
        rows_a,
        "A's detail layer is untouched by B"
    );
    let detail_b: Vec<&DbEntity> = after_b
        .entities()
        .filter(|entity| entity.layer == layer_b)
        .collect();
    assert_eq!(
        detail_b.len(),
        3,
        "B has only the clipped model line, the exact model circle and its border"
    );
    let lines: Vec<(f64, f64, f64, f64)> = detail_b.iter().copied().filter_map(line_span).collect();
    assert_eq!(
        lines.len(),
        1,
        "no A detail line or sampled A border circle is copied"
    );
    assert!(has_line(&lines, (-7.0, 0.0), (8.0, 0.0)));
    assert_eq!(
        circles_on(&after_b, layer_b),
        vec![(0.0, 0.0, 4.0), (1.0, 0.0, 8.0)],
        "one exact model circle copy plus B's boundary circle"
    );
    for entity in &detail_b {
        let geometry = format!("{:?}", entity.geometry);
        assert!(
            !marker_a_rows.contains(&geometry),
            "B copied A's DETAILMARK_ geometry: {geometry}"
        );
    }
    let labels: Vec<&str> = after_b
        .entities()
        .filter(|entity| entity.layer == layer_b)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        labels.is_empty(),
        "the paper DETAIL A label is not a model source and never lands on the detail layer"
    );
}

#[test]
fn detail_copies_entities_on_ordinary_and_custom_user_layers() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "SKETCH")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    let mut sketch_line = model_line(1, (-5.0, 0.0), (5.0, 0.0));
    sketch_line.layer = LayerId(1);
    builder.insert_entity(sketch_line).unwrap();
    builder
        .insert_entity(model_circle(2, 0.0, 0.0, 3.0))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    make_sheet(&mut app, &mut session);
    detail_circle(&mut app, &mut session, 0.0, 0.0, 8.0).expect("detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    let lines: Vec<(f64, f64, f64, f64)> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(line_span)
        .collect();
    assert_eq!(lines.len(), 1, "the SKETCH layer line is copied");
    assert!(has_line(&lines, (-5.0, 0.0), (5.0, 0.0)));
    assert_eq!(
        circles_on(&after, layer),
        vec![(0.0, 0.0, 3.0), (0.0, 0.0, 8.0)],
        "the layer-0 circle exact copy plus the boundary"
    );
}

#[test]
fn copy_layer_prefixes_are_ascii_case_insensitive_and_reference_layers_copy() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let layers = [
        (LayerId(0), "0"),
        (LayerId(1), "view_custom"),
        (LayerId(2), "section_x"),
        (LayerId(3), "detail_x"),
        (LayerId(4), "detailmark_x"),
        (LayerId(5), "cutmark_x"),
        (LayerId(6), "SKETCH"),
        (LayerId(7), "DATUM_REF"),
        (LayerId(8), "ViEw_Custom"),
    ];
    for (id, name) in layers {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for (index, layer) in [
        LayerId(1),
        LayerId(2),
        LayerId(3),
        LayerId(4),
        LayerId(5),
        LayerId(7),
        LayerId(8),
    ]
    .into_iter()
    .enumerate()
    {
        let id = index as u128 + 1;
        let mut row = model_line(id, (-1.0, id as f64), (1.0, id as f64));
        row.layer = layer;
        builder.insert_entity(row).unwrap();
    }
    let mut sketch_line = model_line(20, (-3.0, 0.0), (3.0, 0.0));
    sketch_line.layer = LayerId(6);
    builder.insert_entity(sketch_line).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    make_sheet(&mut app, &mut session);
    detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    let lines: Vec<(f64, f64, f64, f64)> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(line_span)
        .collect();
    assert_eq!(
        lines.len(),
        2,
        "only SKETCH and DATUM_REF copy; lowercase/mixed-case copy prefixes are excluded"
    );
    assert!(has_line(&lines, (-3.0, 0.0), (3.0, 0.0)));
    let datum_id = 6.0;
    assert!(
        has_line(&lines, (-1.0, datum_id), (1.0, datum_id)),
        "DATUM_ reference geometry stays a model source"
    );
}

fn rect_doc() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (-6.0, 0.0), (6.0, 0.0)),
        model_circle(2, 0.0, 0.0, 3.0),
    ]);
    make_sheet(&mut app, &mut session);
    (app, session)
}

#[test]
fn rect_detail_after_drawview_matches_the_control() {
    let (mut control, mut control_session) = rect_doc();
    detail_rect(&mut control, &mut control_session, -5.0, -5.0, 5.0, 5.0)
        .expect("control rect detail");
    let control_drawing = drawing(&control).clone();
    let control_rows = detail_rows(&control_drawing, latest_detail_layer(&control_drawing));

    let (mut app, mut session) = rect_doc();
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    detail_rect(&mut app, &mut session, -5.0, -5.0, 5.0, 5.0).expect("rect detail");
    let after = drawing(&app).clone();
    let layer = latest_detail_layer(&after);
    assert_eq!(
        detail_rows(&after, layer),
        control_rows,
        "RECT detail rows equal the control without DRAWVIEW copies"
    );
    let detail: Vec<&DbEntity> = after
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    assert_eq!(
        detail
            .iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
            .count(),
        5,
        "four border edges plus one clipped model line"
    );
    assert_eq!(
        circles_on(&after, layer),
        vec![(0.0, 0.0, 3.0)],
        "the model circle exact copy only"
    );
}

#[test]
fn detail_with_only_a_view_copy_inside_refuses_as_empty() {
    // The model line sits at z=10: its VIEW_FRONT copy is at model XY y=10
    // while the original line is at y=0, so a detail around y=10 contains no
    // top-model entity after the copy-layer filter.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 10.0), (10.0, 0.0, 10.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let with_views = drawing(&app).clone();
    let front = layer_entities(&with_views, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert!(
        has_line(
            &front.iter().filter_map(line_span).collect::<Vec<_>>(),
            (0.0, 10.0),
            (10.0, 10.0)
        ),
        "the side copy is inside the detail boundary"
    );
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let before_layers = drawing(&app).layers().count();
    let error = detail_circle(&mut app, &mut session, 5.0, 10.0, 8.0)
        .expect_err("only a VIEW_ copy is inside");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let after = drawing(&app).clone();
    assert_eq!(after.revision(), before_revision, "no write on refusal");
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert_eq!(
        after.layouts().next().expect("sheet").viewports.len(),
        2,
        "base + side viewports only"
    );
}
