#![allow(unused_imports, unused_macros)]
use super::*;

/// Run one primitive command with a typed construction payload.
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    kind: ExtendedCommandId,
    input: SolidPrimitiveCommand,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(kind),
        CommandPayload::Solid(input),
    )
}
/// The single spec the fake modeler recorded.
pub(crate) fn one_spec(specs: &Arc<Mutex<Vec<PrimitiveSpec>>>) -> PrimitiveSpec {
    let recorded = specs.lock().unwrap().clone();
    assert_eq!(recorded.len(), 1, "exactly one modeler call");
    recorded[0]
}
/// Set the session `ELEV` token (a finite value, as the setter requires).
pub(crate) fn set_elev(session: &mut SessionState, elevation: f64) {
    session
        .drafting_extras
        .set_elev(elevation)
        .expect("a finite elevation is legal");
}
/// Build one primed app, run `input`, and return its single spec.
pub(crate) fn spec_of(kind: ExtendedCommandId, input: SolidPrimitiveCommand) -> PrimitiveSpec {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    run(&mut app, &mut session, kind, input).expect("the construction creates a body");
    one_spec(&specs)
}
/// Build one primed app at `elevation`, run `input`, and return its single spec.
pub(crate) fn spec_at_elev(
    kind: ExtendedCommandId,
    input: SolidPrimitiveCommand,
    elevation: f64,
) -> PrimitiveSpec {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    set_elev(&mut session, elevation);
    run(&mut app, &mut session, kind, input).expect("the construction creates a body");
    one_spec(&specs)
}

// ---- BOX ----------------------------------------------------------------
#[test]
pub(crate) fn box_cube_uses_one_edge_from_a_plan_corner_at_the_session_elevation() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Cube {
                corner: [2.0, 3.0],
                edge: 4.0,
            },
            10.0,
        ),
        PrimitiveSpec::Box {
            origin: p(2.0, 3.0, 10.0),
            length: 4.0,
            width: 4.0,
            height: 4.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Cube {
                corner: [0.0, 0.0],
                edge: 1.5,
            },
        ),
        PrimitiveSpec::Box {
            origin: p(0.0, 0.0, 0.0),
            length: 1.5,
            width: 1.5,
            height: 1.5,
        },
        "the default ELEV 0 keeps the base on the work plane"
    );
}
#[test]
pub(crate) fn box_center_with_a_corner_is_centred_on_the_3d_midpoint() {
    // AutoCAD's `Center` is centred on the point **in height too**: `corner`'s
    // mirror image about the centre is the opposite corner, so the body spans
    // `center ± (corner - center)`. The points are explicit 3D coordinates, so
    // the session ELEV is irrelevant.
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::CenterPoints {
                center: p(10.0, 10.0, 10.0),
                corner: p(12.0, 14.0, 13.0),
            },
            99.0,
        ),
        PrimitiveSpec::Box {
            origin: p(8.0, 6.0, 7.0),
            length: 4.0,
            width: 8.0,
            height: 6.0,
        },
        "the box is centred on `center` in all three axes; ELEV does not apply"
    );
}
#[test]
pub(crate) fn box_center_cube_and_center_lengths_center_on_all_three_axes() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::CenterCube {
                center: [0.0, 0.0],
                edge: 4.0,
            },
            5.0,
        ),
        PrimitiveSpec::Box {
            origin: p(-2.0, -2.0, 3.0),
            length: 4.0,
            width: 4.0,
            height: 4.0,
        },
        "the cube is centred on z = ELEV, so it spans ELEV ± edge/2"
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::CenterLengths {
                center: [10.0, 10.0],
                length: 2.0,
                width: 4.0,
                height: 6.0,
            },
        ),
        PrimitiveSpec::Box {
            origin: p(9.0, 8.0, -3.0),
            length: 2.0,
            width: 4.0,
            height: 6.0,
        },
        "a centred box spans ELEV − height/2 .. ELEV + height/2"
    );
}
#[test]
pub(crate) fn box_length_takes_a_plan_corner_and_three_extents() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Length {
                corner: [1.0, 2.0],
                length: 3.0,
                width: 4.0,
                height: 5.0,
            },
            -2.0,
        ),
        PrimitiveSpec::Box {
            origin: p(1.0, 2.0, -2.0),
            length: 3.0,
            width: 4.0,
            height: 5.0,
        },
        "a negative ELEV is a legal base plane"
    );
}

