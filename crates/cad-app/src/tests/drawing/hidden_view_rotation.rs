//! `DRAWVIEW <orthographic> ... HIDDEN ROTATE <deg>`: both the visible
//! (`VIEW_<dir>`) and hidden (`VIEW_HIDDEN_<dir>`) copy layers spin about the
//! centre of their combined pre-rotation projected bounds. The pair keeps its
//! layer/space/id/draw_order/type_key (and the hidden layer's `DASHED`
//! reference), the side viewport re-fits the combined rotated bounds, `VIEW_TOP`
//! stays put, and the rotation record is keyed by the visible layer so
//! `DRAWMODELITEMS` applies it for a selection on either layer or across the
//! pair. `ROTATE 0` matches an omitted rotation and records nothing; the
//! existing plain `DRAWVIEW ... ROTATE` paths stay byte-for-byte untouched.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

fn hidden_rotated_input(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: true,
    })
}

fn run_hidden_rotated(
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
        hidden_rotated_input(direction, scale, rotate),
    )
}

fn rotate_about(point: (f64, f64), center: (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    (
        center.0 + cos * dx - sin * dy,
        center.1 + sin * dx + cos * dy,
    )
}

fn rotated_segment(
    entity: &DbEntity,
    center: (f64, f64),
    degrees: f64,
) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("expected a LINE copy, got {:?}", entity.geometry);
    };
    (
        rotate_about((start.x, start.y), center, degrees),
        rotate_about((end.x, end.y), center, degrees),
    )
}

fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
}

fn assert_same_matrix(matrix: [[f64; 4]; 4], expected: [[f64; 4]; 4], what: &str) {
    for (row, expected_row) in matrix.iter().zip(expected.iter()) {
        for (column, (got, want)) in row.iter().zip(expected_row.iter()).enumerate() {
            assert!(
                close(*got, *want),
                "{what}: column {column} got {got} vs {want}"
            );
        }
    }
}

fn has_layer(app: &Application, name: &str) -> bool {
    drawing(app).layers().any(|layer| layer.name == name)
}

fn frozen(viewport: &cad_db::PaperViewport, layer: LayerId) -> bool {
    viewport
        .layer_overrides
        .get(&layer)
        .copied()
        .unwrap_or(false)
}

/// The combined paper-plane bounds of one hidden pair or a single copy layer.
fn combined_bounds(app: &Application, names: &[&str]) -> (Point3, Point3) {
    let mut entities = Vec::new();
    for name in names {
        entities.extend(layer_entities(drawing(app), name));
    }
    crate::app_drawing_view::bounds_of(&entities).expect("copy bounds")
}

fn rotated_bounds(
    entities: &[DbEntity],
    center: (f64, f64),
    degrees: f64,
) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut include = |point: (f64, f64)| {
        min.0 = min.0.min(point.0);
        min.1 = min.1.min(point.1);
        max.0 = max.0.max(point.0);
        max.1 = max.1.max(point.1);
    };
    for entity in entities {
        let (a, b) = rotated_segment(entity, center, degrees);
        include(a);
        include(b);
    }
    (min, max)
}

fn assert_pair_rotated(
    reference: &[DbEntity],
    rotated: &[DbEntity],
    center: (f64, f64),
    degrees: f64,
    what: &str,
) {
    assert_eq!(rotated.len(), reference.len(), "{what}: row count");
    for (want, have) in reference.iter().zip(rotated.iter()) {
        assert_eq!(have.id, want.id, "{what}: id");
        assert_eq!(have.object.id, want.object.id, "{what}: object id");
        assert_eq!(have.layer, want.layer, "{what}: layer");
        assert_eq!(have.space, want.space, "{what}: space");
        assert_eq!(have.draw_order, want.draw_order, "{what}: draw_order");
        assert_eq!(
            have.object.type_key, want.object.type_key,
            "{what}: type_key"
        );
        let expected = rotated_segment(want, center, degrees);
        assert_segment(&have.geometry, expected, what);
    }
}

fn make_hidden_rotation_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    (app, session)
}

