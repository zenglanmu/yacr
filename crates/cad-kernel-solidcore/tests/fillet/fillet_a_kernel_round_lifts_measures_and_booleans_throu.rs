#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_kernel_round_lifts_measures_and_booleans_through_the_neutral_model() {
    let blended = rounded_cube(Blend::Round, R);
    let brep = neutral(&blended.record);

    // The neutral body the reader hands out: seven faces, and the round is the
    // cylinder the record's own label describes.
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.face_count(), 7);
    let rounds: Vec<&BrepFace> = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| matches!(face.surface, BrepSurface::Cylinder { .. }))
        .collect();
    assert_eq!(rounds.len(), 1, "exactly the round is a cylinder");
    let BrepSurface::Cylinder { radius, .. } = rounds[0].surface else {
        unreachable!("filtered to a cylinder")
    };
    assert!(
        (radius - R).abs() < 1e-9,
        "the round's radius survives the label: {radius}"
    );

    // Mass properties: the lift writes the trimmed cylinder back (its exact form and
    // exact pcurves), the kernel integrates it, and the closed form comes back out.
    let measured = volume(&brep);
    assert_closed_form(measured, closed_form(R), "re-lifted round");
    assert_pinned(measured, 0.997_853_981_730_947, "re-lifted round");

    // A boolean proves the *real* reader: the result is `unlift`'s output, so its
    // round face is what `from_record` makes of the kernel's rebuilt record. The
    // notch removes 0.4 × 0.4 × 1 of the unit cube.
    let tool = box_brep(p(0.6, -0.1, -0.1), 0.5, 0.5, 1.2);
    let outcome = run(SolidOperation::Boolean {
        op: BooleanOp::Subtract,
        left: &brep,
        right: &tool,
    });
    let Some(cut) = outcome.body() else {
        panic!("the boolean over the re-lifted round was refused: {outcome:?}");
    };
    assert_eq!(cut.face_count(), 9, "seven faces plus the notch's two");
    let cylinders: Vec<&BrepFace> = cut
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| matches!(face.surface, BrepSurface::Cylinder { .. }))
        .collect();
    assert_eq!(cylinders.len(), 1, "the round comes back as one cylinder");
    let BrepSurface::Cylinder {
        origin,
        axis,
        radius,
        ..
    } = cylinders[0].surface
    else {
        unreachable!("filtered to a cylinder")
    };
    assert!(
        (radius - R).abs() < 1e-9,
        "the round's radius survives the boolean: {radius}"
    );
    assert!(
        (axis.z - 1.0).abs() < 1e-9,
        "the round's axis survives the boolean: {axis:?}"
    );
    assert!(
        (origin.x - R).abs() < 1e-9 && (origin.y - (SIDE - R)).abs() < 1e-9,
        "the round's axis is still at (r, 1 − r): {origin:?}"
    );
    // The round is carried as one trimmed band: a single loop of the two tangency
    // lines and the two end arcs. That is the P2.1b "trimmed side face" shape, so
    // its *display* is the partial one that path already documents (not measured
    // here: this test has no pixels).
    let kinds: Vec<&str> = cylinders[0]
        .loops
        .iter()
        .flat_map(|loop_| &loop_.edges)
        .map(|curve| match curve {
            BrepCurve::Line { .. } => "line",
            BrepCurve::Circle { .. } => "circle",
            BrepCurve::Arc { .. } => "arc",
            _ => "other",
        })
        .collect();
    assert_eq!(
        canonical_cycle(&kinds),
        ["arc", "line", "arc", "line"],
        "two tangency lines and two end arcs, in cycle"
    );
    assert_eq!(cylinders[0].loops.len(), 1);

    let notch = (SIDE - 0.6) * 0.4 * SIDE;
    let cut_volume = volume(cut);
    assert_closed_form(
        cut_volume,
        closed_form(R) - notch,
        "rounded cube less a notch",
    );
    assert_pinned(
        cut_volume,
        0.837_853_981_730_947,
        "rounded cube less a notch",
    );
}
#[test]
pub(crate) fn carrying_the_round_as_its_net_is_still_refused() {
    // Why the label is mapped and the net is not: our writer gives the kernel no
    // pcurve (it computes them), and the kernel's exact-pcurve call has no closed
    // form for an arc lying on a spline surface. The refusal is the lift gate, so it
    // is the same for every operation.
    let blended = rounded_cube(Blend::Round, R);
    let as_net = with_round_as_net(&blended.record);
    let outcome = run(SolidOperation::MassProperties {
        brep: &as_net,
        density: 1.0,
    });
    let (code, detail) = refusal(&outcome);
    assert_eq!(code, PCURVE_NOT_EXACT);
    assert_eq!(
        detail,
        "no exact pcurve for this face's boundary in its surface: pcurve of loop 0 use 0 \
         (Some([0.0, 0.9, 0.0]) to Some([0.1, 1.0, 0.0])): not supported yet: no exact \
         pcurve of a circle on a spline surface",
        "a verbatim measurement of this pin's refusal: the arc ends are the round's"
    );
}
#[test]
pub(crate) fn a_neutral_cone_with_no_slope_cannot_be_written_back() {
    // The other half of the reason for the reader's reclassification: a neutral
    // `BrepSurface::Cone` with sin = 0 is written as `Surface::Cone { half_angle: 0 }`,
    // whose form the writer cannot build, so such a body is refused at every
    // operation. Mapping the record's zero-slope cone to *that* variant would
    // therefore strand the round instead of carrying it.
    let blended = rounded_cube(Blend::Round, R);
    let mut as_cone = neutral(&blended.record);
    for face in as_cone.shells.iter_mut().flat_map(|shell| &mut shell.faces) {
        if let BrepSurface::Cylinder {
            origin,
            axis,
            ref_dir,
            radius,
        } = face.surface
        {
            face.surface = BrepSurface::Cone {
                origin,
                axis,
                ref_dir,
                radius,
                sin_half_angle: 0.0,
                cos_half_angle: 1.0,
            };
        }
    }
    for (what, operation) in [
        (
            "mass",
            SolidOperation::MassProperties {
                brep: &as_cone,
                density: 1.0,
            },
        ),
        (
            "chamfer",
            SolidOperation::Chamfer {
                brep: &as_cone,
                selector: SolidEdgeSelector::NearestToPoint(p(0.5, SIDE, 0.0)),
                distance: 0.05,
                second: None,
            },
        ),
    ] {
        let outcome = run(operation);
        let (code, detail) = refusal(&outcome);
        assert_eq!(code, PCURVE_NOT_EXACT, "{what}: {detail}");
        assert_eq!(
            detail,
            "no exact pcurve for this face's boundary in its surface: portable B-rep: cone \
             dimensions",
            "{what}: a verbatim measurement of this pin's refusal"
        );
    }

    // A body whose round face the neutral model has no placeholder for at all is
    // refused by name rather than guessed: the writer names the key.
    let mut unlabelled = neutral(&blended.record);
    for face in unlabelled
        .shells
        .iter_mut()
        .flat_map(|shell| &mut shell.faces)
    {
        if matches!(face.surface, BrepSurface::Cylinder { .. }) {
            face.surface = BrepSurface::Unsupported {
                type_key: "blend".into(),
            };
        }
    }
    let outcome = run(SolidOperation::MassProperties {
        brep: &unlabelled,
        density: 1.0,
    });
    let (code, detail) = refusal(&outcome);
    assert_eq!(code, LIFT_UNSUPPORTED);
    assert!(
        detail.contains("unsupported surface 'blend'"),
        "the refusal names 'blend': {detail}"
    );
}

