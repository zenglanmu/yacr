#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mview_appends_a_four_corner_viewport_and_one_undo_step() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);

    // No active paper layout: named refusal before any geometry check.
    let model = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::MView),
            CommandPayload::Points(vec![point(10.0, 20.0), point(60.0, 80.0)]),
        ),
    ));
    assert!(model.contains("mview.paper_space_required"), "{model}");

    app.execute(
        &mut session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Set {
                name: "Sheet1".into(),
            }),
        ),
    )
    .expect("switch to the paper layout");

    let start = revision(&app);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::MView),
                CommandPayload::Points(vec![point(10.0, 20.0), point(60.0, 80.0)]),
            ),
        )
        .expect("MVIEW appends a viewport");
    assert!(
        codes(&outcome).contains(&"mview.created"),
        "{:?}",
        codes(&outcome)
    );
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");

    let viewports = drawing(&app)
        .layout(LayoutId(1))
        .expect("layout exists")
        .viewports
        .clone();
    assert_eq!(viewports.len(), 1, "appended to the empty list");
    let viewport = &viewports[0];
    assert_eq!(viewport.clip.len(), 4, "four paper corners");
    assert_eq!(viewport.clip[0], point(10.0, 20.0));
    assert_eq!(viewport.clip[1], point(60.0, 20.0));
    assert_eq!(viewport.clip[2], point(60.0, 80.0));
    assert_eq!(viewport.clip[3], point(10.0, 80.0));
    assert_eq!(viewport.completeness, Completeness::Complete);
    assert_eq!(viewport.model_to_paper.matrix[0][0], 1.0);
    assert_eq!(viewport.model_to_paper.matrix[1][1], 1.0);
    assert_eq!(
        viewport.model_to_paper.matrix[0][3], -35.0,
        "translation is -paper_center.x"
    );
    assert_eq!(viewport.model_to_paper.matrix[1][3], -50.0);

    undo(&mut app, &mut session);
    assert!(
        drawing(&app)
            .layout(LayoutId(1))
            .unwrap()
            .viewports
            .is_empty(),
        "undo restores the previous viewport list"
    );
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).layout(LayoutId(1)).unwrap().viewports.len(),
        1
    );

    // Degenerate / reversed / wrong-count rectangles are refused without a
    // revision bump or an undo step.
    let after_redo = revision(&app);
    for points in [
        vec![point(60.0, 80.0), point(10.0, 20.0)],
        vec![point(10.0, 20.0), point(10.0, 20.0)],
        vec![point(10.0, 20.0)],
    ] {
        let error = refusal(app.execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::MView),
                CommandPayload::Points(points),
            ),
        ));
        assert!(error.contains("mview.invalid_rect"), "{error}");
        assert_eq!(revision(&app), after_redo);
    }
}

