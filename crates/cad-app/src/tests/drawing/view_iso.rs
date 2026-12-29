//! `DRAWVIEW ISO`: the isometric projection. The view rotation maps model
//! space onto the paper plane with paper x = `(-x + y)/√2`, paper y =
//! `(-x - y + 2z)/√6` and depth `(x + y + z)/√3`. Model +Z projects up on the
//! paper. The rows are orthonormal and the determinant is +1, so the three
//! axis directions keep equal true projected lengths (`√(2/3)`) and arc
//! sweeps keep their sign. `DRAWVIEW ISO` writes the `VIEW_TOP` and `VIEW_ISO`
//! copies plus the right-band viewport, through the same
//! static/projection/body/diagnostic rules as every other direction.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;

fn iso_s2() -> f64 {
    std::f64::consts::FRAC_1_SQRT_2
}

fn iso_s6() -> f64 {
    1.0 / 6.0_f64.sqrt()
}

/// The model→paper image of one model point under the `ISO` rotation.
fn iso_paper(x: f64, y: f64, z: f64) -> (f64, f64) {
    // The same arithmetic order as `Transform3::apply_point` so the exact
    // coordinate checks below stay bit-for-bit/1e-9 comparable.
    let s2 = iso_s2();
    let s6 = iso_s6();
    ((-s2) * x + s2 * y, (-s6) * x + (-s6) * y + (2.0 * s6) * z)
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
    assert!(found, "{what}: missing isometric segment {want:?}");
}

fn drawview_scaled(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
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

#[test]
fn drawview_iso_projects_the_three_unit_axes_to_equal_true_lengths() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    let outcome =
        run(&mut app, &mut session, CommandId::DrawView, drawview("ISO")).expect("DRAWVIEW ISO");
    assert_eq!(outcome.objects.len(), 5, "2 top + 3 isometric copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_TOP/VIEW_ISO (5 copied rows)"),
        "diagnostic: {}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let layer_names: Vec<&str> = drawing_ref
        .layers()
        .map(|layer| layer.name.as_str())
        .collect();
    assert!(layer_names.contains(&"VIEW_TOP"), "layers: {layer_names:?}");
    assert!(layer_names.contains(&"VIEW_ISO"), "layers: {layer_names:?}");

    // Top: identity projection flattens the z line to a point and skips it.
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 2, "top keeps the X and Y unit lines");
    assert_segment(&top[0].geometry, ((0.0, 0.0), (1.0, 0.0)), "top X");
    assert_segment(&top[1].geometry, ((0.0, 0.0), (0.0, 1.0)), "top Y");

    let iso = layer_entities(drawing_ref, "VIEW_ISO");
    assert_eq!(iso.len(), 3, "no isometric axis collapses edge-on");
    for row in &iso {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        let SemanticGeometry::Line { start, end } = &row.geometry else {
            panic!("expected LINE, got {:?}", row.geometry);
        };
        assert!(close(start.z, 0.0) && close(end.z, 0.0), "paper z is zero");
        let length = (end.x - start.x).hypot(end.y - start.y);
        assert!(
            close(length, (2.0 / 3.0_f64).sqrt()),
            "isometric axis length {length}"
        );
    }
    let s2 = iso_s2();
    let s6 = iso_s6();
    let iso_x = ((0.0, 0.0), iso_paper(1.0, 0.0, 0.0));
    let iso_y = ((0.0, 0.0), iso_paper(0.0, 1.0, 0.0));
    let iso_z = ((0.0, 0.0), iso_paper(0.0, 0.0, 1.0));
    assert_has_segment(&iso, iso_x, "ISO X");
    assert_has_segment(&iso, iso_y, "ISO Y");
    assert_has_segment(&iso, iso_z, "ISO Z");
    assert!(
        close(iso_x.1 .0, -s2)
            && close(iso_x.1 .1, -s6)
            && close(iso_y.1 .0, s2)
            && close(iso_y.1 .1, -s6)
            && close(iso_z.1 .0, 0.0)
            && close(iso_z.1 .1, 2.0 * s6),
        "the pinned isometric axis images (Z up)"
    );

    // The second viewport is the right band of the A4 two-band split; the
    // original main viewport keeps the left band.
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "main + isometric viewport");
    assert_eq!(
        clip_bounds(&layout.viewports[0].clip),
        ((30.0, 60.0), (150.0, 190.0))
    );
    assert_eq!(
        clip_bounds(&layout.viewports[1].clip),
        ((160.0, 60.0), (277.0, 190.0))
    );
    // The isometric copies map through the right-band fit and stay inside it.
}

