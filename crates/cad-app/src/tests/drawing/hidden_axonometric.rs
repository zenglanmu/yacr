//! `DRAWVIEW ISO|DIMETRIC|TRIMETRIC ... HIDDEN`: the MAKE2D HLR pass on
//! axonometric view frames (`ViewAxes` takes the `u`/`v`/depth rows of
//! `projection_rotation`), paired visible/hidden layers, DASHED linetype,
//! scale/rotate, appending/bands/limits, selection, budgets, undo/redo and
//! persistence. The historical non-HIDDEN axonometric paths stay unchanged.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer};

fn hidden_payload(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn plain_payload(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
}

fn run_hidden(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    scale: f64,
    rotate: Option<f64>,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DrawView,
        hidden_payload(direction, scale, rotate),
    )
}

fn layer_named(app: &Application, name: &str) -> bool {
    drawing(app).layers().any(|layer| layer.name == name)
}

#[test]
fn iso_hidden_creates_paired_layers_dashed_linetype_and_flat_rows() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = drawing(&app).revision();
    let layers_before = drawing(&app).layers().count();
    let outcome = run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert_eq!(drawing(&app).layers().count(), layers_before + 3);
    let hidden_diag = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.view_hidden_created")
        .unwrap_or_else(|| panic!("missing diagnostic: {:?}", outcome.diagnostics));
    assert!(hidden_diag.message.contains("DRAWVIEW ISO HIDDEN"));
    assert!(hidden_diag.message.contains("VIEW_ISO/VIEW_HIDDEN_ISO"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.view_created"),
        "the hidden view reports its own diagnostic code"
    );

    assert!(layer_named(&app, "VIEW_TOP"));
    assert!(layer_named(&app, "VIEW_ISO"));
    assert!(layer_named(&app, "VIEW_HIDDEN_ISO"));
    let visible_layer = layer_id(&app, "VIEW_ISO");
    let hidden_layer = layer_id(&app, "VIEW_HIDDEN_ISO");
    let top_layer = layer_id(&app, "VIEW_TOP");
    let dashed: Vec<&cad_db::LineType> = drawing(&app)
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(dashed.len(), 1, "the hidden view creates one DASHED row");
    assert_eq!(dashed[0].name, "DASHED");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);
    assert!(!dashed[0].complex);
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer).linetype,
        "DASHED",
        "the hidden layer references the DASHED row"
    );
    assert_eq!(
        drawing(&app).layer_attributes(visible_layer).linetype,
        "Continuous",
        "the visible layer keeps the drawing default"
    );

    let visible = layer_entities(drawing(&app), "VIEW_ISO");
    let hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_ISO");
    assert!(!visible.is_empty(), "ISO visible rows");
    assert!(!hidden.is_empty(), "ISO hidden rows");
    assert!(
        visible.len() + hidden.len() >= 13,
        "box edges plus the model line survive projection"
    );
    for (rows, layer, base_order) in [
        (&visible, visible_layer, 1000i64),
        (&hidden, hidden_layer, 900i64),
    ] {
        for (index, row) in rows.iter().enumerate() {
            let SemanticGeometry::Line { start, end } = &row.geometry else {
                panic!("expected LINE, got {:?}", row.geometry);
            };
            assert!(close(start.z, 0.0) && close(end.z, 0.0), "flat z=0");
            assert_eq!(row.layer, layer, "layer");
            assert_eq!(row.space, SpaceId::Model, "model space");
            assert_eq!(row.object.type_key, "AcDbLine", "type_key");
            assert_eq!(row.object.revision, Revision(0), "copy revision");
            assert_eq!(row.draw_order, base_order + index as i64, "draw_order");
        }
    }

    let layout = first_layout(&app);
    assert_eq!(layout.viewports.len(), 2);
    assert!(!frozen(&layout.viewports[0], top_layer));
    assert!(frozen(&layout.viewports[0], visible_layer));
    assert!(frozen(&layout.viewports[0], hidden_layer));
    assert!(frozen(&layout.viewports[1], top_layer));
    assert!(!frozen(&layout.viewports[1], visible_layer));
    assert!(!frozen(&layout.viewports[1], hidden_layer));

    // The first HIDDEN view still writes VIEW_TOP through the old exact path.
    let (mut plain_app, mut plain_session) = sheet_app(hidden_fixture());
    make_sheet(&mut plain_app, &mut plain_session);
    run(
        &mut plain_app,
        &mut plain_session,
        CommandId::DrawView,
        plain_payload("ISO", 1.0),
    )
    .expect("plain ISO");
    let top = layer_entities(drawing(&app), "VIEW_TOP");
    let plain_top = layer_entities(drawing(&plain_app), "VIEW_TOP");
    assert_eq!(top.len(), plain_top.len(), "VIEW_TOP row count");
    for (got, want) in top.iter().zip(plain_top.iter()) {
        assert_eq!(got.geometry, want.geometry, "VIEW_TOP geometry");
        assert_eq!(got.draw_order, want.draw_order, "VIEW_TOP draw_order");
        assert_eq!(got.space, want.space, "VIEW_TOP space");
        assert_eq!(
            got.object.type_key, want.object.type_key,
            "VIEW_TOP type_key"
        );
    }

    // One undo removes the whole hidden view (including DASHED); redo restores.
    let visible_count = visible.len();
    let hidden_count = hidden.len();
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!layer_named(&app, "VIEW_ISO"));
    assert!(!layer_named(&app, "VIEW_HIDDEN_ISO"));
    assert_eq!(first_layout(&app).viewports.len(), 1);
    assert!(
        drawing(&app)
            .linetypes()
            .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")),
        "one undo also removes the DASHED row"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_ISO").len(),
        visible_count
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_ISO").len(),
        hidden_count
    );
    assert_eq!(first_layout(&app).viewports.len(), 2);
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
            .count(),
        1,
        "redo restores the DASHED row"
    );
}

