#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn similarity_transform_scales_a_body_and_non_uniform_is_refused() {
    let modeler = SolidCoreModeler::new();
    let brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let scaled = body(execute(
        &modeler,
        SolidOperation::Transform {
            brep: &brep,
            transform: &Transform3::scale(2.0),
        },
    ));
    assert!((volume(&modeler, &scaled) - 8.0).abs() < 1e-9);

    let mut shear = Transform3::identity().matrix;
    shear[0][1] = 1.0;
    let mut non_uniform = Transform3::identity().matrix;
    non_uniform[0][0] = 2.0;
    for transform in [
        Transform3 { matrix: shear },
        Transform3 {
            matrix: non_uniform,
        },
    ] {
        let outcome = execute(
            &modeler,
            SolidOperation::Transform {
                brep: &brep,
                transform: &transform,
            },
        );
        assert_eq!(unsupported_code(&outcome), NONUNIFORM_TRANSFORM);
        assert!(outcome.body().is_none());
    }
}
#[test]
pub(crate) fn pre_cancelled_request_returns_cancelled() {
    let modeler = SolidCoreModeler::new();
    let primitive = request(SolidOperation::Primitive {
        spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
    });
    assert_eq!(
        execute_solid(&modeler, &primitive, &|| true).unwrap_err(),
        CadError::Cancelled
    );
    // Cancellation also wins over an invalid request.
    let invalid = request(SolidOperation::Primitive {
        spec: box_spec(p(0.0, 0.0, 0.0), 0.0, 1.0, 1.0),
    });
    assert_eq!(
        execute_solid(&modeler, &invalid, &|| true).unwrap_err(),
        CadError::Cancelled
    );
}
#[test]
pub(crate) fn invalid_input_is_rejected_before_kernel_work() {
    let modeler = SolidCoreModeler::new();
    let request = request(SolidOperation::Primitive {
        spec: box_spec(p(0.0, 0.0, 0.0), -1.0, 1.0, 1.0),
    });
    match execute_solid(&modeler, &request, &never()).unwrap_err() {
        CadError::InvalidInput(message) => {
            assert!(message.contains("solid.invalid_dimension"), "{message}");
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn two_threads_share_one_modeler_and_both_succeed() {
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    let workers: Vec<_> = (0..2)
        .map(|index| {
            let modeler = Arc::clone(&modeler);
            std::thread::spawn(move || -> SolidResult {
                let request = SolidRequest {
                    stamp: TaskStamp::new(DocumentId(1), 1),
                    operation: SolidOperation::Primitive {
                        spec: box_spec(p(index as f64 * 4.0, 0.0, 0.0), 1.0, 2.0, 3.0),
                    },
                };
                execute_solid(modeler.as_ref(), &request, &never()).expect("box")
            })
        })
        .collect();
    let mut volumes = Vec::new();
    for worker in workers {
        let result = worker.join().expect("worker thread");
        let brep = result
            .outcome
            .product()
            .and_then(|product| product.body())
            .expect("body product")
            .clone();
        volumes.push(volume(modeler.as_ref(), &brep));
    }
    assert_eq!(volumes.len(), 2);
    for value in volumes {
        assert!((value - 6.0).abs() < 1e-9, "volume {value}");
    }
}

// ---- M1/M2 regressions: implausible bodies and their codes ----------------
#[test]
pub(crate) fn probe_a_reversed_face_is_refused_not_measured() {
    let modeler = SolidCoreModeler::new();
    let mut brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 2.0, 2.0, 2.0),
        },
    ));
    brep.shells[0].faces[0].reversed = true;
    let outcome = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &brep,
            density: 1.0,
        },
    );
    assert_eq!(unsupported_code(&outcome), LIFT_UNSUPPORTED);
    assert!(outcome.mass().is_none(), "no number may be returned");
    assert!(outcome.body().is_none());
}
#[test]
pub(crate) fn probe_a_duplicated_face_is_refused_not_measured() {
    let modeler = SolidCoreModeler::new();
    let mut brep = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 2.0, 2.0, 2.0),
        },
    ));
    let duplicate = brep.shells[0].faces[0].clone();
    brep.shells[0].faces.push(duplicate);
    let outcome = execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &brep,
            density: 1.0,
        },
    );
    assert_eq!(unsupported_code(&outcome), LIFT_UNSUPPORTED);
    assert!(outcome.mass().is_none());
}