#[test]
fn hidden_front_rotate_90_spins_both_layers_about_combined_bounds_and_refits_the_viewport() {
    let (mut ref_app, mut ref_session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut ref_app, &mut ref_session, "FRONT", 1.0, None)
        .expect("reference hidden FRONT");
    let ref_visible = layer_entities(drawing(&ref_app), "VIEW_FRONT");
    let ref_hidden = layer_entities(drawing(&ref_app), "VIEW_HIDDEN_FRONT");
    assert_eq!(ref_visible.len(), 5, "box visible runs + model line");
    assert_eq!(ref_hidden.len(), 4, "box hidden runs");
    let mut ref_all = ref_visible.clone();
    ref_all.extend(ref_hidden.clone());
    let (min, max) =
        crate::app_drawing_view::bounds_of(&ref_all).expect("combined pre-rotation bounds");
    let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
    assert_eq!(center, (15.0, 5.0), "combined visible+hidden centre");
    let degrees = 90.0;
    let rotated = rotated_bounds(&ref_all, center, degrees);

    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let before_revision = revision(&app);
    let outcome = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(degrees))
        .expect("FRONT HIDDEN ROTATE 90");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert!(
        outcome.diagnostics[0].message.contains(
            "DRAWVIEW FRONT HIDDEN: added top/hidden-line views on layers \
             VIEW_TOP/VIEW_FRONT/VIEW_HIDDEN_FRONT (5 visible + 4 hidden rows"
        ),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(
        outcome.diagnostics[0].message.contains(
            "; VIEW_FRONT/VIEW_HIDDEN_FRONT rotated 90 deg about their combined projected \
             bounds centre"
        ),
        "{}",
        outcome.diagnostics[0].message
    );

    assert_eq!(
        layer_entities(drawing(&app), "VIEW_TOP"),
        layer_entities(drawing(&ref_app), "VIEW_TOP"),
        "VIEW_TOP copies are not rotated"
    );
    assert_pair_rotated(
        &ref_visible,
        &layer_entities(drawing(&app), "VIEW_FRONT"),
        center,
        degrees,
        "VIEW_FRONT",
    );
    assert_pair_rotated(
        &ref_hidden,
        &layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        center,
        degrees,
        "VIEW_HIDDEN_FRONT",
    );
    let hidden_layer_id = layer_id(&app, "VIEW_HIDDEN_FRONT");
    assert_eq!(
        drawing(&app).layer_attributes(hidden_layer_id).linetype,
        "DASHED",
        "hidden layer keeps its DASHED reference"
    );
    assert_eq!(
        drawing(&app)
            .linetypes()
            .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
            .count(),
        1
    );

    let layout_id = active_layout(&session);
    let visible_layer_id = layer_id(&app, "VIEW_FRONT");
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, visible_layer_id))
            .copied(),
        Some((degrees, center)),
        "record keyed by the visible layer with the combined centre"
    );
    assert!(
        !app.drawing_view_rotations
            .contains_key(&(DocumentId(1), layout_id, hidden_layer_id)),
        "the hidden layer never carries a separate record"
    );
    assert_eq!(app.drawing_view_rotations.len(), 1);

    let sheet = drawing(&app).layout(layout_id).expect("sheet").clone();
    assert_eq!(sheet.viewports.len(), 2);
    let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((min_x, min_y), (left_max, max_y)),
        "left band unchanged"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, min_y), (max_x, max_y)),
        "right band unchanged"
    );
    let ref_sheet = drawing(&ref_app)
        .layout(layout_id)
        .expect("reference sheet");
    assert_same_matrix(
        sheet.viewports[0].model_to_paper.matrix,
        ref_sheet.viewports[0].model_to_paper.matrix,
        "top viewport ignores ROTATE",
    );
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point3(rotated.0 .0, rotated.0 .1, 0.0),
        point3(rotated.1 .0, rotated.1 .1, 0.0),
        (right_min, min_y),
        (max_x, max_y),
        1.0,
    );
    assert_same_matrix(
        sheet.viewports[1].model_to_paper.matrix,
        expected.matrix,
        "side viewport fits the combined rotated bounds",
    );
    let transform = viewport_transform(&app, &session, 1);
    let ([px0, py0], [px1, py1]) = transform.paper_bounds();
    for name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        for entity in layer_entities(drawing(&app), name) {
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                panic!("{name}: expected LINE");
            };
            for point in [start, end] {
                let paper = transform.model_to_paper(point3(point.x, point.y, 0.0));
                assert!(
                    paper.x >= px0 - 1e-6
                        && paper.x <= px1 + 1e-6
                        && paper.y >= py0 - 1e-6
                        && paper.y <= py1 + 1e-6,
                    "{name}: rotated copy point {paper:?} outside clip"
                );
            }
        }
    }

    // One undo removes the whole hidden view and redo restores it exactly.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!has_layer(&app, "VIEW_FRONT"));
    assert!(!has_layer(&app, "VIEW_HIDDEN_FRONT"));
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet after undo")
            .viewports
            .len(),
        1
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(layer_entities(drawing(&app), "VIEW_FRONT").len(), 5);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT").len(), 4);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet after redo")
            .viewports
            .len(),
        2
    );
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, visible_layer_id))
            .copied(),
        Some((degrees, center)),
        "redo restores the view under the same keyed record"
    );
}

