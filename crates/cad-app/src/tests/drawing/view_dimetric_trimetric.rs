//! `DRAWVIEW DIMETRIC` / `DRAWVIEW TRIMETRIC`: the two other orthogonal
//! axonometric views. Both use the shared `up = +Z` construction:
//!
//! * `DIMETRIC`: sight `(1, 1, 0.5)` normalised to `(2/3, 2/3, 1/3)`;
//!   paper x = `(-x + y)/√2`, paper y = `(-x - y + 4z)/(3√2)`. The model X
//!   and Y axes both project to `√5/3`, Z to `2√2/3` (two equal axes).
//! * `TRIMETRIC`: sight `(1, 0.75, 0.5)` normalised to `(4, 3, 2)/√29`;
//!   paper x = `(-3x + 4y)/5`, paper y = `(-8x - 6y + 25z)/(5√29)`. The
//!   model X/Y/Z axes project to `√(13/29)`, `√(20/29)` and `5/√29` (all
//!   different). Model +Z points up on the paper in both views.
//!
//! The views reuse every other `DRAWVIEW` rule: `VIEW_TOP` plus
//! `VIEW_DIMETRIC`/`VIEW_TRIMETRIC` copies, the right-band second viewport,
//! exact projection of circles/arcs to ellipses/elliptical arcs, exact
//! `Body3d` B-rep edges, static copies and the `drawing.view_created`
//! diagnostic.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;

fn dimetric_s2() -> f64 {
    std::f64::consts::FRAC_1_SQRT_2
}

/// The model→paper image of one model point under the `DIMETRIC` rotation.
fn dimetric_paper(x: f64, y: f64, z: f64) -> (f64, f64) {
    let s2 = dimetric_s2();
    let t = 1.0 / (3.0 * 2.0_f64.sqrt());
    ((-x + y) * s2, (-x - y + 4.0 * z) * t)
}

/// The model→paper image of one model point under the `TRIMETRIC` rotation.
fn trimetric_paper(x: f64, y: f64, z: f64) -> (f64, f64) {
    let s29 = 29.0_f64.sqrt();
    (
        (-3.0 * x + 4.0 * y) / 5.0,
        (-8.0 * x - 6.0 * y + 25.0 * z) / (5.0 * s29),
    )
}

fn sorted_pair(a: (f64, f64), b: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let mut points = [a, b];
    points.sort_by(|left, right| {
        left.0
            .partial_cmp(&right.0)
            .unwrap()
            .then(left.1.partial_cmp(&right.1).unwrap())
    });
    (points[0], points[1])
}

fn assert_has_segment(rows: &[DbEntity], want: ((f64, f64), (f64, f64)), what: &str) {
    let want = sorted_pair(want.0, want.1);
    let found = rows.iter().any(|row| {
        let got = sorted_segment(&row.geometry);
        close(got.0 .0, want.0 .0)
            && close(got.0 .1, want.0 .1)
            && close(got.1 .0, want.1 .0)
            && close(got.1 .1, want.1 .1)
    });
    assert!(found, "{what}: missing projected segment {want:?}");
}

/// The length of the projected copy that runs from the origin to `target`.
fn axis_length(rows: &[DbEntity], target: (f64, f64), what: &str) -> f64 {
    let want = sorted_pair((0.0, 0.0), target);
    for row in rows {
        let got = sorted_segment(&row.geometry);
        if close(got.0 .0, want.0 .0)
            && close(got.0 .1, want.0 .1)
            && close(got.1 .0, want.1 .0)
            && close(got.1 .1, want.1 .1)
        {
            return (got.1 .0 - got.0 .0).hypot(got.1 .1 - got.0 .1);
        }
    }
    panic!("{what}: missing projected axis towards {target:?}");
}

fn drawview_scaled(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
}

fn unit_axis_lines() -> Vec<DbEntity> {
    vec![
        entity(
            1,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (1.0, 0.0, 0.0)),
            1,
        ),
        entity(
            2,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (0.0, 1.0, 0.0)),
            2,
        ),
        entity(
            3,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (0.0, 0.0, 1.0)),
            3,
        ),
    ]
}

fn view_segments_and_layout(
    direction: &str,
    scale: f64,
    layer: &str,
) -> (Vec<((f64, f64), (f64, f64))>, cad_db::Layout) {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview_scaled(direction, scale),
    )
    .expect("DRAWVIEW axonometric");
    let drawing_ref = drawing(&app);
    let rows = layer_entities(drawing_ref, layer);
    let layout = drawing_ref.layouts().next().expect("sheet").clone();
    (segment_list(&rows), layout)
}

