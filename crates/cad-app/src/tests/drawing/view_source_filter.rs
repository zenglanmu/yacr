//! `DRAWVIEW` copies only top model geometry: model-space entities on the
//! drawing-copy layers written by earlier `DRAWVIEW` (`VIEW_*`), `SECTIONVIEW`
//! (`SECTION_*`, `CUTMARK_*`) and `DETAILVIEW` (`DETAIL_*`, `DETAILMARK_*`)
//! runs are excluded (ASCII case-insensitive prefix), so view/section/detail
//! copies are never projected again into a new view. Ordinary user layers
//! (`0`, custom names, `SKETCH`, `DATUM_*`) stay eligible.
//!
//! A `SECTIONVIEW` or `DETAILVIEW` adds a second viewport to its sheet, so the
//! follow-up `DRAWVIEW` runs on a `NEWSHEET` sheet of the same document: the
//! copy-layer filter is document-wide, not per sheet.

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

/// A display-only body (no exact B-rep, display edges empty): `DRAWVIEW` has
/// no exact edge to project, so it still contributes no source row.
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
                reason: "display-only view fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only view fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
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

fn section_view(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start,
            end,
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
}

fn new_sheet(app: &mut Application, session: &mut SessionState) {
    run(app, session, CommandId::NewSheet, CommandPayload::None).expect("NEWSHEET");
}