// ---- P2.0: straight chamfer on one planar edge ----------------------------
/// The unit cube's edge from (0, 0, 0) to (0, 1, 0): the bottom/left corner
/// along Y, shared by the `z = 0` and `x = 0` faces.
pub(crate) fn chamfer_selector() -> SolidEdgeSelector {
    SolidEdgeSelector::NearestToPoint(p(0.0, 0.5, 0.0))
}
#[test]
pub(crate) fn chamfered_unit_edge_removes_its_triangular_prism() {
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));

    let distance = 0.1;
    let chamfered = body(execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &unit,
            selector: chamfer_selector(),
            distance,
            second: None,
        },
    ));

    // P2.0's whole point: a straight chamfer between two planes produces only
    // planes, so the neutral model can carry it and it re-lifts.
    assert!(
        faces(&chamfered).all(|face| matches!(face.surface, BrepSurface::Plane { .. })),
        "a straight chamfer must stay all-planar"
    );
    assert!(
        chamfered.face_count() > unit.face_count(),
        "the chamfer must add the cut face ({} -> {})",
        unit.face_count(),
        chamfered.face_count()
    );
    assert_eq!(chamfered.shells.len(), 1, "one closed shell");

    // Closed form for a symmetric 45 degree chamfer of one box edge:
    //   V = L * W * H - (d^2 / 2) * len(edge)
    // The cross-section perpendicular to the edge is a right isosceles triangle
    // with legs d (the two set-backs), extruded along the edge.
    let edge_length = 1.0;
    let expected = 1.0 - (distance * distance / 2.0) * edge_length;
    let mass = *execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &chamfered,
            density: 1.0,
        },
    )
    .mass()
    .expect("the chamfered body lifts again for mass properties");
    assert!(
        (mass.volume - expected).abs() < 1e-6,
        "volume {} != {expected}",
        mass.volume
    );

    // Watertight through this repository's own tessellator: no missing face, no
    // open edge, no dropped shell.
    match cad_kernel_adapter::tessellate_exchange(
        &cad_kernel_adapter::SolidExchange::Brep(chamfered.clone()),
        cad_kernel_adapter::TessellationTolerance::default(),
        cad_kernel_adapter::TessellationBudget::default(),
    ) {
        cad_kernel_adapter::TessellationOutcome::Success { geometry, .. } => {
            assert!(!geometry.is_empty(), "empty chamfer mesh");
        }
        other => panic!("chamfered body is not watertight: {other:?}"),
    }
}
#[test]
pub(crate) fn chamfer_with_an_asymmetric_second_distance_removes_its_prism() {
    // The non-symmetric path is a real kernel path, not a silent
    // "second = distance". For set-backs `a` along the first face and `b` along
    // the second (perpendicular planes), the removed prism's cross-section is a
    // right triangle with legs a and b, so
    //   V = L·W·H − (a·b / 2) · len(edge).
    // The formula is symmetric in a and b, so it holds whichever face the kernel
    // measures first; a kernel that ignored `second` would leave 0.995, not 0.99.
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let chamfered = body(execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &unit,
            selector: chamfer_selector(),
            distance: 0.1,
            second: Some(0.2),
        },
    ));
    assert!(
        faces(&chamfered).all(|face| matches!(face.surface, BrepSurface::Plane { .. })),
        "an asymmetric straight chamfer must stay all-planar"
    );
    assert_eq!(chamfered.shells.len(), 1, "one closed shell");

    let expected = 1.0 - (0.1 * 0.2 / 2.0) * 1.0;
    let mass = *execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &chamfered,
            density: 1.0,
        },
    )
    .mass()
    .expect("the asymmetric chamfer lifts again");
    assert!(
        (mass.volume - expected).abs() < 1e-6,
        "asymmetric volume {} != {expected}",
        mass.volume
    );
}
#[test]
pub(crate) fn chamfer_on_a_wedge_base_edge_removes_its_prism() {
    // A second planar solid, so the capability is not "works on a box only".
    // The wedge's bottom face (z = 0) and back face (x = 0) meet at a convex
    // 90-degree dihedral along the edge from (0, 0, 0) to (0, 3, 0).
    let modeler = SolidCoreModeler::new();
    let length = 2.0;
    let width = 3.0;
    let height = 4.0;
    let wedge = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Wedge {
                origin: p(0.0, 0.0, 0.0),
                length,
                width,
                height,
            },
        },
    ));
    let distance = 0.1;
    let chamfered = body(execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &wedge,
            selector: SolidEdgeSelector::NearestToPoint(p(0.0, width / 2.0, 0.0)),
            distance,
            second: None,
        },
    ));
    assert!(
        faces(&chamfered).all(|face| matches!(face.surface, BrepSurface::Plane { .. })),
        "a chamfered wedge must stay all-planar"
    );
    assert_eq!(chamfered.shells.len(), 1, "one closed shell");

    // The wedge is a right triangular prism, V = L·W·H/2. The symmetric chamfer
    // removes a prism whose cross-section is a right isosceles triangle of legs
    // d along the edge's full length W:
    //   V = L·W·H/2 − (d² / 2) · W.
    let expected = length * width * height / 2.0 - (distance * distance / 2.0) * width;
    let mass = *execute(
        &modeler,
        SolidOperation::MassProperties {
            brep: &chamfered,
            density: 1.0,
        },
    )
    .mass()
    .expect("the chamfered wedge lifts again");
    assert!(
        (mass.volume - expected).abs() < 1e-6,
        "wedge volume {} != {expected}",
        mass.volume
    );
}
#[test]
pub(crate) fn chamfer_refuses_a_point_far_from_every_edge() {
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    // The cube's centre is 0.5 from every edge: far outside the pick tolerance
    // (1e-3 of the bounding-box diagonal), so nothing may be chamfered.
    let outcome = execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &unit,
            selector: SolidEdgeSelector::NearestToPoint(p(0.5, 0.5, 0.5)),
            distance: 0.1,
            second: None,
        },
    );
    assert_eq!(unsupported_code(&outcome), EDGE_NOT_FOUND);
    let reason = outcome.unsupported().expect("a structured refusal");
    assert_eq!(reason.operation.as_str(), "chamfer");
    assert!(reason.detail.contains("no edge lies within"), "{reason:?}");
    assert!(outcome.body().is_none(), "no body may be invented");
}
