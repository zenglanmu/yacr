#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_unsupported_modeler_answer_is_a_stable_refusal_with_no_commit() {
    let (mut app, mut session, _) = app_with_modeler(Answer::Unsupported);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Cylinder,
                vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, 2.0)],
            ),
        )
        .expect_err("the fake modeler declines");
    assert_eq!(
        error,
        CadError::Unsupported("solid.unsupported: this fake modeler declines".into())
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}
#[test]
pub(crate) fn a_failed_kernel_answer_is_a_stable_refusal_with_no_commit() {
    let (mut app, mut session, _) = app_with_modeler(Answer::Failed);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Sphere,
                vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 2.0)],
            ),
        )
        .expect_err("the fake kernel failed");
    assert_eq!(
        error,
        // The outer prefix names the situation; the diagnostic's own code is
        // deliberately not repeated (`solid.kernel_failed: solid.kernel_failed:`).
        CadError::Unsupported("solid.kernel_failed: the fake kernel produced nothing".into())
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(entity_count(&app), 0);
}
#[test]
pub(crate) fn box_takes_opposite_corners_and_normalises_to_the_min_corner() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(5.0, 5.0, 5.0), p(2.0, 1.0, 0.0)]),
    )
    .expect("BOX");
    assert_eq!(
        *specs.lock().unwrap(),
        vec![PrimitiveSpec::Box {
            origin: p(2.0, 1.0, 0.0),
            length: 3.0,
            width: 4.0,
            height: 5.0,
        }]
    );
}
#[test]
pub(crate) fn the_seven_primitives_map_their_points_onto_the_seam_specs() {
    let cases: [(ExtendedCommandId, Vec<Point3>, PrimitiveSpec); 6] = [
        (
            ExtendedCommandId::Wedge,
            vec![p(0.0, 0.0, 0.0), p(4.0, 2.0, 0.0), p(0.0, 0.0, 3.0)],
            PrimitiveSpec::Wedge {
                origin: p(0.0, 0.0, 0.0),
                length: 4.0,
                width: 2.0,
                height: 3.0,
            },
        ),
        (
            ExtendedCommandId::Pyramid,
            vec![p(0.0, 0.0, 0.0), p(2.0, 2.0, 0.0), p(1.0, 1.0, 3.0)],
            PrimitiveSpec::Pyramid {
                base_center: p(1.0, 1.0, 0.0),
                length: 2.0,
                height: 3.0,
            },
        ),
        (
            ExtendedCommandId::Cylinder,
            vec![p(1.0, 1.0, 0.0), p(4.0, 1.0, 0.0), p(1.0, 1.0, 7.0)],
            PrimitiveSpec::Cylinder {
                origin: p(1.0, 1.0, 0.0),
                radius: 3.0,
                height: 7.0,
            },
        ),
        (
            ExtendedCommandId::Sphere,
            vec![p(0.0, 0.0, 0.0), p(0.0, 3.0, 4.0)],
            PrimitiveSpec::Sphere {
                origin: p(0.0, 0.0, 0.0),
                radius: 5.0,
            },
        ),
        (
            ExtendedCommandId::Cone,
            vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(0.0, 0.0, 5.0)],
            // A top point directly over the base centre is a full cone: r_top = 0.
            PrimitiveSpec::Cone {
                origin: p(0.0, 0.0, 0.0),
                radius_bottom: 2.0,
                radius_top: 0.0,
                height: 5.0,
            },
        ),
        (
            ExtendedCommandId::Torus,
            vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 0.0), p(5.0, 0.0, 1.0)],
            PrimitiveSpec::Torus {
                origin: p(0.0, 0.0, 0.0),
                major_radius: 5.0,
                minor_radius: 1.0,
            },
        ),
    ];
    for (ext, points, expected) in cases {
        let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
        let before = revision(&app);
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ext),
            CommandPayload::Points(points),
        )
        .unwrap_or_else(|error| panic!("{ext:?} creates a body: {error:?}"));
        assert_eq!(*specs.lock().unwrap(), vec![expected], "{ext:?}");
        assert_eq!(revision(&app), Revision(before.0 + 1), "{ext:?}");
    }
}
#[test]
pub(crate) fn cone_takes_a_frustum_top_radius_from_the_top_point() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Cone),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), p(1.0, 0.0, 4.0)]),
    )
    .expect("frustum");
    assert_eq!(
        *specs.lock().unwrap(),
        vec![PrimitiveSpec::Cone {
            origin: p(0.0, 0.0, 0.0),
            radius_bottom: 3.0,
            radius_top: 1.0,
            height: 4.0,
        }]
    );
}
#[test]
pub(crate) fn pyramid_rejects_a_rectangular_base_and_an_off_centre_apex() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);

    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Pyramid,
                vec![p(0.0, 0.0, 0.0), p(3.0, 2.0, 0.0), p(1.5, 1.0, 4.0)],
            ),
        )
        .expect_err("a rectangular base is not the seam's square pyramid");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("pyramid.invalid_base:")),
        "{error:?}"
    );

    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Pyramid,
                vec![p(0.0, 0.0, 0.0), p(2.0, 2.0, 0.0), p(1.0, 1.5, 4.0)],
            ),
        )
        .expect_err("the apex must be over the base centre");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("pyramid.invalid_base:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn wedge_normalises_reversed_base_corners_to_the_same_body() {
    // The documented convention is "tall face at the minimum-x corner", so the
    // point order of the base must not change the resulting spec.
    let forward = wedge_spec(p(0.0, 0.0, 0.0), p(4.0, 2.0, 0.0));
    let reversed = wedge_spec(p(4.0, 2.0, 0.0), p(0.0, 0.0, 0.0));
    assert_eq!(forward, reversed);
    assert_eq!(
        forward,
        PrimitiveSpec::Wedge {
            origin: p(0.0, 0.0, 0.0),
            length: 4.0,
            width: 2.0,
            height: 3.0,
        }
    );
}
pub(crate) fn wedge_spec(p0: Point3, p1: Point3) -> PrimitiveSpec {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Wedge),
        CommandPayload::Points(vec![p0, p1, p(0.0, 0.0, 3.0)]),
    )
    .expect("WEDGE");
    let recorded = specs.lock().unwrap().clone();
    assert_eq!(recorded.len(), 1);
    recorded[0]
}
#[test]
pub(crate) fn wedge_refuses_a_non_coplanar_base() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Wedge,
                vec![p(0.0, 0.0, 0.0), p(4.0, 2.0, 1.0), p(0.0, 0.0, 3.0)],
            ),
        )
        .expect_err("a tilted base has no single height");
    let text = invalid_input(error);
    assert!(text.starts_with("wedge.base_not_coplanar:"), "{text}");
    assert!(specs.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn pyramid_refuses_a_non_coplanar_base() {
    // The base plane is `z = p0.z = p1.z`; a tilted base must not silently take
    // the lower z (p1.z would be dropped).
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Pyramid,
                vec![p(0.0, 0.0, 0.0), p(2.0, 2.0, 1.0), p(1.0, 1.0, 4.0)],
            ),
        )
        .expect_err("a tilted base has no single plane");
    let text = invalid_input(error);
    assert!(text.starts_with("pyramid.base_not_coplanar:"), "{text}");
    assert!(specs.lock().unwrap().is_empty(), "no modeler call happened");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn cone_refuses_equal_radii_and_points_at_cylinder() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    // Base radius 2 and a top point 2 away from the axis: a straight tube.
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Cone,
                vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(2.0, 0.0, 5.0)],
            ),
        )
        .expect_err("equal radii are a cylinder");
    let text = invalid_input(error);
    assert!(text.starts_with("cone.equal_radii:"), "{text}");
    assert!(text.contains("CYLINDER"), "{text}");
    assert!(specs.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn elev_never_translates_an_explicitly_placed_solid() {
    // `ELEV` is the session elevation for *new* 2D objects; an explicit 3D body
    // carries its own Z and must land exactly where its points say.
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    session
        .drafting_extras
        .set_elev(10.0)
        .expect("a finite elevation is legal");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 2.0)]),
    )
    .expect("BOX");
    assert_eq!(
        *specs.lock().unwrap(),
        vec![PrimitiveSpec::Box {
            origin: p(0.0, 0.0, 0.0),
            length: 1.0,
            width: 1.0,
            height: 2.0,
        }],
        "the modeler sees the explicit points, not the ELEV offset"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let entity = drawing.entities().next().expect("the box row");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("BOX must commit a Body3d");
    };
    let brep = body.exact_brep().expect("exact");
    let (min, max) = cad_kernel_adapter::brep_bounds(brep).expect("bounds");
    // The fake modeler returns the unit-box fixture, so z runs 0..1; the point
    // of the assertion is that it starts at the explicit 0, not at ELEV's 10.
    assert_eq!(min.z, 0.0, "ELEV must not lift the body off z=0");
    assert_eq!(max.z, 1.0);
}
#[test]
pub(crate) fn torus_rejects_a_minor_radius_that_is_not_smaller_than_the_major() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Torus,
                vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(2.0, 0.0, 2.0)],
            ),
        )
        .expect_err("a tube as thick as the ring is not a torus");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("torus.degenerate_extent:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn primitives_with_a_non_positive_height_or_radius_are_refused() {
    let (mut app, mut session, specs) = app_with_modeler(Answer::Body);
    let before = revision(&app);
    // SPHERE with a coincident radius point.
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Sphere,
                vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0)],
            ),
        )
        .expect_err("zero radius");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("sphere.degenerate_extent:")),
        "{error:?}"
    );
    // CYLINDER whose top is below its base.
    let error = app
        .execute(
            &mut session,
            solid_command(
                ExtendedCommandId::Cylinder,
                vec![p(0.0, 0.0, 5.0), p(1.0, 0.0, 5.0), p(0.0, 0.0, 1.0)],
            ),
        )
        .expect_err("negative height");
    assert!(
        matches!(&error, CadError::InvalidInput(text) if text.starts_with("cylinder.degenerate_extent:")),
        "{error:?}"
    );
    assert!(specs.lock().unwrap().is_empty());
    assert_eq!(revision(&app), before);
}
/// The kind tags stay stable: they are the diagnostic prefixes above.
#[test]
pub(crate) fn primitive_kind_tags_are_stable() {
    assert_eq!(PrimitiveKind::Box.as_str(), "box");
    assert_eq!(PrimitiveKind::Torus.as_str(), "torus");
}

// ---- P2.1c part 1: the injected display mesher -----------------------------
/// The unit box whose `+Z` face is a degree-1x1 NURBS plane (weights exactly
/// `1.0`, its own `(u, v)` box): the smallest body the neutral tessellator cannot
/// draw and an injected mesher can.
pub(crate) fn nurbs_top_box() -> BrepData {
    let mut brep = unit_box();
    let top = &mut brep.shells[0].faces[1];
    assert!(matches!(top.surface, BrepSurface::Plane { .. }));
    top.surface = BrepSurface::Nurbs {
        u_knots: vec![0.0, 0.0, 1.0, 1.0],
        v_knots: vec![0.0, 0.0, 1.0, 1.0],
        points: vec![
            vec![[0.0, 0.0, 1.0, 1.0], [0.0, 1.0, 1.0, 1.0]],
            vec![[1.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]],
        ],
    };
    top.domain = Some([[0.0, 1.0], [0.0, 1.0]]);
    brep
}
/// A one-triangle stub mesher, so "the seam was used" is visible in the body.
pub(crate) struct StubTessellator;
