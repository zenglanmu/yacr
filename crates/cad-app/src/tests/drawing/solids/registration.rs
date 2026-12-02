#![allow(unused_imports, unused_macros)]
use super::*;

impl SolidTessellator for StubTessellator {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.stub-tessellator".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into(), "BODY".into()],
            capabilities: vec!["nurbs-faces".into()],
        }
    }

    fn tessellate(
        &self,
        request: &TessellationRequest,
        _cancelled: &dyn Fn() -> bool,
    ) -> cad_domain::CadResult<TessellationResult> {
        Ok(TessellationResult {
            stamp: request.stamp.clone(),
            outcome: TessellationOutcome::Success {
                geometry: TessellationMesh {
                    mesh: cad_domain::Mesh {
                        vertices: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
                        triangles: vec![[0, 1, 2]],
                        normals: vec![p(0.0, 0.0, 1.0); 3],
                        face_sources: vec![Some(cad_domain::SubElementId {
                            source_key: "brep:face:0/1".into(),
                            topology_revision: Revision(0),
                        })],
                        colors: Vec::new(),
                        uvs: Vec::new(),
                        texture: None,
                        pbr: None,
                    },
                    edges: vec![vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)]],
                    precision: cad_domain::Precision::Approximate {
                        error_bound: Some(1.0e-2),
                    },
                },
                diagnostics: Vec::new(),
            },
        })
    }
}
#[test]
pub(crate) fn solid_body_uses_the_injected_mesher_and_keeps_the_neutral_refusal_without_one() {
    let brep = nurbs_top_box();

    // Without a mesher the NURBS face stays a missing face: the existing
    // `solid.tessellation_failed` refusal, not a half-drawn body.
    let error = crate::app_drawing::solids::solid_body(brep.clone(), None)
        .expect_err("the neutral tessellator has no NURBS mesher");
    let CadError::Unsupported(reason) = error else {
        panic!("a failed tessellation is Unsupported, got {error:?}");
    };
    assert!(
        reason.starts_with("solid.tessellation_failed: kernel.missing_face:"),
        "{reason}"
    );
    assert!(
        reason.contains("nurbs") && reason.contains("face 1"),
        "the refusal names the NURBS face: {reason}"
    );

    // With one, its facets are the committed display — and the exact B-rep is
    // still the body's authority (display is derived, never the source).
    let body = crate::app_drawing::solids::solid_body(brep, Some(&StubTessellator))
        .expect("the injected mesher draws the body");
    assert_eq!(body.display.mesh.triangles.len(), 1);
    assert_eq!(body.display.edges.len(), 1);
    assert!(matches!(
        body.display.precision,
        cad_domain::Precision::Approximate { .. }
    ));
    assert!(matches!(body.exact, BodyExact::Exact(_)));

    // The fallback is per **neutral failure**, not per body: a body the neutral
    // path cannot draw also delegates. Without a mesher it keeps the neutral
    // refusal by name; with one, the seam's mesh is the display (the exact B-rep
    // stays the authority).
    let error = crate::app_drawing::solids::solid_body(unsupported_surface_body(), None)
        .expect_err("without a mesher the neutral refusal stands");
    let CadError::Unsupported(reason) = error else {
        panic!("a failed tessellation is Unsupported, got {error:?}");
    };
    assert!(
        reason.starts_with("solid.tessellation_failed: kernel.unsupported_surface:"),
        "{reason}"
    );
    let body =
        crate::app_drawing::solids::solid_body(unsupported_surface_body(), Some(&StubTessellator))
            .expect("an injected mesher draws the body the neutral path cannot");
    assert_eq!(body.display.mesh.triangles.len(), 1);
}