#[test]
fn axonometric_hidden_geometry_matches_plain_drawview_projection() {
    let fixture = vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 20.0, 30.0)),
        1,
    )];
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let (mut plain_app, mut plain_session) = sheet_app(fixture.clone());
        make_sheet(&mut plain_app, &mut plain_session);
        run(
            &mut plain_app,
            &mut plain_session,
            CommandId::DrawView,
            plain_payload(direction, 1.0),
        )
        .unwrap_or_else(|error| panic!("plain {direction}: {error}"));
        let plain_side = layer_entities(drawing(&plain_app), &format!("VIEW_{direction}"));
        assert_eq!(plain_side.len(), 1, "{direction}: plain side copy");

        let (mut app, mut session) = sheet_app(fixture.clone());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("DRAWVIEW {direction} HIDDEN")),
            "{}",
            outcome.diagnostics[0].message
        );
        let visible = layer_entities(drawing(&app), &format!("VIEW_{direction}"));
        let hidden = layer_entities(drawing(&app), &format!("VIEW_HIDDEN_{direction}"));
        assert_eq!(visible.len(), 1, "{direction}: one visible run");
        assert!(hidden.is_empty(), "{direction}: no occluders");
        let SemanticGeometry::Line { start: ps, end: pe } = &plain_side[0].geometry else {
            panic!("plain {direction} copy is a LINE");
        };
        let SemanticGeometry::Line { start: hs, end: he } = &visible[0].geometry else {
            panic!("hidden {direction} visible run is a LINE");
        };
        assert!(
            segment_close(
                (ps.x, ps.y, 0.0),
                (pe.x, pe.y, 0.0),
                (hs.x, hs.y, 0.0),
                (he.x, he.y, 0.0),
            ),
            "{direction}: HIDDEN visible run matches plain DRAWVIEW projection"
        );
        let plain_layout = first_layout(&plain_app);
        let hidden_layout = first_layout(&app);
        assert_eq!(plain_layout.viewports.len(), 2);
        assert_eq!(hidden_layout.viewports.len(), 2);
        for row in 0..4 {
            for column in 0..4 {
                assert!(
                    close(
                        plain_layout.viewports[1].model_to_paper.matrix[row][column],
                        hidden_layout.viewports[1].model_to_paper.matrix[row][column],
                    ),
                    "{direction}: side fit matrix [{row}][{column}]"
                );
            }
        }
        assert_eq!(
            clip_bounds(&plain_layout.viewports[1].clip),
            clip_bounds(&hidden_layout.viewports[1].clip),
            "{direction}: side clip"
        );
    }
}

