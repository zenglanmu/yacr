#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn square_face(id: u32, normal: [f64; 3], corners: [[f64; 3]; 4]) -> BrepFace {
    // The frame only has to be non-parallel to the normal; the toy B-rep is
    // never tessellated in these tests.
    let u_dir = if normal[0].abs() > 0.5 {
        p(0.0, 1.0, 0.0)
    } else {
        p(1.0, 0.0, 0.0)
    };
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: p(corners[0][0], corners[0][1], corners[0][2]),
            normal: p(normal[0], normal[1], normal[2]),
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..4)
                .map(|i| {
                    let a = corners[i];
                    let b = corners[(i + 1) % 4];
                    BrepCurve::Line {
                        start: p(a[0], a[1], a[2]),
                        end: p(b[0], b[1], b[2]),
                    }
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    }
}
/// A closed unit cube with outward-wound planar faces, as an exact operand.
pub(crate) fn cube_brep() -> BrepData {
    let faces = vec![
        square_face(
            0,
            [0.0, 0.0, -1.0],
            [
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 1.0, 0.0],
                [1.0, 0.0, 0.0],
            ],
        ),
        square_face(
            1,
            [0.0, 0.0, 1.0],
            [
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 1.0, 1.0],
                [0.0, 1.0, 1.0],
            ],
        ),
        square_face(
            2,
            [-1.0, 0.0, 0.0],
            [
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 1.0, 1.0],
                [0.0, 1.0, 0.0],
            ],
        ),
        square_face(
            3,
            [1.0, 0.0, 0.0],
            [
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [1.0, 1.0, 1.0],
                [1.0, 0.0, 1.0],
            ],
        ),
        square_face(
            4,
            [0.0, -1.0, 0.0],
            [
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 1.0],
                [0.0, 0.0, 1.0],
            ],
        ),
        square_face(
            5,
            [0.0, 1.0, 0.0],
            [
                [0.0, 1.0, 0.0],
                [0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, 0.0],
            ],
        ),
    ];
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}
pub(crate) fn stamp() -> TaskStamp {
    TaskStamp::new(DocumentId(1), 1)
}
pub(crate) fn request<'a>(operation: SolidOperation<'a>) -> SolidRequest<'a> {
    SolidRequest {
        stamp: stamp(),
        operation,
    }
}
pub(crate) fn box_spec() -> PrimitiveSpec {
    PrimitiveSpec::Box {
        origin: p(0.0, 0.0, 0.0),
        length: 1.0,
        width: 2.0,
        height: 3.0,
    }
}
pub(crate) fn cylinder_spec() -> PrimitiveSpec {
    PrimitiveSpec::Cylinder {
        origin: p(0.0, 0.0, 0.0),
        radius: 1.0,
        height: 2.0,
    }
}
pub(crate) fn assert_dimension_error(spec: PrimitiveSpec) {
    let error = spec
        .validate()
        .expect_err("degenerate primitive must be rejected");
    assert_eq!(
        error.code,
        codes::SOLID_INVALID_DIMENSION,
        "unexpected code for {spec:?}: {error}"
    );
}