#[test]
pub(crate) fn the_seam_rounds_one_edge_and_matches_the_closed_form() {
    // The `Fillet` operation is the *command* path over the same kernel call the
    // reader tests above measure: one straight edge of a unit box rounded at R,
    // resolved from a point on that edge.
    let unit = box_brep(p(0.0, 0.0, 0.0), SIDE, SIDE, SIDE);
    let outcome = run(SolidOperation::Fillet {
        brep: &unit,
        selector: SolidEdgeSelector::NearestToPoint(p(0.5, SIDE, 0.0)),
        radius: R,
    });
    let Some(rounded) = outcome.body() else {
        panic!("the seam refused a round on a unit-box edge: {outcome:?}");
    };
    assert_eq!(rounded.face_count(), 7, "six box faces plus the round");
    let cylinders: Vec<&BrepFace> = rounded
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| matches!(face.surface, BrepSurface::Cylinder { .. }))
        .collect();
    assert_eq!(cylinders.len(), 1, "the round is exactly one cylinder");
    let BrepSurface::Cylinder { radius, .. } = cylinders[0].surface else {
        unreachable!("filtered to a cylinder")
    };
    assert!((radius - R).abs() < 1e-9, "the radius survives: {radius}");
    assert_closed_form(volume(rounded), closed_form(R), "seam round");
    assert_pinned(volume(rounded), 0.997_853_981_730_947, "seam round");
}

#[test]
pub(crate) fn the_seam_refuses_a_point_off_every_edge() {
    // A pick far from every edge is `solid.edge_not_found`, never a guess at the
    // nearest edge.
    let unit = box_brep(p(0.0, 0.0, 0.0), SIDE, SIDE, SIDE);
    let outcome = run(SolidOperation::Fillet {
        brep: &unit,
        selector: SolidEdgeSelector::NearestToPoint(p(100.0, 100.0, 100.0)),
        radius: R,
    });
    let (code, detail) = refusal(&outcome);
    assert_eq!(code, EDGE_NOT_FOUND);
    assert!(detail.contains("no edge lies within"), "{detail}");

    // The seam's own radius rule refuses a zero radius before any kernel work.
    let modeler = SolidCoreModeler::new();
    let request = SolidRequest {
        stamp: TaskStamp::new(DocumentId(1), 1),
        operation: SolidOperation::Fillet {
            brep: &unit,
            selector: SolidEdgeSelector::NearestToPoint(p(0.5, SIDE, 0.0)),
            radius: 0.0,
        },
    };
    let error =
        execute_solid(&modeler, &request, &|| false).expect_err("a zero radius is bad input");
    assert!(error.to_string().contains("radius"), "{error}");
}