#[test]
fn axonometric_hidden_box_bounds_follow_the_projected_corners() {
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let (mut app, mut session) = sheet_app(box_only_fixture());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
        let visible = layer_entities(drawing(&app), &format!("VIEW_{direction}"));
        let hidden = layer_entities(drawing(&app), &format!("VIEW_HIDDEN_{direction}"));
        assert!(!visible.is_empty(), "{direction}: visible box edges");
        assert!(!hidden.is_empty(), "{direction}: hidden box edges");
        let rows = pair_entities(&app, direction);
        let (min, max) = bounds_of_rows(&rows);
        let (want_min, want_max) = projected_bounds(&box_points(), direction);
        assert!(
            close(min.x, want_min.x)
                && close(min.y, want_min.y)
                && close(max.x, want_max.x)
                && close(max.y, want_max.y),
            "{direction}: box bounds got ({min:?}, {max:?}), want ({want_min:?}, {want_max:?})"
        );
    }
}

#[test]
fn iso_hidden_scale_and_rotate_transform_both_layers_and_refit() {
    let (mut base_app, mut base_session) = sheet_app(hidden_fixture());
    make_sheet(&mut base_app, &mut base_session);
    run_hidden(&mut base_app, &mut base_session, "ISO", 1.0, None).expect("ISO HIDDEN base");

    let (mut rot_app, mut rot_session) = sheet_app(hidden_fixture());
    make_sheet(&mut rot_app, &mut rot_session);
    run_hidden(&mut rot_app, &mut rot_session, "ISO", 1.0, Some(30.0))
        .expect("ISO HIDDEN ROTATE 30");
    let (mut scaled_app, mut scaled_session) = sheet_app(hidden_fixture());
    make_sheet(&mut scaled_app, &mut scaled_session);
    run_hidden(&mut scaled_app, &mut scaled_session, "ISO", 2.0, Some(30.0))
        .expect("ISO HIDDEN SCALE 2 ROTATE 30");

    let (min, max) = bounds_of_rows(&pair_entities(&base_app, "ISO"));
    let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
    let expected_center = fixture_center("ISO");
    assert!(
        close(center.0, expected_center.0) && close(center.1, expected_center.1),
        "combined pre-rotation centre: got {center:?}, want {expected_center:?}"
    );
    let layout = active_layout(&rot_session);
    let visible_layer = layer_id(&rot_app, "VIEW_ISO");
    let hidden_layer = layer_id(&rot_app, "VIEW_HIDDEN_ISO");
    assert_record(
        &rot_app,
        DocumentId(1),
        layout,
        visible_layer,
        (30.0, center),
    );
    assert!(
        !rot_app
            .drawing_view_rotations
            .contains_key(&(DocumentId(1), layout, hidden_layer)),
        "hidden layer has no rotation record"
    );

    let rotation = rotation_transform(30.0, center);
    for base_row in pair_entities(&base_app, "ISO") {
        let rotated_row = drawing(&rot_app)
            .entity(base_row.id)
            .unwrap_or_else(|| panic!("rotated row {:?}", base_row.id));
        let expected =
            cad_db::transform_geometry(&base_row.geometry, &rotation).expect("expected rotation");
        assert_eq!(
            rotated_row.geometry, expected,
            "both layers rotate about the combined centre"
        );
        let scaled_row = drawing(&scaled_app)
            .entity(base_row.id)
            .unwrap_or_else(|| panic!("scaled row {:?}", base_row.id));
        assert_eq!(
            scaled_row.geometry, rotated_row.geometry,
            "SCALE does not change the rotated copy geometry"
        );
    }
    let rotated_layout = first_layout(&rot_app);
    let scaled_layout = first_layout(&scaled_app);
    for row in 0..2 {
        assert!(
            close(
                scaled_layout.viewports[1].model_to_paper.matrix[row][row],
                rotated_layout.viewports[1].model_to_paper.matrix[row][row] / 2.0,
            ),
            "SCALE 2 halves side fit diagonal [{row}]"
        );
        for column in 0..4 {
            assert!(
                close(
                    scaled_layout.viewports[0].model_to_paper.matrix[row][column],
                    rotated_layout.viewports[0].model_to_paper.matrix[row][column],
                ),
                "top viewport is not scaled [{row}][{column}]"
            );
        }
    }
    let base_layout = first_layout(&base_app);
    for row in 0..4 {
        for column in 0..4 {
            assert!(
                close(
                    base_layout.viewports[0].model_to_paper.matrix[row][column],
                    rotated_layout.viewports[0].model_to_paper.matrix[row][column],
                ),
                "ROTATE does not change VIEW_TOP [{row}][{column}]"
            );
        }
    }
}