#[test]
fn hidden_rotate_30_and_45_transform_every_pair_copy_exactly() {
    for (direction, degrees, expected_center) in
        [("FRONT", 30.0, (15.0, 5.0)), ("RIGHT", 45.0, (5.0, 5.0))]
    {
        let (mut ref_app, mut ref_session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut ref_app, &mut ref_session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} reference: {error}"));
        let visible_name = format!("VIEW_{direction}");
        let hidden_name = format!("VIEW_HIDDEN_{direction}");
        let ref_visible = layer_entities(drawing(&ref_app), &visible_name);
        let ref_hidden = layer_entities(drawing(&ref_app), &hidden_name);
        let mut ref_all = ref_visible.clone();
        ref_all.extend(ref_hidden.clone());
        let (min, max) =
            crate::app_drawing_view::bounds_of(&ref_all).expect("combined pre-rotation bounds");
        let center = ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
        assert_eq!(center, expected_center, "{direction}: combined centre");
        let rotated = rotated_bounds(&ref_all, center, degrees);

        let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut app, &mut session, direction, 1.0, Some(degrees))
            .unwrap_or_else(|error| panic!("{direction} ROTATE {degrees}: {error}"));
        assert_pair_rotated(
            &ref_visible,
            &layer_entities(drawing(&app), &visible_name),
            center,
            degrees,
            &visible_name,
        );
        assert_pair_rotated(
            &ref_hidden,
            &layer_entities(drawing(&app), &hidden_name),
            center,
            degrees,
            &hidden_name,
        );
        let layout_id = active_layout(&session);
        let visible_layer_id = layer_id(&app, &visible_name);
        assert_eq!(
            app.drawing_view_rotations
                .get(&(DocumentId(1), layout_id, visible_layer_id))
                .copied(),
            Some((degrees, center)),
            "{direction}: record"
        );
        let sheet = drawing(&app).layout(layout_id).expect("sheet");
        let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
        let ((_min_x, min_y), (max_x, max_y)) = region;
        let (_left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
        let expected = crate::app_drawing_view::fit_transform_scaled(
            point3(rotated.0 .0, rotated.0 .1, 0.0),
            point3(rotated.1 .0, rotated.1 .1, 0.0),
            (right_min, min_y),
            (max_x, max_y),
            1.0,
        );
        assert_same_matrix(
            sheet.viewports[1].model_to_paper.matrix,
            expected.matrix,
            &format!("{direction}: side viewport fit"),
        );
        assert_eq!(
            clip_bounds(&sheet.viewports[1].clip),
            ((right_min, min_y), (max_x, max_y)),
            "{direction}: right clip"
        );
        assert_eq!(
            layer_entities(drawing(&app), "VIEW_TOP"),
            layer_entities(drawing(&ref_app), "VIEW_TOP"),
            "{direction}: VIEW_TOP unchanged"
        );
    }
}

