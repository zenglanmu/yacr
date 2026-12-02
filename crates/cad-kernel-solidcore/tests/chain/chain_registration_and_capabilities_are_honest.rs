#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn registration_and_capabilities_are_honest() {
    let modeler = SolidCoreModeler::new();
    let registration = modeler.registration();
    assert_eq!(registration.type_key, TYPE_KEY);
    assert_eq!(registration.priority, 10);
    // The modeler only handles closed solids: `REGION`/`SURFACE` are sheet
    // bodies it neither creates nor consumes (P2's SURFACE family).
    assert_eq!(registration.entity_types, ["3DSOLID", "BODY"]);
    assert!(
        registration
            .capabilities
            .iter()
            .any(|entry| entry == &format!("solidcore.version={UPSTREAM_VERSION}")),
        "the pinned upstream version is advertised: {:?}",
        registration.capabilities
    );

    let capabilities = modeler.capabilities();
    for kind in [
        PrimitiveKind::Box,
        PrimitiveKind::Wedge,
        PrimitiveKind::Pyramid,
        PrimitiveKind::Cylinder,
        PrimitiveKind::Sphere,
        PrimitiveKind::Cone,
        PrimitiveKind::Torus,
    ] {
        assert!(
            capabilities.primitives.supports(kind),
            "{} must be declared",
            kind.as_str()
        );
    }
    assert!(capabilities.booleans);
    assert!(capabilities.mass_properties);
    // P2.0: the straight chamfer on one edge; P2.1c-2: the constant-radius
    // round on one edge. A shell or a NURBS *edit* is still absent.
    assert!(capabilities.chamfer);
    // P2.1b part 2: a curved (non-planar) face is lifted back into the kernel,
    // so the curved-operand capability is claimed.
    assert!(capabilities.nurbs);
    assert!(capabilities.fillet && !capabilities.shell);
    for entry in ["chamfer.sides", "fillet.round", "nurbs.faces"] {
        assert!(
            registration
                .capabilities
                .iter()
                .any(|advertised| advertised == entry),
            "the {entry} capability is advertised: {:?}",
            registration.capabilities
        );
    }
}
#[test]
pub(crate) fn object_safe_and_shareable_as_a_trait_object() {
    fn assert_send_sync<T: Send + Sync + ?Sized>() {}
    assert_send_sync::<dyn SolidModeler>();

    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    let brep = body(execute(
        modeler.as_ref(),
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 2.0, 3.0),
        },
    ));
    assert_eq!(brep.face_count(), 6);
    assert!((volume(modeler.as_ref(), &brep) - 6.0).abs() < 1e-9);
}
#[test]
pub(crate) fn authored_box_wedge_and_pyramid_have_their_closed_form_volumes() {
    let modeler = SolidCoreModeler::new();

    let box_brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 2.0, 3.0, 4.0),
        },
    ));
    assert_eq!(box_brep.face_count(), 6);
    assert!((volume(&modeler, &box_brep) - 24.0).abs() < 1e-9);

    let wedge_brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Wedge {
                origin: p(0.0, 0.0, 0.0),
                length: 2.0,
                width: 3.0,
                height: 4.0,
            },
        },
    ));
    assert_eq!(wedge_brep.face_count(), 5);
    assert!((volume(&modeler, &wedge_brep) - 12.0).abs() < 1e-9);

    let pyramid_brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Pyramid {
                base_center: p(0.0, 0.0, 0.0),
                length: 2.0,
                height: 3.0,
            },
        },
    ));
    assert_eq!(pyramid_brep.face_count(), 5);
    assert!((volume(&modeler, &pyramid_brep) - 4.0).abs() < 1e-9);
}
#[test]
pub(crate) fn subtract_corner_leaves_eleven_eighths() {
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let corner = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.5, 0.5, 0.5), 0.5, 0.5, 0.5),
        },
    ));
    let cut = body(execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Subtract,
            left: &unit,
            right: &corner,
        },
    ));
    // The result is still all-planar: it must lift again for mass properties.
    assert!((volume(&modeler, &cut) - 0.875).abs() < 1e-9);
}
#[test]
pub(crate) fn a_through_hole_keeps_its_inner_loop_and_measures_exactly() {
    let modeler = SolidCoreModeler::new();
    // A 2 x 2 x 2 cube minus a 1 x 1 column that pokes out of both faces.
    let outer = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 2.0, 2.0, 2.0),
        },
    ));
    let hole = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.5, 0.5, -0.5), 1.0, 1.0, 3.0),
        },
    ));
    let cut = body(execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Subtract,
            left: &outer,
            right: &hole,
        },
    ));

    // The top and bottom faces each carry the hole as an inner loop. This is the
    // shape that proves the closed-shell invariant does not over-reject holes.
    let inner_loops: usize = cut
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .map(|face| face.loops.len().saturating_sub(1))
        .sum();
    assert_eq!(inner_loops, 2, "top and bottom each gain one hole loop");

    let mass = *execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &cut,
            density: 1.0,
        },
    )
    .mass()
    .expect("the through-hole body lifts again");
    // Volume 8 - 2. Surface 24 (outer) - 2 (the two 1 x 1 openings) + 8 (the
    // four 1 x 2 hole walls) = 30.
    assert!(
        (mass.volume - 6.0).abs() < 1e-6,
        "volume {} != 6",
        mass.volume
    );
    assert!(
        (mass.surface_area - 30.0).abs() < 1e-5,
        "area {} != 30",
        mass.surface_area
    );
}
#[test]
pub(crate) fn a_disjoint_union_is_a_body_whose_next_lift_is_refused() {
    // The asymmetry the docs describe: a multi-shell result is a legitimate
    // body, so the boolean succeeds; the refusal arrives on the *next* lift
    // (mass properties here, another boolean below), not at the boolean.
    let modeler = SolidCoreModeler::new();
    let left = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let right = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(5.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let union = body(execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Union,
            left: &left,
            right: &right,
        },
    ));
    assert_eq!(
        union.shells.len(),
        2,
        "a disjoint union is returned with two closed shells"
    );

    let mass = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &union,
            density: 1.0,
        },
    );
    assert_eq!(unsupported_code(&mass), LIFT_UNSUPPORTED);
    assert!(mass.mass().is_none(), "no summed volume");

    let again = execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Union,
            left: &union,
            right: &left,
        },
    );
    assert_eq!(unsupported_code(&again), LIFT_UNSUPPORTED);
}
#[test]
pub(crate) fn a_cavity_result_is_refused_at_the_boolean_itself() {
    // The other half of the asymmetry: a *void region* (a fully enclosed cavity)
    // cannot be mapped on the way in, so the boolean that produces it refuses
    // immediately instead of handing out a body.
    let modeler = SolidCoreModeler::new();
    let shell = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 3.0, 3.0, 3.0),
        },
    ));
    let cavity = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(1.0, 1.0, 1.0), 1.0, 1.0, 1.0),
        },
    ));
    let outcome = execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Subtract,
            left: &shell,
            right: &cavity,
        },
    );
    assert_eq!(unsupported_code(&outcome), LIFT_UNSUPPORTED);
    assert!(outcome.body().is_none(), "no body for an unmappable cavity");
}
#[test]
pub(crate) fn empty_intersection_is_failed_never_a_success() {
    let modeler = SolidCoreModeler::new();
    let left = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let right = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(5.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let outcome = execute(
        &modeler,
        SolidOperation::Boolean {
            op: BooleanOp::Intersect,
            left: &left,
            right: &right,
        },
    );
    assert!(!outcome.is_success(), "{outcome:?}");
    assert!(outcome.body().is_none());
    let SolidOutcome::Failed { diagnostics } = &outcome else {
        panic!("expected Failed, got {outcome:?}");
    };
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, cad_kernel_solidcore::EMPTY_RESULT);
}
#[test]
pub(crate) fn mass_properties_of_a_unit_box_are_its_closed_forms() {
    let modeler = SolidCoreModeler::new();
    let brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let outcome = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &brep,
            density: 7.85,
        },
    );
    let mass = outcome.mass().expect("mass product");
    assert!((mass.volume - 1.0).abs() < 1e-9, "volume {}", mass.volume);
    assert!(
        (mass.surface_area - 6.0).abs() < 1e-6,
        "area {}",
        mass.surface_area
    );
    assert!(
        (mass.centroid.x - 0.5).abs() < 1e-9
            && (mass.centroid.y - 0.5).abs() < 1e-9
            && (mass.centroid.z - 0.5).abs() < 1e-9,
        "centroid {:?}",
        mass.centroid
    );
    assert_eq!(mass.density, 7.85);
    // Requested, never proved: the seam must not claim an analytic bound.
    assert!(matches!(
        mass.accuracy,
        cad_kernel_adapter::MassAccuracy::Requested { .. }
    ));
    // Inertia is the **mass** inertia at the requested density: the kernel's
    // unit-density tensor (diag((1+1)/12)) scaled by 7.85.
    let inertia = mass.inertia.expect("inertia tensor");
    for (axis, row) in inertia.iter().enumerate() {
        for (column, value) in row.iter().enumerate() {
            let expected = if axis == column { 7.85 / 6.0 } else { 0.0 };
            assert!(
                (value - expected).abs() < 1e-5,
                "inertia[{axis}][{column}] = {value}, expected {expected}"
            );
        }
    }
}
#[test]
pub(crate) fn density_scales_the_inertia_tensor_but_not_the_geometry() {
    let modeler = SolidCoreModeler::new();
    let brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let at = |density: f64| {
        *execute(
            &modeler,
            SolidOperation::MassProperties {
                brep: &brep,
                density,
            },
        )
        .mass()
        .expect("mass product")
    };
    let unit = at(1.0);
    let doubled = at(2.0);
    assert!(
        (doubled.volume - unit.volume).abs() < 1e-12,
        "volume is geometric"
    );
    assert!(
        (doubled.surface_area - unit.surface_area).abs() < 1e-12,
        "area is geometric"
    );
    assert_eq!(doubled.centroid, unit.centroid, "centroid is geometric");
    let unit_tensor = unit.inertia.expect("unit tensor");
    let doubled_tensor = doubled.inertia.expect("doubled tensor");
    for axis in 0..3 {
        for column in 0..3 {
            assert!(
                (doubled_tensor[axis][column] - 2.0 * unit_tensor[axis][column]).abs() < 1e-9,
                "inertia[{axis}][{column}] must double at density 2"
            );
        }
    }
}