#[test]
fn axonometric_hidden_appends_with_plain_and_hidden_views() {
    // Plain ISO first, then FRONT HIDDEN.
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        plain_payload("ISO", 1.0),
    )
    .expect("plain ISO");
    let iso_before = layer_entities(drawing(&app), "VIEW_ISO");
    let outcome = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(outcome.diagnostics[0]
        .message
        .contains("DRAWVIEW FRONT HIDDEN"));
    assert_eq!(first_layout(&app).viewports.len(), 3);
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_ISO"),
        iso_before,
        "the old plain ISO layer stays untouched"
    );
    let top = layer_id(&app, "VIEW_TOP");
    let iso = layer_id(&app, "VIEW_ISO");
    let front = layer_id(&app, "VIEW_FRONT");
    let front_hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let layout = first_layout(&app);
    let region =
        crate::app_drawing_sheet::layout_view_region(drawing(&app), active_layout(&session));
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, (viewport, clip)) in layout.viewports.iter().zip(clips.iter()).enumerate() {
        assert_eq!(clip_bounds(&viewport.clip), *clip, "band clip {index}");
    }
    assert!(!frozen(&layout.viewports[0], top));
    assert!(frozen(&layout.viewports[0], iso));
    assert!(frozen(&layout.viewports[0], front));
    assert!(frozen(&layout.viewports[0], front_hidden));
    assert!(!frozen(&layout.viewports[1], iso));
    assert!(frozen(&layout.viewports[1], top));
    assert!(frozen(&layout.viewports[1], front));
    assert!(frozen(&layout.viewports[1], front_hidden));
    assert!(frozen(&layout.viewports[2], top));
    assert!(frozen(&layout.viewports[2], iso));
    assert!(!frozen(&layout.viewports[2], front));
    assert!(!frozen(&layout.viewports[2], front_hidden));

    // FRONT HIDDEN first, then ISO HIDDEN.
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    let front_before = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden_before = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(outcome.diagnostics[0]
        .message
        .contains("DRAWVIEW ISO HIDDEN"));
    assert!(layer_named(&app, "VIEW_HIDDEN_ISO"));
    assert_eq!(first_layout(&app).viewports.len(), 3);
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_before,
        "old front visible layer stays untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden_before,
        "old front hidden layer stays untouched"
    );
    let top = layer_id(&app, "VIEW_TOP");
    let front = layer_id(&app, "VIEW_FRONT");
    let front_hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let iso = layer_id(&app, "VIEW_ISO");
    let iso_hidden = layer_id(&app, "VIEW_HIDDEN_ISO");
    let layout = first_layout(&app);
    assert!(!frozen(&layout.viewports[0], top));
    assert!(frozen(&layout.viewports[0], iso));
    assert!(frozen(&layout.viewports[0], iso_hidden));
    assert!(!frozen(&layout.viewports[1], front));
    assert!(!frozen(&layout.viewports[1], front_hidden));
    assert!(frozen(&layout.viewports[1], iso));
    assert!(frozen(&layout.viewports[1], iso_hidden));
    assert!(frozen(&layout.viewports[2], top));
    assert!(frozen(&layout.viewports[2], front));
    assert!(frozen(&layout.viewports[2], front_hidden));
    assert!(!frozen(&layout.viewports[2], iso));
    assert!(!frozen(&layout.viewports[2], iso_hidden));
}