#[test]
fn hidden_rotate_with_scale_keeps_the_copies_and_scales_only_the_side_viewport() {
    let (mut app1, mut session1) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app1, &mut session1, "FRONT", 1.0, Some(30.0))
        .expect("FRONT HIDDEN SCALE 1 ROTATE 30");
    let (mut app2, mut session2) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app2, &mut session2, "FRONT", 2.0, Some(30.0))
        .expect("FRONT HIDDEN SCALE 2 ROTATE 30");

    for name in ["VIEW_TOP", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        assert_eq!(
            layer_entities(drawing(&app1), name),
            layer_entities(drawing(&app2), name),
            "{name}: SCALE never changes the copy rows"
        );
    }
    let layout1 = active_layout(&session1);
    let layout2 = active_layout(&session2);
    assert_eq!(
        app1.drawing_view_rotations
            .get(&(DocumentId(1), layout1, layer_id(&app1, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0)))
    );
    assert_eq!(
        app2.drawing_view_rotations
            .get(&(DocumentId(1), layout2, layer_id(&app2, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0))),
        "SCALE does not change the recorded pre-rotation centre"
    );
    let sheet1 = drawing(&app1).layout(layout1).expect("sheet1");
    let sheet2 = drawing(&app2).layout(layout2).expect("sheet2");
    assert!(
        close(
            sheet2.viewports[1].model_to_paper.matrix[0][0],
            sheet1.viewports[1].model_to_paper.matrix[0][0] / 2.0
        ) && close(
            sheet2.viewports[1].model_to_paper.matrix[1][1],
            sheet1.viewports[1].model_to_paper.matrix[1][1] / 2.0
        ),
        "SCALE 2 halves both axes of the rotated side viewport"
    );
    assert_same_matrix(
        sheet1.viewports[0].model_to_paper.matrix,
        sheet2.viewports[0].model_to_paper.matrix,
        "the top viewport ignores SCALE and ROTATE",
    );
}

#[test]
fn hidden_rotate_zero_is_identical_to_an_omitted_rotation() {
    let (mut default_app, mut default_session) = make_hidden_rotation_app(hidden_fixture());
    let default_outcome =
        run_hidden_rotated(&mut default_app, &mut default_session, "FRONT", 1.0, None)
            .expect("omitted rotation");
    let (mut zero_app, mut zero_session) = make_hidden_rotation_app(hidden_fixture());
    let zero_outcome =
        run_hidden_rotated(&mut zero_app, &mut zero_session, "FRONT", 1.0, Some(0.0))
            .expect("ROTATE 0");
    assert_eq!(
        default_outcome.diagnostics[0].message, zero_outcome.diagnostics[0].message,
        "ROTATE 0 keeps the exact untouched HIDDEN diagnostic"
    );
    assert_eq!(
        default_outcome.diagnostics[0].code,
        "drawing.view_hidden_created"
    );
    assert!(
        !zero_outcome.diagnostics[0].message.contains("rotated"),
        "no rotation suffix for ROTATE 0"
    );
    assert_eq!(default_outcome.objects, zero_outcome.objects);
    for name in ["VIEW_TOP", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        assert_eq!(
            layer_entities(drawing(&default_app), name),
            layer_entities(drawing(&zero_app), name),
            "{name}: geometry and row identity"
        );
    }
    let default_layout = active_layout(&default_session);
    let zero_layout = active_layout(&zero_session);
    let default_sheet = drawing(&default_app).layout(default_layout).expect("sheet");
    let zero_sheet = drawing(&zero_app).layout(zero_layout).expect("sheet");
    assert_eq!(default_sheet.viewports.len(), zero_sheet.viewports.len());
    for (base, zero) in default_sheet
        .viewports
        .iter()
        .zip(zero_sheet.viewports.iter())
    {
        assert_same_matrix(
            base.model_to_paper.matrix,
            zero.model_to_paper.matrix,
            "ROTATE 0 matrix",
        );
        assert_eq!(base.clip, zero.clip);
    }
    for (app, session, what) in [
        (&default_app, &default_session, "omitted"),
        (&zero_app, &zero_session, "ROTATE 0"),
    ] {
        let layout = active_layout(session);
        for name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
            assert!(
                !app.drawing_view_rotations.contains_key(&(
                    DocumentId(1),
                    layout,
                    layer_id(app, name)
                )),
                "{what}: {name} has no record"
            );
        }
        assert!(app.drawing_view_rotations.is_empty(), "{what}: no records");
    }
}

