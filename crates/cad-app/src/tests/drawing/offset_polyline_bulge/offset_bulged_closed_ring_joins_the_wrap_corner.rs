#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn offset_bulged_closed_ring_joins_the_wrap_corner_and_stays_closed() {
    let (points, bulges) = bulged_ring(true);
    let offset = run(points, bulges, true, bulged_ring_outward_pick());

    assert!(offset.closed, "a closed ring stays closed");
    assert_eq!(offset.points.len(), 4, "n vertices in, n vertices out");
    assert_eq!(offset.bulges.len(), 4);
    // The two straight/straight corners are the exact miters (vertices 2 and 3).
    assert_point(offset.points[2], point(12.0, 12.0), 1e-12);
    assert_point(offset.points[3], point(-2.0, 12.0), 1e-12);
    // The wrap corner (vertex 0) is the arc/line join, and vertex 1 is its
    // mirror: both are the intersections of the offset side line `x = ±2` with
    // the concentric arc of radius 5√2 + 2 about (5, 5).
    let radius = 5.0 * 2.0_f64.sqrt() + 2.0;
    let y = 5.0 - (radius * radius - 49.0).sqrt();
    assert_point(offset.points[0], point(-2.0, y), 1e-12);
    assert_point(offset.points[1], point(12.0, y), 1e-12);
    // The arc keeps its centre, takes the picked distance, and its sweep grows a
    // little at both convex joins (the straight arm's segments grow too).
    let (center, recovered_radius, sweep) = recovered(&offset.points, &offset.bulges, 0);
    assert_point(center, point(5.0, 5.0), 1e-12);
    assert!(
        (recovered_radius - radius).abs() < 1e-12,
        "R' = 5√2 + 2, got {recovered_radius}"
    );
    assert!(
        sweep > std::f64::consts::FRAC_PI_2 && sweep < std::f64::consts::PI,
        "the outward miter extends the arc without wrapping: {sweep}"
    );
    assert!(offset.bulges[0] > quarter_bulge());
}
#[test]
pub(crate) fn offset_bulged_clockwise_ring_matches_the_counter_clockwise_geometry() {
    let (ccw_points, ccw_bulges) = bulged_ring(true);
    let counter_clockwise = run(ccw_points, ccw_bulges, true, bulged_ring_outward_pick());
    let (cw_points, cw_bulges) = bulged_ring(false);
    let clockwise = run(cw_points, cw_bulges, true, bulged_ring_outward_pick());

    // The negative-sweep ring must offset to the same shape, with a negative
    // bulge: nothing is mirrored by the `+Z` bulge frame.
    assert!(clockwise.closed);
    let mut expected = vec![
        counter_clockwise.points[0],
        counter_clockwise.points[1],
        counter_clockwise.points[2],
        counter_clockwise.points[3],
    ];
    for actual in &clockwise.points {
        let index = expected
            .iter()
            .position(|candidate| distance_of(*candidate, *actual) < 1e-9)
            .unwrap_or_else(|| panic!("{actual:?} is not one of the counter-clockwise corners"));
        expected.remove(index);
    }
    assert!(expected.is_empty(), "all four corners match");
    let (center, radius, sweep) = recovered(&clockwise.points, &clockwise.bulges, 2);
    assert_point(center, point(5.0, 5.0), 1e-12);
    assert!((radius - (5.0 * 2.0_f64.sqrt() + 2.0)).abs() < 1e-12);
    assert!(
        sweep < 0.0,
        "the clockwise arc keeps its negative sweep: {sweep}"
    );
    assert!(clockwise.bulges[2] < 0.0);
}
#[test]
pub(crate) fn offset_bulged_polyline_is_one_transaction_and_one_undo_step() {
    let (points, bulges) = arc_then_sharp_line();
    let offset = run(points, bulges, false, point(14.0, 0.0));
    let copy = EntityId(offset.outcome.objects[0].0);
    assert_eq!(undo_depth(&offset.app), 1);
    assert_eq!(
        offset.app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        2
    );
    // The source is untouched.
    match &offset.app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .expect("the source exists")
        .geometry
    {
        SemanticGeometry::Polyline {
            points: source_points,
            bulges: source_bulges,
            closed,
            ..
        } => {
            assert_eq!(source_points.len(), 3);
            assert_eq!(source_bulges[0], quarter_bulge());
            assert!(!closed);
        }
        other => panic!("expected a polyline, got {other:?}"),
    }

    let mut app = offset.app;
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(copy)
        .is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        1,
        "one undo removes the whole bulged offset"
    );
}
#[test]
pub(crate) fn offset_arc_that_would_vanish_is_refused_by_name() {
    // A semicircle of radius 1 (bulge 1) plus a vertical line. The pick is 3 units
    // from the line, so the whole polyline offsets by 3 — more than the arc's
    // radius. The arc is refused, not deleted or blended into its neighbour.
    let points = vec![point(0.0, 0.0), point(2.0, 0.0), point(2.0, 10.0)];
    let bulges = vec![1.0, 0.0, 0.0];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(-1.0, 5.0));
    assert_refusal(&error, "offset.arc_collapsed");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_join_with_no_candidate_is_refused_by_name() {
    // Two arcs of the same centre and radius: offset concentrically they become
    // one circle, which has no join point at all.
    let points = vec![point(-5.0, 0.0), point(0.0, 5.0), point(5.0, 0.0)];
    let bulges = vec![-quarter_bulge(), -quarter_bulge()];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(0.0, 8.0));
    assert_refusal(&error, "offset.join_failed");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_join_with_two_equally_near_candidates_is_refused_by_name() {
    // The quarter arc (10,0)→(0,10) followed by the horizontal line to (10,10).
    // Offsetting by 0.5 puts the line at y = 9.5, which cuts the concentric
    // circle of radius 10.5 at x = ±√20: both points are exactly as near the
    // source vertex (0,10), so there is no join to pick.
    let points = vec![point(10.0, 0.0), point(0.0, 10.0), point(10.0, 10.0)];
    let bulges = vec![quarter_bulge(), 0.0];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(8.0, 9.5));
    assert_refusal(&error, "offset.join_failed");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_bulged_polyline_with_collinear_chords_refuses_the_plane() {
    // Two collinear chords and a bulge: the arc's plane is a free rotation about
    // the chord, so an assumed plane would be a guess.
    let points = vec![point(0.0, 0.0), point(5.0, 0.0), point(10.0, 0.0)];
    let bulges = vec![0.5, 0.0, 0.0];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(5.0, 3.0));
    assert_refusal(&error, "offset.ambiguous_plane");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_bulged_polyline_with_a_full_turn_bulge_is_refused_by_name() {
    // `bulge = tan(sweep/4)` reaches a full turn only as the bulge grows without
    // bound, so a huge finite bulge is the non-constructible case (a polyline
    // segment can never span a whole circle).
    let points = vec![point(10.0, 0.0), point(0.0, 10.0), point(0.0, 20.0)];
    let bulges = vec![1e300, 0.0, 0.0];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(14.0, 0.0));
    assert_refusal(&error, "offset.bulge_segment");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_bulged_polyline_refuses_a_vertex_off_its_own_plane() {
    // The quarter arc, then a vertex lifted out of the plane: there is no single
    // offset side for a skew vertex. (Three vertices can never be skew — a
    // triangle always has a plane — so the polyline needs a fourth.)
    let points = vec![
        point(10.0, 0.0),
        point(0.0, 10.0),
        point(-10.0, 10.0),
        p3(-10.0, 0.0, 4.0),
    ];
    let bulges = vec![quarter_bulge(), 0.0, 0.0, 0.0];
    let ref_before = polyline_app(points.clone(), bulges.clone(), false);
    let before = revision(&ref_before);
    let (error, app) = run_err(points, bulges, false, point(14.0, 0.0));
    assert_refusal(&error, "offset.non_planar");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn offset_bulged_polyline_result_round_trips_through_the_dxf_export() {
    let (points, bulges) = bulged_ring(true);
    let source_points = points.clone();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let mut source = ent(
        1,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: true,
            width: 0.0,
        },
        0,
    );
    source.object.type_key = "AcDbPolyline".into();
    b.insert_entity(source).unwrap();
    let mut app = app_with_drawing(b.finish().unwrap());

    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: bulged_ring_outward_pick(),
        },
    )
    .expect("OFFSET runs");
    let (expected_points, expected_bulges, _) = created_polyline(&app, &outcome);

    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (bytes, report) = export(&ExportRequest {
        database: &drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: Some(UnitContext::drawing_units()),
    })
    .expect("export succeeds");
    assert!(
        report.counts.exact >= 1,
        "the z-constant LWPOLYLINE is written exactly (bulges preserved): {:?}",
        report.counts
    );
    assert_eq!(
        report.counts.dropped, 0,
        "nothing is silently dropped on export"
    );

    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("re-import succeeds");
    let matching: Vec<(Vec<Point3>, Vec<f64>)> = imported
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            // The source ring re-imports too; the offset is the one whose vertices
            // are no longer the source's.
            SemanticGeometry::Polyline { points, bulges, .. }
                if points.len() == expected_points.len()
                    && points
                        .iter()
                        .zip(&source_points)
                        .any(|(imported, source)| distance_of(*imported, *source) > 1e-9) =>
            {
                Some((points.clone(), bulges.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "exactly one re-imported LWPOLYLINE is the offset copy"
    );
    let (imported_points, imported_bulges) = &matching[0];
    for (index, (actual, expected)) in imported_points.iter().zip(&expected_points).enumerate() {
        assert_point(*actual, *expected, 1e-9);
        let _ = index;
    }
    assert_eq!(imported_bulges.len(), expected_bulges.len());
    for (index, (actual, expected)) in imported_bulges.iter().zip(&expected_bulges).enumerate() {
        assert!(
            (actual - expected).abs() < 1e-9,
            "bulge {index}: {actual} vs {expected} (the arc segments keep their sweep)"
        );
    }
}