#[test]
fn four_side_views_with_axonometric_hidden_and_the_fifth_is_refused() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("FRONT HIDDEN");
    for direction in ["RIGHT", "ISO", "BACK"] {
        run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
    }
    assert_eq!(first_layout(&app).viewports.len(), 5, "top + four sides");
    for direction in ["FRONT", "RIGHT", "ISO", "BACK"] {
        assert!(layer_named(&app, &format!("VIEW_{direction}")));
        assert!(layer_named(&app, &format!("VIEW_HIDDEN_{direction}")));
    }
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "BOTTOM", 1.0, None)
        .expect_err("a fifth side view is refused");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    assert_zero_write(&app, revision_before, 5, layers_before);
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("a repeated axonometric direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_zero_write(&app, revision_before, 5, layers_before);
}

#[test]
fn standard_hidden_still_refused_and_unknown_keeps_unsupported() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    for rotate in [None, Some(30.0)] {
        let error = run_hidden(&mut app, &mut session, "STANDARD", 1.0, rotate)
            .expect_err("STANDARD HIDDEN stays refused");
        assert!(
            format!("{error}").contains("drawing.view_hidden"),
            "{error}"
        );
        assert_zero_write(&app, revision_before, 1, layers_before);
        assert!(app.drawing_view_rotations.is_empty());
    }
    let error = run_hidden(&mut app, &mut session, "SIDE", 1.0, None)
        .expect_err("unknown direction keeps the old unsupported code");
    assert!(
        format!("{error}").contains("drawing.view_unsupported"),
        "{error}"
    );
    assert_zero_write(&app, revision_before, 1, layers_before);
}