// ---- WEDGE --------------------------------------------------------------
#[test]
pub(crate) fn wedge_takes_the_same_cube_center_and_length_constructions_as_box() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Wedge,
            SolidPrimitiveCommand::Cube {
                corner: [0.0, 0.0],
                edge: 2.0,
            },
            1.0,
        ),
        PrimitiveSpec::Wedge {
            origin: p(0.0, 0.0, 1.0),
            length: 2.0,
            width: 2.0,
            height: 2.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Wedge,
            SolidPrimitiveCommand::CenterLengths {
                center: [5.0, 5.0],
                length: 2.0,
                width: 3.0,
                height: 4.0,
            },
        ),
        PrimitiveSpec::Wedge {
            origin: p(4.0, 3.5, -2.0),
            length: 2.0,
            width: 3.0,
            height: 4.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Wedge,
            SolidPrimitiveCommand::Length {
                corner: [0.0, 0.0],
                length: 2.0,
                width: 3.0,
                height: 4.0,
            },
        ),
        PrimitiveSpec::Wedge {
            origin: p(0.0, 0.0, 0.0),
            length: 2.0,
            width: 3.0,
            height: 4.0,
        }
    );
}

// ---- CYLINDER -----------------------------------------------------------
#[test]
pub(crate) fn cylinder_takes_radius_diameter_and_two_point_bases() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Cylinder,
            SolidPrimitiveCommand::CylinderPlan {
                base: PlanCircle::Radius {
                    center: [1.0, 1.0],
                    radius: 2.0,
                },
                height: 5.0,
            },
            7.0,
        ),
        PrimitiveSpec::Cylinder {
            origin: p(1.0, 1.0, 7.0),
            radius: 2.0,
            height: 5.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Cylinder,
            SolidPrimitiveCommand::CylinderPlan {
                base: PlanCircle::Diameter {
                    center: [0.0, 0.0],
                    diameter: 6.0,
                },
                height: 1.0,
            },
        ),
        PrimitiveSpec::Cylinder {
            origin: p(0.0, 0.0, 0.0),
            radius: 3.0,
            height: 1.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Cylinder,
            SolidPrimitiveCommand::CylinderPlan {
                base: PlanCircle::TwoPoint {
                    first: [0.0, 0.0],
                    second: [0.0, 8.0],
                },
                height: 2.0,
            },
        ),
        PrimitiveSpec::Cylinder {
            origin: p(0.0, 4.0, 0.0),
            radius: 4.0,
            height: 2.0,
        },
        "2P supplies the two ends of a base diameter"
    );
}

// ---- CONE ---------------------------------------------------------------
#[test]
pub(crate) fn cone_takes_diameter_and_two_point_bases() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::ConePlan {
                base: PlanCircle::Diameter {
                    center: [0.0, 0.0],
                    diameter: 4.0,
                },
                top_radius: 0.0,
                height: 5.0,
            },
            3.0,
        ),
        PrimitiveSpec::Cone {
            origin: p(0.0, 0.0, 3.0),
            radius_bottom: 2.0,
            radius_top: 0.0,
            height: 5.0,
        },
        "top radius 0 is AutoCAD's pointed cone"
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::ConePlan {
                base: PlanCircle::TwoPoint {
                    first: [-2.0, 0.0],
                    second: [2.0, 0.0],
                },
                top_radius: 0.5,
                height: 3.0,
            },
        ),
        PrimitiveSpec::Cone {
            origin: p(0.0, 0.0, 0.0),
            radius_bottom: 2.0,
            radius_top: 0.5,
            height: 3.0,
        }
    );
}
#[test]
pub(crate) fn cone_top_radius_is_a_frustum_and_may_widen_upwards() {
    assert_eq!(
        spec_of(
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::ConePlan {
                base: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 2.0,
                },
                top_radius: 1.0,
                height: 5.0,
            },
        ),
        PrimitiveSpec::Cone {
            origin: p(0.0, 0.0, 0.0),
            radius_bottom: 2.0,
            radius_top: 1.0,
            height: 5.0,
        },
        "Top radius creates a frustum"
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::ConePlan {
                base: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 2.0,
                },
                top_radius: 3.0,
                height: 5.0,
            },
        ),
        PrimitiveSpec::Cone {
            origin: p(0.0, 0.0, 0.0),
            radius_bottom: 2.0,
            radius_top: 3.0,
            height: 5.0,
        },
        "AutoCAD's Top radius may be wider than the base"
    );
}
#[test]
pub(crate) fn cone_top_radius_equal_to_the_base_radius_is_refused_as_a_cylinder() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        ExtendedCommandId::Cone,
        SolidPrimitiveCommand::ConePlan {
            base: PlanCircle::Radius {
                center: [0.0, 0.0],
                radius: 2.0,
            },
            top_radius: 2.0,
            height: 5.0,
        },
    )
    .expect_err("equal radii are a straight tube");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("cone.equal_radii:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}

// ---- SPHERE -------------------------------------------------------------
