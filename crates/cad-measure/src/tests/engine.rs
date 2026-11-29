#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn engine() -> MeasurementEngine {
    MeasurementEngine::default()
}
pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn z_plane() -> WorkPlane {
    WorkPlane {
        origin: p(0.0, 0.0, 0.0),
        u: p(1.0, 0.0, 0.0),
        v: p(0.0, 1.0, 0.0),
    }
}
pub(crate) fn request(algorithm: MeasurementAlgorithm, points: Vec<Point3>) -> MeasurementRequest {
    MeasurementRequest {
        algorithm,
        points,
        tapped: Vec::new(),
        space: MeasurementSpace::World3d,
        units: UnitContext::drawing_units(),
        source: GeometrySource::Analytic,
        precision: Precision::Analytic,
    }
}
pub(crate) fn plane_request(
    algorithm: MeasurementAlgorithm,
    points: Vec<Point3>,
) -> MeasurementRequest {
    let mut r = request(algorithm, points);
    r.space = MeasurementSpace::Plane(z_plane());
    r
}
pub(crate) fn selection() -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(Vec::new()),
        sub_element: None,
    }
}
pub(crate) fn candidate(kind: SnapKind, point: Point3, space: SpaceId) -> SnapCandidate {
    SnapCandidate {
        kind,
        point,
        space,
        source: selection(),
        secondary: None,
        precision: Precision::Analytic,
        geometry_source: cad_domain::GeometrySource::Analytic,
        logical_pixel_distance: 0.0,
    }
}

// ---- planar space policy (B24) -----------------------------------------
#[test]
pub(crate) fn distance_2d_requires_an_explicit_plane() {
    let r = engine().measure(&request(
        MeasurementAlgorithm::Distance2d,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    ));
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn polyline_length_requires_an_explicit_plane() {
    let r = engine().measure(&request(
        MeasurementAlgorithm::PolylineLength,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
    ));
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn planar_area_requires_an_explicit_plane() {
    let r = engine().measure(&request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    ));
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn object_area_is_refused_by_the_point_engine() {
    // `AREA OBJECT` measures one entity's stored geometry in `cad-app`; this
    // engine has no points to feed it, so it refuses the variant by name instead
    // of returning a number derived from a point list that does not exist — and it
    // refuses in every space, including a valid plane.
    for request in [
        request(MeasurementAlgorithm::ObjectArea, Vec::new()),
        plane_request(
            MeasurementAlgorithm::ObjectArea,
            vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        ),
    ] {
        let r = engine().measure(&request);
        match r {
            Err(CadError::Unsupported(message)) => {
                assert!(
                    message.contains("area.object.points_unsupported"),
                    "{message}"
                );
                assert!(
                    message.contains("not from picked points"),
                    "the refusal must say where the value does come from: {message}"
                );
            }
            other => panic!("object area must be refused by name, got {other:?}"),
        }
    }
}
#[test]
pub(crate) fn distance_2d_in_plane_matches_planar_projection() {
    // A point off the plane contributes no in-plane distance.
    let r = engine()
        .measure(&plane_request(
            MeasurementAlgorithm::Distance2d,
            vec![p(0.0, 0.0, 0.0), p(3.0, 4.0, 100.0)],
        ))
        .unwrap();
    assert!((r.value - 5.0).abs() < 1e-12);
}

// ---- work-plane-aware area (B24) ---------------------------------------
#[test]
pub(crate) fn area_on_tilted_work_plane_is_projected() {
    // A 2x1 rectangle in the XZ plane, measured on a work plane that *is*
    // that XZ plane. Projection must recover 2.0, and the ring is coplanar.
    let mut req = plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![
            p(0.0, 0.0, 0.0),
            p(2.0, 0.0, 0.0),
            p(2.0, 0.0, 1.0),
            p(0.0, 0.0, 1.0),
        ],
    );
    req.space = MeasurementSpace::Plane(WorkPlane {
        origin: p(0.0, 0.0, 0.0),
        u: p(1.0, 0.0, 0.0),
        v: p(0.0, 0.0, 1.0),
    });
    let r = engine().measure(&req).unwrap();
    assert!((r.value - 2.0).abs() < 1e-12, "got {}", r.value);
}
#[test]
pub(crate) fn area_rejects_ring_off_the_measurement_plane() {
    // Three of four corners lie on the z=0 work plane, one is lifted. The
    // old code flattened z to 0 and returned a valid-looking 1.0.
    let r = engine().measure(&plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 1.0, 5.0),
            p(0.0, 1.0, 0.0),
        ],
    ));
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
    let msg = format!("{}", r.unwrap_err());
    assert!(msg.contains("coplanar"), "{msg}");
}
#[test]
pub(crate) fn area_rejects_skewed_work_plane() {
    let mut req = plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    );
    req.space = MeasurementSpace::Plane(WorkPlane {
        origin: p(0.0, 0.0, 0.0),
        u: p(1.0, 0.0, 0.0),
        v: p(1.0, 1.0, 0.0), // 45°, not orthogonal
    });
    let r = engine().measure(&req);
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
    let msg = format!("{}", r.unwrap_err());
    assert!(msg.contains("skewed"), "{msg}");
}
#[test]
pub(crate) fn area_rejects_degenerate_work_plane() {
    let mut req = plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    );
    req.space = MeasurementSpace::Plane(WorkPlane {
        origin: p(0.0, 0.0, 0.0),
        u: p(1.0, 0.0, 0.0),
        v: p(2.0, 0.0, 0.0), // parallel to u
    });
    let r = engine().measure(&req);
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn area_rejects_non_finite_work_plane() {
    let mut req = plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    );
    req.space = MeasurementSpace::Plane(WorkPlane {
        origin: p(0.0, 0.0, 0.0),
        u: p(f64::NAN, 0.0, 0.0),
        v: p(0.0, 1.0, 0.0),
    });
    let r = engine().measure(&req);
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn area_rejects_extreme_finite_coordinates_without_overflowing() {
    // Large but finite coordinates; the shoelace products overflow to inf,
    // which must surface as an explicit error, never a bogus number.
    let big = 1e200;
    let r = engine().measure(&plane_request(
        MeasurementAlgorithm::PlanarPolygonArea,
        vec![
            p(big, 0.0, 0.0),
            p(big, big, 0.0),
            p(0.0, big, 0.0),
            p(0.0, 0.0, 0.0),
        ],
    ));
    assert!(r.is_err(), "expected overflow rejection, got {r:?}");
}

