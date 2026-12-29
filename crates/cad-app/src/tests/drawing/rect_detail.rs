
const ONE_APPROX: &str = "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE \
                          curve(s) as clipped line-segment approximations";
const TWO_APPROX: &str = "DETAILVIEW: copied 2 CIRCLE/ARC/ELLIPSE/SPLINE \
                          curve(s) as clipped line-segment approximations";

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

fn detail_layer(drawing: &cad_db::DrawingDatabase) -> LayerId {
    drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id
}

fn layer_rows(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .cloned()
        .collect()
}

fn detail_lines(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    layer_rows(drawing, layer)
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .collect()
}

/// `(center.x, center.y, normal.z, radius)` of every CIRCLE copy, sorted.
fn detail_circles(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64, f64, f64)> {
    let mut circles: Vec<(f64, f64, f64, f64)> = layer_rows(drawing, layer)
        .into_iter()
        .filter_map(|entity| match entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => Some((center.x, center.y, normal.z, radius)),
            _ => None,
        })
        .collect();
    circles.sort_by(|a, b| a.partial_cmp(b).unwrap());
    circles
}

fn approx_message(outcome: &CommandOutcome) -> Option<&str> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.detail_approx")
        .map(|diagnostic| diagnostic.message.as_str())
}

fn xy_circle(cx: f64, cy: f64, radius: f64) -> BrepCurve {
    BrepCurve::Circle {
        center: point3(cx, cy, 0.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius,
    }
}

/// A cylinder-like exact body: top (+Z) and bottom (−Z) XY circles at
/// (20, 15) with r=5, plus a vertical seam edge that collapses in XY.
fn cylinder_body_entity(id: u128) -> DbEntity {
    let top = BrepCurve::Circle {
        center: point3(20.0, 15.0, 20.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let bottom = BrepCurve::Circle {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, 0.0, -1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let seam = line_curve((25.0, 15.0, 0.0), (25.0, 15.0, 20.0));
    exact_body_entity(id, single_face_brep(vec![top, bottom, seam], None))
}

#[test]
fn rect_detail_copies_exact_box_body_edges_and_skips_collapsed_vertical_edges() {
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let outcome = detail_rect(&mut app, &mut session, -5.0, -5.0, 45.0, 35.0).expect("box detail");
    assert_eq!(drawing(&app).revision(), Revision(before_rev.0 + 1));
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "body LINE edges are exact: no drawing.detail_approx"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (13 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        18,
        "12 detail lines + DETAIL A label + 4 marker lines + marker A label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let rows = layer_rows(&d, layer);
    assert_eq!(rows.len(), 12, "8 body edge copies + 4 boundary lines");
    for row in &rows {
        assert_eq!(row.object.type_key, "AcDbLine");
        assert_eq!(row.layer, layer);
        assert_eq!(row.space, SpaceId::Model);
    }
    let expected = sorted_expected(vec![
        // 8 horizontal box edges; the z=0/z=20 pairs overlap in XY.
        ((0.0, 0.0), (40.0, 0.0)),
        ((0.0, 0.0), (40.0, 0.0)),
        ((0.0, 30.0), (40.0, 30.0)),
        ((0.0, 30.0), (40.0, 30.0)),
        ((0.0, 0.0), (0.0, 30.0)),
        ((0.0, 0.0), (0.0, 30.0)),
        ((40.0, 0.0), (40.0, 30.0)),
        ((40.0, 0.0), (40.0, 30.0)),
        // rectangle boundary
        ((-5.0, -5.0), (45.0, -5.0)),
        ((-5.0, -5.0), (-5.0, 35.0)),
        ((45.0, -5.0), (45.0, 35.0)),
        ((-5.0, 35.0), (45.0, 35.0)),
    ]);
    assert_eq!(segment_list(&rows), expected);
    assert!(
        d.entities().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "DETAIL A"
        )),
        "the sheet carries the detail label"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn circle_detail_accepts_an_exact_body_only_model() {
    let (mut app, mut session) = sheet_app(vec![box_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect("an exact body alone produces a detail (not drawing.detail_empty)");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (10 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        12,
        "8 body lines + boundary circle + label + marker circle + marker label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 8, "8 horizontal box edges");
    assert_eq!(
        segment_list(&lines),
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
    assert_eq!(detail_circles(&d, layer), vec![(20.0, 15.0, 1.0, 30.0)]);
    assert_eq!(
        d.layouts().next().expect("sheet").viewports.len(),
        2,
        "base + detail viewports"
    );
}

#[test]
fn circle_detail_copies_xy_body_circles_exactly_and_ignores_the_vertical_seam() {
    let (mut app, mut session) = sheet_app(vec![cylinder_body_entity(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0).expect("cylinder detail");
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "exact body circles emit no drawing.detail_approx"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (4 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        6,
        "2 exact circles + boundary circle + label + marker circle + marker label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let rows = layer_rows(&d, layer);
    assert_eq!(rows.len(), 3, "two exact circles + the boundary circle");
    for row in &rows {
        assert_eq!(row.object.type_key, "AcDbCircle");
        assert_eq!(row.layer, layer);
        assert_eq!(row.space, SpaceId::Model);
    }
    assert!(
        detail_lines(&d, layer).is_empty(),
        "the vertical seam edge collapses in XY and contributes no zero-length LINE"
    );
    assert_eq!(
        detail_circles(&d, layer),
        vec![
            (20.0, 15.0, -1.0, 5.0),
            (20.0, 15.0, 1.0, 5.0),
            (20.0, 15.0, 1.0, 30.0),
        ],
        "both body circles are copied exactly (top +Z, bottom −Z) plus the boundary"
    );
}

#[test]
fn non_xy_body_circles_and_arcs_are_projected_and_approximated() {
    let circle_xz = BrepCurve::Circle {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, 1.0, 0.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let arc_yz = BrepCurve::Arc {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(1.0, 0.0, 0.0),
        u_dir: point3(0.0, 1.0, 0.0),
        radius: 5.0,
        start: point3(20.0, 20.0, 0.0),
        end: point3(20.0, 15.0, 5.0),
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle_xz, arc_yz], None),
    )]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect("non-XY body circle/arc are projected into the detail view");
    assert_eq!(drawing(&app).revision(), Revision(before_rev.0 + 1));
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, TWO_APPROX);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (82 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        84,
        "80 projected chords + boundary circle + label + marker circle + marker label"
    );

    let after = drawing(&app).clone();
    let layer = detail_layer(&after);
    let lines = detail_lines(&after, layer);
    assert_eq!(
        lines.len(),
        80,
        "64 projected circle chords + 16 projected arc chords"
    );
    let arcs = layer_rows(&after, layer)
        .into_iter()
        .filter(|row| matches!(row.geometry, SemanticGeometry::Arc { .. }))
        .count();
    assert_eq!(arcs, 0, "non-XY arcs are approximated, not copied exactly");
    assert_eq!(
        detail_circles(&after, layer),
        vec![(20.0, 15.0, 1.0, 30.0)],
        "the boundary circle is the only exact CIRCLE copy"
    );
    assert_eq!(after.layouts().next().expect("sheet").viewports.len(), 2);
}

#[test]
fn body_circle_crossing_the_detail_boundary_is_sampled_once() {
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![xy_circle(20.0, 15.0, 10.0)], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 30.0, 15.0, 15.0).expect("crossing detail");
    assert_eq!(
        approx_message(&outcome),
        Some(ONE_APPROX),
        "a crossing XY body circle is counted once by drawing.detail_approx"
    );
    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert!(
        lines.len() > 10,
        "the crossing circle is sampled into clipped chords, got {}",
        lines.len()
    );
    for row in &lines {
        let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
        for (x, y) in [(ax, ay), (bx, by)] {
            assert!(
                (x - 30.0).hypot(y - 15.0) <= 15.0 + 1e-6,
                "clipped chord point ({x}, {y}) outside the disc"
            );
        }
    }
    assert_eq!(
        detail_circles(&d, layer),
        vec![(30.0, 15.0, 1.0, 15.0)],
        "no exact CIRCLE copy for the crossing body circle; only the boundary circle"
    );
}

#[test]
fn unavailable_and_all_unsupported_bodies_refuse_as_empty_without_display_fallback() {
    let unavailable = body_entity(
        10,
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "display-only detail fixture".into(),
        },
        vec![vec![point3(0.0, 0.0, 0.0), point3(40.0, 0.0, 0.0)]],
    );
    let (mut app, mut session) = sheet_app(vec![unavailable]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let error = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect_err("Unavailable body has no exact edges");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), before_rev);
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));

    let unsupported = exact_body_entity(
        11,
        single_face_brep(
            vec![
                BrepCurve::Unsupported {
                    type_key: "INTVCURVE".into(),
                },
                BrepCurve::Unsupported {
                    type_key: "PCURVE".into(),
                },
            ],
            None,
        ),
    );
    let (mut app, mut session) = sheet_app(vec![unsupported]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let error = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect_err("all-Unsupported body has no exact edges");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let after = drawing(&app).clone();
    assert_eq!(after.revision(), before_rev);
    assert!(!after
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
    assert_eq!(after.layouts().next().expect("sheet").viewports.len(), 1);
}