#[test]
fn drawview_dimetric_projects_the_three_unit_axes_with_two_equal_lengths() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("DIMETRIC"),
    )
    .expect("DRAWVIEW DIMETRIC");
    assert_eq!(outcome.objects.len(), 5, "2 top + 3 dimetric copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_TOP/VIEW_DIMETRIC (5 copied rows)"),
        "diagnostic: {}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layer_names: Vec<&str> = drawing_ref
        .layers()
        .map(|layer| layer.name.as_str())
        .collect();
    assert!(layer_names.contains(&"VIEW_TOP"), "layers: {layer_names:?}");
    assert!(
        layer_names.contains(&"VIEW_DIMETRIC"),
        "layers: {layer_names:?}"
    );

    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 2, "top keeps the X and Y unit lines");
    assert_segment(&top[0].geometry, ((0.0, 0.0), (1.0, 0.0)), "top X");
    assert_segment(&top[1].geometry, ((0.0, 0.0), (0.0, 1.0)), "top Y");

    let rows = layer_entities(drawing_ref, "VIEW_DIMETRIC");
    assert_eq!(rows.len(), 3, "no dimetric axis collapses edge-on");
    for row in &rows {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        let SemanticGeometry::Line { start, end } = &row.geometry else {
            panic!("expected LINE, got {:?}", row.geometry);
        };
        assert!(close(start.z, 0.0) && close(end.z, 0.0), "paper z is zero");
    }
    let image_x = dimetric_paper(1.0, 0.0, 0.0);
    let image_y = dimetric_paper(0.0, 1.0, 0.0);
    let image_z = dimetric_paper(0.0, 0.0, 1.0);
    assert_has_segment(&rows, ((0.0, 0.0), image_x), "DIMETRIC X");
    assert_has_segment(&rows, ((0.0, 0.0), image_y), "DIMETRIC Y");
    assert_has_segment(&rows, ((0.0, 0.0), image_z), "DIMETRIC Z");
    assert!(image_z.1 > 0.0, "model +Z points up on the paper");

    let len_x = axis_length(&rows, image_x, "DIMETRIC X");
    let len_y = axis_length(&rows, image_y, "DIMETRIC Y");
    let len_z = axis_length(&rows, image_z, "DIMETRIC Z");
    assert!(close(len_x, 5.0_f64.sqrt() / 3.0), "X length {len_x}");
    assert!(close(len_y, 5.0_f64.sqrt() / 3.0), "Y length {len_y}");
    assert!(close(len_z, 2.0 * 2.0_f64.sqrt() / 3.0), "Z length {len_z}");
    assert!(close(len_x, len_y), "dimetric has two equal axes");
    assert!(!close(len_x, len_z), "dimetric has a third axis length");

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "main + dimetric viewport");
}

#[test]
fn drawview_trimetric_projects_the_three_unit_axes_with_three_distinct_lengths() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("TRIMETRIC"),
    )
    .expect("DRAWVIEW TRIMETRIC");
    assert_eq!(outcome.objects.len(), 5, "2 top + 3 trimetric copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_TOP/VIEW_TRIMETRIC (5 copied rows)"),
        "diagnostic: {}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layer_names: Vec<&str> = drawing_ref
        .layers()
        .map(|layer| layer.name.as_str())
        .collect();
    assert!(layer_names.contains(&"VIEW_TOP"), "layers: {layer_names:?}");
    assert!(
        layer_names.contains(&"VIEW_TRIMETRIC"),
        "layers: {layer_names:?}"
    );

    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 2, "top keeps the X and Y unit lines");
    assert_segment(&top[0].geometry, ((0.0, 0.0), (1.0, 0.0)), "top X");
    assert_segment(&top[1].geometry, ((0.0, 0.0), (0.0, 1.0)), "top Y");

    let rows = layer_entities(drawing_ref, "VIEW_TRIMETRIC");
    assert_eq!(rows.len(), 3, "no trimetric axis collapses edge-on");
    for row in rows.iter() {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        let SemanticGeometry::Line { start, end } = &row.geometry else {
            panic!("expected LINE, got {:?}", row.geometry);
        };
        assert!(close(start.z, 0.0) && close(end.z, 0.0), "paper z is zero");
    }
    let image_x = trimetric_paper(1.0, 0.0, 0.0);
    let image_y = trimetric_paper(0.0, 1.0, 0.0);
    let image_z = trimetric_paper(0.0, 0.0, 1.0);
    assert_has_segment(&rows, ((0.0, 0.0), image_x), "TRIMETRIC X");
    assert_has_segment(&rows, ((0.0, 0.0), image_y), "TRIMETRIC Y");
    assert_has_segment(&rows, ((0.0, 0.0), image_z), "TRIMETRIC Z");
    assert!(image_z.1 > 0.0, "model +Z points up on the paper");

    let len_x = axis_length(&rows, image_x, "TRIMETRIC X");
    let len_y = axis_length(&rows, image_y, "TRIMETRIC Y");
    let len_z = axis_length(&rows, image_z, "TRIMETRIC Z");
    assert!(close(len_x, (13.0_f64 / 29.0).sqrt()), "X length {len_x}");
    assert!(close(len_y, (20.0_f64 / 29.0).sqrt()), "Y length {len_y}");
    assert!(close(len_z, 5.0 / 29.0_f64.sqrt()), "Z length {len_z}");
    assert!(!close(len_x, len_y), "trimetric X/Y differ");
    assert!(!close(len_y, len_z), "trimetric Y/Z differ");
    assert!(!close(len_x, len_z), "trimetric X/Z differ");

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "main + trimetric viewport");
}

