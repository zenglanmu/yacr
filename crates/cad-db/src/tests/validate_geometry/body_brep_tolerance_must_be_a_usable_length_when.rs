#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn body_brep_tolerance_must_be_a_usable_length_when_stated() {
    let with_body_tolerance = |tolerance: Option<f64>| {
        let mut brep = plane_brep();
        brep.tolerance = tolerance;
        let mut body = sheet_body();
        body.exact = BodyExact::Exact(Box::new(brep));
        body_geometry(body)
    };
    // `None` is "the source stated none" and is representable; a stated tolerance
    // must be a positive finite length.
    assert!(validate_geometry(&with_body_tolerance(None)).is_ok());
    assert!(validate_geometry(&with_body_tolerance(Some(1e-7))).is_ok());
    for bad in [Some(0.0), Some(-1e-6), Some(f64::NAN), Some(f64::INFINITY)] {
        let message = validate_geometry(&with_body_tolerance(bad))
            .expect_err("the B-rep tolerance must be finite and positive")
            .to_string();
        assert!(
            message.contains(REASON_BODY_BREP_TOLERANCE),
            "the refusal must name the B-rep tolerance rule: {message}"
        );
    }

    // The same rule for a face, which the record cannot even carry today: a
    // producer that states one must state a usable length.
    let mut brep = plane_brep();
    brep.shells[0].faces[0].tolerance = Some(0.0);
    let mut body = sheet_body();
    body.exact = BodyExact::Exact(Box::new(brep));
    let message = validate_geometry(&body_geometry(body))
        .expect_err("a face tolerance of zero is not a length")
        .to_string();
    assert!(
        message.contains(REASON_BODY_BREP_TOLERANCE),
        "the refusal must name the B-rep tolerance rule: {message}"
    );
}
#[test]
pub(crate) fn body_bounds_include_edges_when_the_mesh_is_empty() {
    let mut body = sheet_body();
    body.display.mesh = Mesh::default();
    body.display.edges = vec![vec![p(-2.0, 3.0), p(4.0, -1.0)]];
    let mut bounds = crate::BoundsAccumulator::new();
    bounds.add_geometry(&body_geometry(body));
    let (min, max) = bounds.finish().expect("edges bound the body");
    assert_eq!(
        min,
        Point3 {
            x: -2.0,
            y: -1.0,
            z: 0.0
        }
    );
    assert_eq!(
        max,
        Point3 {
            x: 4.0,
            y: 3.0,
            z: 0.0
        }
    );
}
#[test]
pub(crate) fn body_uniform_scale_transforms_display_and_keeps_exact() {
    let moved = crate::transform_geometry(&body_geometry(sheet_body()), &Transform3::scale(2.0))
        .expect("a uniform scale is representable");
    let SemanticGeometry::Body3d(moved) = moved else {
        panic!("expected a body");
    };
    assert!(moved.is_exact(), "a similarity keeps the exact B-rep");
    assert_eq!(moved.display.mesh.vertices[1], p(2.0, 0.0));
    assert_eq!(moved.display.edges[0][1], p(20.0, 0.0));
    let placement = moved
        .exact_brep()
        .expect("exact B-rep")
        .placement
        .expect("the composed placement is stored");
    assert!((placement.scale - 2.0).abs() < 1e-12);
    // The placement and the display agree: the source corner (10, 0, 0) maps to
    // the same world point the edge polyline now ends at.
    let corner = placement.apply(p(10.0, 0.0));
    assert!((corner.x - 20.0).abs() < 1e-9, "{corner:?}");
}
#[test]
pub(crate) fn body_brep_tolerance_stays_a_model_length_under_a_similarity() {
    let mut brep = plane_brep();
    brep.tolerance = Some(0.5);
    brep.shells[0].faces[0].tolerance = Some(0.25);
    let mut body = sheet_body();
    body.exact = BodyExact::Exact(Box::new(brep));
    let moved = crate::transform_geometry(&body_geometry(body), &Transform3::scale(2.0))
        .expect("a uniform scale is representable");
    let SemanticGeometry::Body3d(moved) = moved else {
        panic!("expected a body");
    };
    let brep = moved.exact_brep().expect("exact B-rep");
    // A B-rep tolerance is in **model** units, and a transform only composes the
    // placement: the shell coordinates are untouched, so both tolerances — body
    // and face — stay exactly as they were. Scaling them here as well would scale
    // them twice, because baking the composed placement into a record scales the
    // geometry *and* the tolerances by the placement's factor (pinned by
    // `cad-kernel-solidcore`'s `baking_a_similarity_scales_body_and_face_tolerances_as_lengths`).
    assert_eq!(brep.tolerance, Some(0.5));
    assert_eq!(brep.shells[0].faces[0].tolerance, Some(0.25));
    assert!(
        (brep.placement.expect("composed placement").scale - 2.0).abs() < 1e-12,
        "the scale lives in the placement, not in the tolerance"
    );

    // `None` (unspecified) stays unspecified — never filled in from the scale.
    let mut instant = plane_brep();
    instant.tolerance = None;
    let mut body = sheet_body();
    body.exact = BodyExact::Exact(Box::new(instant));
    let moved = crate::transform_geometry(&body_geometry(body), &Transform3::scale(3.0))
        .expect("a uniform scale is representable");
    let SemanticGeometry::Body3d(moved) = moved else {
        panic!("expected a body");
    };
    assert_eq!(moved.exact_brep().expect("exact").tolerance, None);
}
#[test]
pub(crate) fn body_non_uniform_scale_keeps_display_and_demotes_exact_and_solid_kind() {
    let mut body = sheet_body();
    body.kind = BodyKind::Solid;
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = 2.0;
    matrix[1][1] = 3.0;
    let moved = crate::transform_geometry(&body_geometry(body), &Transform3 { matrix })
        .expect("the display is still transformable");
    let SemanticGeometry::Body3d(moved) = moved else {
        panic!("expected a body");
    };
    assert!(matches!(
        &moved.exact,
        BodyExact::Unavailable { reason } if reason == "body.nonuniform_scale"
    ));
    assert_eq!(moved.kind, BodyKind::Unknown);
    // The display cache is still the transformed one, not the source.
    assert_eq!(moved.display.mesh.vertices[1], p(2.0, 0.0));
    assert_eq!(moved.display.edges[0][1], p(20.0, 0.0));
    assert_eq!(
        moved.display.tolerance, None,
        "a direction-dependent deflection is recorded as unknown"
    );
}
#[test]
pub(crate) fn body_face_sources_must_be_parallel_to_its_triangles() {
    use cad_domain::{Revision, SubElementId};

    let source = |key: &str| SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    };

    // Empty is "not face-addressable" and stays valid.
    let mut body = sheet_body();
    assert!(body.display.mesh.face_sources.is_empty());
    assert!(validate_geometry(&body_geometry(body.clone())).is_ok());

    // One B-rep face source per triangle is the populated form: accepted, and
    // the id itself stays opaque to the database.
    body.display.mesh.face_sources = vec![Some(source("brep:face:0/3"))];
    assert!(validate_geometry(&body_geometry(body.clone())).is_ok());

    // A source list that is not parallel to the triangles is unrepresentable.
    body.display.mesh.face_sources = vec![Some(source("brep:face:0/3")), None];
    let message = validate_geometry(&body_geometry(body))
        .expect_err("a mismatched face-source list must be rejected")
        .to_string();
    assert!(
        message.contains("face sources"),
        "the refusal must name the face-source rule: {message}"
    );
}
