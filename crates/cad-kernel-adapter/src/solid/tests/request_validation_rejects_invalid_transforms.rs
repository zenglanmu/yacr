#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn request_validation_rejects_invalid_transforms() {
    let brep = cube_brep();
    let identity = Transform3::identity();

    let mut non_finite = identity.matrix;
    non_finite[0][0] = f64::NAN;
    let mut non_affine = identity.matrix;
    non_affine[3][3] = 2.0;

    for transform in [
        Transform3 { matrix: non_finite },
        Transform3 { matrix: non_affine },
        // Singular: a zero uniform scale collapses the body.
        Transform3::scale(0.0),
    ] {
        let req = request(SolidOperation::Transform {
            brep: &brep,
            transform: &transform,
        });
        let error = req
            .validate()
            .expect_err("invalid transform must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_TRANSFORM);
    }

    request(SolidOperation::Transform {
        brep: &brep,
        transform: &Transform3::translation(p(10.0, 0.0, 0.0)),
    })
    .validate()
    .expect("an affine translation is valid");
}

// ---- Capability probing ----
#[test]
pub(crate) fn offset_face_validation_accepts_either_sign_and_rejects_zero() {
    let brep = cube_brep();
    let selector = SolidFaceSelector::NearestToPoint(p(0.0, 0.0, 1.0));

    // Both signs are meaningful (pull/push); zero and non-finite values are not.
    for distance in [1.0, -1.0, MAX_OFFSET_FACE_DISTANCE] {
        let req = request(SolidOperation::OffsetFace {
            brep: &brep,
            selector,
            distance,
        });
        req.validate()
            .unwrap_or_else(|error| panic!("{distance} refused: {error}"));
    }
    for distance in [0.0, f64::NAN, f64::INFINITY, MAX_OFFSET_FACE_DISTANCE + 1.0] {
        let req = request(SolidOperation::OffsetFace {
            brep: &brep,
            selector,
            distance,
        });
        let error = req
            .validate()
            .expect_err("a zero/non-finite/oversized distance must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_DIMENSION, "{error}");
    }

    // A non-finite selector point is bad input, not an unsupported operation.
    let req = request(SolidOperation::OffsetFace {
        brep: &brep,
        selector: SolidFaceSelector::NearestToPoint(p(f64::NAN, 0.0, 0.0)),
        distance: 1.0,
    });
    let error = req
        .validate()
        .expect_err("a non-finite selector point must be rejected");
    assert_eq!(error.code, codes::SOLID_INVALID_POINT, "{error}");

    // An empty operand is rejected before any selector work.
    let empty = BrepData::default();
    let error = request(SolidOperation::OffsetFace {
        brep: &empty,
        selector,
        distance: 1.0,
    })
    .validate()
    .expect_err("an empty operand must be rejected");
    assert_eq!(error.code, codes::SOLID_EMPTY_OPERAND, "{error}");
}
#[test]
pub(crate) fn capability_probe_reports_per_family_flags() {
    let brep = cube_brep();
    let transform = Transform3::identity();
    let box_op = SolidOperation::Primitive { spec: box_spec() };
    let cylinder_op = SolidOperation::Primitive {
        spec: cylinder_spec(),
    };
    let boolean_op = SolidOperation::Boolean {
        op: BooleanOp::Union,
        left: &brep,
        right: &brep,
    };
    let transform_op = SolidOperation::Transform {
        brep: &brep,
        transform: &transform,
    };
    let mass_op = SolidOperation::MassProperties {
        brep: &brep,
        density: 1.0,
    };
    let chamfer_op = SolidOperation::Chamfer {
        brep: &brep,
        selector: SolidEdgeSelector::NearestToPoint(p(0.0, 0.0, 0.0)),
        distance: 0.1,
        second: None,
    };
    let fillet_op = SolidOperation::Fillet {
        brep: &brep,
        selector: SolidEdgeSelector::NearestToPoint(p(0.0, 0.0, 0.0)),
        radius: 0.1,
    };
    let offset_face_op = SolidOperation::OffsetFace {
        brep: &brep,
        selector: SolidFaceSelector::NearestToPoint(p(0.0, 0.0, 1.0)),
        distance: 1.0,
    };
    let profile = [
        cad_domain::BrepCurve::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        cad_domain::BrepCurve::Line {
            start: p(1.0, 0.0, 0.0),
            end: p(0.0, 0.0, 0.0),
        },
    ];
    let extrude_profile_op = SolidOperation::ExtrudeProfile {
        profile: &profile,
        direction: p(0.0, 0.0, 1.0),
        distance: 1.0,
    };

    let mut caps = ModelerCapabilities::default();
    assert!(!caps.supports(&box_op));
    assert!(!caps.supports(&cylinder_op));
    assert!(!caps.supports(&boolean_op));
    assert!(!caps.supports(&chamfer_op));
    assert!(!caps.supports(&fillet_op));
    assert!(!caps.supports(&offset_face_op));
    assert!(!caps.supports(&extrude_profile_op));
    assert!(!caps.supports(&mass_op));
    // A similarity transform is the seam's baseline, not a declared capability.
    assert!(caps.supports(&transform_op));

    caps.primitives.box_primitive = true;
    assert!(caps.supports(&box_op));
    assert!(!caps.supports(&cylinder_op));
    assert!(!caps.supports(&chamfer_op));

    caps.primitives = ModelerPrimitives::all();
    assert!(caps.supports(&cylinder_op));
    assert_eq!(box_op.primitive_kind(), Some(PrimitiveKind::Box));
    assert_eq!(boolean_op.primitive_kind(), None);

    caps.booleans = true;
    assert!(caps.supports(&boolean_op));
    caps.mass_properties = true;
    assert!(caps.supports(&mass_op));
    // Chamfer is its own family flag: booleans/mass do not imply it.
    assert!(!caps.supports(&chamfer_op));
    caps.chamfer = true;
    assert!(caps.supports(&chamfer_op));
    // The round is its own family flag, not implied by the chamfer.
    assert!(!caps.supports(&fillet_op));
    caps.fillet = true;
    assert!(caps.supports(&fillet_op));
    // The one-face move is its own flag, not implied by the chamfer.
    assert!(!caps.supports(&offset_face_op));
    caps.offset_face = true;
    assert!(caps.supports(&offset_face_op));
    // Profile extrusion is its own flag too.
    assert!(!caps.supports(&extrude_profile_op));
    caps.extrude_profile = true;
    assert!(caps.supports(&extrude_profile_op));
    // ... and the flag does not imply the P2 families that are still absent.
    assert!(!caps.shell && !caps.nurbs);

    // Family tags are stable contract values.
    assert_eq!(box_op.family().as_str(), "primitive");
    assert_eq!(boolean_op.family(), SolidOperationFamily::Boolean);
    assert_eq!(chamfer_op.family().as_str(), "chamfer");
    assert_eq!(fillet_op.family().as_str(), "fillet");
    assert_eq!(offset_face_op.family().as_str(), "offset_face");
    assert_eq!(extrude_profile_op.family().as_str(), "extrude_profile");
    assert_eq!(transform_op.family().as_str(), "transform");
    assert_eq!(mass_op.family().as_str(), "mass_properties");
}
/// The `nurbs` flag is **load-bearing**, not documentation: a curved operand is
/// refused by the capability probe itself when the modeler does not claim it,
/// with its own stable code, while a planar operand is unaffected.
#[test]
pub(crate) fn a_curved_operand_needs_the_nurbs_capability() {
    let mut curved = cube_brep();
    curved.shells[0].faces[0].surface = BrepSurface::Cylinder {
        origin: p(0.0, 0.0, 0.0),
        axis: p(0.0, 0.0, 1.0),
        ref_dir: p(1.0, 0.0, 0.0),
        radius: 1.0,
    };
    let planar = cube_brep();
    let transform = Transform3::identity();
    let ops = [
        SolidOperation::MassProperties {
            brep: &curved,
            density: 1.0,
        },
        SolidOperation::Boolean {
            op: BooleanOp::Union,
            left: &planar,
            right: &curved,
        },
        SolidOperation::Chamfer {
            brep: &curved,
            selector: SolidEdgeSelector::NearestToPoint(p(0.0, 0.0, 0.0)),
            distance: 0.1,
            second: None,
        },
        SolidOperation::OffsetFace {
            brep: &curved,
            selector: SolidFaceSelector::NearestToPoint(p(0.0, 0.0, 0.0)),
            distance: 0.1,
        },
    ];

    let mut caps = ModelerCapabilities {
        primitives: ModelerPrimitives::all(),
        booleans: true,
        mass_properties: true,
        chamfer: true,
        offset_face: true,
        extrude_profile: false,
        revolve_profile: false,
        fillet: false,
        shell: false,
        nurbs: false,
    };
    for operation in &ops {
        assert!(requires_nurbs(operation), "the operand is curved");
        assert!(
            !caps.supports(operation),
            "a curved operand needs `nurbs`: {operation:?}"
        );
        assert_eq!(
            caps.refusal(operation).code,
            codes::SOLID_NURBS_NOT_SUPPORTED
        );
    }
    // A planar operand of the same family is unaffected...
    for operation in [
        SolidOperation::MassProperties {
            brep: &planar,
            density: 1.0,
        },
        SolidOperation::Boolean {
            op: BooleanOp::Union,
            left: &planar,
            right: &planar,
        },
    ] {
        assert!(!requires_nurbs(&operation));
        assert!(caps.supports(&operation));
    }
    // ...and a transform never reads an operand, so it stays the baseline.
    assert!(caps.supports(&SolidOperation::Transform {
        brep: &curved,
        transform: &transform,
    }));
    assert!(!requires_nurbs(&SolidOperation::Transform {
        brep: &curved,
        transform: &transform,
    }));

    // Claiming `nurbs` is exactly what switches the gate off.
    caps.nurbs = true;
    for operation in &ops {
        assert!(caps.supports(operation), "{operation:?}");
    }
}
/// A modeler with `nurbs: false` answers a curved operand with
/// `solid.nurbs_not_supported` — never a silent attempt and never the generic
/// "family unknown" code.
#[test]
pub(crate) fn a_modeler_without_nurbs_refuses_a_curved_operand_by_name() {
    let modeler = ToyModeler::new();
    let mut curved = cube_brep();
    curved.shells[0].faces[1].surface = BrepSurface::Sphere {
        center: p(0.5, 0.5, 0.5),
        radius: 0.5,
        u_dir: p(1.0, 0.0, 0.0),
        pole: p(0.0, 0.0, 1.0),
    };
    let req = request(SolidOperation::MassProperties {
        brep: &curved,
        density: 1.0,
    });
    let result = modeler.execute(&req, &|| false).expect("unsupported is Ok");
    let SolidOutcome::Unsupported { reason } = &result.outcome else {
        panic!("expected Unsupported, got {:?}", result.outcome);
    };
    assert_eq!(reason.code, codes::SOLID_NURBS_NOT_SUPPORTED);
    assert_eq!(reason.operation, SolidOperationFamily::MassProperties);
    assert!(reason.detail.contains("nurbs"), "{reason:?}");
    assert!(result.outcome.mass().is_none() && result.outcome.body().is_none());

    // The same request on a modeler that claims `nurbs` is not the probe's
    // business; the family flag and the operand both pass.
    let claiming = ToyModeler::new().with_nurbs();
    let result = claiming.execute(&req, &|| false).expect("not an Err");
    assert!(result.outcome.mass().is_some(), "{:?}", result.outcome);
}

// ---- Outcome accessors ----
#[test]
pub(crate) fn outcome_accessors_separate_body_and_mass() {
    let note = Diagnostic {
        object: None,
        code: "test.note".into(),
        message: "non-fatal note".into(),
    };

    let body = SolidOutcome::Success(SolidProduct::Body {
        brep: cube_brep(),
        diagnostics: vec![note.clone()],
    });
    assert!(body.is_success());
    assert!(body.product().is_some());
    assert_eq!(body.body().map(BrepData::face_count), Some(6));
    assert!(body.mass().is_none());
    assert_eq!(body.diagnostics().len(), 1);
    assert!(body.unsupported().is_none());

    let mass = SolidOutcome::Success(SolidProduct::Mass(SolidMassProperties {
        volume: 1.0,
        surface_area: 6.0,
        centroid: p(0.5, 0.5, 0.5),
        inertia: None,
        density: 2.5,
        accuracy: MassAccuracy::Requested { relative: 1e-6 },
    }));
    assert!(mass.is_success());
    assert!(mass.body().is_none());
    assert_eq!(mass.mass().expect("mass product").density, 2.5);
    assert!(mass.diagnostics().is_empty());

    let unsupported = SolidOutcome::Unsupported {
        reason: SolidUnsupportedReason {
            code: codes::SOLID_UNSUPPORTED,
            operation: SolidOperationFamily::Boolean,
            detail: "no boolean kernel".into(),
        },
    };
    assert!(!unsupported.is_success());
    assert!(unsupported.product().is_none());
    assert!(unsupported.body().is_none());
    assert!(unsupported.mass().is_none());
    assert!(unsupported.diagnostics().is_empty());
    assert_eq!(
        unsupported.unsupported().map(|r| r.code),
        Some(codes::SOLID_UNSUPPORTED)
    );

    let failed = SolidOutcome::Failed {
        diagnostics: vec![Diagnostic {
            object: None,
            code: codes::SOLID_FAILED.into(),
            message: "empty boolean result".into(),
        }],
    };
    assert!(!failed.is_success());
    assert!(failed.product().is_none());
    assert_eq!(failed.diagnostics().len(), 1);
    assert!(failed.unsupported().is_none());
}

// ---- A toy modeler: object safety and Send + Sync ----
pub(crate) struct ToyModeler {
    pub(crate) caps: ModelerCapabilities,
}
impl ToyModeler {
    fn with_nurbs(mut self) -> Self {
        self.caps.nurbs = true;
        self
    }

    pub(crate) fn new() -> Self {
        let primitives = ModelerPrimitives {
            box_primitive: true,
            ..ModelerPrimitives::default()
        };
        ToyModeler {
            caps: ModelerCapabilities {
                primitives,
                booleans: false,
                mass_properties: true,
                chamfer: false,
                offset_face: false,
                extrude_profile: false,
                revolve_profile: false,
                fillet: false,
                shell: false,
                nurbs: false,
            },
        }
    }
}