#[test]
fn drawview_dimetric_and_trimetric_accept_lowercase_and_scale_two() {
    for (lower, upper, layer) in [
        ("dimetric", "DIMETRIC", "VIEW_DIMETRIC"),
        ("trimetric", "TRIMETRIC", "VIEW_TRIMETRIC"),
    ] {
        let (segments_one, layout_one) = view_segments_and_layout(lower, 1.0, layer);
        let (segments_two, layout_two) = view_segments_and_layout(upper, 2.0, layer);
        assert_eq!(
            segments_one, segments_two,
            "{upper}: the projected copies do not depend on the paper scale"
        );
        assert_eq!(layout_two.viewports.len(), 2);

        // viewports[0] re-fits the top view at the default scale in both runs.
        let top_one = &layout_one.viewports[0].model_to_paper;
        let top_two = &layout_two.viewports[0].model_to_paper;
        for row in 0..3 {
            for column in 0..4 {
                assert!(
                    close(top_one.matrix[row][column], top_two.matrix[row][column]),
                    "{upper}: top viewport [{row}][{column}] changed with SCALE"
                );
            }
        }

        // SCALE 2 halves the stored paper→model diagonal (twice the paper
        // size) and keeps the right-band clip unchanged.
        let side_one = &layout_one.viewports[1];
        let side_two = &layout_two.viewports[1];
        assert!(
            close(
                side_two.model_to_paper.matrix[0][0],
                side_one.model_to_paper.matrix[0][0] * 0.5
            ),
            "{upper}: x scale 2"
        );
        assert!(
            close(
                side_two.model_to_paper.matrix[1][1],
                side_one.model_to_paper.matrix[1][1] * 0.5
            ),
            "{upper}: y scale 2"
        );
        for index in 0..4 {
            assert!(
                close(side_one.clip[index].x, side_two.clip[index].x)
                    && close(side_one.clip[index].y, side_two.clip[index].y),
                "{upper}: the right-band clip is unchanged by SCALE"
            );
        }
    }
}

#[test]
fn drawview_dimetric_and_trimetric_project_an_xy_circle_to_an_exact_ellipse() {
    let circle = circle_geometry((10.0, 20.0, 0.0), (0.0, 0.0, 1.0), 5.0);
    for (direction, layer, center, ratio) in [
        (
            "DIMETRIC",
            "VIEW_DIMETRIC",
            dimetric_paper(10.0, 20.0, 0.0),
            1.0 / 3.0,
        ),
        (
            "TRIMETRIC",
            "VIEW_TRIMETRIC",
            trimetric_paper(10.0, 20.0, 0.0),
            2.0 / 29.0_f64.sqrt(),
        ),
    ] {
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbCircle", circle.clone(), 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("DRAWVIEW axonometric");

        let drawing_ref = drawing(&app);
        let top = layer_entities(drawing_ref, "VIEW_TOP");
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].object.type_key, "AcDbCircle");
        assert_eq!(top[0].geometry, circle, "{direction}: top copy unchanged");

        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 1, "{direction}: one exact projected ellipse");
        assert_eq!(rows[0].object.type_key, "AcDbEllipse");
        assert_ellipse(
            &rows[0].geometry,
            center,
            (5.0, 0.0),
            ratio,
            0.0,
            std::f64::consts::TAU,
            direction,
        );
        assert_circle_set_matches_projection(
            &circle,
            &rows[0].geometry,
            direction,
            &format!("{direction} XY circle"),
        );
    }
}

