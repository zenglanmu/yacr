//! `DRAWVIEW` exact `Body3d` sources: box/standard edge projection, empty
//! source refusals and the section-copy layer filter.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use crate::app_drawing_view_body::body_source_edges;

#[test]
fn body_source_edges_deduplicates_shared_box_edges_into_twelve_lines() {
    let entity = box_body_entity(10);
    let rows = body_source_edges(&entity, body_of(&entity));
    assert_eq!(
        rows.len(),
        12,
        "six faces × four edges with every edge shared twice dedupe to 12"
    );
    let expected = [
        // along x (4)
        ((0.0, 0.0, 0.0), (40.0, 0.0, 0.0)),
        ((0.0, 30.0, 0.0), (40.0, 30.0, 0.0)),
        ((0.0, 0.0, 20.0), (40.0, 0.0, 20.0)),
        ((0.0, 30.0, 20.0), (40.0, 30.0, 20.0)),
        // along y (4)
        ((0.0, 0.0, 0.0), (0.0, 30.0, 0.0)),
        ((40.0, 0.0, 0.0), (40.0, 30.0, 0.0)),
        ((0.0, 0.0, 20.0), (0.0, 30.0, 20.0)),
        ((40.0, 0.0, 20.0), (40.0, 30.0, 20.0)),
        // along z (4)
        ((0.0, 0.0, 0.0), (0.0, 0.0, 20.0)),
        ((40.0, 0.0, 0.0), (40.0, 0.0, 20.0)),
        ((0.0, 30.0, 0.0), (0.0, 30.0, 20.0)),
        ((40.0, 30.0, 0.0), (40.0, 30.0, 20.0)),
    ];
    for want in expected {
        assert_has_segment3(&rows, want, "deduped box edge");
    }
    for row in &rows {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.layer, LayerId(0));
        assert_eq!(row.space, SpaceId::Model);
        assert_eq!(row.draw_order, 10);
    }
}

#[test]
fn drawview_projects_exact_box_brep_edges_into_top_and_front_views() {
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("a box-only exact body produces a view");
    assert_eq!(outcome.objects.len(), 16, "8 top + 8 front copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_TOP/VIEW_FRONT (16 copied rows)"),
        "diagnostic: {}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref.layouts().next().expect("sheet").viewports.len(),
        2,
        "the existing viewport plus the projected side viewport"
    );

    // Top: the four vertical (along z) edges collapse to points and are
    // skipped; the four x edges and four y edges project to 2×4 segments (the
    // z=0 and z=20 edges overlap after flattening).
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 8, "top projection keeps 8 LINE copies");
    for row in &top {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        assert_eq!(row.draw_order, 10);
    }
    assert_eq!(
        segment_list(&top),
        sorted_expected(vec![
            ((0.0, 0.0), (40.0, 0.0)),
            ((0.0, 0.0), (40.0, 0.0)),
            ((0.0, 30.0), (40.0, 30.0)),
            ((0.0, 30.0), (40.0, 30.0)),
            ((0.0, 0.0), (0.0, 30.0)),
            ((0.0, 0.0), (0.0, 30.0)),
            ((40.0, 0.0), (40.0, 30.0)),
            ((40.0, 0.0), (40.0, 30.0)),
        ])
    );

    // Front: the four y edges collapse; the four x edges (at z=0/20) and four
    // z edges (at x=0/40) project to 8 segments.
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 8, "front projection keeps 8 LINE copies");
    for row in &front {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        assert_eq!(row.draw_order, 10);
    }
    assert_eq!(
        segment_list(&front),
        sorted_expected(vec![
            ((0.0, 0.0), (40.0, 0.0)),
            ((0.0, 0.0), (40.0, 0.0)),
            ((0.0, 20.0), (40.0, 20.0)),
            ((0.0, 20.0), (40.0, 20.0)),
            ((0.0, 0.0), (0.0, 20.0)),
            ((0.0, 0.0), (0.0, 20.0)),
            ((40.0, 0.0), (40.0, 20.0)),
            ((40.0, 0.0), (40.0, 20.0)),
        ])
    );
}

#[test]
fn drawview_standard_projects_exact_box_brep_edges_into_three_views() {
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("a box-only exact body produces STANDARD views");
    assert_eq!(outcome.objects.len(), 24, "three views × 8 copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    assert_eq!(
        drawing_ref.layouts().next().expect("sheet").viewports.len(),
        3,
        "three paper viewports"
    );
    for (layer, expected) in [
        (
            "VIEW_TOP",
            vec![
                ((0.0, 0.0), (40.0, 0.0)),
                ((0.0, 0.0), (40.0, 0.0)),
                ((0.0, 30.0), (40.0, 30.0)),
                ((0.0, 30.0), (40.0, 30.0)),
                ((0.0, 0.0), (0.0, 30.0)),
                ((0.0, 0.0), (0.0, 30.0)),
                ((40.0, 0.0), (40.0, 30.0)),
                ((40.0, 0.0), (40.0, 30.0)),
            ],
        ),
        (
            "VIEW_FRONT",
            vec![
                ((0.0, 0.0), (40.0, 0.0)),
                ((0.0, 0.0), (40.0, 0.0)),
                ((0.0, 20.0), (40.0, 20.0)),
                ((0.0, 20.0), (40.0, 20.0)),
                ((0.0, 0.0), (0.0, 20.0)),
                ((0.0, 0.0), (0.0, 20.0)),
                ((40.0, 0.0), (40.0, 20.0)),
                ((40.0, 0.0), (40.0, 20.0)),
            ],
        ),
        (
            "VIEW_RIGHT",
            vec![
                ((0.0, 0.0), (30.0, 0.0)),
                ((0.0, 0.0), (30.0, 0.0)),
                ((0.0, 20.0), (30.0, 20.0)),
                ((0.0, 20.0), (30.0, 20.0)),
                ((0.0, 0.0), (0.0, 20.0)),
                ((0.0, 0.0), (0.0, 20.0)),
                ((30.0, 0.0), (30.0, 20.0)),
                ((30.0, 0.0), (30.0, 20.0)),
            ],
        ),
    ] {
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 8, "{layer}: 8 LINE copies");
        for row in &rows {
            assert_eq!(row.object.type_key, "AcDbLine", "{layer}: class key");
        }
        assert_eq!(segment_list(&rows), sorted_expected(expected), "{layer}");
    }
}