/// One projected-view layer's rows without ids: `(type_key, draw_order,
/// geometry)`. Two runs over the same top-model source must produce identical
/// rows even when earlier commands allocated different entity ids.
fn view_rows(drawing: &DrawingDatabase, layer_name: &str) -> Vec<(String, i64, String)> {
    let mut rows: Vec<(String, i64, String)> = layer_entities(drawing, layer_name)
        .into_iter()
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

/// A model line, circle and display-only body on layer 0, with a sheet already
/// made.
fn line_circle_body_doc() -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(vec![
        model_line(1, (-10.0, 0.0), (10.0, 0.0)),
        model_circle(2, 0.0, 0.0, 5.0),
        box_body(10),
    ]);
    make_sheet(&mut app, &mut session);
    (app, session)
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
fn drawview_after_sectionview_matches_the_control_without_section_copies() {
    // Control: no section, a new sheet, DRAWVIEW FRONT over the model
    // LINE+CIRCLE (the display-only body has no exact B-rep edges to project;
    // an exact body's B-rep edges are covered by `view_body_edges`).
    let (mut control, mut control_session) = line_circle_body_doc();
    new_sheet(&mut control, &mut control_session);
    run(
        &mut control,
        &mut control_session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("control DRAWVIEW FRONT");
    let control_drawing = drawing(&control).clone();
    let control_top = view_rows(&control_drawing, "VIEW_TOP");
    let control_front = view_rows(&control_drawing, "VIEW_FRONT");
    assert_eq!(control_top.len(), 2, "control top: line + exact circle");
    assert_eq!(control_front.len(), 2, "control front: two lines");

    let (mut app, mut session) = line_circle_body_doc();
    section_view(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("SECTIONVIEW");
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
    let section_model_rows = with_section
        .entities()
        .filter(|entity| entity.layer == section_layer && entity.space == SpaceId::Model)
        .count();
    let cutmark_model_rows = with_section
        .entities()
        .filter(|entity| entity.layer == cutmark_layer && entity.space == SpaceId::Model)
        .count();
    assert!(
        section_model_rows >= 8,
        "section outline + hatch written in model space, got {section_model_rows}"
    );
    assert_eq!(
        cutmark_model_rows, 5,
        "cut line + four arrow legs in model space"
    );

    // The section took the second viewport of sheet 1; DRAWVIEW runs on a new
    // sheet while the document still holds the SECTION_/CUTMARK_ model copies.
    new_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT after SECTIONVIEW");

    let after = drawing(&app).clone();
    assert_eq!(
        view_rows(&after, "VIEW_TOP"),
        control_top,
        "VIEW_TOP must equal the control: no SECTION_/CUTMARK_ row is projected"
    );
    assert_eq!(
        view_rows(&after, "VIEW_FRONT"),
        control_front,
        "VIEW_FRONT must equal the control: no SECTION_/CUTMARK_ row is projected"
    );
    assert_eq!(
        layer_entities(&after, "VIEW_TOP").len(),
        2,
        "no section outline, hatch line or cut marker enters VIEW_TOP"
    );
    assert_eq!(
        layer_entities(&after, "VIEW_FRONT").len(),
        2,
        "no section outline, hatch line or cut marker enters VIEW_FRONT"
    );
}

#[test]
fn drawview_after_detailview_matches_the_control_without_detail_copies() {
    let (mut control, mut control_session) = line_and_circle_doc();
    new_sheet(&mut control, &mut control_session);
    run(
        &mut control,
        &mut control_session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("control DRAWVIEW FRONT");
    let control_drawing = drawing(&control).clone();
    let control_top = view_rows(&control_drawing, "VIEW_TOP");
    let control_front = view_rows(&control_drawing, "VIEW_FRONT");
    assert_eq!(control_top.len(), 2);
    assert_eq!(control_front.len(), 2);

    let (mut app, mut session) = line_and_circle_doc();
    detail_circle(&mut app, &mut session, 0.0, 0.0, 8.0).expect("DETAILVIEW");
    let with_detail = drawing(&app).clone();
    let detail_layer = with_detail
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id;
    let detailmark_layer = with_detail
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detailmark layer")
        .id;
    let detail_model_rows = with_detail
        .entities()
        .filter(|entity| entity.layer == detail_layer && entity.space == SpaceId::Model)
        .count();
    let detailmark_model_rows = with_detail
        .entities()
        .filter(|entity| entity.layer == detailmark_layer && entity.space == SpaceId::Model)
        .count();
    assert!(
        detail_model_rows >= 3,
        "line copy + exact circle + border circle written in model space, got {detail_model_rows}"
    );
    assert!(
        detailmark_model_rows >= 1,
        "the detail marker boundary is a model-space row"
    );

    new_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT after DETAILVIEW");

    let after = drawing(&app).clone();
    assert_eq!(
        view_rows(&after, "VIEW_TOP"),
        control_top,
        "VIEW_TOP must equal the control: no DETAIL_/DETAILMARK_ row is projected"
    );
    assert_eq!(
        view_rows(&after, "VIEW_FRONT"),
        control_front,
        "VIEW_FRONT must equal the control: no DETAIL_/DETAILMARK_ row is projected"
    );
    assert_eq!(
        layer_entities(&after, "VIEW_TOP").len(),
        2,
        "no detail line, exact circle copy or boundary circle enters VIEW_TOP"
    );
    assert_eq!(
        layer_entities(&after, "VIEW_FRONT").len(),
        2,
        "no detail line, exact circle copy or boundary circle enters VIEW_FRONT"
    );
}

#[test]
fn drawview_still_refuses_when_projected_view_layers_already_exist() {
    let (mut app, mut session) = line_and_circle_doc();
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("first DRAWVIEW FRONT");
    new_sheet(&mut app, &mut session);
    let SpaceId::Paper(second_sheet) = session.active_space else {
        panic!("NEWSHEET must activate a paper sheet");
    };
    let before = drawing(&app).clone();
    let before_revision = before.revision();
    let before_entities = before.entities().count();
    let before_layers = before.layers().count();
    assert_eq!(
        before
            .layout(second_sheet)
            .expect("second sheet")
            .viewports
            .len(),
        1
    );

    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("existing VIEW_ layers are refused");
    let text = format!("{error}");
    assert!(
        text.contains("drawing.view_exists"),
        "existing refusal code: {text}"
    );
    assert!(
        text.contains("this document already has a projected-view layer"),
        "existing refusal message: {text}"
    );

    let after = drawing(&app).clone();
    assert_eq!(
        after.revision(),
        before_revision,
        "an existing-layer refusal writes nothing"
    );
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert_eq!(
        after
            .layout(second_sheet)
            .expect("second sheet")
            .viewports
            .len(),
        1,
        "the refused DRAWVIEW adds no viewport"
    );
}

#[test]
fn drawview_projects_user_layers_and_excludes_case_variant_copy_layers() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let layers = [
        (LayerId(0), "0"),
        (LayerId(1), "SKETCH"),
        (LayerId(2), "DATUM_REF"),
        (LayerId(3), "view_custom"),
        (LayerId(4), "section_x"),
        (LayerId(5), "detail_x"),
        (LayerId(6), "detailmark_x"),
        (LayerId(7), "cutmark_x"),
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
    // Each layer's line sits in its own x band, so the projected rows identify
    // which layers contributed a source.
    for (index, layer) in [
        LayerId(0),
        LayerId(1),
        LayerId(2),
        LayerId(3),
        LayerId(4),
        LayerId(5),
        LayerId(6),
        LayerId(7),
        LayerId(8),
    ]
    .into_iter()
    .enumerate()
    {
        let base = index as f64 * 10.0;
        let mut row = model_line(index as u128 + 1, (base, 0.0), (base + 1.0, 0.0));
        row.layer = layer;
        builder.insert_entity(row).unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(builder);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT over mixed layers");

    let after = drawing(&app).clone();
    let expected = [
        ((0.0, 0.0), (1.0, 0.0)),
        ((10.0, 0.0), (11.0, 0.0)),
        ((20.0, 0.0), (21.0, 0.0)),
    ];
    for layer_name in ["VIEW_TOP", "VIEW_FRONT"] {
        let rows = layer_entities(&after, layer_name);
        assert_eq!(
            rows.len(),
            expected.len(),
            "{layer_name}: only 0/SKETCH/DATUM_REF project; lowercase and mixed-case copy layers are excluded"
        );
        let mut segments: Vec<((f64, f64), (f64, f64))> = rows
            .iter()
            .map(|row| sorted_segment(&row.geometry))
            .collect();
        segments.sort_by(|left, right| left.partial_cmp(right).unwrap());
        let want: Vec<((f64, f64), (f64, f64))> = expected.to_vec();
        for (got, want) in segments.iter().zip(want.iter()) {
            assert!(
                close(got.0 .0, want.0 .0)
                    && close(got.0 .1, want.0 .1)
                    && close(got.1 .0, want.1 .0)
                    && close(got.1 .1, want.1 .1),
                "{layer_name}: got {got:?}, want {want:?}"
            );
        }
    }
    let top = view_rows(&after, "VIEW_TOP");
    let front = view_rows(&after, "VIEW_FRONT");
    assert_eq!(
        top, front,
        "the top and front copies share the same filtered source set"
    );
}

#[test]
fn drawview_with_only_a_display_body_and_section_copies_refuses_as_empty_without_writing() {
    let (mut app, mut session) = sheet_app(vec![box_body(10)]);
    make_sheet(&mut app, &mut session);
    section_view(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("SECTIONVIEW");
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
    assert!(
        with_section
            .entities()
            .filter(|entity| entity.layer == section_layer && entity.space == SpaceId::Model)
            .count()
            >= 8,
        "SECTION_ model rows would have been projected before the copy-layer filter"
    );
    assert_eq!(
        with_section
            .entities()
            .filter(|entity| entity.layer == cutmark_layer && entity.space == SpaceId::Model)
            .count(),
        5,
        "CUTMARK_ model rows would have been projected before the copy-layer filter"
    );
    let first_sheet = with_section.layouts().next().expect("first sheet").id;

    new_sheet(&mut app, &mut session);
    let SpaceId::Paper(second_sheet) = session.active_space else {
        panic!("NEWSHEET must activate a paper sheet");
    };
    let before = drawing(&app).clone();
    let before_revision = before.revision();
    let before_entities = before.entities().count();
    let before_layers = before.layers().count();

    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("a display-only body (no exact B-rep) plus section copies has no top-model source");
    let text = format!("{error}");
    assert!(
        text.contains("drawing.view_empty"),
        "refusal code unchanged: {text}"
    );

    let after = drawing(&app).clone();
    assert_eq!(
        after.revision(),
        before_revision,
        "the empty-projection refusal writes nothing"
    );
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert!(
        !after.layers().any(|layer| layer.name.starts_with("VIEW_")),
        "no projected-view layer is created on refusal"
    );
    assert_eq!(
        after
            .layout(second_sheet)
            .expect("second sheet")
            .viewports
            .len(),
        1,
        "the second sheet keeps its single model viewport"
    );
    assert_eq!(
        after
            .layout(first_sheet)
            .expect("first sheet")
            .viewports
            .len(),
        2,
        "the first sheet keeps its model and section viewports"
    );
}