#[test]
fn hidden_rotated_model_items_project_through_the_visible_layer_record() {
    let degrees = 90.0;
    let center = (15.0, 5.0);
    let rotated_start = rotate_about((20.0, 0.0), center, degrees);
    let rotated_end = rotate_about((30.0, 10.0), center, degrees);

    for (layers, what) in [
        (&["VIEW_FRONT"][..], "visible layer"),
        (&["VIEW_HIDDEN_FRONT"][..], "hidden layer"),
        (
            &["VIEW_FRONT", "VIEW_HIDDEN_FRONT"][..],
            "both paired layers",
        ),
    ] {
        let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(degrees))
            .expect("FRONT HIDDEN ROTATE 90");
        let mut ids = Vec::new();
        for name in layers {
            let entity = layer_entities(drawing(&app), name)
                .into_iter()
                .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
                .unwrap_or_else(|| panic!("{what}: {name} has no LINE copy"));
            ids.push(entity.id.0);
        }
        let transform = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
            &transform,
            point3(rotated_start.0, rotated_start.1, 0.0),
            point3(rotated_end.0, rotated_end.1, 0.0),
        );
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &ids);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("DRAWMODELITEMS {what}: {error}"));
        assert_eq!(outcome.objects.len(), 4, "{what}: one linear dimension");
        assert_eq!(entity_count(&app), before_count + 4, "{what}");
        assert_eq!(revision(&app), Revision(before_revision.0 + 1), "{what}");
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), what);
        assert_has_text(&written, "14.14", (tx, ty), what);
        assert_inside(&written, &transform, what);
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!(diagnostic.code, "drawing.model_items", "{what}");
        assert!(
            diagnostic.message.contains("wrote 1 linear dimension(s)"),
            "{what}: {}",
            diagnostic.message
        );
        // The true model length stays 14.14: only the placement rotates.
        let unrotated_transform = {
            let (mut plain_app, mut plain_session) = make_hidden_rotation_app(hidden_fixture());
            run_hidden_rotated(&mut plain_app, &mut plain_session, "FRONT", 1.0, None)
                .expect("plain hidden FRONT");
            let plain_transform = viewport_transform(&plain_app, &plain_session, 1);
            let ((ux, uy), (vx, vy), _) = expected_dimension_line(
                &plain_transform,
                point3(20.0, 0.0, 0.0),
                point3(30.0, 10.0, 0.0),
            );
            (ux, uy, vx, vy)
        };
        assert!(
            !(close(ax, unrotated_transform.0)
                && close(ay, unrotated_transform.1)
                && close(bx, unrotated_transform.2)
                && close(by, unrotated_transform.3)),
            "{what}: the dimension lands on the rotated copy, not the old projection"
        );
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo model items");
        assert_eq!(entity_count(&app), before_count, "{what}: one undo step");
        run(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo model items");
        assert_eq!(entity_count(&app), before_count + 4, "{what}: redo");
    }
}

