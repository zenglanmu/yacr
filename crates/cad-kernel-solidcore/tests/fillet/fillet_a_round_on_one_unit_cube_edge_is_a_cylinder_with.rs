#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_round_on_one_unit_cube_edge_is_a_cylinder_with_a_rational_net() {
    let blended = rounded_cube(Blend::Round, R);
    let record = &blended.record;

    // The edge is the record's first shared straight edge, and the kernel accepted
    // the round: 12 edges → 15 (the rounded edge's 4 new ones less the old one),
    // 6 faces → 7.
    assert_eq!(blended.edge, 0, "the box record's first shared Line edge");
    assert_eq!(record.faces.len(), 7, "six box faces plus the round");
    assert_eq!(blended.made, vec![6], "the kernel's own list of made faces");
    assert_eq!(record.edges.len(), 15);
    assert!(
        record.regions.iter().skip(1).count() == 1
            && record.regions[1].shells.len() == 1
            && !record.regions[1].void,
        "one bounded region, one shell, no void"
    );

    // The label census: the round face is a cylinder at this pin, not a `Blend`.
    assert_eq!(
        census(record),
        vec!["plane", "plane", "plane", "plane", "plane", "plane", "cylinder"],
        "the round face's analytic label"
    );
    let round = &record.faces[6];
    let Surface::Cylinder { frame, radius } = &round.surface else {
        panic!(
            "the round face is not a cylinder: {}",
            label(&round.surface)
        )
    };
    assert!(
        (radius - R).abs() < 1e-12,
        "the label's radius is the round's: {radius}"
    );
    // The rounded edge is the cube's at x = 0, y = 1: its axis sits at (r, 1 − r).
    let axis = unit(cross(
        unit(point_of(frame.x_axis)),
        unit(point_of(frame.y_axis)),
    ));
    assert!(
        (axis.x).abs() < 1e-12 && (axis.y).abs() < 1e-12 && (axis.z - 1.0).abs() < 1e-12,
        "the round's axis runs along the box edge (+z): {axis:?}"
    );
    let origin = point_of(frame.origin);
    assert!(
        (origin.x - R).abs() < 1e-9 && (origin.y - (SIDE - R)).abs() < 1e-9,
        "the round's axis is at (r, 1 − r): {origin:?}"
    );

    // `Face.nurbs`: the net is a **rational** 3×2 grid of degree (2, 1).
    let Some(net) = round.nurbs.as_ref() else {
        panic!("the round face carries no net");
    };
    let Surface::RationalSpline {
        u_knots,
        v_knots,
        homogeneous,
    } = net
    else {
        panic!(
            "the round's net is a '{}', not a rational spline",
            label(net)
        )
    };
    assert_eq!(homogeneous.len(), 3, "3 control rows along u");
    assert_eq!(homogeneous[0].len(), 2, "2 control columns along v");
    assert!(
        homogeneous.iter().all(|row| row.len() == 2),
        "a rectangular control grid"
    );
    assert_eq!(
        u_knots,
        &vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        "6 u knots: degree 2 over [0, 1]"
    );
    assert_eq!(v_knots.len(), 4, "4 v knots: degree 1");
    for (knot, expected) in v_knots.iter().zip([0.25, 0.25, 0.75, 0.75]) {
        assert!(
            (knot - expected).abs() < 1e-12,
            "the v knots are the box's quarter lines: {v_knots:?}"
        );
    }
    assert_eq!(
        u_knots.len() - homogeneous.len() - 1,
        2,
        "u degree is implicit"
    );
    assert_eq!(
        v_knots.len() - homogeneous[0].len() - 1,
        1,
        "v degree is implicit"
    );

    // The weights, row by row: 1, 1 / √2⁄2, √2⁄2 / 1, 1. The net is genuinely
    // rational — the middle row's control points carry 1/√2 — so the "is the round
    // rational NURBS?" question is answered with numbers, not by symmetry.
    let weights: Vec<f64> = homogeneous
        .iter()
        .flat_map(|row| row.iter().map(|q| q[3]))
        .collect();
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for (measured, expected) in weights.iter().zip([1.0, 1.0, half, half, 1.0, 1.0]) {
        assert!(
            (measured - expected).abs() < 1e-12,
            "the weight profile is 1, √2⁄2, 1: {weights:?}"
        );
    }
    assert!(
        weights.iter().any(|weight| (weight - 1.0).abs() > 1e-6),
        "at least one weight is not 1: {weights:?}"
    );
    // Homogeneous, not Cartesian: the coefficients are `[x·w, y·w, z·w, w]`. The
    // middle row carries w = 1/√2, so its stored numbers are not its coordinates;
    // dehomogenised, that control point sits on the corner of the two tangency
    // planes (x = 0, y = 1) — one radius out at 45°, which is why it needs a weight.
    let corner = homogeneous[1][0];
    assert!(
        (corner[1] - corner[1] / corner[3]).abs() > 1e-3,
        "the stored coefficients are premultiplied by the weight: {corner:?}"
    );
    assert!(
        (corner[0] / corner[3]).abs() < 1e-9 && (corner[1] / corner[3] - SIDE).abs() < 1e-9,
        "the weighted control point is the corner of the tangency planes: {corner:?}"
    );

    // The round's loop: two tangent **lines** and two **arcs** on the box's end
    // faces (an open circle is an arc in this record). Compared as a cycle: this
    // pin starts the loop at a different use, not in a different order.
    let families = loop_families(record, round);
    assert_eq!(families.len(), 1, "the round has one loop");
    assert_eq!(
        canonical_cycle(&families[0]),
        ["circle", "line", "circle", "line"],
        "the round is bounded by two tangency lines and two end arcs (cycle)"
    );
    // ... and the two end faces each gained one arc (4 → 5 uses); the two tangent
    // faces keep four lines (the rounded edge is replaced by the tangency line).
    // Faces are found by shape: this pin's face order is not the box's.
    let mut end_faces = 0;
    let mut plain_faces = 0;
    for face in &record.faces {
        if !matches!(face.surface, Surface::Plane { .. }) {
            continue;
        }
        let families = loop_families(record, face);
        assert_eq!(families.len(), 1, "every box face has one loop");
        let arcs = families[0].iter().filter(|kind| **kind == "circle").count();
        match (families[0].len(), arcs) {
            (5, 1) => end_faces += 1,
            (4, 0) => plain_faces += 1,
            other => panic!("an unexpected box face: {other:?}, {families:?}"),
        }
    }
    assert_eq!(end_faces, 2, "two end faces with the round's arc");
    assert_eq!(plain_faces, 4, "four untrimmed planar box faces");

    // The `(u, v)` box the producer states is a positive finite box.
    let domain = round.domain;
    assert!(
        domain.iter().flatten().all(|value| value.is_finite())
            && domain[0][1] > domain[0][0]
            && domain[1][1] > domain[1][0],
        "the round states a real (u, v) box: {domain:?}"
    );

    // The kernel proves its own record again (topology, loops and agreement).
    match Body::from_record(record, false) {
        Ok((_body, _order)) => {}
        Err(error) => panic!("the blended record does not read back: {error:?}"),
    }

    // Volume against the closed form, at the accuracy the operation is asked for.
    // The measured value is 0.997853981730947 for r = 0.1, i.e. 9.7e-11 above the
    // closed form — the integrator's own error, not a modelling difference.
    let measured = match blended.body.mass_properties(ACCURACY) {
        Ok(estimate) => estimate.volume,
        Err(error) => panic!("the round's volume could not be integrated: {error:?}"),
    };
    assert_closed_form(measured, closed_form(R), "one round r = 0.1");
    assert_pinned(measured, 0.997_853_981_730_947, "one round r = 0.1");
}
#[test]
pub(crate) fn other_round_sizes_build_and_match_the_same_closed_form() {
    // 0.25 (a quarter of the side) and 0.49 (the largest that still leaves room on
    // both tangent faces) build, keep the same census, and remove the same prism.
    for radius in [0.25, 0.49] {
        let blended = rounded_cube(Blend::Round, radius);
        assert_eq!(blended.record.faces.len(), 7, "r = {radius}");
        assert_eq!(
            census(&blended.record),
            vec!["plane", "plane", "plane", "plane", "plane", "plane", "cylinder"],
            "r = {radius}"
        );
        let measured = match blended.body.mass_properties(ACCURACY) {
            Ok(estimate) => estimate.volume,
            Err(error) => panic!("r = {radius} has no volume: {error:?}"),
        };
        assert_closed_form(
            measured,
            closed_form(radius),
            &format!("one round r = {radius}"),
        );
    }
}
#[test]
pub(crate) fn a_curvature_round_is_a_blend_label_with_its_net_in_face_nurbs() {
    // The G² round is the contrast: it has no analytic surface to fall back on, so
    // this pin labels the face `Surface::Blend` with a procedural definition and
    // carries the geometry in `Face.nurbs`; its boundary curves are splines, not
    // lines and arcs. The neutral model has no blend surface and no spline *curve*,
    // so the reader refuses it by name — this stays P2.1c-2's remaining gap.
    let blended = rounded_cube(Blend::Curvature, R);
    let record = &blended.record;
    assert_eq!(record.faces.len(), 7);
    assert_eq!(blended.made, vec![6]);
    assert_eq!(
        census(record),
        vec!["plane", "plane", "plane", "plane", "plane", "plane", "blend"],
        "the G² round's label is the blend definition"
    );
    let round = &record.faces[6];
    let Surface::Blend { definition } = &round.surface else {
        panic!("the G² round is not a blend: {}", label(&round.surface))
    };
    let solidcore_record::brep::blend::BlendDefinition::Procedural(definition) = &**definition
    else {
        panic!("the G² round is not a procedural blend definition");
    };
    assert_eq!(definition.order, 2, "a G² section, not the ball");
    match definition.radius {
        solidcore_record::brep::blend::RadiusRecord::Constant { offsets } => {
            for offset in offsets {
                assert!(
                    (offset - R).abs() < 1e-12,
                    "the G² round's radius is the one asked for: {offsets:?}"
                );
            }
        }
        _ => panic!("the G² round is not a constant-radius round"),
    }
    let source = round
        .nurbs
        .as_ref()
        .expect("a blend-labelled face carries its net in Face.nurbs");
    let BrepSurface::Nurbs {
        u_knots,
        v_knots,
        points,
    } = net(source)
    else {
        unreachable!("net() only builds a Nurbs")
    };
    assert_eq!(points.len(), 4, "4 rows along u");
    assert_eq!(points[0].len(), 8, "8 columns along v");
    assert_eq!(u_knots.len(), 8, "8 u knots: degree 3");
    assert_eq!(v_knots.len(), 16, "16 v knots: degree 7");
    let weights: Vec<f64> = points
        .iter()
        .flat_map(|row| row.iter().map(|q| q[3]))
        .collect();
    assert!(
        weights.iter().any(|weight| (weight - 1.0).abs() > 1e-6),
        "the G² net is rational: {weights:?}"
    );
    let families = loop_families(record, round);
    for family in &families {
        assert!(
            family.iter().all(|kind| *kind == "spline"),
            "the G² round's boundary is splines: {families:?}"
        );
    }
    // The round itself is exact: an equal-area G² section removes the same prism.
    let measured = match blended.body.mass_properties(ACCURACY) {
        Ok(estimate) => estimate.volume,
        Err(error) => panic!("the G² round has no volume: {error:?}"),
    };
    assert_closed_form(measured, closed_form(R), "one curvature round r = 0.1");
}
#[test]
pub(crate) fn a_blend_label_appears_only_for_the_curvature_round_at_this_pin() {
    // Which blend classes carry `Surface::Blend { definition }` at this pin? The
    // round and the chord have an analytic surface (`Surface::Cylinder`); the G²
    // round's face is the blend definition with its net in `Face.nurbs`. So a
    // `Blend` label reaches `record::surface`'s "blend" refusal only on the G²
    // path, and the round lifts through the cylinder label.
    for (kind, blended_label) in [
        (Blend::Round, false),
        (Blend::Chord, false),
        (Blend::Curvature, true),
    ] {
        let blended = rounded_cube(kind, R);
        let labels = census(&blended.record);
        assert_eq!(
            labels.contains(&"blend"),
            blended_label,
            "{kind:?} label census: {labels:?}"
        );
    }
}