#[test]
fn iso_hidden_empty_and_budget_refusals_write_nothing() {
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbEntity",
        SemanticGeometry::Point(point3(1.0, 2.0, 0.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("point-only ISO HIDDEN is empty");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision_before, 1, layers_before);

    // A line along the ISO sight direction projects to one paper point and
    // yields no visible or hidden run, like the old degenerate orthographic
    // projection.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 10.0, 10.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("sight-aligned ISO HIDDEN is degenerate");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision_before, 1, layers_before);

    let many: Vec<DbEntity> = (0..=crate::app_drawing_view_hlr::MAX_HIDDEN_EDGES)
        .map(|index| {
            let x = index as f64;
            entity(
                index as u128 + 1,
                "AcDbLine",
                line_geometry((x, 0.0, 0.0), (x + 0.5, 0.0, 0.0)),
                index as i64,
            )
        })
        .collect();
    let (mut app, mut session) = sheet_app(many);
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("over-budget ISO HIDDEN is refused");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_zero_write(&app, revision_before, 1, layers_before);
}

#[test]
fn axonometric_hidden_pair_selection_maps_to_iso_viewport_and_rotation() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    let transform = viewport_transform(&app, &session, 1);
    let visible = layer_entities(drawing(&app), "VIEW_ISO");
    let hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_ISO");
    let visible_line = visible
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("visible ISO line")
        .id
        .0;
    let hidden_line = hidden
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("hidden ISO line")
        .id
        .0;

    let p0 = projected("ISO", point3(20.0, 0.0, 0.0));
    let p1 = projected("ISO", point3(30.0, 0.0, 10.0));
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&transform, point3(p0.0, p0.1, 0.0), point3(p1.0, p1.1, 0.0));
    for ids in [
        vec![visible_line],
        vec![hidden_line],
        vec![visible_line, hidden_line],
    ] {
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &ids);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .expect("DRAWMODELITEMS on the ISO HIDDEN pair");
        assert_eq!(outcome.objects.len(), 4, "one 4-row linear dimension");
        assert_eq!(entity_count(&app), before_count + 4);
        assert_eq!(revision(&app), Revision(before_revision.0 + 1));
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), "ISO HIDDEN DRAWMODELITEMS");
        assert_has_text(&written, "14.14", (tx, ty), "ISO HIDDEN DRAWMODELITEMS");
        assert_inside(&written, &transform, "ISO HIDDEN DRAWMODELITEMS");
        assert_eq!(outcome.diagnostics[0].code, "drawing.model_items");
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }

    // DRAWSMARTDIM on one copy line from either layer uses the same pair
    // viewport and measures the copy's geometry.
    for (layer_name, rows) in [("VIEW_ISO", &visible), ("VIEW_HIDDEN_ISO", &hidden)] {
        let (entity_id, expected_text) = rows
            .iter()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    let length = (end.x - start.x).hypot(end.y - start.y);
                    Some((entity.id.0, format!("{length:.2}")))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{layer_name}: line copy"));
        let before_count = entity_count(&app);
        select(&mut session, &[entity_id]);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawSmartDim,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("DRAWSMARTDIM {layer_name}: {error}"));
        assert_eq!(outcome.objects.len(), 4, "{layer_name}: dimension rows");
        assert_eq!(entity_count(&app), before_count + 4);
        let written = written_entities(&app, &outcome);
        let texts = paper_texts(&written);
        assert!(
            texts.iter().any(|text| text == &expected_text),
            "{layer_name}: expected {expected_text} in {texts:?}"
        );
        assert_inside(&written, &transform, &format!("DRAWSMARTDIM {layer_name}"));
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }

    // CENTERLINE across a parallel visible/hidden pair writes one paper LINE.
    let (visible_id, hidden_id) = parallel_pair(&visible, &hidden);
    let layout = active_layout(&session);
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    select(&mut session, &[visible_id, hidden_id]);
    let outcome = center_line(&mut app, &mut session)
        .unwrap_or_else(|error| panic!("CENTERLINE ISO HIDDEN pair: {error}"));
    assert_eq!(outcome.objects.len(), 1, "one paper LINE");
    assert_eq!(entity_count(&app), before_count + 1);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let written = written_entities(&app, &outcome);
    assert_eq!(written[0].layer, LayerId(0));
    assert_eq!(written[0].space, SpaceId::Paper(layout));
    assert_eq!(written[0].draw_order, 805);
    let SemanticGeometry::Line { start, end } = &written[0].geometry else {
        panic!("CENTERLINE writes a LINE");
    };
    assert!(close(start.z, 0.0) && close(end.z, 0.0), "paper z=0");
    assert_inside(&written, &transform, "CENTERLINE ISO HIDDEN pair");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), before_count);

    // DRAWMODELITEMS on a rotated ISO HIDDEN pair applies the visible-layer
    // record before the viewport map.
    let (mut rot_app, mut rot_session) = sheet_app(hidden_fixture());
    make_sheet(&mut rot_app, &mut rot_session);
    run_hidden(&mut rot_app, &mut rot_session, "ISO", 1.0, Some(90.0))
        .expect("ISO HIDDEN ROTATE 90");
    let center = fixture_center("ISO");
    let rot_layout = active_layout(&rot_session);
    let rot_visible = layer_id(&rot_app, "VIEW_ISO");
    assert_record(
        &rot_app,
        DocumentId(1),
        rot_layout,
        rot_visible,
        (90.0, center),
    );
    let rot_hidden_line = layer_entities(drawing(&rot_app), "VIEW_HIDDEN_ISO")
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("rotated hidden ISO line")
        .id
        .0;
    let rot_transform = viewport_transform(&rot_app, &rot_session, 1);
    let r0 = rotate_about(projected("ISO", point3(20.0, 0.0, 0.0)), 90.0, center);
    let r1 = rotate_about(projected("ISO", point3(30.0, 0.0, 10.0)), 90.0, center);
    let ((rax, ray), (rbx, rby), (rtx, rty)) = expected_dimension_line(
        &rot_transform,
        point3(r0.0, r0.1, 0.0),
        point3(r1.0, r1.1, 0.0),
    );
    select(&mut rot_session, &[rot_hidden_line]);
    let outcome = run(
        &mut rot_app,
        &mut rot_session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS on the rotated ISO HIDDEN pair");
    assert_eq!(outcome.objects.len(), 4);
    let written = written_entities(&rot_app, &outcome);
    assert_has_line(
        &written,
        (rax, ray),
        (rbx, rby),
        "rotated ISO DRAWMODELITEMS",
    );
    assert_has_text(&written, "14.14", (rtx, rty), "rotated ISO DRAWMODELITEMS");
    assert_inside(&written, &rot_transform, "rotated ISO DRAWMODELITEMS");
}

