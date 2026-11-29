#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn sphere_takes_a_diameter_and_the_3d_two_point_form() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Sphere,
            SolidPrimitiveCommand::SphereDiameter {
                center: [1.0, 2.0],
                diameter: 6.0,
            },
            3.0,
        ),
        PrimitiveSpec::Sphere {
            origin: p(1.0, 2.0, 3.0),
            radius: 3.0,
        }
    );
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Sphere,
            SolidPrimitiveCommand::SphereTwoPoint {
                first: p(0.0, 0.0, 0.0),
                second: p(0.0, 0.0, 10.0),
            },
            42.0,
        ),
        PrimitiveSpec::Sphere {
            origin: p(0.0, 0.0, 5.0),
            radius: 5.0,
        },
        "2P's points are explicitly 3D, so ELEV never shifts the sphere"
    );
}

// ---- TORUS --------------------------------------------------------------
#[test]
pub(crate) fn torus_takes_a_diameter_or_two_point_ring_and_a_radius_or_diameter_tube() {
    assert_eq!(
        spec_at_elev(
            ExtendedCommandId::Torus,
            SolidPrimitiveCommand::TorusPlan {
                ring: PlanCircle::Diameter {
                    center: [0.0, 0.0],
                    diameter: 20.0,
                },
                tube: PlanLength::Radius(2.0),
            },
            5.0,
        ),
        PrimitiveSpec::Torus {
            origin: p(0.0, 0.0, 5.0),
            major_radius: 10.0,
            minor_radius: 2.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Torus,
            SolidPrimitiveCommand::TorusPlan {
                ring: PlanCircle::TwoPoint {
                    first: [-10.0, 0.0],
                    second: [10.0, 0.0],
                },
                tube: PlanLength::Diameter(4.0),
            },
        ),
        PrimitiveSpec::Torus {
            origin: p(0.0, 0.0, 0.0),
            major_radius: 10.0,
            minor_radius: 2.0,
        }
    );
    assert_eq!(
        spec_of(
            ExtendedCommandId::Torus,
            SolidPrimitiveCommand::TorusPlan {
                ring: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 9.0,
                },
                tube: PlanLength::TwoPoint {
                    first: [0.0, 0.0],
                    second: [3.0, 4.0],
                },
            },
        ),
        PrimitiveSpec::Torus {
            origin: p(0.0, 0.0, 0.0),
            major_radius: 9.0,
            minor_radius: 5.0,
        },
        "tube 2Point takes the plan distance between the two points as the tube radius"
    );
}
#[test]
pub(crate) fn torus_refuses_a_tube_that_does_not_fit_inside_the_ring() {
    // The modeler seam's `Torus` requires `minor < major`; AutoCAD's
    // negative-radius "apple"/"rugby ball" forms are outside it and are refused
    // by name rather than silently clamped.
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        ExtendedCommandId::Torus,
        SolidPrimitiveCommand::TorusPlan {
            ring: PlanCircle::Radius {
                center: [0.0, 0.0],
                radius: 9.0,
            },
            tube: PlanLength::Radius(11.0),
        },
    )
    .expect_err("a tube wider than the ring is outside the seam");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("torus.degenerate_extent:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}
#[test]
pub(crate) fn torus_refuses_a_negative_ring_or_a_degenerate_tube() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        ExtendedCommandId::Torus,
        SolidPrimitiveCommand::TorusPlan {
            ring: PlanCircle::Radius {
                center: [0.0, 0.0],
                radius: -4.0,
            },
            tube: PlanLength::Radius(1.0),
        },
    )
    .expect_err("a negative ring radius is not a body");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("torus.degenerate_extent:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}

// ---- ELEV ---------------------------------------------------------------
#[test]
pub(crate) fn elev_lifts_the_plan_forms_and_never_the_explicit_points_form() {
    // One session token, two payload shapes: the plan form's base plane is the
    // token; the explicit 3D form keeps the caller's z.
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    set_elev(&mut session, 7.0);
    run(
        &mut app,
        &mut session,
        ExtendedCommandId::Box,
        SolidPrimitiveCommand::Cube {
            corner: [0.0, 0.0],
            edge: 2.0,
        },
    )
    .expect("plan BOX");
    run(
        &mut app,
        &mut session,
        ExtendedCommandId::Box,
        SolidPrimitiveCommand::Points(vec![p(0.0, 0.0, 0.0), p(2.0, 2.0, 2.0)]),
    )
    .expect("explicit BOX");
    assert_eq!(
        *specs.lock().unwrap(),
        vec![
            PrimitiveSpec::Box {
                origin: p(0.0, 0.0, 7.0),
                length: 2.0,
                width: 2.0,
                height: 2.0,
            },
            PrimitiveSpec::Box {
                origin: p(0.0, 0.0, 0.0),
                length: 2.0,
                width: 2.0,
                height: 2.0,
            },
        ],
        "ELEV lifts the plan construction and leaves the explicit corners alone"
    );
}

// ---- refusals -----------------------------------------------------------
#[test]
pub(crate) fn a_construction_the_kind_does_not_take_is_refused_before_any_write() {
    let cases: [(ExtendedCommandId, SolidPrimitiveCommand, &str); 3] = [
        (
            ExtendedCommandId::Sphere,
            SolidPrimitiveCommand::Cube {
                corner: [0.0, 0.0],
                edge: 1.0,
            },
            "solid.option_not_supported: SPHERE does not take the Cube construction",
        ),
        (
            ExtendedCommandId::Pyramid,
            SolidPrimitiveCommand::Length {
                corner: [0.0, 0.0],
                length: 1.0,
                width: 1.0,
                height: 1.0,
            },
            "solid.option_not_supported: PYRAMID does not take the Length construction",
        ),
        (
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::TorusPlan {
                ring: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 5.0,
                },
                tube: PlanLength::Radius(1.0),
            },
            "solid.option_not_supported: CONE does not take the plan ring and tube construction",
        ),
    ];
    for (kind, input, expected) in cases {
        let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
        let before = revision(&app);
        let error = run(&mut app, &mut session, kind, input)
            .expect_err("a foreign construction is refused");
        let CadError::InvalidInput(text) = error else {
            panic!("{kind:?} refuses with InvalidInput");
        };
        assert!(text.starts_with(expected), "{kind:?}: {text}");
        assert!(
            specs.lock().unwrap().is_empty(),
            "{kind:?}: no modeler call"
        );
        assert_eq!(revision(&app), before, "{kind:?}");
        assert!(!app.can_undo(&DocumentId(1)), "{kind:?}");
        assert_eq!(entity_count(&app), 0, "{kind:?}");
    }
}
#[test]
pub(crate) fn degenerate_or_non_finite_plan_input_is_refused_before_the_modeler() {
    let cases: [(ExtendedCommandId, SolidPrimitiveCommand, &str); 8] = [
        (
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Length {
                corner: [0.0, 0.0],
                length: 1.0,
                width: 1.0,
                height: 0.0,
            },
            "box.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Cube {
                corner: [0.0, 0.0],
                edge: -1.0,
            },
            "box.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Box,
            SolidPrimitiveCommand::Cube {
                corner: [f64::NAN, 0.0],
                edge: 1.0,
            },
            "box.non_finite_point:",
        ),
        (
            ExtendedCommandId::Cylinder,
            SolidPrimitiveCommand::CylinderPlan {
                base: PlanCircle::Diameter {
                    center: [0.0, 0.0],
                    diameter: 0.0,
                },
                height: 1.0,
            },
            "cylinder.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Cylinder,
            SolidPrimitiveCommand::CylinderPlan {
                base: PlanCircle::TwoPoint {
                    first: [1.0, 1.0],
                    second: [1.0, 1.0],
                },
                height: 1.0,
            },
            "cylinder.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Cone,
            SolidPrimitiveCommand::ConePlan {
                base: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 2.0,
                },
                top_radius: -1.0,
                height: 1.0,
            },
            "cone.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Sphere,
            SolidPrimitiveCommand::SphereDiameter {
                center: [0.0, 0.0],
                diameter: f64::INFINITY,
            },
            "sphere.degenerate_extent:",
        ),
        (
            ExtendedCommandId::Torus,
            SolidPrimitiveCommand::TorusPlan {
                ring: PlanCircle::Radius {
                    center: [0.0, 0.0],
                    radius: 5.0,
                },
                tube: PlanLength::Radius(0.0),
            },
            "torus.degenerate_extent:",
        ),
    ];
    for (kind, input, expected) in cases {
        let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
        let before = revision(&app);
        let error = run(&mut app, &mut session, kind, input)
            .expect_err("a degenerate construction is refused");
        let CadError::InvalidInput(text) = error else {
            panic!("{kind:?} refuses with InvalidInput");
        };
        assert!(text.starts_with(expected), "{kind:?}: {text}");
        assert!(
            specs.lock().unwrap().is_empty(),
            "{kind:?}: no modeler call"
        );
        assert_eq!(revision(&app), before, "{kind:?}");
        assert!(!app.can_undo(&DocumentId(1)), "{kind:?}");
        assert_eq!(entity_count(&app), 0, "{kind:?}");
    }
}

// ---- one transaction ----------------------------------------------------
#[test]
pub(crate) fn a_plan_construction_commits_one_body_in_one_undo_step() {
    let (mut app, mut session, _) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        ExtendedCommandId::Cylinder,
        SolidPrimitiveCommand::CylinderPlan {
            base: PlanCircle::Diameter {
                center: [5.0, 5.0],
                diameter: 4.0,
            },
            height: 10.0,
        },
    )
    .expect("CYLINDER DIAMETER creates a body");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .next()
        .expect("the committed row exists");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("CYLINDER must commit a Body3d");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    assert!(matches!(body.exact, BodyExact::Exact(_)));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), 0);
    assert!(!app.can_undo(&DocumentId(1)));
}