// ---- Primitive validation ----
#[test]
pub(crate) fn primitive_validation_rejects_zero_negative_and_non_finite() {
    let o = p(0.0, 0.0, 0.0);
    assert_dimension_error(PrimitiveSpec::Box {
        origin: o,
        length: 0.0,
        width: 1.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Box {
        origin: o,
        length: -1.0,
        width: 1.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Box {
        origin: o,
        length: 1.0,
        width: 1.0,
        height: f64::NAN,
    });
    assert_dimension_error(PrimitiveSpec::Wedge {
        origin: o,
        length: 1.0,
        width: f64::INFINITY,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Pyramid {
        base_center: o,
        length: 0.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Cylinder {
        origin: o,
        radius: -2.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Sphere {
        origin: o,
        radius: f64::NAN,
    });
    assert_dimension_error(PrimitiveSpec::Cone {
        origin: o,
        radius_bottom: 0.0,
        radius_top: 0.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Cone {
        origin: o,
        radius_bottom: 1.0,
        radius_top: -1.0,
        height: 1.0,
    });
    assert_dimension_error(PrimitiveSpec::Torus {
        origin: o,
        major_radius: 1.0,
        minor_radius: 0.0,
    });
}
#[test]
pub(crate) fn primitive_validation_rejects_non_finite_origin() {
    let error = PrimitiveSpec::Sphere {
        origin: p(f64::NAN, 0.0, 0.0),
        radius: 1.0,
    }
    .validate()
    .expect_err("non-finite origin must be rejected");
    assert_eq!(error.code, codes::SOLID_INVALID_POINT);
    assert!(error.message.contains("origin.x"));
}
#[test]
pub(crate) fn primitive_validation_accepts_well_formed_specs() {
    let o = p(0.0, 0.0, 0.0);
    let specs = [
        box_spec(),
        PrimitiveSpec::Wedge {
            origin: o,
            length: 1.0,
            width: 1.0,
            height: 1.0,
        },
        PrimitiveSpec::Pyramid {
            base_center: o,
            length: 1.0,
            height: 1.0,
        },
        cylinder_spec(),
        PrimitiveSpec::Sphere {
            origin: o,
            radius: 1.0,
        },
        // A full cone (apex) is valid with `radius_top == 0`.
        PrimitiveSpec::Cone {
            origin: o,
            radius_bottom: 1.0,
            radius_top: 0.0,
            height: 1.0,
        },
        PrimitiveSpec::Torus {
            origin: o,
            major_radius: 2.0,
            minor_radius: 0.5,
        },
    ];
    for spec in specs {
        spec.validate().unwrap_or_else(|e| panic!("{spec:?}: {e}"));
    }
}

// ---- Request validation ----
#[test]
pub(crate) fn request_validation_rejects_bad_density() {
    let brep = cube_brep();
    for density in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let req = request(SolidOperation::MassProperties {
            brep: &brep,
            density,
        });
        let error = req
            .validate()
            .expect_err("non-positive density must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_DENSITY);
    }
    request(SolidOperation::MassProperties {
        brep: &brep,
        density: 7.85,
    })
    .validate()
    .expect("a positive density is valid");
}
#[test]
pub(crate) fn fillet_validation_rejects_bad_radii_and_selectors() {
    let brep = cube_brep();
    let selector = SolidEdgeSelector::NearestToPoint(p(0.0, 0.5, 0.0));

    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY, MAX_FILLET_RADIUS + 1.0] {
        let req = request(SolidOperation::Fillet {
            brep: &brep,
            selector,
            radius,
        });
        let error = req
            .validate()
            .expect_err("a non-positive/oversized radius must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_DIMENSION, "{error}");
        assert!(error.message.contains("radius"), "{error}");
    }

    // A non-finite selector point is bad input, not an unsupported operation.
    let req = request(SolidOperation::Fillet {
        brep: &brep,
        selector: SolidEdgeSelector::NearestToPoint(p(f64::NAN, 0.0, 0.0)),
        radius: 0.1,
    });
    let error = req
        .validate()
        .expect_err("a non-finite selector point must be rejected");
    assert_eq!(error.code, codes::SOLID_INVALID_POINT, "{error}");

    // An empty operand is rejected before any selector work.
    let empty = BrepData::default();
    let error = request(SolidOperation::Fillet {
        brep: &empty,
        selector,
        radius: 0.1,
    })
    .validate()
    .expect_err("an empty fillet operand must be rejected");
    assert_eq!(error.code, codes::SOLID_EMPTY_OPERAND, "{error}");

    // Well-formed requests pass, including the maximum accepted radius.
    for radius in [0.1, MAX_FILLET_RADIUS] {
        request(SolidOperation::Fillet {
            brep: &brep,
            selector,
            radius,
        })
        .validate()
        .unwrap_or_else(|error| panic!("{radius}: {error}"));
    }
}
#[test]
pub(crate) fn request_validation_rejects_empty_operands() {
    let empty = BrepData::default();
    let solid = cube_brep();
    for req in [
        request(SolidOperation::Boolean {
            op: BooleanOp::Union,
            left: &empty,
            right: &solid,
        }),
        request(SolidOperation::Boolean {
            op: BooleanOp::Subtract,
            left: &solid,
            right: &empty,
        }),
        request(SolidOperation::Transform {
            brep: &empty,
            transform: &Transform3::identity(),
        }),
        request(SolidOperation::MassProperties {
            brep: &empty,
            density: 1.0,
        }),
    ] {
        let error = req.validate().expect_err("empty operand must be rejected");
        assert_eq!(error.code, codes::SOLID_EMPTY_OPERAND);
    }
}
#[test]
pub(crate) fn chamfer_validation_rejects_bad_distances_and_selectors() {
    let brep = cube_brep();
    let selector = SolidEdgeSelector::NearestToPoint(p(0.0, 0.5, 0.0));

    for distance in [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        MAX_CHAMFER_DISTANCE + 1.0,
    ] {
        let req = request(SolidOperation::Chamfer {
            brep: &brep,
            selector,
            distance,
            second: None,
        });
        let error = req
            .validate()
            .expect_err("a non-positive/oversized distance must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_DIMENSION, "{error}");
        assert!(error.message.contains("distance"), "{error}");
    }

    // The second set-back has exactly the same rule as the first.
    for second in [0.0, -0.5, f64::NAN, MAX_CHAMFER_DISTANCE + 1.0] {
        let req = request(SolidOperation::Chamfer {
            brep: &brep,
            selector,
            distance: 0.1,
            second: Some(second),
        });
        let error = req
            .validate()
            .expect_err("an invalid second distance must be rejected");
        assert_eq!(error.code, codes::SOLID_INVALID_DIMENSION, "{error}");
        assert!(error.message.contains("second"), "{error}");
    }

    // A non-finite selector point is bad input, not an unsupported operation.
    let req = request(SolidOperation::Chamfer {
        brep: &brep,
        selector: SolidEdgeSelector::NearestToPoint(p(f64::NAN, 0.0, 0.0)),
        distance: 0.1,
        second: None,
    });
    let error = req
        .validate()
        .expect_err("a non-finite selector point must be rejected");
    assert_eq!(error.code, codes::SOLID_INVALID_POINT, "{error}");

    // An empty operand is rejected before any selector work.
    let empty = BrepData::default();
    let error = request(SolidOperation::Chamfer {
        brep: &empty,
        selector,
        distance: 0.1,
        second: None,
    })
    .validate()
    .expect_err("an empty chamfer operand must be rejected");
    assert_eq!(error.code, codes::SOLID_EMPTY_OPERAND, "{error}");

    // Well-formed requests pass, including the maximum accepted distance.
    for (distance, second) in [
        (0.1, None),
        (0.1, Some(0.2)),
        (MAX_CHAMFER_DISTANCE, Some(MAX_CHAMFER_DISTANCE)),
    ] {
        request(SolidOperation::Chamfer {
            brep: &brep,
            selector,
            distance,
            second,
        })
        .validate()
        .unwrap_or_else(|error| panic!("({distance}, {second:?}): {error}"));
    }
}