#[test]
fn drawview_refuses_unavailable_and_all_unsupported_exact_bodies_as_empty() {
    // An Unavailable body has display edges and a display mesh, but no exact
    // B-rep: it must not fall back to the display edges.
    let unavailable = body_entity(
        10,
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "display-only view fixture".into(),
        },
        vec![vec![point3(0.0, 0.0, 0.0), point3(40.0, 0.0, 0.0)]],
    );
    assert!(
        body_source_edges(&unavailable, body_of(&unavailable)).is_empty(),
        "an Unavailable body contributes no exact edges"
    );
    let (mut app, mut session) = sheet_app(vec![unavailable]);
    make_sheet(&mut app, &mut session);
    let before_entities = drawing(&app).entities().count();
    let before_layers = drawing(&app).layers().count();
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("an Unavailable body-only model has no drawable edge copy");
    assert!(
        format!("{error}").contains("drawing.view_empty"),
        "refusal code: {error:?}"
    );
    let after = drawing(&app);
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert!(!after.layers().any(|layer| layer.name.starts_with("VIEW_")));
    assert_eq!(after.layouts().next().unwrap().viewports.len(), 1);

    // An exact body whose only edge is Unsupported contributes no row either.
    let unsupported = exact_body_entity(
        11,
        single_face_brep(
            vec![BrepCurve::Unsupported {
                type_key: "INTVCURVE".into(),
            }],
            None,
        ),
    );
    assert!(
        body_source_edges(&unsupported, body_of(&unsupported)).is_empty(),
        "an Unsupported edge is skipped"
    );
    let (mut app, mut session) = sheet_app(vec![unsupported]);
    make_sheet(&mut app, &mut session);
    let before_entities = drawing(&app).entities().count();
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("an all-Unsupported exact body has no drawable edge copy");
    assert!(
        format!("{error}").contains("drawing.view_empty"),
        "refusal code: {error:?}"
    );
    let after = drawing(&app);
    assert_eq!(after.entities().count(), before_entities);
    assert!(!after.layers().any(|layer| layer.name.starts_with("VIEW_")));
    assert_eq!(after.layouts().next().unwrap().viewports.len(), 1);
}

#[test]
fn drawview_projects_an_exact_body_on_another_sheet_while_section_copies_stay_filtered() {
    // Control: exact body only, no section, new sheet, DRAWVIEW FRONT.
    let (mut control, mut control_session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut control, &mut control_session);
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
    assert_eq!(control_top.len(), 8, "control top: 8 body-edge lines");
    assert_eq!(control_front.len(), 8, "control front: 8 body-edge lines");

    // Same exact body plus a SECTIONVIEW: its SECTION_/CUTMARK_ model rows are
    // still filtered, while the exact body's B-rep edges are projected.
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    section_view(&mut app, &mut session, [0.0, 10.0], [40.0, 10.0]).expect("SECTIONVIEW");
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
        "SECTION_ model rows exist and would be projected without the copy-layer filter"
    );
    assert!(
        with_section
            .entities()
            .filter(|entity| entity.layer == cutmark_layer && entity.space == SpaceId::Model)
            .count()
            >= 5,
        "CUTMARK_ model rows exist and would be projected without the copy-layer filter"
    );

    new_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT over an exact body after SECTIONVIEW succeeds");
    let after = drawing(&app).clone();
    assert_eq!(
        view_rows(&after, "VIEW_TOP"),
        control_top,
        "VIEW_TOP equals the control: exact body edges only, no SECTION_/CUTMARK_ rows"
    );
    assert_eq!(
        view_rows(&after, "VIEW_FRONT"),
        control_front,
        "VIEW_FRONT equals the control: exact body edges only, no SECTION_/CUTMARK_ rows"
    );
    assert_eq!(layer_entities(&after, "VIEW_TOP").len(), 8);
    assert_eq!(layer_entities(&after, "VIEW_FRONT").len(), 8);

    // A sheet whose only top-model rows are the display-only body (no exact
    // B-rep) plus section copies has no projectable source and still refuses.
    let (mut display, mut display_session) = sheet_app(vec![body_entity(
        12,
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "display-only view fixture".into(),
        },
        Vec::new(),
    )]);
    make_sheet(&mut display, &mut display_session);
    section_view(
        &mut display,
        &mut display_session,
        [0.0, 10.0],
        [40.0, 10.0],
    )
    .expect("SECTIONVIEW over the display-only body");
    new_sheet(&mut display, &mut display_session);
    let before_revision = drawing(&display).revision();
    let before_entities = drawing(&display).entities().count();
    let error = run(
        &mut display,
        &mut display_session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("a display-only body plus section copies has no top-model source");
    assert!(
        format!("{error}").contains("drawing.view_empty"),
        "refusal code unchanged: {error:?}"
    );
    let after = drawing(&display);
    assert_eq!(after.revision(), before_revision);
    assert_eq!(after.entities().count(), before_entities);
    assert!(!after.layers().any(|layer| layer.name.starts_with("VIEW_")));
}