#[test]
fn centerline_on_rotated_hidden_pair_copies_still_maps_the_pair_viewport() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(90.0))
        .expect("FRONT HIDDEN ROTATE 90");
    // The FRONT box square (0..10)^2 rotates about (15,5) to x 10..20,
    // y -10..0. Select one visible and one hidden horizontal edge at y=0 and
    // y=-10; the centerline is the y=-5 mid line between x=10 and x=20.
    let visible_line = copy_line_id(&app, "VIEW_FRONT", (20.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let hidden_line = copy_line_id(
        &app,
        "VIEW_HIDDEN_FRONT",
        (10.0, -10.0, 0.0),
        (20.0, -10.0, 0.0),
    );
    let transform = viewport_transform(&app, &session, 1);
    let start = transform.model_to_paper(point3(10.0, -5.0, 0.0));
    let end = transform.model_to_paper(point3(20.0, -5.0, 0.0));
    let layout = active_layout(&session);
    let before_count = entity_count(&app);
    select(&mut session, &[visible_line, hidden_line]);
    let outcome = center_line(&mut app, &mut session)
        .unwrap_or_else(|error| panic!("CENTERLINE on rotated hidden pair: {error}"));
    assert_eq!(outcome.objects.len(), 1, "one paper centerline");
    assert_eq!(entity_count(&app), before_count + 1);
    let written = written_entities(&app, &outcome);
    assert_eq!(written[0].layer, LayerId(0));
    assert_eq!(written[0].space, SpaceId::Paper(layout));
    assert_eq!(written[0].draw_order, 805);
    assert_has_line(
        &written,
        (start.x, start.y),
        (end.x, end.y),
        "rotated hidden pair centerline",
    );
}

#[test]
fn appending_a_second_rotated_hidden_view_keeps_earlier_geometry_and_refits_every_band() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect("FRONT HIDDEN ROTATE 30");
    let front_visible = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run_hidden_rotated(&mut app, &mut session, "RIGHT", 1.0, Some(45.0))
        .expect("RIGHT HIDDEN ROTATE 45");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_visible,
        "the earlier rotated visible layer is untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden,
        "the earlier rotated hidden layer is untouched"
    );
    let layout_id = active_layout(&session);
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0)))
    );
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_RIGHT")))
            .copied(),
        Some((45.0, (5.0, 5.0)))
    );
    assert_eq!(app.drawing_view_rotations.len(), 2);
    let sheet = drawing(&app).layout(layout_id).expect("sheet").clone();
    assert_eq!(sheet.viewports.len(), 3);
    let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, viewport) in sheet.viewports.iter().enumerate() {
        assert_eq!(clip_bounds(&viewport.clip), clips[index], "band {index}");
    }
    let expected = [
        ("VIEW_TOP", vec!["VIEW_TOP"]),
        ("VIEW_FRONT", vec!["VIEW_FRONT", "VIEW_HIDDEN_FRONT"]),
        ("VIEW_RIGHT", vec!["VIEW_RIGHT", "VIEW_HIDDEN_RIGHT"]),
    ];
    for (index, (what, names)) in expected.into_iter().enumerate() {
        let (min, max) = combined_bounds(&app, &names);
        let fit = crate::app_drawing_view::fit_transform_scaled(
            min,
            max,
            clips[index].0,
            clips[index].1,
            1.0,
        );
        assert_same_matrix(
            sheet.viewports[index].model_to_paper.matrix,
            fit.matrix,
            &format!("refit {what}"),
        );
    }
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    let front_hidden_id = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let right_id = layer_id(&app, "VIEW_RIGHT");
    let right_hidden_id = layer_id(&app, "VIEW_HIDDEN_RIGHT");
    assert!(!frozen(&sheet.viewports[0], top_id));
    assert!(frozen(&sheet.viewports[0], front_id));
    assert!(frozen(&sheet.viewports[0], right_id));
    assert!(!frozen(&sheet.viewports[1], front_id));
    assert!(!frozen(&sheet.viewports[1], front_hidden_id));
    assert!(frozen(&sheet.viewports[1], right_id));
    assert!(!frozen(&sheet.viewports[2], right_id));
    assert!(!frozen(&sheet.viewports[2], right_hidden_id));
    assert!(frozen(&sheet.viewports[2], front_id));
    assert!(frozen(&sheet.viewports[2], top_id));
}

#[test]
fn plain_and_hidden_views_append_each_other_without_losing_rotations() {
    // Rotated HIDDEN first, then a plain DRAWVIEW: the plain path keeps its
    // old layer/diagnostic and the persisted rotation record drives the refit
    // of the earlier rotated pair.
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(90.0))
        .expect("FRONT HIDDEN ROTATE 90");
    let front_visible = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("RIGHT"),
    )
    .expect("plain RIGHT after rotated HIDDEN FRONT");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(outcome.diagnostics[0].message.contains("VIEW_RIGHT"));
    assert!(!has_layer(&app, "VIEW_HIDDEN_RIGHT"));
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_visible,
        "rotated visible layer untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden,
        "rotated hidden layer untouched"
    );
    let layout_id = active_layout(&session);
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_FRONT")))
            .copied(),
        Some((90.0, (15.0, 5.0)))
    );
    assert!(
        !app.drawing_view_rotations.contains_key(&(
            DocumentId(1),
            layout_id,
            layer_id(&app, "VIEW_RIGHT")
        )),
        "a plain appended view has no rotation record"
    );

    // Plain view first, then a rotated HIDDEN append: the plain layer and its
    // viewport semantics stay, and the new pair records its own centre.
    let (mut app2, mut session2) = make_hidden_rotation_app(hidden_fixture());
    run(
        &mut app2,
        &mut session2,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("plain FRONT");
    let plain_front = layer_entities(drawing(&app2), "VIEW_FRONT");
    let outcome = run_hidden_rotated(&mut app2, &mut session2, "RIGHT", 1.0, Some(45.0))
        .expect("RIGHT HIDDEN ROTATE 45 after plain FRONT");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert_eq!(
        layer_entities(drawing(&app2), "VIEW_FRONT"),
        plain_front,
        "the plain view copies are untouched"
    );
    let layout2 = active_layout(&session2);
    assert_eq!(
        app2.drawing_view_rotations
            .get(&(DocumentId(1), layout2, layer_id(&app2, "VIEW_RIGHT")))
            .copied(),
        Some((45.0, (5.0, 5.0)))
    );
    assert_eq!(
        drawing(&app2)
            .layout(layout2)
            .expect("sheet")
            .viewports
            .len(),
        3
    );
    assert!(has_layer(&app2, "VIEW_HIDDEN_RIGHT"));
}

