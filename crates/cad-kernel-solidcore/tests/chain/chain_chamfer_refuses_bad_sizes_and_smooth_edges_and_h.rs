#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn chamfer_refuses_bad_sizes_and_smooth_edges_and_honours_cancellation() {
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));

    // A zero or negative set-back is invalid input, rejected before the kernel.
    for distance in [0.0, -0.1] {
        let req = request(SolidOperation::Chamfer {
            brep: &unit,
            selector: chamfer_selector(),
            distance,
            second: None,
        });
        match execute_solid(&modeler, &req, &never()).unwrap_err() {
            CadError::InvalidInput(message) => {
                assert!(message.contains("solid.invalid_dimension"), "{message}");
            }
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }

    // A curved body now *lifts*, so what stops this chamfer is the **pick**: the
    // cylinder's only `Line` edge is the seam the writer reconstructs to close the
    // record, and a seam (both uses on one face) is not something a user can
    // select. Handing it to the kernel used to answer "this edge has no blend
    // (Smooth)" — naming an edge the caller never picked. Cutting a rim needs a
    // curve-edge selector (P2.2).
    let cylinder = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: PrimitiveSpec::Cylinder {
                origin: p(0.0, 0.0, 0.0),
                radius: 1.0,
                height: 2.0,
            },
        },
    ));
    let outcome = execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &cylinder,
            selector: SolidEdgeSelector::NearestToPoint(p(1.0, 0.0, 0.0)),
            distance: 0.1,
            second: None,
        },
    );
    assert_ne!(
        unsupported_code(&outcome),
        LIFT_REQUIRES_PLANAR,
        "a curved operand is no longer a curved-lift refusal"
    );
    assert_eq!(unsupported_code(&outcome), EDGE_NOT_FOUND);
    assert!(
        outcome
            .unsupported()
            .is_some_and(|reason| reason.detail.contains("seam")),
        "the pick names the seam it refuses to hand over: {outcome:?}"
    );
    assert!(outcome.body().is_none());

    // Cancellation wins before any work and leaves no product.
    let req = request(SolidOperation::Chamfer {
        brep: &unit,
        selector: chamfer_selector(),
        distance: 0.1,
        second: None,
    });
    assert_eq!(
        execute_solid(&modeler, &req, &|| true).unwrap_err(),
        CadError::Cancelled
    );
}
#[test]
pub(crate) fn chamfer_refusals_name_the_chamfer_family() {
    // A size the kernel cannot fit (larger than the unit box) is a geometric
    // chamfer refusal: `Unsupported` with the chamfer-specific code, never a
    // silent success or a plausible smaller cut.
    let modeler = SolidCoreModeler::new();
    let unit = body(execute(
        &modeler,
        SolidOperation::Primitive {
            spec: box_spec(p(0.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        },
    ));
    let outcome = execute(
        &modeler,
        SolidOperation::Chamfer {
            brep: &unit,
            selector: chamfer_selector(),
            distance: 2.0,
            second: None,
        },
    );
    assert!(outcome.body().is_none(), "{outcome:?}");
    let reason = outcome.unsupported().unwrap_or_else(|| {
        panic!("a size too large for the faces must be Unsupported, got {outcome:?}")
    });
    assert_eq!(reason.code, CHAMFER_FAILED);
    assert_eq!(reason.operation.as_str(), "chamfer");
}
