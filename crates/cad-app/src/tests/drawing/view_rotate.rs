//! `DRAWVIEW ... ROTATE <deg>`: the requested projected copy (`VIEW_<dir>`)
//! spins in the paper plane about its own pre-rotation projected bounds
//! centre. The `VIEW_TOP` copy, the left viewport and the layer names stay
//! unchanged; the right viewport re-fits the rotated bounds and `SCALE` keeps
//! its meaning (a factor on the right viewport's paper-per-model scale).
//! `ROTATE 0` is bit-identical to an omitted rotation, and `DRAWVIEW STANDARD`
//! refuses any `ROTATE` (including zero) by `drawing.view_rotate`.

use super::view_curves_helpers::*;
use super::*;

fn drawview_rotated(direction: &str, scale: f64, rotate: Option<f64>) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate,
        hidden: false,
    })
}

fn run_drawview(
    entities: Vec<DbEntity>,
    direction: &str,
    scale: f64,
    rotate: Option<f64>,
) -> (Application, CommandOutcome) {
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview_rotated(direction, scale, rotate),
    )
    .expect("DRAWVIEW");
    (app, outcome)
}

fn point_at(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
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

fn horizontal_x_line() -> Vec<DbEntity> {
    vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        1,
    )]
}

fn box_wireframe() -> Vec<DbEntity> {
    let edges = [
        ((0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        ((100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        ((100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        ((0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        ((0.0, 0.0, 40.0), (100.0, 0.0, 40.0)),
        ((100.0, 0.0, 40.0), (100.0, 60.0, 40.0)),
        ((100.0, 60.0, 40.0), (0.0, 60.0, 40.0)),
        ((0.0, 60.0, 40.0), (0.0, 0.0, 40.0)),
        ((0.0, 0.0, 0.0), (0.0, 0.0, 40.0)),
        ((100.0, 0.0, 0.0), (100.0, 0.0, 40.0)),
        ((100.0, 60.0, 0.0), (100.0, 60.0, 40.0)),
        ((0.0, 60.0, 0.0), (0.0, 60.0, 40.0)),
    ];
    edges
        .iter()
        .enumerate()
        .map(|(index, (start, end))| {
            entity(
                index as u128 + 1,
                "AcDbLine",
                line_geometry(*start, *end),
                index as i64 + 1,
            )
        })
        .collect()
}

#[test]
fn drawview_front_rotate_90_spins_only_the_projected_copy_and_refits_the_right_viewport() {
    let (app, outcome) = run_drawview(horizontal_x_line(), "FRONT", 1.0, Some(90.0));
    assert_eq!(outcome.objects.len(), 2, "one top copy and one front copy");
    assert_eq!(outcome.diagnostics.len(), 1);
    let message = &outcome.diagnostics[0].message;
    assert_eq!(
        message,
        "DRAWVIEW: added top/front views on layers VIEW_TOP/VIEW_FRONT (2 copied rows); \
         the copies do not update with the model, and section/detail views are NOT \
         IMPLEMENTED; VIEW_FRONT rotated 90 deg about its projected bounds centre",
        "diagnostic keeps the default prefix and appends the rotation suffix"
    );

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbLine");
    assert_segment(
        &top[0].geometry,
        ((0.0, 0.0), (10.0, 0.0)),
        "VIEW_TOP keeps its coordinates",
    );

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_eq!(front[0].space, SpaceId::Model);
    // Horizontal (0,0)-(10,0): centre (5,0); +90 deg CCW about the centre gives
    // the vertical segment (5,-5)-(5,5).
    assert_segment(
        &front[0].geometry,
        ((5.0, -5.0), (5.0, 5.0)),
        "rotated VIEW_FRONT copy",
    );

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewport");
    let region = crate::app_drawing_sheet::layout_view_region(drawing_ref, layout.id);
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (left_max, right_min) = crate::app_drawing_sheet::two_band_split(region);
    assert_eq!(
        clip_bounds(&layout.viewports[0].clip),
        ((min_x, min_y), (left_max, max_y)),
        "the left band is unchanged"
    );
    assert_eq!(
        clip_bounds(&layout.viewports[1].clip),
        ((right_min, min_y), (max_x, max_y)),
        "the right band is unchanged"
    );
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point_at(5.0, -5.0),
        point_at(5.0, 5.0),
        (right_min, min_y),
        (max_x, max_y),
        1.0,
    );
    assert_same_matrix(
        layout.viewports[1].model_to_paper.matrix,
        expected.matrix,
        "the right viewport fits the rotated bounds",
    );
    assert_view_centered(
        &layout.viewports[1],
        (5.0, 0.0),
        "rotated front view centre",
    );
}

#[test]
fn drawview_rotate_zero_is_identical_to_an_omitted_rotation() {
    let entities = horizontal_x_line();
    let (default_app, default_outcome) = run_drawview(entities.clone(), "FRONT", 1.0, None);
    let (zero_app, zero_outcome) = run_drawview(entities, "FRONT", 1.0, Some(0.0));

    assert_eq!(
        default_outcome.diagnostics[0].message, zero_outcome.diagnostics[0].message,
        "ROTATE 0 keeps the exact default diagnostic"
    );
    assert!(
        !zero_outcome.diagnostics[0].message.contains("rotated"),
        "no rotation suffix for ROTATE 0"
    );
    assert_eq!(default_outcome.objects, zero_outcome.objects);

    let default_drawing = drawing(&default_app);
    let zero_drawing = drawing(&zero_app);
    for layer in ["VIEW_TOP", "VIEW_FRONT"] {
        let base = layer_entities(default_drawing, layer);
        let zero = layer_entities(zero_drawing, layer);
        assert_eq!(base.len(), zero.len(), "{layer}: copy count");
        for (base_row, zero_row) in base.iter().zip(zero.iter()) {
            assert_eq!(base_row.geometry, zero_row.geometry, "{layer}: geometry");
            assert_eq!(base_row.object.type_key, zero_row.object.type_key);
            assert_eq!(base_row.layer, zero_row.layer);
            assert_eq!(base_row.space, zero_row.space);
            assert_eq!(base_row.draw_order, zero_row.draw_order);
        }
    }
    let base_layout = default_drawing.layouts().next().expect("sheet");
    let zero_layout = zero_drawing.layouts().next().expect("sheet");
    assert_eq!(base_layout.viewports.len(), zero_layout.viewports.len());
    for (base_view, zero_view) in base_layout
        .viewports
        .iter()
        .zip(zero_layout.viewports.iter())
    {
        assert_same_matrix(
            base_view.model_to_paper.matrix,
            zero_view.model_to_paper.matrix,
            "ROTATE 0 viewport matrix",
        );
        assert_eq!(base_view.clip, zero_view.clip);
    }
}

#[test]
fn drawview_right_rotate_30_turns_a_projected_edge_on_circle_line() {
    // An XY circle seen from RIGHT projects edge-on to the line
    // (15,3)-(25,3) with bounds centre (20,3).
    let circle = entity(
        1,
        "AcDbCircle",
        circle_geometry((10.0, 20.0, 3.0), (0.0, 0.0, 1.0), 5.0),
        1,
    );
    let (app, _) = run_drawview(vec![circle.clone()], "RIGHT", 1.0, Some(30.0));
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    match &top[0].geometry {
        cad_domain::SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_eq!(center.x, 10.0, "the top circle is not rotated");
            assert_eq!(center.y, 20.0, "the top circle is not rotated");
            assert_eq!(center.z, 0.0, "the projection flattens the top circle");
            assert_eq!(normal.z, 1.0);
            assert_eq!(*radius, 5.0);
        }
        other => panic!("the top copy is not a circle: {other:?}"),
    }
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 1);
    assert_eq!(right[0].object.type_key, "AcDbLine");
    let start = rotate_about((15.0, 3.0), (20.0, 3.0), 30.0);
    let end = rotate_about((25.0, 3.0), (20.0, 3.0), 30.0);
    assert_segment(
        &right[0].geometry,
        (start, end),
        "RIGHT rotated edge-on circle",
    );
}

#[test]
fn drawview_iso_rotate_45_turns_the_projected_ellipse_and_refits_its_bounds() {
    let circle = entity(
        1,
        "AcDbCircle",
        circle_geometry((10.0, 20.0, 0.0), (0.0, 0.0, 1.0), 5.0),
        1,
    );
    let (app, _) = run_drawview(vec![circle.clone()], "ISO", 1.0, Some(45.0));
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(
        top[0].geometry, circle.geometry,
        "the top circle is not rotated"
    );

    let iso = layer_entities(drawing_ref, "VIEW_ISO");
    assert_eq!(iso.len(), 1);
    assert_eq!(iso[0].object.type_key, "AcDbEllipse");
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    let s6 = 1.0 / 6.0_f64.sqrt();
    let center = ((-s2) * 10.0 + s2 * 20.0, (-s6) * 10.0 + (-s6) * 20.0);
    // The projected ellipse's bounds centre is its own centre; +45 deg turns
    // the major axis from +paper x to (5/√2, 5/√2) and keeps ratio/start/sweep.
    assert_ellipse(
        &iso[0].geometry,
        center,
        (5.0 * s2, 5.0 * s2),
        1.0 / 3.0_f64.sqrt(),
        0.0,
        std::f64::consts::TAU,
        "ISO rotated ellipse",
    );

    let layout = drawing_ref.layouts().next().expect("sheet");
    let region = crate::app_drawing_sheet::layout_view_region(drawing_ref, layout.id);
    let ((_min_x, min_y), (max_x, max_y)) = region;
    let (_, right_min) = crate::app_drawing_sheet::two_band_split(region);
    let ratio = 1.0 / 3.0_f64.sqrt();
    let major = (5.0 * s2, 5.0 * s2);
    let half_x = major.0.hypot(major.1 * ratio);
    let half_y = major.1.hypot(major.0 * ratio);
    let expected = crate::app_drawing_view::fit_transform_scaled(
        point_at(center.0 - half_x, center.1 - half_y),
        point_at(center.0 + half_x, center.1 + half_y),
        (right_min, min_y),
        (max_x, max_y),
        1.0,
    );
    assert_same_matrix(
        layout.viewports[1].model_to_paper.matrix,
        expected.matrix,
        "the right viewport fits the rotated ellipse bounds",
    );
}

#[test]
fn drawview_front_rotate_30_turns_a_paper_plane_arc_about_its_centre() {
    // An arc lying in the FRONT paper plane (model normal -Y maps to paper +Z)
    // keeps its centre, radius and sweep; a proper in-paper rotation advances
    // the start parameter by the rotation angle.
    let arc = entity(
        1,
        "AcDbArc",
        arc_geometry(
            (10.0, 0.0, 20.0),
            (0.0, -1.0, 0.0),
            4.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        1,
    );
    let arc_fields = |rotate: Option<f64>| {
        let (app, _) = run_drawview(vec![arc.clone()], "FRONT", 1.0, rotate);
        let drawing_ref = drawing(&app);
        let rows = layer_entities(drawing_ref, "VIEW_FRONT");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].object.type_key, "AcDbArc");
        match &rows[0].geometry {
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => (*center, *normal, *radius, *start, *sweep),
            other => panic!("expected ARC, got {other:?}"),
        }
    };
    let (base_center, base_normal, base_radius, base_start, base_sweep) = arc_fields(None);
    let (center, normal, radius, start, sweep) = arc_fields(Some(30.0));
    assert!(
        close(center.x, base_center.x) && close(center.y, base_center.y) && close(center.z, 0.0),
        "rotating about the bounds centre keeps the centre: {center:?} vs {base_center:?}"
    );
    assert!(
        close(normal.x, base_normal.x)
            && close(normal.y, base_normal.y)
            && close(normal.z, base_normal.z)
            && close(radius, base_radius)
            && close(sweep, base_sweep),
        "normal/radius/sweep are preserved"
    );
    let shift = (start - base_start - 30.0_f64.to_radians()).rem_euclid(std::f64::consts::TAU);
    assert!(
        shift < 1e-9 || std::f64::consts::TAU - shift < 1e-9,
        "the start parameter advances by 30 deg (shift {shift})"
    );
}

#[test]
fn drawview_right_rotate_30_turns_every_projected_box_edge_about_the_bounds_centre() {
    let (base_app, _) = run_drawview(box_wireframe(), "RIGHT", 1.0, None);
    let (rotated_app, _) = run_drawview(box_wireframe(), "RIGHT", 1.0, Some(30.0));
    let base_drawing = drawing(&base_app);
    let rotated_drawing = drawing(&rotated_app);

    let base_top = layer_entities(base_drawing, "VIEW_TOP");
    let rotated_top = layer_entities(rotated_drawing, "VIEW_TOP");
    assert_eq!(base_top.len(), 8, "the top view skips the four Z edges");
    assert_eq!(rotated_top.len(), base_top.len());
    for (base_row, rotated_row) in base_top.iter().zip(rotated_top.iter()) {
        let base_segment = sorted_segment(&base_row.geometry);
        let rotated_segment = sorted_segment(&rotated_row.geometry);
        assert!(
            close(base_segment.0 .0, rotated_segment.0 .0)
                && close(base_segment.0 .1, rotated_segment.0 .1)
                && close(base_segment.1 .0, rotated_segment.1 .0)
                && close(base_segment.1 .1, rotated_segment.1 .1),
            "the top copies keep their coordinates"
        );
    }

    let base_front = layer_entities(base_drawing, "VIEW_RIGHT");
    let rotated_front = layer_entities(rotated_drawing, "VIEW_RIGHT");
    assert_eq!(base_front.len(), 8, "the right view skips the four X edges");
    assert_eq!(rotated_front.len(), base_front.len());
    // RIGHT projects paper x = model y (0..60), paper y = model z (0..40):
    // the pre-rotation bounds centre is (30, 20).
    for (base_row, rotated_row) in base_front.iter().zip(rotated_front.iter()) {
        let base_segment = sorted_segment(&base_row.geometry);
        let start = rotate_about(base_segment.0, (30.0, 20.0), 30.0);
        let end = rotate_about(base_segment.1, (30.0, 20.0), 30.0);
        assert_segment(&rotated_row.geometry, (start, end), "rotated box edge");
        assert_eq!(rotated_row.object.type_key, "AcDbLine");
    }
}

#[test]
fn drawview_rotate_with_scale_keeps_the_copies_and_halves_the_right_viewport_scale() {
    let (base_app, base_outcome) = run_drawview(horizontal_x_line(), "FRONT", 1.0, Some(90.0));
    let (scaled_app, scaled_outcome) = run_drawview(horizontal_x_line(), "FRONT", 2.0, Some(90.0));

    for layer in ["VIEW_TOP", "VIEW_FRONT"] {
        let base = layer_entities(drawing(&base_app), layer);
        let scaled = layer_entities(drawing(&scaled_app), layer);
        assert_eq!(base.len(), scaled.len());
        for (base_row, scaled_row) in base.iter().zip(scaled.iter()) {
            assert_eq!(
                base_row.geometry, scaled_row.geometry,
                "SCALE does not change the rotated {layer} copy"
            );
        }
    }
    assert_eq!(
        base_outcome.diagnostics[0].message, scaled_outcome.diagnostics[0].message,
        "the rotation suffix is unaffected by SCALE"
    );

    let base_layout = drawing(&base_app).layouts().next().expect("sheet");
    let scaled_layout = drawing(&scaled_app).layouts().next().expect("sheet");
    for (base_view, scaled_view) in base_layout
        .viewports
        .iter()
        .zip(scaled_layout.viewports.iter())
    {
        assert_eq!(base_view.clip, scaled_view.clip, "clip unchanged by SCALE");
    }
    let base_right = &base_layout.viewports[1].model_to_paper.matrix;
    let scaled_right = &scaled_layout.viewports[1].model_to_paper.matrix;
    assert!(
        close(scaled_right[0][0], base_right[0][0] * 0.5)
            && close(scaled_right[1][1], base_right[1][1] * 0.5),
        "SCALE 2 halves the stored paper→model diagonal of the right viewport"
    );
    let base_left = &base_layout.viewports[0].model_to_paper.matrix;
    let scaled_left = &scaled_layout.viewports[0].model_to_paper.matrix;
    assert_same_matrix(
        *base_left,
        *scaled_left,
        "the left (top) viewport ignores SCALE and ROTATE",
    );
}

#[test]
fn drawview_standard_refuses_rotate_without_writing() {
    for rotate in [Some(30.0), Some(0.0)] {
        let (mut app, mut session) = sheet_app(horizontal_x_line());
        make_sheet(&mut app, &mut session);
        let before = drawing(&app).clone();
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_rotated("STANDARD", 1.0, rotate),
        )
        .expect_err("DRAWVIEW STANDARD does not take ROTATE");
        let text = format!("{error}");
        assert!(
            text.contains(
                "drawing.view_rotate: DRAWVIEW STANDARD does not take ROTATE; \
                 rotate one projected view instead"
            ),
            "rotate {rotate:?}: {text}"
        );
        let after = drawing(&app);
        assert_eq!(
            after.revision(),
            before.revision(),
            "refusal writes nothing"
        );
        assert_eq!(after.entities().count(), before.entities().count());
        assert_eq!(after.layers().count(), before.layers().count());
        assert_eq!(
            after.layouts().next().expect("sheet").viewports.len(),
            1,
            "the refused STANDARD adds no viewport"
        );
    }
}

#[test]
fn drawview_non_finite_rotate_is_refused_without_writing() {
    for (rotate, label) in [
        (f64::NAN, "NaN"),
        (f64::INFINITY, "inf"),
        (f64::NEG_INFINITY, "-inf"),
    ] {
        let (mut app, mut session) = sheet_app(horizontal_x_line());
        make_sheet(&mut app, &mut session);
        let before = drawing(&app).clone();
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_rotated("FRONT", 1.0, Some(rotate)),
        )
        .expect_err("a non-finite rotation is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawing.view_rotate")
                && text.contains("the view rotation must be a finite number of degrees")
                && text.contains(&format!("got {label}")),
            "{label}: {text}"
        );
        let after = drawing(&app);
        assert_eq!(
            after.revision(),
            before.revision(),
            "refusal writes nothing"
        );
        assert_eq!(after.entities().count(), before.entities().count());
        assert_eq!(after.layers().count(), before.layers().count());
        assert_eq!(
            after.layouts().next().expect("sheet").viewports.len(),
            1,
            "the refused rotation adds no viewport"
        );
    }
}
