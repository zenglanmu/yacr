#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_placed_body_is_baked_into_the_record() {
    let mut brep = unit_box();
    brep.tolerance = Some(0.5);
    brep.placement = Some(cad_domain::BrepPlacement {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: p(10.0, 0.0, 0.0),
        scale: 2.0,
    });
    let record = crate::ops::lift(&brep).expect("placed body lifts");
    // The geometry was doubled by the placement, so the length tolerance is
    // doubled with it.
    assert_eq!(record.tolerance, 1.0);
    assert_eq!(record.edges[0].tolerance, 1.0);
    let min = record
        .vertices
        .iter()
        .map(|vertex| vertex.point[0])
        .fold(f64::INFINITY, f64::min);
    let max = record
        .vertices
        .iter()
        .map(|vertex| vertex.point[0])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!((min - 10.0).abs() < 1e-12, "min {min}");
    assert!((max - 12.0).abs() < 1e-12, "max {max}");
}
#[test]
pub(crate) fn a_negative_tolerance_is_refused() {
    let refusal = to_record(&unit_box(), 0.0).expect_err("zero tolerance refused");
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("tolerance"), "{}", refusal.detail);
}
#[test]
pub(crate) fn a_stated_face_tolerance_becomes_the_record_tolerance_or_is_refused_by_name() {
    // Body 'unspecified' + one stated face: the face's number is the record's
    // tolerance. Dropping it (and lifting at 1e-7) would silently widen a
    // producer's geometry checks.
    let mut brep = unit_box();
    brep.tolerance = None;
    brep.shells[0].faces[0].tolerance = Some(0.5);
    let record = crate::ops::lift(&brep).expect("a stated face tolerance is honoured");
    assert_eq!(record.tolerance, 0.5);
    assert_eq!(record.edges[0].tolerance, 0.5);

    // Several stated faces: the coarsest wins (one record tolerance must cover
    // them all).
    brep.shells[0].faces[1].tolerance = Some(0.2);
    brep.shells[0].faces[2].tolerance = Some(0.75);
    let record = crate::ops::lift(&brep).expect("the coarsest face tolerance wins");
    assert_eq!(record.tolerance, 0.75);

    // Nothing stated: our own default, not a fabricated producer number.
    brep.shells[0].faces[2].tolerance = None;
    brep.shells[0].faces[1].tolerance = None;
    brep.shells[0].faces[0].tolerance = None;
    let record = crate::ops::lift(&brep).expect("no stated tolerance");
    assert_eq!(record.tolerance, DEFAULT_TOLERANCE);

    // A body tolerance that a face agrees with is fine...
    brep.tolerance = Some(0.25);
    brep.shells[0].faces[0].tolerance = Some(0.25);
    let record = crate::ops::lift(&brep).expect("an agreeing face tolerance");
    assert_eq!(record.tolerance, 0.25);

    // ...but one that differs materially is refused by name, with both numbers
    // and the face id: the record cannot carry both, and picking one silently
    // would change a geometry check the producer stated.
    brep.shells[0].faces[3].tolerance = Some(0.5);
    let refusal = to_record(&brep, 0.25).expect_err("a divergent face tolerance");
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(
        refusal.detail.contains("face 3")
            && refusal.detail.contains("0.5")
            && refusal.detail.contains("0.25"),
        "the refusal names the face and both numbers: {}",
        refusal.detail
    );

    // A nonsensical stated face tolerance is refused rather than ignored.
    let mut bad = unit_box();
    bad.tolerance = None;
    bad.shells[0].faces[0].tolerance = Some(0.0);
    let refusal = to_record(&bad, DEFAULT_TOLERANCE).expect_err("zero face tolerance");
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
    assert!(refusal.detail.contains("face 0"), "{}", refusal.detail);
}
#[test]
pub(crate) fn lift_takes_the_body_tolerance_and_none_uses_the_default() {
    let mut brep = unit_box();
    brep.tolerance = Some(0.25);
    let record = crate::ops::lift(&brep).expect("box lifts");
    assert_eq!(record.tolerance, 0.25);
    for edge in &record.edges {
        assert_eq!(edge.tolerance, 0.25);
    }
    for vertex in &record.vertices {
        assert_eq!(vertex.tolerance, 0.25);
    }

    brep.tolerance = None;
    let record = crate::ops::lift(&brep).expect("box lifts");
    assert_eq!(record.tolerance, DEFAULT_TOLERANCE);
}
/// One table: each refusal site, and the one code it must report. This is the
/// guard against code conflation — `solid.lift_requires_planar` is only for
/// curved geometry, structural problems are `solid.lift_unsupported`, and a
/// bad frame is `solid.placement_not_supported`.
#[test]
pub(crate) fn refusal_codes_are_not_conflated() {
    let mut cases: Vec<(&str, BrepData, &'static str)> = Vec::new();

    // (1) the one remaining `lift_requires_planar` site: a boundary curve kind
    // this build does not carry. A curved *surface* is no longer one (it is
    // written with its exact form), and neither is a full circle.
    let mut unsupported = unit_box();
    unsupported.shells[0].faces[0].loops[0].edges[0] = cad_domain::BrepCurve::Unsupported {
        type_key: "b-spline".into(),
    };
    cases.push((
        "unsupported boundary curve",
        unsupported,
        LIFT_REQUIRES_PLANAR,
    ));

    // (2) structural refusals.
    let mut circle = unit_box();
    circle.shells[0].faces[0].loops[0].edges[0] = cad_domain::BrepCurve::Circle {
        center: p(0.5, 0.5, 0.0),
        normal: p(0.0, 0.0, 1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius: 0.5,
    };
    cases.push(("a circle that does not chain", circle, LIFT_UNSUPPORTED));

    // A curved face that states no (u, v) domain: refused by name, not given
    // an invented box.
    let mut no_domain = unit_box();
    no_domain.shells[0].faces[0].surface = BrepSurface::Cylinder {
        origin: p(0.0, 0.0, 0.0),
        axis: p(0.0, 0.0, 1.0),
        ref_dir: p(1.0, 0.0, 0.0),
        radius: 1.0,
    };
    no_domain.shells[0].faces[0].domain = None;
    cases.push((
        "a curved face without a domain",
        no_domain,
        LIFT_UNSUPPORTED,
    ));

    // A surface kind this build cannot write.
    let mut unsupported_surface = unit_box();
    unsupported_surface.shells[0].faces[0].surface = BrepSurface::Unsupported {
        type_key: "blend".into(),
    };
    cases.push((
        "an unsupported surface",
        unsupported_surface,
        LIFT_UNSUPPORTED,
    ));

    let mut reversed = unit_box();
    reversed.shells[0].faces[0].reversed = true;
    cases.push(("reversed face", reversed, LIFT_UNSUPPORTED));

    let mut duplicated = unit_box();
    let duplicate = duplicated.shells[0].faces[0].clone();
    duplicated.shells[0].faces.push(duplicate);
    cases.push(("duplicated face", duplicated, LIFT_UNSUPPORTED));

    // A loop written backwards (order reversed *and* each segment flipped):
    // still a closed cycle, but it winds the other way round the face.
    let mut reversed_loop = unit_box();
    let edges = &mut reversed_loop.shells[0].faces[0].loops[0].edges;
    *edges = edges
        .iter()
        .rev()
        .map(|curve| match curve {
            cad_domain::BrepCurve::Line { start, end } => cad_domain::BrepCurve::Line {
                start: *end,
                end: *start,
            },
            other => other.clone(),
        })
        .collect();
    cases.push(("reversed loop", reversed_loop, LIFT_UNSUPPORTED));

    let mut two_shells = unit_box();
    let shell = two_shells.shells[0].clone();
    two_shells.shells.push(shell);
    cases.push(("two shells", two_shells, LIFT_UNSUPPORTED));

    let mut sheet = unit_box();
    sheet.shells[0].faces.truncate(1);
    cases.push(("open sheet", sheet, LIFT_UNSUPPORTED));

    // (3) frame refusals: a plane normal cannot be zero.
    let mut degenerate = unit_box();
    degenerate.shells[0].faces[0].surface = BrepSurface::Plane {
        origin: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 0.0),
        u_dir: p(1.0, 0.0, 0.0),
    };
    cases.push(("degenerate frame", degenerate, PLACEMENT_NOT_SUPPORTED));

    for (name, body, expected) in cases {
        let refusal = to_record(&body, DEFAULT_TOLERANCE).expect_err(name);
        assert_eq!(refusal.code, expected, "{name}: {refusal:?}");
        assert!(!refusal.detail.is_empty(), "{name}: empty detail");
    }

    // Tolerance is structural, not curved.
    let refusal = to_record(&unit_box(), 0.0).expect_err("tolerance");
    assert_eq!(refusal.code, LIFT_UNSUPPORTED);
}