#[test]
fn drawview_iso_lowercase_direction_and_scale_two_keep_the_copies() {
    // The host uppercases the direction; the paper fit shrinks by the scale
    // factor while the model-space projected copies stay unchanged.
    let run_iso = |direction: &str, scale: f64| {
        let (mut app, mut session) = sheet_app(unit_axis_lines());
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_scaled(direction, scale),
        )
        .expect("DRAWVIEW ISO");
        let drawing_ref = drawing(&app);
        let iso = layer_entities(drawing_ref, "VIEW_ISO");
        let layout = drawing_ref.layouts().next().expect("sheet").clone();
        (segment_list(&iso), layout)
    };

    let (segments_one, layout_one) = run_iso("iso", 1.0);
    let (segments_two, layout_two) = run_iso("ISO", 2.0);
    assert_eq!(
        segments_one, segments_two,
        "the projected VIEW_ISO copies do not depend on the paper scale"
    );
    assert_eq!(layout_two.viewports.len(), 2);

    // viewports[0] re-fits the top view at the default scale in both runs.
    let top_one = &layout_one.viewports[0].model_to_paper;
    let top_two = &layout_two.viewports[0].model_to_paper;
    for row in 0..3 {
        for column in 0..4 {
            assert!(
                close(top_one.matrix[row][column], top_two.matrix[row][column]),
                "top viewport [{row}][{column}] changed with SCALE"
            );
        }
    }

    // SCALE 2 halves the stored paper→model diagonal (twice the paper size)
    // and keeps the isometric view centred in its right-band clip.
    let side_one = &layout_one.viewports[1];
    let side_two = &layout_two.viewports[1];
    assert!(
        close(
            side_two.model_to_paper.matrix[0][0],
            side_one.model_to_paper.matrix[0][0] * 0.5
        ),
        "x scale 2"
    );
    assert!(
        close(
            side_two.model_to_paper.matrix[1][1],
            side_one.model_to_paper.matrix[1][1] * 0.5
        ),
        "y scale 2"
    );
    let model_center = (0.0, iso_s6() * 0.5);
    assert_view_centered(side_one, model_center, "ISO scale 1");
    assert_view_centered(side_two, model_center, "ISO scale 2");
    assert_eq!(
        clip_bounds(&side_one.clip),
        clip_bounds(&side_two.clip),
        "the right-band clip is unchanged by SCALE"
    );
}

#[test]
fn drawview_iso_projects_an_xy_circle_to_an_exact_ellipse() {
    let circle = circle_geometry((10.0, 20.0, 0.0), (0.0, 0.0, 1.0), 5.0);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbCircle", circle.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(&mut app, &mut session, CommandId::DrawView, drawview("ISO")).expect("DRAWVIEW ISO");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbCircle");
    assert_eq!(top[0].geometry, circle, "top copy is unchanged");

    // The XY-plane circle is tilted relative to the isometric paper plane:
    // its exact image is an ellipse with semi-axes 5 and 5/√3 (ratio 1/√3)
    // whose major axis lies on paper +x.
    let iso = layer_entities(drawing_ref, "VIEW_ISO");
    assert_eq!(iso.len(), 1, "one exact projected ellipse");
    assert_eq!(iso[0].object.type_key, "AcDbEllipse");
    let (center_x, center_y) = iso_paper(10.0, 20.0, 0.0);
    assert_ellipse(
        &iso[0].geometry,
        (center_x, center_y),
        (5.0, 0.0),
        1.0 / 3.0_f64.sqrt(),
        0.0,
        std::f64::consts::TAU,
        "ISO XY circle",
    );
    assert_circle_set_matches_projection(&circle, &iso[0].geometry, "ISO", "ISO XY circle");
}

#[test]
fn drawview_iso_projects_a_partial_arc_to_an_elliptical_arc_with_sweep_kept() {
    let arc = arc_geometry(
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 1.0),
        1.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbArc", arc.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(&mut app, &mut session, CommandId::DrawView, drawview("ISO")).expect("DRAWVIEW ISO");

    let drawing_ref = drawing(&app);
    let iso = layer_entities(drawing_ref, "VIEW_ISO");
    assert_eq!(iso.len(), 1);
    assert_eq!(iso[0].object.type_key, "AcDbEllipse");
    // det = +1: the sweep keeps its sign; the principal-axis frame starts at
    // theta = atan2(1/√2, -1/√2) = 3π/4, so start = 0 - theta = -3π/4 and
    // the major axis is paper +x.
    assert_ellipse(
        &iso[0].geometry,
        (0.0, 0.0),
        (1.0, 0.0),
        1.0 / 3.0_f64.sqrt(),
        -3.0 * std::f64::consts::FRAC_PI_4,
        std::f64::consts::FRAC_PI_2,
        "ISO XY arc",
    );
    assert_arc_matches_projection(&arc, &iso[0].geometry, "ISO", "ISO XY arc");
}

#[test]
fn drawview_iso_projects_the_exact_box_brep_into_twelve_lines() {
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(&mut app, &mut session, CommandId::DrawView, drawview("ISO"))
        .expect("a box-only exact body produces an isometric view");
    assert_eq!(outcome.objects.len(), 20, "8 top + 12 isometric copies");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("VIEW_TOP/VIEW_ISO (20 copied rows)"),
        "diagnostic: {}",
        outcome.diagnostics[0].message
    );

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 8, "top collapses the four z edges");
    let iso = layer_entities(drawing_ref, "VIEW_ISO");
    assert_eq!(iso.len(), 12, "isometric keeps every box edge");
    for row in &iso {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.space, SpaceId::Model);
        assert_eq!(row.draw_order, 10);
        let SemanticGeometry::Line { start, end } = &row.geometry else {
            panic!("expected LINE, got {:?}", row.geometry);
        };
        assert!(close(start.z, 0.0) && close(end.z, 0.0));
        assert!(
            (end.x - start.x).hypot(end.y - start.y) > 1e-9,
            "no box edge collapses under the isometric projection"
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
        let want = (iso_paper(a.0, a.1, a.2), iso_paper(b.0, b.1, b.2));
        assert_has_segment(&iso, want, "box edge");
    }
}

#[test]
fn drawview_iso_refuses_unknown_directions_with_the_updated_direction_list() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    for direction in ["ISOMETRIC", "TOP"] {
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect_err("only ISO is the isometric direction token");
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
}