#[test]
fn drawview_dimetric_and_trimetric_keep_arc_sweep_and_elliptical_parameterisation() {
    let arc = arc_geometry(
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 1.0),
        1.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let trimetric_theta = 4.0_f64.atan2(-3.0);
    for (direction, layer, ratio, start) in [
        (
            "DIMETRIC",
            "VIEW_DIMETRIC",
            1.0 / 3.0,
            -3.0 * std::f64::consts::FRAC_PI_4,
        ),
        (
            "TRIMETRIC",
            "VIEW_TRIMETRIC",
            2.0 / 29.0_f64.sqrt(),
            -trimetric_theta,
        ),
    ] {
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbArc", arc.clone(), 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("DRAWVIEW axonometric");

        let drawing_ref = drawing(&app);
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].object.type_key, "AcDbEllipse");
        assert_ellipse(
            &rows[0].geometry,
            (0.0, 0.0),
            (1.0, 0.0),
            ratio,
            start,
            std::f64::consts::FRAC_PI_2,
            &format!("{direction} XY arc"),
        );
        assert_arc_matches_projection(
            &arc,
            &rows[0].geometry,
            direction,
            &format!("{direction} XY arc"),
        );
    }
}

#[test]
fn drawview_dimetric_and_trimetric_project_the_exact_box_brep_into_twelve_lines() {
    for (direction, layer) in [
        ("DIMETRIC", "VIEW_DIMETRIC"),
        ("TRIMETRIC", "VIEW_TRIMETRIC"),
    ] {
        let paper = |x: f64, y: f64, z: f64| {
            if direction == "DIMETRIC" {
                dimetric_paper(x, y, z)
            } else {
                trimetric_paper(x, y, z)
            }
        };
        let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
        make_sheet(&mut app, &mut session);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("a box-only exact body produces an axonometric view");
        assert_eq!(
            outcome.objects.len(),
            20,
            "{direction}: 8 top + 12 projected copies"
        );
        assert_eq!(outcome.diagnostics.len(), 1);
        assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("VIEW_TOP/{layer} (20 copied rows)")),
            "{direction}: diagnostic: {}",
            outcome.diagnostics[0].message
        );

        let drawing_ref = drawing(&app);
        let top = layer_entities(drawing_ref, "VIEW_TOP");
        assert_eq!(top.len(), 8, "{direction}: top collapses the four z edges");
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 12, "{direction}: keeps every box edge");
        for row in &rows {
            assert_eq!(row.object.type_key, "AcDbLine");
            assert_eq!(row.space, SpaceId::Model);
            assert_eq!(row.draw_order, 10);
            let SemanticGeometry::Line { start, end } = &row.geometry else {
                panic!("expected LINE, got {:?}", row.geometry);
            };
            assert!(close(start.z, 0.0) && close(end.z, 0.0));
            assert!(
                (end.x - start.x).hypot(end.y - start.y) > 1e-9,
                "{direction}: no box edge collapses under the projection"
            );
        }
        let edges = [
            ((0.0, 0.0, 0.0), (40.0, 0.0, 0.0)),
            ((0.0, 30.0, 0.0), (40.0, 30.0, 0.0)),
            ((0.0, 0.0, 20.0), (40.0, 0.0, 20.0)),
            ((0.0, 30.0, 20.0), (40.0, 30.0, 20.0)),
            ((0.0, 0.0, 0.0), (0.0, 30.0, 0.0)),
            ((40.0, 0.0, 0.0), (40.0, 30.0, 0.0)),
            ((0.0, 0.0, 20.0), (0.0, 30.0, 20.0)),
            ((40.0, 0.0, 20.0), (40.0, 30.0, 20.0)),
            ((0.0, 0.0, 0.0), (0.0, 0.0, 20.0)),
            ((40.0, 0.0, 0.0), (40.0, 0.0, 20.0)),
            ((0.0, 30.0, 0.0), (0.0, 30.0, 20.0)),
            ((40.0, 30.0, 0.0), (40.0, 30.0, 20.0)),
        ];
        for (a, b) in edges {
            let want = (paper(a.0, a.1, a.2), paper(b.0, b.1, b.2));
            assert_has_segment(&rows, want, &format!("{direction} box edge"));
        }
    }
}

#[test]
fn drawview_dimetric_and_trimetric_refuse_unknown_directions_and_bad_scales() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    for direction in ["ISOMETRIC", "TOP", "ISODIMETRIC"] {
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect_err("only ISO/DIMETRIC/TRIMETRIC are axonometric direction tokens");
        let text = match error {
            CadError::Unsupported(text) => text,
            other => panic!("{direction}: expected Unsupported, got {other:?}"),
        };
        assert!(
            text.contains(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, \
                 ISO, DIMETRIC, TRIMETRIC and STANDARD"
            ),
            "{direction}: {text}"
        );
        assert!(
            text.contains(&format!("got {direction}")),
            "{direction}: {text}"
        );
    }
    for direction in ["DIMETRIC", "TRIMETRIC"] {
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_scaled(direction, 0.0),
        )
        .expect_err("SCALE 0 is refused");
        assert!(
            error.to_string().contains("drawing.view_scale"),
            "{direction}: expected drawing.view_scale, got {error:?}"
        );
    }
}