// ---------------------------------------------------------------------------
// Polygonal viewport writes: `MVIEW` with 3+ points and polygonal `VPCLIP`,
// plus the viewport-targeted `LAYVPI` form.
// ---------------------------------------------------------------------------
pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn viewports(app: &Application) -> Vec<cad_db::PaperViewport> {
    drawing(app)
        .layout(LayoutId(1))
        .expect("layout exists")
        .viewports
        .clone()
}
pub(crate) fn mview(points: Vec<Point3>) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::MView),
        CommandPayload::Points(points),
    )
}
pub(crate) fn switch_to_sheet(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        command(
            CommandId::Layout,
            layout_payload(LayoutPayload::Set {
                name: "Sheet1".into(),
            }),
        ),
    )
    .expect("switch to the paper layout");
}
#[test]
pub(crate) fn mview_appends_a_polygonal_viewport_in_one_undo_step() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    let start = revision(&app);
    let polygon = vec![point(10.0, 20.0), point(70.0, 20.0), point(40.0, 90.0)];
    let outcome = app
        .execute(&mut session, mview(polygon.clone()))
        .expect("MVIEW accepts a polygonal boundary");
    assert_eq!(
        codes(&outcome),
        vec!["mview.created_polygon", "mview.no_holes"],
        "a polygonal boundary is stored and drawn: no not-renderable residual"
    );
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert!(app.can_undo(&DOC), "one undo step");
    let written = viewports(&app);
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].clip, polygon, "the boundary is stored verbatim");
    assert_eq!(written[0].completeness, Completeness::Complete);
    assert_eq!(written[0].model_to_paper.matrix[0][0], 1.0);
    // The paper centre of the polygon's bounding box is the model origin.
    assert_eq!(written[0].model_to_paper.matrix[0][3], -40.0);
    assert_eq!(written[0].model_to_paper.matrix[1][3], -55.0);
    // The written polygon is a *drawable* viewport, not stored-only data.
    let layouts = cad_representation::enumerate_layouts(drawing(&app));
    let layout = layouts
        .iter()
        .find(|layout| layout.id == LayoutId(1))
        .expect("layout is listed");
    assert!(
        layout.supported,
        "the polygonal viewport must resolve: {}",
        layout.reason
    );

    undo(&mut app, &mut session);
    assert!(viewports(&app).is_empty(), "undo removes the viewport");
    redo(&mut app, &mut session);
    assert_eq!(viewports(&app)[0].clip, polygon);
}
#[test]
pub(crate) fn mview_refuses_degenerate_polygons_by_name() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    let start = revision(&app);
    for (points, expected) in [
        // Collinear vertices: zero-area boundary.
        (
            vec![point(0.0, 0.0), point(10.0, 10.0), point(20.0, 20.0)],
            "mview.degenerate_polygon",
        ),
        // Repeated vertex.
        (
            vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 0.0),
                point(0.0, 10.0),
            ],
            "mview.degenerate_polygon",
        ),
        // Bow-tie: edges 0-1 and 2-3 cross.
        (
            vec![
                point(0.0, 0.0),
                point(10.0, 10.0),
                point(10.0, 0.0),
                point(0.0, 10.0),
            ],
            "mview.self_intersecting",
        ),
        // A three-point boundary centred on the paper origin would be stored
        // with a zero translation and read back as the legacy rectangle.
        (
            vec![point(-10.0, -10.0), point(10.0, -10.0), point(0.0, 10.0)],
            "mview.ambiguous_triangle",
        ),
        // A paper clip boundary cannot leave the paper plane.
        (
            vec![point(0.0, 0.0), point(10.0, 0.0), p3(0.0, 10.0, 5.0)],
            "mview.non_coplanar",
        ),
    ] {
        let error = refusal(app.execute(&mut session, mview(points)));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), start, "refusals write nothing");
    assert!(!app.can_undo(&DOC));
}
#[test]
pub(crate) fn vpclip_refuses_a_three_point_boundary_on_a_translation_free_viewport() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    // A viewport centred on the paper origin stores a zero translation, so a
    // three-point clip could not be told apart from the legacy rectangle record.
    app.execute(
        &mut session,
        mview(vec![point(-10.0, -10.0), point(10.0, 10.0)]),
    )
    .expect("one translation-free viewport");
    let start = revision(&app);
    let error = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipPolygon {
                points: vec![point(-5.0, -5.0), point(5.0, -5.0), point(0.0, 8.0)],
                viewport: None,
            }),
        ),
    ));
    assert!(error.contains("vpclip.ambiguous_triangle"), "{error}");
    assert_eq!(revision(&app), start, "the refusal writes nothing");
    assert_eq!(viewports(&app)[0].clip.len(), 4, "the rectangle is intact");

    // A four-point polygon is unambiguous on the same viewport.
    app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipPolygon {
                points: vec![
                    point(-5.0, -5.0),
                    point(5.0, -5.0),
                    point(5.0, 5.0),
                    point(0.0, 8.0),
                ],
                viewport: None,
            }),
        ),
    )
    .expect("a four-point boundary is unambiguous");
    assert_eq!(viewports(&app)[0].clip.len(), 4);
}
#[test]
pub(crate) fn vpclip_polygon_replaces_the_clip_after_a_mview_and_round_trips() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("one rectangular viewport to clip");
    let start = revision(&app);
    let polygon = vec![
        point(5.0, 5.0),
        point(50.0, 5.0),
        point(50.0, 40.0),
        point(20.0, 45.0),
    ];
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::VpClip,
                layout_payload(LayoutPayload::ClipPolygon {
                    points: polygon.clone(),
                    viewport: None,
                }),
            ),
        )
        .expect("polygonal VPCLIP rewrites the first viewport clip");
    assert_eq!(
        codes(&outcome),
        vec!["vpclip.applied_polygon"],
        "a polygonal clip is drawn: no not-renderable residual"
    );
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    let clipped = viewports(&app);
    assert_eq!(clipped[0].clip, polygon);
    assert_eq!(
        clipped[0].model_to_paper.matrix[0][0], 1.0,
        "the clip write preserves the transform"
    );
    // The rewritten clip resolves in the representation layer: the polygon is
    // drawable, so nothing is "written but not renderable".
    let layouts = cad_representation::enumerate_layouts(drawing(&app));
    let layout = layouts
        .iter()
        .find(|layout| layout.id == LayoutId(1))
        .expect("layout is listed");
    assert!(
        layout.supported,
        "the polygonal clip must resolve: {}",
        layout.reason
    );

    undo(&mut app, &mut session);
    assert_eq!(
        viewports(&app)[0].clip.len(),
        4,
        "undo restores the rectangle"
    );
    assert_eq!(viewports(&app)[0].clip[0], point(10.0, 20.0));
}
#[test]
pub(crate) fn vpclip_polygon_refuses_bad_boundaries_by_name() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    switch_to_sheet(&mut app, &mut session);
    let start = revision(&app);
    // No viewport yet: the boundary is validated first, then the viewport.
    let no_viewport = refusal(app.execute(
        &mut session,
        command(
            CommandId::VpClip,
            layout_payload(LayoutPayload::ClipPolygon {
                points: vec![point(0.0, 0.0), point(10.0, 0.0), point(0.0, 10.0)],
                viewport: None,
            }),
        ),
    ));
    assert!(no_viewport.contains("vpclip.no_viewport"), "{no_viewport}");

    app.execute(
        &mut session,
        mview(vec![point(10.0, 20.0), point(60.0, 80.0)]),
    )
    .expect("one viewport to clip");
    let with_viewport = revision(&app);
    for (points, expected) in [
        (
            vec![point(0.0, 0.0), point(10.0, 0.0)],
            "vpclip.degenerate_polygon",
        ),
        (
            vec![point(0.0, 0.0), point(10.0, 10.0), point(20.0, 20.0)],
            "vpclip.degenerate_polygon",
        ),
        (
            vec![
                point(0.0, 0.0),
                point(10.0, 10.0),
                point(10.0, 0.0),
                point(0.0, 10.0),
            ],
            "vpclip.self_intersecting",
        ),
        (
            vec![point(0.0, 0.0), point(10.0, 0.0), p3(0.0, 10.0, 3.0)],
            "vpclip.non_coplanar",
        ),
    ] {
        let error = refusal(app.execute(
            &mut session,
            command(
                CommandId::VpClip,
                layout_payload(LayoutPayload::ClipPolygon {
                    points,
                    viewport: None,
                }),
            ),
        ));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), with_viewport, "refusals write nothing");
    assert_ne!(revision(&app), start);
}