// ---- space constraints (B24 / F04) -------------------------------------
#[test]
pub(crate) fn distance_3d_in_paper_space_is_refused() {
    let mut req = request(
        MeasurementAlgorithm::Distance3d,
        vec![p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0)],
    );
    req.space = MeasurementSpace::Paper(LayoutId(1));
    assert!(matches!(
        engine().measure(&req),
        Err(CadError::Unsupported(_))
    ));
}
#[test]
pub(crate) fn angle_in_paper_space_is_refused() {
    let mut req = request(
        MeasurementAlgorithm::Angle3Points,
        vec![p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
    );
    req.space = MeasurementSpace::Paper(LayoutId(1));
    assert!(matches!(
        engine().measure(&req),
        Err(CadError::Unsupported(_))
    ));
}
#[test]
pub(crate) fn mixing_spaces_in_one_measurement_is_refused() {
    let tapped = vec![
        MeasurementPoint::model(p(0.0, 0.0, 0.0)),
        MeasurementPoint::paper(p(3.0, 4.0, 0.0), LayoutId(1)),
    ];
    let req = MeasurementRequest::from_tapped(
        MeasurementAlgorithm::Distance3d,
        tapped,
        MeasurementSpace::World3d,
        UnitContext::drawing_units(),
        GeometrySource::UserPoints,
        Precision::Analytic,
    );
    let r = engine().measure(&req);
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
    assert!(format!("{}", r.unwrap_err()).contains("mixes"));
}
#[test]
pub(crate) fn model_space_cannot_consume_paper_points() {
    let tapped = vec![
        MeasurementPoint::paper(p(0.0, 0.0, 0.0), LayoutId(1)),
        MeasurementPoint::paper(p(3.0, 4.0, 0.0), LayoutId(1)),
    ];
    let req = MeasurementRequest::from_tapped(
        MeasurementAlgorithm::Distance3d,
        tapped,
        MeasurementSpace::World3d,
        UnitContext::drawing_units(),
        GeometrySource::UserPoints,
        Precision::Analytic,
    );
    let r = engine().measure(&req);
    assert!(matches!(r, Err(CadError::InvalidInput(_))), "{r:?}");
}
#[test]
pub(crate) fn consistent_model_points_are_accepted() {
    let tapped = vec![
        MeasurementPoint::model(p(0.0, 0.0, 0.0)),
        MeasurementPoint::model(p(3.0, 4.0, 0.0)),
    ];
    let req = MeasurementRequest::from_tapped(
        MeasurementAlgorithm::Distance3d,
        tapped,
        MeasurementSpace::World3d,
        UnitContext::drawing_units(),
        GeometrySource::UserPoints,
        Precision::Analytic,
    );
    let r = engine().measure(&req).unwrap();
    assert!((r.value - 5.0).abs() < 1e-12);
}

// ---- snapping (B24) ----------------------------------------------------
#[test]
pub(crate) fn snap_ignores_candidates_behind_the_ray_origin() {
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let behind = candidate(SnapKind::Endpoint, p(-0.5, 0.0, 0.0), SpaceId::Model);
    let front = candidate(SnapKind::Endpoint, p(0.25, 0.0, 0.0), SpaceId::Model);
    let hit = engine().snap_to_points(&[behind, front], &ray, 1.0, None);
    assert_eq!(hit.map(|c| c.point.x), Some(0.25));
}
#[test]
pub(crate) fn snap_rejects_non_unit_ray_direction() {
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(0.0, 0.0, 0.0),
    };
    let c = candidate(SnapKind::Endpoint, p(0.0, 0.0, 0.0), SpaceId::Model);
    assert!(engine().snap_to_points(&[c], &ray, 1.0, None).is_none());
}
#[test]
pub(crate) fn snap_returns_original_logical_distance_and_kind() {
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(2.0, 0.0, 0.0), // not unit; engine normalises
    };
    let c = candidate(SnapKind::Midpoint, p(1.0, 0.2, 0.0), SpaceId::Model);
    let hit = engine()
        .snap_to_points(&[c], &ray, 0.1, None)
        .expect("midpoint within tolerance");
    assert!((hit.logical_pixel_distance - 2.0).abs() < 1e-9);
}
#[test]
pub(crate) fn snap_filters_by_space() {
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let model = candidate(SnapKind::Endpoint, p(1.0, 0.0, 0.0), SpaceId::Model);
    let paper = candidate(
        SnapKind::Endpoint,
        p(0.5, 0.0, 0.0),
        SpaceId::Paper(LayoutId(1)),
    );
    let hit = engine()
        .snap_to_points(&[model, paper], &ray, 1.0, Some(SpaceId::Model))
        .expect("model candidate");
    assert_eq!(hit.space, SpaceId::Model);
    assert_eq!(hit.point.x, 1.0);
}
#[test]
pub(crate) fn snap_rejects_non_positive_world_per_px() {
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let c = candidate(SnapKind::Endpoint, p(1.0, 0.0, 0.0), SpaceId::Model);
    assert!(engine().snap_to_points(&[c], &ray, 0.0, None).is_none());
}

// ---- pre-existing behaviour preserved ----------------------------------
#[test]
pub(crate) fn distance_3d_is_euclidean() {
    let r = engine()
        .measure(&request(
            MeasurementAlgorithm::Distance3d,
            vec![p(0.0, 0.0, 0.0), p(3.0, 4.0, 0.0)],
        ))
        .unwrap();
    assert!((r.value - 5.0).abs() < 1e-12);
}
#[test]
pub(crate) fn angle_three_points_is_degrees() {
    let r = engine()
        .measure(&request(
            MeasurementAlgorithm::Angle3Points,
            vec![p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        ))
        .unwrap();
    assert!((r.value - 90.0).abs() < 1e-9);
}
#[test]
pub(crate) fn non_finite_points_are_rejected() {
    let r = engine().measure(&request(
        MeasurementAlgorithm::Distance3d,
        vec![p(f64::NAN, 0.0, 0.0), p(0.0, 0.0, 0.0)],
    ));
    assert!(r.is_err());
}
