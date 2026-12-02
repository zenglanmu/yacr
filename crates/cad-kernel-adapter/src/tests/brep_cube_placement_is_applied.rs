#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn brep_cube_placement_is_applied() {
    let mut brep = cube_brep(1.0);
    brep.placement = Some(BrepPlacement {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: pt(10.0, 0.0, 0.0),
        scale: 1.0,
    });
    let req = brep_request(brep);
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let mesh = result.outcome.mesh().unwrap();
    assert!(mesh.mesh.vertices.iter().all(|p| p.x >= 10.0 - 1e-9));
}
#[test]
pub(crate) fn brep_sphere_is_closed_and_monotone_in_tolerance() {
    let sphere = |tolerance: f64| {
        let brep = BrepData {
            shells: vec![BrepShell {
                id: 0,
                faces: vec![BrepFace {
                    id: 0,
                    surface: BrepSurface::Sphere {
                        center: pt(0.0, 0.0, 0.0),
                        radius: 1.0,
                        u_dir: pt(1.0, 0.0, 0.0),
                        pole: pt(0.0, 0.0, 1.0),
                    },
                    reversed: false,
                    loops: Vec::new(),
                    tolerance: None,
                    domain: None,
                }],
            }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        };
        let mut req = brep_request(brep);
        req.tolerance.linear_deflection = tolerance;
        let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
        assert!(
            matches!(result.outcome, TessellationOutcome::Success { .. }),
            "sphere must be a closed success: {:?}",
            result.outcome
        );
        let mesh = result.outcome.mesh().unwrap();
        assert!(mesh.triangle_count() > 0);
        let err = match mesh.precision {
            Precision::Approximate {
                error_bound: Some(e),
            } => e,
            ref other => panic!("sphere must report a chordal bound, got {other:?}"),
        };
        (mesh.triangle_count(), err)
    };
    let (coarse_tris, coarse_err) = sphere(0.5);
    let (fine_tris, fine_err) = sphere(0.05);
    assert!(
        fine_tris >= coarse_tris,
        "finer tolerance must not coarsen: {fine_tris} < {coarse_tris}"
    );
    assert!(
        fine_err <= coarse_err + 1e-12,
        "finer tolerance must not increase error: {fine_err} > {coarse_err}"
    );
}
#[test]
pub(crate) fn brep_budget_exceeded_is_reported_not_truncated() {
    let mut brep = BrepData::default();
    brep.shells.push(BrepShell {
        id: 0,
        faces: vec![BrepFace {
            id: 0,
            surface: BrepSurface::Sphere {
                center: pt(0.0, 0.0, 0.0),
                radius: 1.0,
                u_dir: pt(1.0, 0.0, 0.0),
                pole: pt(0.0, 0.0, 1.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        }],
    });
    let mut req = brep_request(brep);
    req.budget.max_faces = 2;
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Failed { diagnostics } = result.outcome else {
        panic!("over-budget sphere must fail, not truncate");
    };
    assert_eq!(diagnostics[0].code, codes::KERNEL_BUDGET_EXCEEDED);
}
#[test]
pub(crate) fn brep_partial_reports_missing_face_and_open_edge() {
    // A lone planar square plus one unsupported face: usable facets, with
    // the unsupported face and the square's open boundary both explicit.
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 7,
            faces: vec![
                plane_face(
                    0,
                    [0.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    &[
                        [0.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [1.0, 1.0, 0.0],
                        [0.0, 1.0, 0.0],
                    ],
                ),
                BrepFace {
                    id: 5,
                    surface: BrepSurface::Unsupported {
                        type_key: "nurbs-surface".into(),
                    },
                    reversed: false,
                    loops: Vec::new(),
                    tolerance: None,
                    domain: None,
                },
            ],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    let req = brep_request(brep);
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Partial {
        geometry,
        degradation,
        diagnostics,
    } = result.outcome
    else {
        panic!("expected Partial, got a different outcome");
    };
    assert_eq!(geometry.triangle_count(), 2);
    assert_eq!(degradation.missing_faces.len(), 1);
    assert_eq!(degradation.missing_faces[0].id, 5);
    assert!(!degradation.open_edges.is_empty());
    assert!(diagnostics
        .iter()
        .any(|d| d.code == codes::KERNEL_MISSING_FACE));
    assert!(diagnostics
        .iter()
        .any(|d| d.code == codes::KERNEL_OPEN_EDGE));
}
#[test]
pub(crate) fn brep_all_unsupported_is_unsupported_not_empty_success() {
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![BrepFace {
                id: 0,
                surface: BrepSurface::Unsupported {
                    type_key: "spline-surface".into(),
                },
                reversed: false,
                loops: Vec::new(),
                tolerance: None,
                domain: None,
            }],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    let req = brep_request(brep);
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Unsupported { reason } = result.outcome else {
        panic!("all-unsupported B-rep must be Unsupported");
    };
    assert_eq!(reason.code, codes::KERNEL_UNSUPPORTED_SURFACE);
    assert!(!reason.detail.is_empty());
}
#[test]
pub(crate) fn empty_brep_is_failed_not_success() {
    let req = brep_request(BrepData::default());
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Failed { diagnostics } = result.outcome else {
        panic!("empty B-rep must fail");
    };
    assert_eq!(diagnostics[0].code, codes::KERNEL_EMPTY_GEOMETRY);
}
#[test]
pub(crate) fn brep_tessellator_never_parses_raw_bytes() {
    let req = request(SolidExchange::Sat(b"ACIS ...".to_vec()));
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Unsupported { reason } = result.outcome else {
        panic!("raw SAT must stay unsupported");
    };
    assert_eq!(reason.code, codes::KERNEL_NO_ACIS_KERNEL);
    assert_eq!(reason.exchange, ExchangeKind::Sat);
}
#[test]
pub(crate) fn brep_tessellator_honours_cancellation() {
    let req = brep_request(cube_brep(1.0));
    assert_eq!(
        BrepTessellator.tessellate(&req, &|| true).unwrap_err(),
        CadError::Cancelled
    );
}

// ---- B-rep face identity on produced facets (ADR-0036 C3b) ----
/// Every facet a B-rep face produces carries that face's stable source id, one
/// entry per triangle, so a pick can map a display triangle back to the face.
#[test]
pub(crate) fn brep_cube_facets_carry_stable_face_sources() {
    let brep = cube_brep(1.0);
    let face_ids: Vec<u32> = brep
        .shells
        .iter()
        .flat_map(|shell| shell.faces.iter().map(|f| f.id))
        .collect();
    let req = brep_request(brep);
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let mesh = result.outcome.mesh().expect("cube must produce a mesh");

    assert_eq!(
        mesh.mesh.face_sources.len(),
        mesh.mesh.triangles.len(),
        "one source per triangle"
    );
    assert!(
        mesh.mesh.face_sources.iter().all(|s| s.is_some()),
        "every cube facet belongs to a face"
    );

    let mut keys: Vec<&str> = Vec::new();
    for source in &mesh.mesh.face_sources {
        let source = source.as_ref().unwrap();
        assert!(
            source.source_key.starts_with("brep:face:0/"),
            "unexpected source key {:?}",
            source.source_key
        );
        if !keys.contains(&source.source_key.as_str()) {
            keys.push(&source.source_key);
        }
    }
    assert_eq!(keys.len(), 6, "a box has six distinct faces: {keys:?}");

    // Every stamped face id is a real face of the input B-rep.
    for key in &keys {
        let face_id: u32 = key
            .rsplit('/')
            .next()
            .expect("key has a face id")
            .parse()
            .expect("face id is numeric");
        assert!(
            face_ids.contains(&face_id),
            "stamped face id {face_id} is not in the B-rep face set {face_ids:?}"
        );
    }
}
/// A curved face's facets all resolve to the cylinder face that produced them.
#[test]
pub(crate) fn brep_cylinder_facets_carry_the_face_id() {
    let ring = |z: f64| BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: pt(0.0, 0.0, z),
            normal: pt(0.0, 0.0, 1.0),
            u_dir: pt(1.0, 0.0, 0.0),
            radius: 1.0,
        }],
    };
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 1,
            faces: vec![BrepFace {
                id: 7,
                surface: BrepSurface::Cylinder {
                    origin: pt(0.0, 0.0, 0.0),
                    axis: pt(0.0, 0.0, 1.0),
                    ref_dir: pt(1.0, 0.0, 0.0),
                    radius: 1.0,
                },
                reversed: false,
                loops: vec![ring(0.0), ring(1.0)],
                tolerance: None,
                domain: None,
            }],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    let req = brep_request(brep);
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let mesh = result.outcome.mesh().expect("cylinder side must mesh");
    assert!(mesh.mesh.triangles.len() > 2, "the strip is many facets");
    assert_eq!(mesh.mesh.face_sources.len(), mesh.mesh.triangles.len());
    for source in &mesh.mesh.face_sources {
        assert_eq!(
            source.as_ref().map(|s| s.source_key.as_str()),
            Some("brep:face:1/7"),
            "every strip facet belongs to the cylinder face"
        );
        assert_eq!(
            source.as_ref().map(|s| s.topology_revision),
            Some(Revision(0)),
            "Revision(0) is the documented no-entity-revision placeholder"
        );
    }
}

// ---------------------------------------------------------------------------
// Arc-bounded planar faces at body level
// ---------------------------------------------------------------------------
