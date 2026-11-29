#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn angle_is_scale_invariant_for_large_finite_arms() {
    for magnitude in [1.0, 1e154, 1e200, 1e308] {
        for (x, y, expected) in [
            (1.0, 0.0, 0.0),
            (1.0, 1.0, 45.0),
            (0.0, 1.0, 90.0),
            (-1.0, 1.0, 135.0),
            (-1.0, 0.0, 180.0),
        ] {
            let result = engine()
                .measure(&request(
                    MeasurementAlgorithm::Angle3Points,
                    vec![
                        p(magnitude, 0.0, 0.0),
                        p(0.0, 0.0, 0.0),
                        p(x * magnitude, y * magnitude, 0.0),
                    ],
                ))
                .unwrap();
            assert!(
                (result.value - expected).abs() < 1e-9,
                "magnitude={magnitude}, expected={expected}, got {}",
                result.value
            );
        }
    }
}
#[test]
pub(crate) fn angle_accepts_finite_arms_whose_lengths_exceed_f64_range() {
    let magnitude = f64::MAX;
    let result = engine()
        .measure(&request(
            MeasurementAlgorithm::Angle3Points,
            vec![
                p(magnitude, magnitude, magnitude),
                p(0.0, 0.0, 0.0),
                p(magnitude, magnitude, -magnitude),
            ],
        ))
        .unwrap();
    let expected = (1.0_f64 / 3.0).acos().to_degrees();
    assert!((result.value - expected).abs() < 1e-9);
}
#[test]
pub(crate) fn planar_angle_projects_large_finite_arms_before_normalization() {
    let magnitude = 1e200;
    let result = engine()
        .measure(&plane_request(
            MeasurementAlgorithm::Angle3Points,
            vec![
                p(magnitude, 0.0, magnitude),
                p(0.0, 0.0, 0.0),
                p(magnitude, magnitude, -magnitude),
            ],
        ))
        .unwrap();
    assert!((result.value - 45.0).abs() < 1e-9);
}
#[test]
pub(crate) fn angle_rejects_zero_and_below_tolerance_arms() {
    for arm in [p(0.0, 0.0, 0.0), p(1e-200, 1e-200, 0.0)] {
        for points in [
            vec![arm, p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
            vec![p(0.0, 1.0, 0.0), p(0.0, 0.0, 0.0), arm],
        ] {
            let result = engine().measure(&request(MeasurementAlgorithm::Angle3Points, points));
            assert!(
                matches!(result, Err(CadError::InvalidInput(_))),
                "{result:?}"
            );
        }
    }
}
#[test]
pub(crate) fn angle_rejects_non_finite_points_in_every_position() {
    for coordinate in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for index in 0..3 {
            let mut points = vec![p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0)];
            points[index].x = coordinate;
            let result = engine().measure(&request(MeasurementAlgorithm::Angle3Points, points));
            assert!(
                matches!(result, Err(CadError::InvalidInput(_))),
                "{result:?}"
            );
        }
    }
}
#[test]
pub(crate) fn angle_rejects_non_finite_arm_subtraction() {
    let result = engine().measure(&request(
        MeasurementAlgorithm::Angle3Points,
        vec![
            p(f64::MAX, 0.0, 0.0),
            p(-f64::MAX, 0.0, 0.0),
            p(-f64::MAX, 1.0, 0.0),
        ],
    ));
    assert!(
        matches!(result, Err(CadError::InvalidInput(_))),
        "{result:?}"
    );
}
#[test]
pub(crate) fn polygon_area_rejects_self_intersection() {
    let bowtie = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
    ];
    let r = engine().measure(&plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        bowtie,
    ));
    assert!(r.is_err());
}