#[test]
fn four_rotated_hidden_side_views_fit_and_the_fifth_is_refused() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let cases = [
        ("FRONT", 10.0, (15.0, 5.0)),
        ("RIGHT", 20.0, (5.0, 5.0)),
        ("BACK", 30.0, (-15.0, 5.0)),
        ("LEFT", 40.0, (-5.0, 5.0)),
    ];
    for (direction, degrees, expected_center) in cases {
        run_hidden_rotated(&mut app, &mut session, direction, 1.0, Some(degrees))
            .unwrap_or_else(|error| panic!("{direction} HIDDEN ROTATE {degrees}: {error}"));
        let layout_id = active_layout(&session);
        assert_eq!(
            app.drawing_view_rotations
                .get(&(
                    DocumentId(1),
                    layout_id,
                    layer_id(&app, &format!("VIEW_{direction}"))
                ))
                .copied(),
            Some((degrees, expected_center)),
            "{direction}: record centre"
        );
    }
    let layout_id = active_layout(&session);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5,
        "top + four rotated hidden side views"
    );
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "BOTTOM", 1.0, Some(50.0))
        .expect_err("a fifth side view is refused");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(60.0))
        .expect_err("a repeated direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
}

#[test]
fn hidden_rotate_refusals_and_invalid_angles_leave_no_write() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let layout = active_layout(&session);
    let check_zero_write = |app: &Application, what: &str| {
        assert!(app.drawing_view_rotations.is_empty(), "{what}: no record");
        assert_eq!(
            drawing(app).layout(layout).expect("sheet").viewports.len(),
            1,
            "{what}: viewport count"
        );
    };
    for direction in ["STANDARD", "ISO", "DIMETRIC", "TRIMETRIC"] {
        for rotate in [None, Some(30.0)] {
            let revision_before = revision(&app);
            let layers_before = drawing(&app).layers().count();
            let error = run_hidden_rotated(&mut app, &mut session, direction, 1.0, rotate)
                .expect_err("non-orthographic HIDDEN is refused");
            assert!(
                format!("{error}").contains("drawing.view_hidden"),
                "{direction} hidden rotate {rotate:?}: {error}"
            );
            assert_eq!(revision(&app), revision_before);
            assert_eq!(drawing(&app).layers().count(), layers_before);
            check_zero_write(&app, &format!("{direction} {rotate:?}"));
        }
    }
    let revision_before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "STANDARD".into(),
            scale: 1.0,
            rotate: Some(0.0),
            hidden: false,
        }),
    )
    .expect_err("STANDARD still refuses ROTATE 0");
    assert!(
        format!("{error}").contains("drawing.view_rotate"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
    for rotate in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(rotate))
            .expect_err("non-finite HIDDEN ROTATE is refused");
        assert!(
            format!("{error}").contains("drawing.view_rotate"),
            "{error}"
        );
        assert_eq!(revision(&app), revision_before);
    }
    let error = run_hidden_rotated(&mut app, &mut session, "SIDE", 1.0, Some(30.0))
        .expect_err("unknown direction keeps the old unsupported code");
    assert!(
        format!("{error}").contains("drawing.view_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
    check_zero_write(&app, "refusals");
}

#[test]
fn hidden_rotate_keeps_hlr_budget_and_empty_refusals_before_rotation() {
    let (mut app, mut session) = make_hidden_rotation_app(vec![entity(
        1,
        "AcDbEntity",
        SemanticGeometry::Point(point3(1.0, 2.0, 0.0)),
        1,
    )]);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect_err("point-only HIDDEN view stays empty");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert!(app.drawing_view_rotations.is_empty());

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
    let (mut app, mut session) = make_hidden_rotation_app(many);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect_err("over-budget HIDDEN ROTATE is refused");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert!(app.drawing_view_rotations.is_empty());
}