#[test]
fn iso_hidden_view_survives_snapshot_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in hidden_fixture() {
        builder.insert_entity(entity).unwrap();
    }
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().unwrap());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("drawing");
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport,
                payload: hidden_payload("ISO", 1.0, Some(90.0)),
            },
        )
        .expect("ISO HIDDEN");
    let layout = active_layout(&source.session);
    let center = fixture_center("ISO");
    let drawing_ref = source.drawing().expect("drawing");
    let visible_layer = drawing_ref
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("VIEW_ISO")
        .id;
    let hidden_layer = drawing_ref
        .layers()
        .find(|layer| layer.name == "VIEW_HIDDEN_ISO")
        .expect("VIEW_HIDDEN_ISO")
        .id;
    let visible_count = drawing_ref
        .entities()
        .filter(|entity| entity.layer == visible_layer)
        .count();
    let hidden_count = drawing_ref
        .entities()
        .filter(|entity| entity.layer == hidden_layer)
        .count();
    assert!(visible_count > 0 && hidden_count > 0);
    assert_record(
        &source.application,
        document,
        layout,
        visible_layer,
        (90.0, center),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank reopened");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("drawview-hidden-iso.ymodel".into()),
        )
        .expect("install");
    let reopened_drawing = reopened.drawing().expect("reopened drawing");
    let reopened_visible = reopened_drawing
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("reopened VIEW_ISO")
        .id;
    let reopened_hidden = reopened_drawing
        .layers()
        .find(|layer| layer.name == "VIEW_HIDDEN_ISO")
        .expect("reopened VIEW_HIDDEN_ISO")
        .id;
    assert_eq!(
        reopened_drawing
            .entities()
            .filter(|entity| entity.layer == reopened_visible)
            .count(),
        visible_count
    );
    assert_eq!(
        reopened_drawing
            .entities()
            .filter(|entity| entity.layer == reopened_hidden)
            .count(),
        hidden_count
    );
    assert_eq!(
        reopened_drawing.layer_attributes(reopened_hidden).linetype,
        "DASHED"
    );
    let reopened_layout = reopened_drawing.layout(layout).expect("reopened sheet");
    assert_eq!(reopened_layout.viewports.len(), 2);
    assert!(!frozen(&reopened_layout.viewports[0], reopened_visible));
    assert!(frozen(&reopened_layout.viewports[0], reopened_hidden));
    assert!(!frozen(&reopened_layout.viewports[1], reopened_visible));
    assert!(!frozen(&reopened_layout.viewports[1], reopened_hidden));
    assert_record(
        &reopened.application,
        reopened.document_id,
        layout,
        reopened_visible,
        (90.0, center),
    );
}
