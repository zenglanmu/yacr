
#[test]
fn iso_selection_projects_all_three_axis_lines() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 10.0),
                end: p3(50.0, -30.0, 10.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 0.0),
                end: p3(-50.0, 30.0, 0.0),
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            12,
        ),
    ];
    let (app, session, outcome) = run_selected("ISO", entities);
    assert_eq!(
        outcome.objects.len(),
        12,
        "three non-degenerate isometric lines x four rows"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "100.00".to_string(),
            "20.00".to_string(),
            "60.00".to_string()
        ]
    );
    let iso = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(-50.0, -30.0, 10.0), p3(50.0, -30.0, 10.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso X edge");
    assert_has_text(&written, "100.00", (tx, ty), "iso X edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(-50.0, -30.0, 0.0), p3(-50.0, 30.0, 0.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Y edge");
    assert_has_text(&written, "60.00", (tx, ty), "iso Y edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "iso Z edge value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 3 linear dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn front_selection_dimensions_face_on_curves_and_skips_edge_on_ones() {
    let tau = std::f64::consts::TAU;
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 10.0,
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
            },
            12,
        ),
        ent(
            13,
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
            },
            13,
        ),
        ent(
            14,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            14,
        ),
        ent(
            15,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            15,
        ),
    ];
    let (app, session, outcome) = run_selected("FRONT", entities);
    assert_eq!(
        outcome.objects.len(),
        6,
        "circle, arc and ellipse leader + text; the edge-on XY curves are skipped"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "R5.00".to_string(),
            "Ø20.00".to_string(),
            "Ø20.00".to_string()
        ],
        "measurements stay the true model diameter/radius/major diameter"
    );
    let front = viewport_transform(&app, &session, 1);

    let (rim, anchor) = expected_diameter_leader("FRONT", &front, p3(0.0, 0.0, 10.0), 10.0);
    assert_has_line(&written, rim, anchor, "front XZ circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "front XZ circle value");

    let mid = crate::app_extended_w9_draw::arc_point(
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        5.0,
        std::f64::consts::FRAC_PI_2,
    );
    let paper_mid = front.model_to_paper(view_frame_point("FRONT", mid));
    let arc_anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
    assert_has_line(
        &written,
        (paper_mid.x, paper_mid.y),
        arc_anchor,
        "front XZ arc leader",
    );
    assert_has_text(&written, "R5.00", arc_anchor, "front XZ arc value");

    let view_center = view_frame_point("FRONT", p3(0.0, 0.0, 10.0));
    let view_major = view_frame_vector("FRONT", p3(10.0, 0.0, 0.0));
    let paper_center = front.model_to_paper(view_center);
    let paper_plus = front.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: 0.0,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    let ellipse_anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    assert_has_line(
        &written,
        (paper_plus.x, paper_plus.y),
        ellipse_anchor,
        "front XZ ellipse leader",
    );
    assert_has_text(&written, "Ø20.00", ellipse_anchor, "front XZ ellipse value");

    let diagnostic = &outcome.diagnostics[0];
    assert!(
        diagnostic.message.contains("wrote 3 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn right_selection_skips_the_xy_circle_and_dimensions_a_yz_circle() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 5.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(1.0, 0.0, 0.0),
                radius: 10.0,
            },
            11,
        ),
    ];
    let (app, session, outcome) = run_selected("RIGHT", entities);
    assert_eq!(
        outcome.objects.len(),
        2,
        "only the YZ circle faces the right view: leader + text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let right = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_diameter_leader("RIGHT", &right, p3(0.0, 0.0, 10.0), 10.0);
    assert_has_line(&written, rim, anchor, "right YZ circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "right YZ circle value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 1 dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn iso_selection_dimensions_the_tilted_xy_circle_and_the_z_line() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 5.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            11,
        ),
    ];
    let (app, session, outcome) = run_selected("ISO", entities);
    assert_eq!(
        outcome.objects.len(),
        6,
        "the Z line plus the tilted circle's projected ellipse leader and text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["20.00".to_string(), "Ø20.00".to_string()],
        "the tilted circle keeps its true model diameter"
    );
    let iso = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "iso Z edge value");
    let (rim, anchor) =
        expected_tilted_circle_leader("ISO", &iso, p3(0.0, 0.0, 5.0), p3(0.0, 0.0, 1.0), 10.0);
    assert_has_line(&written, rim, anchor, "iso tilted XY circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "iso tilted XY circle value");
    let diagnostic = &outcome.diagnostics[0];
    assert!(
        diagnostic.message.contains("wrote 2 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}