// ---- paper vs viewport-model measurement (F04/F06) ---------------------
#[test]
pub(crate) fn paper_distance_is_measured_directly_on_the_sheet() {
    let mut req = request(
        MeasurementAlgorithm::Distance2d,
        vec![p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0)],
    );
    req.space = MeasurementSpace::Paper(LayoutId(1));
    let record = engine().measure(&req).unwrap();
    assert!((record.value - 5.0).abs() < 1e-12);
    assert!(record.plane.is_some());
    // Paper inputs stay in paper coordinates.
    assert_eq!(record.inputs[0], p(0.0, 0.0, 0.0));
}
#[test]
pub(crate) fn paper_area_is_planar_on_the_sheet() {
    let mut req = request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![
            p(0.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            p(2.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
    );
    req.space = MeasurementSpace::Paper(LayoutId(1));
    let record = engine().measure(&req).unwrap();
    assert!((record.value - 2.0).abs() < 1e-12);
}
#[test]
pub(crate) fn viewport_model_distance_uses_the_verified_inverse() {
    // 1:100: one paper unit is 100 model units, so the paper→model inverse
    // scales by 100.
    let inverse = Transform3::scale(100.0);
    let mut req = request(
        MeasurementAlgorithm::Distance2d,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    );
    req.space = MeasurementSpace::ViewportModel {
        layout: LayoutId(1),
        inverse,
    };
    let record = engine().measure(&req).unwrap();
    assert!((record.value - 100.0).abs() < 1e-9, "got {}", record.value);
    // The recorded input is a model point, not a paper pixel.
    assert_eq!(record.inputs[1], p(100.0, 0.0, 0.0));
}
#[test]
pub(crate) fn paper_and_viewport_measurements_are_distinguishable() {
    let paper = {
        let mut req = request(
            MeasurementAlgorithm::Distance2d,
            vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
        );
        req.space = MeasurementSpace::Paper(LayoutId(1));
        engine().measure(&req).unwrap()
    };
    let model = {
        let mut req = request(
            MeasurementAlgorithm::Distance2d,
            vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
        );
        req.space = MeasurementSpace::ViewportModel {
            layout: LayoutId(1),
            inverse: Transform3::scale(100.0),
        };
        engine().measure(&req).unwrap()
    };
    assert!((paper.value - 1.0).abs() < 1e-12);
    assert!((model.value - 100.0).abs() < 1e-9);
    assert_ne!(paper.value, model.value);
    // Paper records paper coordinates, model records model coordinates.
    assert_eq!(paper.inputs[1], p(1.0, 0.0, 0.0));
    assert_eq!(model.inputs[1], p(100.0, 0.0, 0.0));
    assert!(paper.plane.is_some() && model.plane.is_some());
}
#[test]
pub(crate) fn viewport_model_without_a_valid_inverse_is_disabled() {
    let mut singular = Transform3::scale(100.0).matrix;
    singular[0][0] = 0.0;
    for inverse in [Transform3::scale(0.0), Transform3 { matrix: singular }] {
        let mut req = request(
            MeasurementAlgorithm::Distance2d,
            vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
        );
        req.space = MeasurementSpace::ViewportModel {
            layout: LayoutId(1),
            inverse,
        };
        assert!(
            matches!(engine().measure(&req), Err(CadError::Unsupported(_))),
            "singular inverse {inverse:?} must be refused, not guessed"
        );
    }
    // A non-finite inverse is refused too.
    let mut m = Transform3::scale(100.0).matrix;
    m[0][0] = f64::NAN;
    let mut req = request(
        MeasurementAlgorithm::Distance2d,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    );
    req.space = MeasurementSpace::ViewportModel {
        layout: LayoutId(1),
        inverse: Transform3 { matrix: m },
    };
    assert!(matches!(
        engine().measure(&req),
        Err(CadError::Unsupported(_))
    ));
}
#[test]
pub(crate) fn viewport_model_area_rejects_a_non_coplanar_ring() {
    let mut req = request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![
            p(0.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            p(2.0, 1.0, 0.0),
            p(0.0, 1.0, 5.0),
        ],
    );
    req.space = MeasurementSpace::ViewportModel {
        layout: LayoutId(1),
        inverse: Transform3::scale(100.0),
    };
    assert!(matches!(
        engine().measure(&req),
        Err(CadError::InvalidInput(_))
    ));
}
#[test]
pub(crate) fn viewport_model_angle_is_defined_in_model_space() {
    let mut req = request(
        MeasurementAlgorithm::Angle3Points,
        vec![p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    );
    req.space = MeasurementSpace::ViewportModel {
        layout: LayoutId(1),
        inverse: Transform3::scale(100.0),
    };
    let record = engine().measure(&req).unwrap();
    assert!((record.value - 90.0).abs() < 1e-9);
}
#[test]
pub(crate) fn unknown_units_display_drawing_units_and_record_the_source() {
    let mut req = request(
        MeasurementAlgorithm::Distance3d,
        vec![p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0)],
    );
    req.units = UnitContext::drawing_units();
    let record = engine().measure(&req).unwrap();
    assert_eq!(record.units.label(), "drawing units");
    assert_eq!(record.units.source, Unit::DrawingUnits);
    assert_eq!(record.units.display, Unit::DrawingUnits);

    // A known display unit keeps its source unit on the record.
    req.units = UnitContext {
        source: Unit::Millimeter,
        display: Unit::Inch,
        display_per_source: Some(0.039_370_078_7),
        decimal_places: 3,
    };
    let record = engine().measure(&req).unwrap();
    assert_eq!(record.units.source, Unit::Millimeter);
    assert_eq!(record.units.label(), "in");
}
#[test]
pub(crate) fn hatch_boundary_vertices_remain_snap_points() {
    // ADR 0018 E: the boundary loops are part of the hatch display, so a snap
    // target built from the first-class variant still yields the corner as an
    // endpoint candidate (the pre-P6a `Compound` parity).
    let hatch = HatchGeometry::new(
        vec![HatchLoop::new(
            vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
            Vec::new(),
            HatchLoopFlags::default(),
        )],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    let target = SnapTarget::new(
        SemanticGeometry::Hatch(Box::new(hatch)),
        selection(),
        SpaceId::Model,
        Precision::Analytic,
    );
    let ray = Ray3 {
        origin: p(0.02, 0.01, 10.0),
        direction: p(0.0, 0.0, -1.0),
    };
    let candidates = collect_candidates(
        &[target],
        &ray,
        None,
        1.0,
        Some(&SpaceId::Model),
        &TolerancePolicy::default(),
    )
    .expect("snap candidates");
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate.kind == SnapKind::Endpoint
                && candidate.point.x.abs() < 1e-9
                && candidate.point.y.abs() < 1e-9),
        "{candidates:?}"
    );
}
